// Сетевой аудиодвижок neunRadio.
//
// HTMLAudioElement напрямую с Icecast/Shoutcast в Chromium WebView2 зависает:
// медиазагрузчик читает поток диапазонами, а станции отвечают на Range
// текущим эфиром с начала. Поэтому байты забирает обычный fetch, а
// MediaSource отдаёт их декодеру как непрерывный MP3/AAC-поток.
//
// В Tauri fetch идёт через локальный Rust-ретранслятор (CORS + чистая
// звуковая дорожка без ICY-метаданных). В обычном браузере — напрямую.

const WATCHDOG_MS = 15000;
const TRIM_BEHIND_SECONDS = 20;
const TRIM_EVERY_CHUNKS = 24;
const DEFAULT_VOLUME = 0.78;

let current = null;
let volume = DEFAULT_VOLUME;

function mimeForContentType(contentType) {
  const type = String(contentType || "").split(";")[0].trim().toLowerCase();
  if (type.includes("mpegurl")) return null;
  if (
    ["audio/mpeg", "audio/mp3", "audio/mpeg3", "audio/x-mpeg", "audio/x-mp3"].includes(type) ||
    type === "application/octet-stream" ||
    type === ""
  ) {
    return "audio/mpeg";
  }
  if (["audio/aac", "audio/aacp", "audio/x-aac", "audio/aac-adts"].includes(type)) {
    return "audio/aac";
  }
  if (["audio/mp4", "audio/m4a", "audio/x-m4a"].includes(type)) {
    return 'audio/mp4; codecs="mp4a.40.2"';
  }
  if (type === "audio/webm" || type === "video/webm") {
    return 'audio/webm; codecs="opus"';
  }
  // Ogg/Vorbis, Ogg/Opus и FLAC в MSE этого WebView2 не поддерживаются.
  if (type.includes("ogg") || type.includes("opus") || type.includes("flac")) return null;
  return MediaSource.isTypeSupported(type) ? type : null;
}

function armWatchdog(session) {
  if (!session || session.stopped) return;
  if (session.timer) clearTimeout(session.timer);
  session.timer = setTimeout(() => {
    session.timer = null;
    fail(session, "timeout");
  }, WATCHDOG_MS);
}

function cleanup(session) {
  if (!session || session.stopped) return;
  session.stopped = true;
  if (session.timer) clearTimeout(session.timer);
  session.timer = null;
  try {
    session.controller.abort();
  } catch {
    // AbortController уже остановлен.
  }
  try {
    if (session.reader) session.reader.cancel().catch(() => {});
  } catch {
    // Поток уже закрыт.
  }
  try {
    session.audio.pause();
  } catch {
    // Элемент мог быть уже удалён.
  }
  try {
    session.audio.removeAttribute("src");
    session.audio.load();
  } catch {
    // После удаления src ошибок не ждём.
  }
  URL.revokeObjectURL(session.objectUrl);
  if (current === session) current = null;
}

function fail(session, reason) {
  if (!session || session.stopped || current !== session) return;
  cleanup(session);
  try {
    session.onError(reason);
  } catch (error) {
    console.error("[neunRadio audio] onError callback failed", error);
  }
}

function waitForSourceOpen(session) {
  if (session.mediaSource.readyState === "open") return Promise.resolve();
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error("sourceopen timeout")), WATCHDOG_MS);
    session.mediaSource.addEventListener(
      "sourceopen",
      () => {
        clearTimeout(timer);
        resolve();
      },
      { once: true },
    );
  });
}

function appendChunk(session, chunk) {
  return new Promise((resolve, reject) => {
    const buffer = session.sourceBuffer;
    const done = () => {
      buffer.removeEventListener("updateend", done);
      buffer.removeEventListener("error", onError);
      resolve();
    };
    const onError = () => {
      buffer.removeEventListener("updateend", done);
      buffer.removeEventListener("error", onError);
      reject(buffer.error || new Error("SourceBuffer error"));
    };
    buffer.addEventListener("updateend", done);
    buffer.addEventListener("error", onError);
    try {
      buffer.appendBuffer(chunk);
    } catch (error) {
      buffer.removeEventListener("updateend", done);
      buffer.removeEventListener("error", onError);
      reject(error);
    }
  });
}

async function trimBehind(session) {
  const buffer = session.sourceBuffer;
  if (!buffer || buffer.updating || !buffer.buffered.length) return;
  const cutoff = session.audio.currentTime - TRIM_BEHIND_SECONDS;
  const start = buffer.buffered.start(0);
  const end = buffer.buffered.end(0);
  if (cutoff <= start + 2 || cutoff >= end) return;
  await new Promise((resolve) => {
    const done = () => {
      buffer.removeEventListener("updateend", done);
      resolve();
    };
    buffer.addEventListener("updateend", done);
    try {
      buffer.remove(start, cutoff);
    } catch {
      buffer.removeEventListener("updateend", done);
      resolve();
    }
  });
}

async function resolveSourceUrl(url) {
  const tauri = window.__TAURI_INTERNALS__;
  if (tauri && typeof tauri.invoke === "function") {
    return await tauri.invoke("stream_proxy_url", { url });
  }
  return url;
}

async function run(session, originalUrl) {
  let sourceUrl;
  try {
    sourceUrl = await resolveSourceUrl(originalUrl);
  } catch (error) {
    console.error("[neunRadio audio] stream relay failed", error);
    fail(session, "network");
    return;
  }
  if (session.stopped) return;

  let response;
  try {
    response = await fetch(sourceUrl, {
      signal: session.controller.signal,
      cache: "no-store",
      redirect: "follow",
    });
  } catch (error) {
    if (session.stopped) return;
    console.error("[neunRadio audio] fetch failed", error);
    fail(session, "network");
    return;
  }
  armWatchdog(session);

  if (!response.ok || !response.body) {
    try {
      await response.body?.cancel();
    } catch {
      // Тело уже закрыто.
    }
    fail(session, "network");
    return;
  }

  const mime = mimeForContentType(response.headers.get("content-type"));
  if (!mime || !MediaSource.isTypeSupported(mime)) {
    try {
      await response.body.cancel();
    } catch {
      // Тело уже закрыто.
    }
    console.warn(
      "[neunRadio audio] unsupported media type",
      response.headers.get("content-type"),
    );
    fail(session, "unsupported");
    return;
  }

  try {
    await waitForSourceOpen(session);
    if (session.stopped) return;
    session.sourceBuffer = session.mediaSource.addSourceBuffer(mime);
    session.mime = mime;
  } catch (error) {
    console.error("[neunRadio audio] MediaSource setup failed", error);
    fail(session, "unsupported");
    return;
  }

  const reader = response.body.getReader();
  session.reader = reader;
  let chunks = 0;
  try {
    while (!session.stopped) {
      const { done, value } = await reader.read();
      if (session.stopped) break;
      if (done) {
        fail(session, "ended");
        break;
      }
      if (!value || value.byteLength === 0) continue;
      await appendChunk(session, value);
      if (session.stopped) break;
      session.bytes = (session.bytes || 0) + value.byteLength;
      chunks += 1;
      armWatchdog(session);
      if (chunks % TRIM_EVERY_CHUNKS === 0) {
        try {
          await trimBehind(session);
        } catch (error) {
          console.warn("[neunRadio audio] buffer trim failed", error);
        }
      }
    }
  } catch (error) {
    if (session.stopped) return;
    console.error("[neunRadio audio] playback pipeline failed", error);
    const reason =
      error && (error.name === "QuotaExceededError" || error.name === "InvalidStateError")
        ? "decode"
        : "network";
    fail(session, reason);
  }
}

export function startAudio(url, onPlaying, onWaiting, onError) {
  if (current) cleanup(current);

  const audio = new Audio();
  audio.preload = "auto";
  audio.volume = volume;
  const mediaSource = new MediaSource();
  const objectUrl = URL.createObjectURL(mediaSource);
  const session = {
    audio,
    mediaSource,
    objectUrl,
    controller: new AbortController(),
    onPlaying,
    onWaiting,
    onError,
    timer: null,
    reader: null,
    sourceBuffer: null,
    mime: null,
    bytes: 0,
    stopped: false,
  };
  current = session;

  audio.addEventListener("playing", () => {
    if (session.stopped || current !== session) return;
    armWatchdog(session);
    onPlaying();
  });
  audio.addEventListener("waiting", () => {
    if (session.stopped || current !== session) return;
    onWaiting();
  });
  audio.addEventListener("error", () => {
    console.error("[neunRadio audio] media error", audio.error);
    fail(session, "decode");
  });
  audio.addEventListener("ended", () => fail(session, "ended"));

  // play() вызывается до любого await: это сохраняет пользовательский жест
  // для autoplay-политики WebView2.
  audio.src = objectUrl;
  try {
    const playResult = audio.play();
    if (playResult && typeof playResult.catch === "function") {
      playResult.catch((error) => {
        if (session.stopped) return;
        console.error("[neunRadio audio] play() rejected", error);
        fail(session, error && error.name === "NotAllowedError" ? "autoplay" : "decode");
      });
    }
  } catch (error) {
    console.error("[neunRadio audio] play() threw", error);
    fail(session, "decode");
    return;
  }

  armWatchdog(session);
  run(session, url).catch((error) => {
    if (session.stopped) return;
    console.error("[neunRadio audio] unexpected pipeline error", error);
    fail(session, "network");
  });
}

export function pauseAudio() {
  if (current) cleanup(current);
}

export function setAudioVolume(nextVolume) {
  const value = Number(nextVolume);
  if (!Number.isFinite(value)) return;
  volume = Math.min(1, Math.max(0, value));
  if (current) {
    try {
      current.audio.volume = volume;
    } catch {
      // Элемент уже остановлен.
    }
  }
}

// Перезагрузка страницы обрывает fetch на уровне браузера. Помечаем сессию
// остановленной заранее, чтобы этот ожидаемый обрыв не попадал в консоль.
window.addEventListener("pagehide", () => {
  if (current) cleanup(current);
});

// Диагностический снимок для CDP-проверок и ручной отладки.
window.__neunAudioDebug = () => {
  if (!current) return null;
  return {
    currentTime: current.audio.currentTime,
    readyState: current.audio.readyState,
    paused: current.audio.paused,
    mime: current.mime,
    bytes: current.bytes,
    buffered: current.sourceBuffer ? current.sourceBuffer.buffered.length : 0,
  };
};
