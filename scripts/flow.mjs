// Сквозная проверка живого приложения через CDP.
// Запуск: CDP_PORT=9224 APP_MATCH=tauri.localhost node scripts/flow.mjs
// Скрипт оставляет localStorage приложения чистым и перезагружает его в конце.
import fs from 'node:fs';
import { connectApp, sleep } from './cdp.mjs';

const app = await connectApp();
const { send, evaluate, logs } = app;
const results = [];
const shots = [];
const attempts = [];

function check(name, ok, detail = '') {
  results.push({ name, ok: Boolean(ok), detail: String(detail) });
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? ' — ' + detail : ''}`);
}

async function waitFor(expression, timeout = 20000, interval = 300) {
  const deadline = Date.now() + timeout;
  let lastError;
  while (Date.now() < deadline) {
    try {
      if (await evaluate(`Boolean(${expression})`)) return true;
    } catch (error) {
      lastError = error;
    }
    await sleep(interval);
  }
  throw new Error(`Не дождались: ${expression}${lastError ? ' / ' + lastError.message : ''}`);
}

async function waitQuiet(expression, timeout = 12000, interval = 300) {
  const deadline = Date.now() + timeout;
  while (Date.now() < deadline) {
    try {
      if (await evaluate(`Boolean(${expression})`)) return true;
    } catch {
      // Страница могла перерисоваться между опросами — просто пробуем снова.
    }
    await sleep(interval);
  }
  return false;
}

async function click(selector) {
  return evaluate(`(() => {
    const el = document.querySelector(${JSON.stringify(selector)});
    if (!el) throw new Error(${JSON.stringify('Нет элемента: ' + selector)});
    el.click();
    return true;
  })()`);
}

async function clickByText(selector, text) {
  return evaluate(`(() => {
    const el = [...document.querySelectorAll(${JSON.stringify(selector)})]
      .find((node) => node.textContent.includes(${JSON.stringify(text)}));
    if (!el) throw new Error(${JSON.stringify('Нет элемента ' + selector + ' с текстом ' + text)});
    el.click();
    return el.textContent.trim();
  })()`);
}

async function setInput(selector, value) {
  return evaluate(`(() => {
    const el = document.querySelector(${JSON.stringify(selector)});
    if (!el) throw new Error(${JSON.stringify('Нет поля: ' + selector)});
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(el, ${JSON.stringify(value)});
    el.dispatchEvent(new Event('input', { bubbles: true }));
    return el.value;
  })()`);
}

async function screenInfo() {
  return JSON.parse(
    await evaluate(`JSON.stringify({
      screen: document.querySelector('.nav-item.is-active .nav-label')?.textContent ?? null,
      h1: document.querySelector('.page h1')?.textContent ?? null,
      h2: document.querySelector('.page .results-head h2')?.textContent ?? null,
      cards: document.querySelectorAll('.page .station-card:not(.skeleton)').length,
      skeletons: document.querySelectorAll('.page .skeleton').length,
      countries: document.querySelectorAll('.country-tile').length,
      tags: document.querySelectorAll('.tag-pill').length,
      empty: document.querySelector('.page .empty-state h2')?.textContent ?? null,
      notice: document.querySelector('.page .notice')?.innerText.replace(/\\s+/g, ' ').trim() ?? null,
      browseTitle: document.querySelector('.page-browse .browse-head h1')?.textContent ?? null,
      searchSuggest: Boolean(document.querySelector('.search-suggest')),
    })`)
  );
}

async function playerInfo() {
  return JSON.parse(
    await evaluate(`JSON.stringify({
      cls: document.querySelector('.player')?.className ?? '',
      eyebrow: document.querySelector('.player-eyebrow')?.innerText.replace(/\\s+/g, ' ').trim() ?? '',
      name: document.querySelector('.player-name')?.textContent ?? '',
      sub: document.querySelector('.player-sub')?.textContent ?? '',
      toggle: document.querySelector('.player-toggle')?.getAttribute('aria-label') ?? '',
      eqBars: document.querySelectorAll('.player-eq i').length,
      favOn: document.querySelector('.player-fav')?.classList.contains('is-on') ?? false,
      volume: document.querySelector('.volume-range')?.value ?? null,
      audio: window.__neunAudioDebug?.() ?? null,
    })`)
  );
}

async function shot(name) {
  const response = await send('Page.captureScreenshot', {
    format: 'png',
    fromSurface: true,
    captureBeyondViewport: false,
  });
  fs.writeFileSync(`reports/${name}`, Buffer.from(response.result.data, 'base64'));
  shots.push(name);
}

try {
  // Чистый старт в десктопном размере.
  await send('Emulation.setDeviceMetricsOverride', {
    width: 1440,
    height: 1000,
    deviceScaleFactor: 1,
    mobile: false,
  });
  await evaluate(`localStorage.clear()`);
  // Явно тёмная тема на старте, чтобы проверка переключателя не зависела от ОС.
  await evaluate(`localStorage.setItem('neun-radio:settings:v1', JSON.stringify({ theme: 'dark', volume: 0.78 }))`);
  await send('Page.reload', { ignoreCache: true });
  await sleep(700);
  await waitFor(
    `document.querySelectorAll('.hero-stat strong').length >= 3 &&
     /\\d/.test(document.querySelector('.hero-stat strong')?.textContent ?? '') &&
     document.querySelectorAll('.station-card:not(.skeleton)').length >= 5 &&
     document.querySelectorAll('.skeleton').length === 0`,
    30000
  );

  let info = await screenInfo();
  const heroStats = await evaluate(
    `[...document.querySelectorAll('.hero-stat strong')].map((e) => e.textContent)`
  );
  check(
    'Обзор загружает каталог: тренды, страны, жанры, статистику',
    info.cards >= 10 && info.countries === 12 && info.tags >= 20 &&
      heroStats.every((value) => value !== '—'),
    `станций ${info.cards}, стран ${info.countries}, жанров ${info.tags}, статистика ${heroStats.join(' / ')}`
  );

  // Тема и сохранение настройки.
  await click('.theme-toggle');
  await sleep(200);
  const lightTheme = await evaluate(
    `JSON.stringify({ theme: document.documentElement.dataset.theme, saved: JSON.parse(localStorage.getItem('neun-radio:settings:v1')).theme, bg: getComputedStyle(document.body).backgroundColor })`
  );
  const light = JSON.parse(lightTheme);
  check('Светлая тема переключается и сохраняется', light.theme === 'light' && light.saved === 'light', lightTheme);
  await click('.theme-toggle');
  await sleep(200);
  const backDark = await evaluate(`document.documentElement.dataset.theme`);
  check('Возврат к тёмной теме', backDark === 'dark', backDark);

  // Реальный поток. В трендах Radio Browser бывают молчащие станции,
  // поэтому сначала пробуем заведомо рабочие потоки из этого же списка.
  let playing = null;
  const totalCards = await evaluate(
    `document.querySelectorAll('.station-grid .station-card:not(.skeleton) .station-hit').length`
  );
  const preferred = ['Heart 80s', 'Radio Paradise Main Mix', 'ZENO'];
  const tried = new Set();
  for (const preferredName of preferred) {
    const index = await evaluate(`(() => {
      const cards = [...document.querySelectorAll('.station-grid .station-card:not(.skeleton)')];
      return cards.findIndex((card) =>
        (card.querySelector('.station-name')?.textContent ?? '').includes(${JSON.stringify(preferredName)})
      );
    })()`);
    if (index < 0) continue;
    tried.add(index);
    await evaluate(`document.querySelectorAll('.station-grid .station-card:not(.skeleton) .station-hit')[${index}].click()`);
    await sleep(700);
    await waitQuiet(
      `(() => { const p = document.querySelector('.player'); return p.classList.contains('is-playing') || p.querySelector('.player-eyebrow')?.textContent.includes('Нет сигнала'); })()`,
      16000
    );
    const current = await playerInfo();
    attempts.push(current);
    if (current.cls.includes('is-playing')) {
      playing = current;
      break;
    }
  }
  for (let attempt = 0; !playing && attempt < Math.min(8, totalCards); attempt++) {
    if (tried.has(attempt)) continue;
    await evaluate(
      `document.querySelectorAll('.station-grid .station-card:not(.skeleton) .station-hit')[${attempt}].click()`
    );
    await sleep(700);
    await waitQuiet(
      `(() => { const p = document.querySelector('.player'); return p.classList.contains('is-playing') || p.querySelector('.player-eyebrow')?.textContent.includes('Нет сигнала'); })()`,
      16000
    );
    const current = await playerInfo();
    attempts.push(current);
    if (current.cls.includes('is-playing')) {
      playing = current;
      break;
    }
  }
  check(
    'Реальный радиопоток воспроизводится',
    Boolean(playing),
    playing ? `${playing.name}: ${playing.eyebrow}` : `не заиграли ${attempts.length} кандидатов`
  );
  if (playing) {
    const beforeAudio = (await playerInfo()).audio;
    await sleep(1800);
    const afterAudio = (await playerInfo()).audio;
    check(
      'Звук реально декодируется: currentTime растёт, буфер MSE получает байты',
      Boolean(
        beforeAudio && afterAudio &&
        afterAudio.currentTime > beforeAudio.currentTime + 0.8 &&
        afterAudio.bytes > 0 &&
        afterAudio.readyState >= 3 &&
        !afterAudio.paused
      ),
      beforeAudio && afterAudio
        ? `${afterAudio.mime}: ${beforeAudio.currentTime.toFixed(1)} → ${afterAudio.currentTime.toFixed(1)} с, ${afterAudio.bytes} байт`
        : 'нет диагностики аудиодвижка'
    );
    check(
      'Плеер показывает «В эфире», кнопка паузы и эквалайзер на месте',
      playing.eyebrow.toLowerCase().includes('в эфире') && playing.toggle.includes('Пауза') && playing.eqBars === 10,
      `${playing.eyebrow}; ${playing.toggle}; полосок ${playing.eqBars}`
    );
    await shot('tauri-playing.png');

    // Пауза и продолжение.
    await click('.player-toggle');
    const paused = await waitQuiet(
      `document.querySelector('.player-eyebrow')?.textContent.includes('Пауза')`,
      5000
    );
    const pauseInfo = await playerInfo();
    check('Пауза останавливает эфир', paused && !pauseInfo.cls.includes('is-playing'), pauseInfo.eyebrow);
    await click('.player-toggle');
    const resumed = await waitQuiet(
      `document.querySelector('.player').classList.contains('is-playing')`,
      12000
    );
    const resumeInfo = await playerInfo();
    check('Продолжение возвращает эфир', resumed, resumeInfo.eyebrow);
    if (resumed) playing = resumeInfo;

    // Избранное: плюс, экран, минус, пустое состояние.
    await click('.player-fav');
    await waitFor(`document.querySelector('.player-fav')?.classList.contains('is-on')`);
    const favNow = await evaluate(
      `JSON.stringify({ on: document.querySelector('.player-fav').classList.contains('is-on'), badge: [...document.querySelectorAll('.nav-item')].find((e) => e.textContent.includes('Избранное'))?.querySelector('.nav-badge')?.textContent, stored: Boolean(localStorage.getItem('neun-radio:library:v1')) })`
    );
    const fav = JSON.parse(favNow);
    check('Звезда добавляет станцию в избранное', fav.on && fav.badge === '1' && fav.stored, favNow);

    await clickByText('.nav-item', 'Избранное');
    await waitFor(`document.querySelector('.page-library')?.querySelector('h1')?.textContent === 'Избранное'`);
    await waitFor(`document.querySelector('.page-library .station-card:not(.skeleton)')`);
    info = await screenInfo();
    check('Экран «Избранное» показывает сохранённую станцию', info.cards === 1, `${info.h1}: ${info.cards}`);

    await click('.page-library .station-card .card-fav');
    await waitFor(`document.querySelector('.page-library .empty-state h2')?.textContent === 'Пока пусто'`);
    info = await screenInfo();
    check('Удаление из избранного возвращает пустое состояние', info.cards === 0 && info.empty === 'Пока пусто', info.empty);

    // Недавние: станция запомнена, история очищается.
    await clickByText('.nav-item', 'Недавние');
    await waitFor(`document.querySelector('.page-library')?.querySelector('h1')?.textContent === 'Недавние'`);
    await waitFor(`document.querySelector('.page-library .station-card:not(.skeleton)')`);
    info = await screenInfo();
    check('Экран «Недавние» показывает включённую станцию', info.cards >= 1, `${info.h1}: ${info.cards}`);
    await click('.page-library .btn-quiet-danger');
    await waitFor(`document.querySelector('.page-library .empty-state h2')?.textContent.includes('не включали')`);
    info = await screenInfo();
    check('Очистка истории работает', info.cards === 0 && info.empty.includes('не включали'), info.empty);
  } else {
    await shot('tauri-audio-failed.png');
  }

  // Страна и жанр из обзора.
  await clickByText('.nav-item', 'Обзор');
  await waitFor(`document.querySelector('.page-discover') && document.querySelector('.country-tile')`);
  const countryName = await evaluate(`document.querySelector('.country-tile .country-name').textContent`);
  await click('.country-tile');
  await waitFor(`document.querySelector('.page-browse .browse-head h1')`);
  await waitQuiet(
    `document.querySelector('.page-browse .station-grid .station-card:not(.skeleton)') ||
     document.querySelector('.page-browse .empty-state') || document.querySelector('.page-browse .notice')`,
    25000
  );
  info = await screenInfo();
  check(
    'Страна из обзора открывает подборку',
    info.browseTitle === countryName && info.notice === null,
    `${countryName}: станций ${info.cards}${info.notice ? ', ' + info.notice : ''}`
  );
  await shot('tauri-browse.png');
  await click('.back-btn');
  await waitFor(`document.querySelector('.page-discover') && document.querySelector('.country-tile')`);

  const tagName = await evaluate(`document.querySelector('.tag-pill .tag-name')?.textContent`);
  await click('.tag-pill');
  await waitFor(`document.querySelector('.page-browse .browse-head h1')`);
  await waitQuiet(
    `document.querySelector('.page-browse .station-grid .station-card:not(.skeleton)') ||
     document.querySelector('.page-browse .empty-state') || document.querySelector('.page-browse .notice')`,
    25000
  );
  info = await screenInfo();
  check(
    'Жанр из облака открывает подборку',
    info.browseTitle?.startsWith('#') && info.notice === null,
    `${tagName}: станций ${info.cards}${info.notice ? ', ' + info.notice : ''}`
  );
  await click('.back-btn');
  await waitFor(`document.querySelector('.page-discover') && document.querySelector('.country-tile')`);

  // «Все страны» и сворачивание списка.
  const beforeAll = (await screenInfo()).countries;
  await clickByText('.page-discover .section-head .text-btn', 'Все страны');
  await waitQuiet(`document.querySelectorAll('.country-tile').length > 12`, 3000);
  const afterAll = (await screenInfo()).countries;
  check('Кнопка «Все страны» раскрывает каталог', beforeAll === 12 && afterAll > 50, `${beforeAll} → ${afterAll}`);
  await clickByText('.page-discover .section-head .text-btn', 'Свернуть');
  await sleep(250);
  const afterCollapse = (await screenInfo()).countries;
  check('Список стран сворачивается обратно', afterCollapse === 12, String(afterCollapse));

  // Поиск из hero, затем пустой результат и очистка на странице поиска.
  await setInput('.hero-search-input', 'jazz');
  await sleep(200);
  await click('.hero-search-submit');
  await waitFor(`document.querySelector('.page-search')`);
  await waitQuiet(
    `document.querySelector('.page-search .results-head h2')?.textContent.includes('по запросу') ||
     document.querySelector('.page-search .empty-state') || document.querySelector('.page-search .notice')`,
    25000
  );
  info = await screenInfo();
  check(
    'Поиск из hero находит станции по «jazz»',
    info.cards > 0 && info.h2?.toLowerCase().includes('jazz') && info.notice === null,
    `${info.h2}; станций ${info.cards}${info.notice ? ', ' + info.notice : ''}`
  );
  await shot('tauri-search.png');

  await setInput('.search-page-input', 'zzzzqqqqvvvv12345');
  await waitQuiet(`document.querySelector('.page-search .empty-state h2')?.textContent === 'Ничего не нашлось'`, 25000);
  info = await screenInfo();
  check('Бессмысленный запрос показывает пустой результат', info.cards === 0 && info.empty === 'Ничего не нашлось', info.empty);
  await click('.page-search .empty-state .btn-accent');
  await waitQuiet(`document.querySelector('.search-suggest')`, 5000);
  info = await screenInfo();
  const clearedInput = await evaluate(`document.querySelector('.search-page-input')?.value ?? null`);
  check(
    '«Очистить запрос» возвращает подсказки жанров',
    info.searchSuggest && info.tags > 0 && clearedInput === '',
    `подсказок ${info.tags}, поле «${clearedInput}»`
  );

  // Мобильный вид с играющим плеером.
  await clickByText('.tab-item', 'Обзор');
  await waitFor(`document.querySelector('.page-discover') && document.querySelector('.country-tile')`);
  await send('Emulation.setDeviceMetricsOverride', {
    width: 390,
    height: 844,
    deviceScaleFactor: 2,
    mobile: true,
    screenWidth: 390,
    screenHeight: 844,
  });
  await sleep(700);
  const mobile = JSON.parse(
    await evaluate(`JSON.stringify({
      inner: [innerWidth, innerHeight],
      scrollWidth: document.documentElement.scrollWidth,
      sidebar: getComputedStyle(document.querySelector('.sidebar')).display,
      mobileHead: getComputedStyle(document.querySelector('.mobile-head')).display,
      tabbar: getComputedStyle(document.querySelector('.tabbar')).display,
      tabs: document.querySelectorAll('.tab-item').length,
      tabHeights: [...document.querySelectorAll('.tab-item')].map((e) => Math.round(e.getBoundingClientRect().height)),
      fav: (() => { const r = document.querySelector('.card-fav').getBoundingClientRect(); return [Math.round(r.width), Math.round(r.height)]; })(),
      themeBtn: (() => { const r = document.querySelector('.mobile-head .icon-btn').getBoundingClientRect(); return [Math.round(r.width), Math.round(r.height)]; })(),
      playerPlaying: document.querySelector('.player').classList.contains('is-playing'),
      volumeShown: getComputedStyle(document.querySelector('.player-volume')).display,
    })`)
  );
  check(
    'Мобильный layout 390×844 без горизонтального переполнения',
    mobile.inner[0] === 390 && mobile.scrollWidth <= 390 && mobile.sidebar === 'none' &&
      mobile.mobileHead !== 'none' && mobile.tabbar !== 'none' && mobile.tabs === 4,
    mobileJson(mobile)
  );
  check(
    'Мобильные тапы не меньше 40 px',
    mobile.tabHeights.every((h) => h >= 40) && mobile.fav.every((n) => n >= 40) &&
      mobile.themeBtn.every((n) => n >= 40),
    `вкладки ${mobile.tabHeights.join('/')}, звезда ${mobile.fav.join('×')}, тема ${mobile.themeBtn.join('×')}`
  );
  check(
    'В мобильном плеере звук продолжается, громкость скрыта по дизайну',
    mobile.playerPlaying && mobile.volumeShown === 'none',
    `играет=${mobile.playerPlaying}, громкость=${mobile.volumeShown}`
  );
  await shot('tauri-mobile-playing.png');
} catch (error) {
  check('Сценарий проверки дошёл до конца', false, error.stack ?? String(error));
  try {
    await shot('tauri-flow-failed.png');
  } catch {
    // Скриншот необязателен, если страница уже недоступна.
  }
} finally {
  try {
    // Возвращаем приложение пользователю в чистом виде.
    await evaluate(`localStorage.clear()`);
    await send('Emulation.setDeviceMetricsOverride', {
      width: 1440,
      height: 1000,
      deviceScaleFactor: 1,
      mobile: false,
    });
    await send('Page.reload', { ignoreCache: true });
    await sleep(800);
  } catch {
    // Приложение могли закрыть — это не должно скрывать итог проверок.
  }
  const failed = results.filter((item) => !item.ok);
  const browserIssues = logs.filter((line) => /^EXCEPTION|^ERROR|Uncaught|panicked/i.test(line));
  const blockedImages = logs.filter((line) => line.includes('ERR_BLOCKED_BY_RESPONSE')).length;
  fs.writeFileSync(
    'reports/flow-report.json',
    JSON.stringify({ results, attempts, browserIssues, blockedImages, shots }, null, 2)
  );
  console.log(`\nИТОГ: ${results.length - failed.length}/${results.length} проверок пройдено; блокированных чужих логотипов: ${blockedImages}; исключений JS: ${browserIssues.length}`);
  if (browserIssues.length) console.log(browserIssues.join('\n'));
  app.close();
  process.exitCode = failed.length ? 1 : 0;
}

function mobileJson(mobile) {
  return `viewport ${mobile.inner.join('×')}, scrollWidth ${mobile.scrollWidth}, sidebar ${mobile.sidebar}, header ${mobile.mobileHead}, tabbar ${mobile.tabbar}, вкладок ${mobile.tabs}`;
}
