# neunRadio — передача состояния

Дата: 20.12.2026 (Asia/Yekaterinburg). Проект: `E:\neun\neun_radio`.

## Что готово

- Полноценный интерфейс на Leptos 0.8 CSR: обзор с каталогом Radio Browser,
  поиск, страны/жанры, избранное, недавние, тёмная/светлая темы, мобильный
  layout, один общий плеер.
- **Звук переписан и реально проверен в Tauri 2 / WebView2.** Работают MP3 и
  AAC: Heart 80s (MP3 128 kbps, Великобритания) и Radio Paradise Main Mix EU
  (AAC 320 kbps). `currentTime` растёт, `readyState = 4`, UI — «В ЭФИРЕ»;
  воспроизведение проверялось дольше минуты с очисткой буфера.
- Пауза останавливает поток, «продолжить» заново подключается к эфиру и
  возвращает звук. Переключение станций закрывает предыдущую сессию.
- Зависающая Christmas Hits Radio NL даёт понятную ошибку через ~15 с.
  France Info (AAC-URL из трендов) не отвечает и также уходит в timeout.
- `cargo check --workspace` — OK; `cargo test --workspace` — **14 host-тестов
  OK** (финальный прогон после release-сборки).
- `cargo tauri build --debug --no-bundle` — OK.
- `cargo tauri build` — OK: NSIS `neunRadio_0.1.0_x64-setup.exe` (2,66 MiB)
  и MSI `neunRadio_0.1.0_x64_en-US.msi` (3,55 MiB) в `target/release/bundle/`.
- Полный CDP-сценарий `scripts/flow.mjs` на Tauri: **23/23 PASS, JS-исключений
  0**, 13 заблокированных чужих логотипов (штатно). Финальный прогон сделан
  на `target/release/neun_radio.exe` после релизной сборки. Отчёт и лог локально:
  `reports/flow-report.json` и `reports/flow-run.log` (каталог `reports/` целиком
  в `.gitignore`; в git идут только скриншоты из `docs/assets/`).
- NSIS-установщик проверен тихой установкой в отдельный каталог, запуском
  установленного EXE и удалением без остатка. MSI проверен административной
  распаковкой (`msiexec /a`): EXE внутри найден. Это не заменяет ручную проверку
  установки на чистой машине и проверку подписи.

## Ключевые файлы

- `src-tauri/src/lib.rs` — Tauri-команда `stream_proxy_url` и локальный
  TCP/HTTP-ретранслятор (`reqwest` + `tokio`, loopback, chunked, без ICY,
  CORS `*`, таймауты 10/15/30 с, редиректы до 8).
- `src/audio_engine.js` — `fetch` → `MediaSource`; выбор MIME по
  `Content-Type`; watchdog 15 с; обрезка буфера старше 20 с каждые 24 чанка;
  `pauseAudio`, `setAudioVolume`; `window.__neunAudioDebug()`;
  `pagehide`-очистка (убирает ложный `network error` при перезагрузке).
- `src/audio.rs` — wasm-bindgen-импорт JS-функций и единые `Closure`-колбэки.
- `src/state.rs` — `init_audio`, `play_station`, `play_fresh`, `pause`,
  `toggle_play`; маппинг кодов `timeout`/`unsupported`/`ended`/`decode`/
  `autoplay`/`network` в русские сообщения. Поля `loaded_id` и `resume()` нет:
  после паузы всегда создаётся новая сессия.
- `src-tauri/Cargo.toml` — добавлены `reqwest 0.13` (`stream`) и
  `tokio 1` (`io-util`, `net`, `time`).
- `scripts/flow.mjs` — аудио-шаг выбирает Heart 80s / Radio Paradise / ZENO
  и отдельно проверяет рост `currentTime` и байтов MSE; исправлены ожидания
  10 полос эквалайзера и регистра «В ЭФИРЕ».
- `scripts/shot.mjs`, `scripts/eval.mjs`, `scripts/cdp.mjs` — инструменты
  отладки. `shot.mjs` перезагружает страницу и не запускает звук.
- `scripts/gallery.mjs` — съёмка трёх финальных скриншотов Playing-состояния в
  `docs/assets/` с проверкой роста `currentTime` и очисткой localStorage после
  прогона.

## Почему именно так со звуком

Прямой `<audio>` с живым потоком зависал в WebView2 и чистом Edge:
Chromium просит `Range`, Icecast игнорирует диапазоны и отдаёт эфир с начала,
загрузчик зацикливается без внятной ошибки. Короткий MP3 с MDN играл, `curl`
и `fetch` качали те же потоки — проблема именно в медиазагрузчике.

Старый клон `E:\Tauri\lofi-engine` (Svelte + Tone.js, Tauri v1) — не сетевое
радио; его «фикс тишины» — `base: "./"` в Vite для локальных ассетов. Идею
обычного `new Audio()` для живого потока он не решает; чужие файлы не менялись.
Итоговое решение — собственный Rust-ретранслятор и MSE.

Проверено в WebView2: MSE поддерживает `audio/mpeg`, `audio/aac`,
`audio/mp4; codecs="mp4a.40.2"`, `audio/webm; codecs="opus"`; не поддерживает
Ogg/Vorbis, Ogg/Opus, FLAC. `audio.play()` можно вызывать сразу после
`audio.src = objectURL`, до `sourceopen`, — это сохраняет пользовательский жест.

## Что осталось / возможные улучшения

- Установщики 0.1.0 собраны, но не подписаны сертификатом подписи кода:
  SmartScreen может предупреждать. Для следующих релизов нужна подпись и,
  желательно, проверка установки на чистой машине с Windows 10/11.
- Не реализованы HLS, Ogg/Opus, FLAC и медиа-клавиши Windows. Это осознанные
  ограничения текущей версии, а не незавершённая отладка.
- В трендах Radio Browser есть мёртвые станции; выбор случайной волны может
  попасть на такую. Улучшение на будущее — рейтинг проверенных хостов,
  предварительная проверка потока или автопереход на следующую станцию.
  Сейчас пользователь через 15 с видит причину и может выбрать другую.
- После успешного потока стоит вручную послушать разные жанры/устройства
  вывода и проверить громкость; автоматика проверяет рост `currentTime` и
  байтов, но не качество звука на конкретной колонке.
- CSP в `tauri.conf.json` пока `null`; для следующих релизов стоит ужесточить.
- Git-репозиторий: <https://github.com/Nointoter/neun_radio>, ветка `main`.
  Не коммитить `target/`, `dist/`, `.cache/`, `reports/`, `releases/`.
  Релиз 0.1.0 оформлен тегом `v0.1.0` и GitHub Release; заметки —
  `docs/releases/v0.1.0.md`.

## Как продолжить проверку

```powershell
$env:NO_COLOR = 'false'
cargo test --workspace
cargo tauri build --debug --no-bundle
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=9224'
Start-Process .\target\debug\neun_radio.exe
$env:CDP_PORT = '9224'; $env:APP_MATCH = 'tauri.localhost'
node .\scripts\flow.mjs
```

После прогона приложение остаётся запущенным в чистом виде (localStorage
очищен, страница перезагружена); остановите его перед следующей сборкой.
Финальные скриншоты Playing-состояния лежат в `docs/assets/`, отчёт и логи
прогонов — локально в `reports/` (не в git). Временные диагностические пробы
`audio-proxy-probe.mjs` и `stream-probe.mjs` удалены.
