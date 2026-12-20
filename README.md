# neunRadio

Настольное радио всего мира: **Tauri 2 + Rust + Leptos 0.8 (CSR)** и каталог
[Radio Browser](https://www.radio-browser.info/). Тёмный и светлый интерфейс,
поиск, страны, жанры, избранное, недавние станции и настоящий звук в WebView2.

![neunRadio: Heart 80s в эфире](docs/assets/screenshot-dark.png)

**Скачать:** [neunRadio 0.1.0 для Windows x64](https://github.com/Nointoter/neun_radio/releases/tag/v0.1.0)
([заметки о выпуске](docs/releases/v0.1.0.md)). В релизе — установщики NSIS и
MSI, portable-архив и SHA-256. Установщики не подписаны: SmartScreen может
показать предупреждение.

## Что умеет

- **Обзор.** Статистика каталога, 15 трендов, 12 стран с раскрытием до всех
  доступных стран, облако жанров. Всё, кроме героя, приходит из Radio Browser.
- **Поиск.** Поиск по названию с задержкой 320 мс, подсказки жанров, пустое
  состояние и очистка запроса.
- **Подборки.** Экран страны или жанра с карточками станций и переходом назад.
- **Слушание.** Один общий плеер живёт при переходах по экранам. Play/pause,
  громкость, избранное, состояния загрузки, эфира, паузы и понятная ошибка.
- **Библиотека.** Избранное и недавние хранятся только в `localStorage`, без
  аккаунта и сервера neunRadio. История ограничена 24 станциями.
- **Темы и адаптивность.** Тёмная/светлая тема запоминается. На узком экране
  боковая навигация сменяется нижней панелью, плеер остаётся доступным.
- **Кэш.** Последний каталог и настройки показываются сразу, затем обновляются
  по сети. Если сети нет, уже загруженный каталог остаётся на экране.

Станция из каталога не гарантирует вещание: Radio Browser индексирует и чужие
нестабильные потоки. neunRadio не зависает на них: через 15 секунд без данных
показывает «Нет сигнала» и причину. Например, на момент проверки 20.12.2026
`Christmas Hits Radio NL` отдавал 1254 байта и замолкал, а `France Info`
не отвечал; обе станции корректно переходят в ошибку, а Heart 80s и
Radio Paradise AAC играют.

## Запуск

Нужны Windows 10/11 с WebView2, Rust (edition 2024, проверено на 1.100),
[Trunk](https://trunkrs.dev/) 0.21 и `cargo-tauri` 2.x.

```powershell
cd E:\neun\neun_radio
cargo tauri dev
```

Готовая release-сборка:

```powershell
cargo tauri build --no-bundle
.\target\release\neun_radio.exe
```

Установщики NSIS и MSI:

```powershell
cargo tauri build
```

Результат — `target\release\bundle\nsis\neunRadio_0.1.0_x64-setup.exe` и
`target\release\bundle\msi\neunRadio_0.1.0_x64_en-US.msi`. Debug-вариант для
отладки: `cargo tauri build --debug --no-bundle`, результат —
`target\debug\neun_radio.exe`.

Для быстрой разработки только фронтенда: `trunk serve --port 1422` и открыть
`http://127.0.0.1:1422/`. В обычном браузере нет Rust-ретранслятора, поэтому
звук идёт прямым `fetch` и зависит от CORS станции; для реального слушания
используйте Tauri.

## Как устроен звук

Прямой `<audio src="поток">` в WebView2/Chromium **не работает** с живыми
Icecast/Shoutcast-потоками. Медиазагрузчик запрашивает `Range: bytes=0-`,
получает поток без поддержки диапазонов, затем повторяет запросы с других
смещений; сервер каждый раз начинает эфир заново. `readyState` остаётся 0,
`waiting` повторяется, внятной ошибки нет.

Рабочая схема:

```text
станция (HTTP/HTTPS, MP3 или AAC)
        │  reqwest, без ICY-метаданных
        ▼
src-tauri/src/lib.rs: локальный HTTP-ретранслятор 127.0.0.1:<эфемерный порт>
        │  chunked HTTP + CORS, Content-Type станции
        ▼
src/audio_engine.js: fetch → ReadableStream → SourceBuffer → MediaSource
        │  audio.src = blob:…, audio.play() вызывается до await
        ▼
HTMLAudioElement в WebView2 (MP3/AAC декодируются MSE)
```

1. При нажатии Play Rust-команда `stream_proxy_url` проверяет URL (только
   `http`/`https`), создаёт `reqwest::Client` с таймаутами, слушает
   `127.0.0.1:0` и возвращает фронтенду локальный URL. Поток она забирает
   только при подключении WebView, не заранее.
2. Ретранслятор отдаёт `Content-Type` станции, `Transfer-Encoding: chunked`,
   CORS-заголовки, не запрашивает `Icy-MetaData`. Если станция молчит 15 секунд,
   ответ закрывается; `OPTIONS` обслуживается отдельно. Одно соединение
   обслуживается за раз, порт живёт 30 секунд ожидания.
3. `audio_engine.js` создаёт `Audio` и `MediaSource`, вызывает `audio.play()`
   синхронно в пользовательском жесте, затем читает `fetch(...).body` и
   добавляет чанки в `SourceBuffer`.
4. MSE-тип выбирается по `Content-Type`: MP3 → `audio/mpeg`, AAC →
   `audio/aac`, MP4/M4A → `audio/mp4; codecs="mp4a.40.2"`, WebM →
   `audio/webm; codecs="opus"`. На неподдерживаемый тип или ошибку декодера
   выводится «Формат этого потока пока не поддерживается…».
5. Watchdog фронтенда — 15 секунд без новых байтов или события `playing`.
   Каждые 24 чанка движок удаляет из буфера данные старше 20 секунд позади
   `currentTime`, чтобы память не росла в бесконечном эфире.
6. Пауза отменяет `fetch` и читатель, останавливает элемент и освобождает
   object URL. «Продолжить» открывает **новое** соединение с новым
   ретранслятором — это даёт актуальный эфир, а не догон старого буфера.

Коды ошибок из JS и сообщения в `src/state.rs`: `timeout` — станция не
ответила вовремя; `ended`/`decode` — поток оборвался или не декодировался;
`unsupported` — формат MSE не подходит; `autoplay` — нажмите кнопку ещё раз;
остальные (`network` и т. п.) — поток не отвечает.

### Ограничения звука

- HLS (`.m3u8`) не поддерживается и отсекается ещё в модели; станции с
  `hls = 1` в каталоге не показываются.
- В этой версии WebView2 MSE не поддерживает Ogg/Vorbis, Ogg/Opus и FLAC.
  Такие потоки дают сообщение о неподдерживаемом формате.
- Проверены MP3 (Heart 80s, 128 kbps) и AAC (Radio Paradise Main Mix EU,
  320 kbps). Поддержка формата конкретной станцией всё равно зависит от того,
  что она реально отдаёт и какие заголовки использует.
- Некоторые станции мертвы, блокируют нестандартный User-Agent, требуют
  HTTPS-переадресацию или геолокацию. Это ограничения каталога/вещателя, а
  не ожидание, которое neunRadio может убрать. Таймаут и понятная ошибка —
  штатное поведение.
- Выборка громкости идёт в `HTMLAudioElement.volume`; системная громкость и
  медиа-клавиши Windows не перехватываются.

## Проверка

```powershell
cargo test --workspace        # 14 host-тестов: модель, API-пути, склейка URL
cargo check --workspace
cargo tauri build --debug --no-bundle
cargo tauri build --no-bundle
```

Сквозной сценарий через Chrome DevTools Protocol запускает настоящий Tauri,
кликает по интерфейсу и проверяет не только статус, но и `currentTime`:

```powershell
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=9224'
Start-Process .\target\release\neun_radio.exe
$env:CDP_PORT = '9224'
$env:APP_MATCH = 'tauri.localhost'
node .\scripts\flow.mjs
```

Сценарий проходит обзор, темы, реальный поток, рост MSE-буфера, паузу/возврат,
избранное, недавние, страну, жанр, раскрытие стран, поиск, пустой поиск,
очистку и мобильный layout. Последний результат на 20.12.2026 — **23/23 PASS,
JS-исключений 0**. Отчёт и лог сохраняются локально в `reports/flow-report.json`
и `reports/flow-run.log`; каталог `reports/` целиком в `.gitignore`. Финальные
скриншоты для документации — в `docs/assets/`.

Скрипты:

- `node scripts/eval.mjs "<JS>"` — выполнить выражение на странице (CDP_PORT и
  APP_MATCH те же). В Tauri `window.__neunAudioDebug()` возвращает
  `{currentTime, readyState, paused, mime, bytes, buffered}`.
- `node scripts/shot.mjs 1440 1000 1 out.png [dark|light]` — снимок текущего
  приложения (для Tauri нужны CDP_PORT и APP_MATCH; скрипт перезагружает
  страницу и снимает её без запуска звука).
- `node scripts/gallery.mjs` — три финальных скриншота играющего приложения:
  `docs/assets/screenshot-dark.png`, `screenshot-light.png`, `screenshot-mobile.png`.
  Скрипт сам запускает Heart 80s, проверяет рост `currentTime` и очищает
  localStorage после съёмки.
- `scripts/cdp.mjs` — небольшой клиент CDP для Node 22, без npm-зависимостей.

Грабли окружения:

- Trunk 0.21.14 **ломается при `NO_COLOR=1`**. Наоборот, эту переменную нужно
  снимать или выставлять в `false` перед `trunk build`/`cargo tauri build`.
- Сборка Trunk и Rust занимает минуты; для свежей проверки лучше запускать
  debug-Tauri, который использует `dist` после `trunk build --release`.
- В `tauri.conf.json` включены права `core:default`; JS-вызов идёт через
  `window.__TAURI_INTERNALS__.invoke("stream_proxy_url", { url })`. CSP сейчас
  `null` (локальное приложение без сторонних скриптов); для публичного
  распространения стоит ужесточить CSP и подписать установщик.
- `reports/` целиком локальный и не коммитится: там отчёты и снимки CDP-прогонов,
  логи сборок и временные файлы. В git лежат только финальные скриншоты
  `docs/assets/screenshot-*.png`, на которые ссылается README (полный список
  правил — в `.gitignore`). Не путайте замороженные снимки с текущим состоянием
  приложения.

## Структура

```text
src/
  main.rs, app.rs        точка входа Leptos и оболочка
  state.rs               AppState, все действия, статусы и ошибки плеера
  model.rs               станции, кэш, настройки, избранное; host-тесты
  api.rs                 Radio Browser: balance по узлам, retry, URL
  audio.rs               wasm-bindgen мост к audio_engine.js
  audio_engine.js        fetch + MediaSource, watchdog, очистка буфера
  storage.rs             localStorage
  ui/                    discover, search, library, player, nav, icons
styles.css               тёмная/светлая темы, адаптивность, анимации
src-tauri/src/lib.rs     команда stream_proxy_url и TCP-ретранслятор
scripts/                 CDP-проверки и скриншоты
reports/                 локальные отчёты, логи и CDP-снимки (не в git)
docs/assets/             финальные скриншоты для документации
docs/HANDOFF.md          передача состояния и следующие шаги
```

## Приватность и данные

Каталог и обложки приходят с публичного Radio Browser и сайтов вещателей.
Настройки, кэш, избранное и история лежат в `localStorage` с ключами
`neun-radio:settings:v1`, `neun-radio:cache:v1`, `neun-radio:library:v1`.
Аккаунтов, телеметрии и серверов neunRadio нет.

Публичный API Radio Browser неофициальный по доступности: клиент перебирает
`all.api.radio-browser.info`, `de1.api.radio-browser.info` и
`fi1.api.radio-browser.info`, делает три круга с паузами и запоминает
рабочий узел на сессию. Логотипы станций — чужие изображения и могут не
загружаться; на это есть запасной значок.
