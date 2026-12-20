# AGENTS.md — neunRadio

Коротко для следующего агента. Подробности и состояние — в
`docs/HANDOFF.md` и `README.md`.

## Границы и язык

- Работаем только в `E:\neun\neun_radio`. `E:\neun\neun_sudoku`,
  `E:\Tauri\lofi-engine` и прочие проекты — только чтение/референс, без правок.
- Общение с пользователем и документация/комментарии — по-русски.
  Идентификаторы, имена файлов, команды и API — английские.
- Не вызывайте `create_goal`, если пользователь прямо не попросил автономную
  цель. Делегирования — по глобальным правилам DSH; каждое отмечайте в
  `reports/delegations.log`. Архитектуру и финальные правки не делегируйте.

## Сборка и проверки

Среда: Windows, Rust/Cargo 1.100, Trunk 0.21.14, cargo-tauri 2.12, Node 22.

```powershell
$env:NO_COLOR = 'false'           # NO_COLOR=1 ломает Trunk 0.21.14!
cargo check --workspace
cargo test --workspace            # 14 host-тестов
cargo tauri build --debug --no-bundle
cargo tauri build --no-bundle     # release EXE: target\release\neun_radio.exe
cargo tauri build                 # NSIS + MSI: target\release\bundle\
```

Перед сборкой закройте запущенные `neun_radio.exe` и `trunk serve`; Trunk пишет
в тот же `dist`. Сборка Tauri запускает `trunk build --release`. Не правите
`dist/`, `target/` и `.cache/` вручную.

Сквозная CDP-проверка (настоящий Tauri, не браузер):

```powershell
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=9224'
Start-Process .\target\release\neun_radio.exe
$env:CDP_PORT = '9224'; $env:APP_MATCH = 'tauri.localhost'
node .\scripts\flow.mjs
```

`flow.mjs` сам очищает localStorage и перезагружает приложение в конце. Ждёт
до 16 секунд на станцию (watchdog 15 с). Не делайте вывод «звука нет» только по
`readyState` или статусу UI: смотрите `window.__neunAudioDebug()` —
`currentTime` и `bytes` должны расти. Результат — локальный
`reports/flow-report.json` (каталог `reports/` целиком в `.gitignore`).
Активные чужие Edge-процессы не убивайте; тестовые запускайте с временным
профилем и останавливайте только свои.

## Аудио: не откатывайтесь на прямой `<audio src=…>`

В WebView2/Chromium медиазагрузчик не может играть живые Icecast/Shoutcast:
Range-запросы зацикливаются. Это проверено на чистом Edge и Tauri. Рабочая
архитектура:

1. `src-tauri/src/lib.rs`: `stream_proxy_url` → loopback HTTP-ретранслятор
   через `reqwest` без ICY-метаданных и с CORS.
2. `src/audio_engine.js`: `fetch` → `ReadableStream` → `SourceBuffer` →
   `MediaSource` → `HTMLAudioElement`.
3. `src/audio.rs` — только wasm-bindgen-мост; `src/state.rs` — статусы и
   русские сообщения.

`audio.play()` вызывается синхронно до `await` — иначе autoplay-политика может
заблокировать запуск. Пауза полностью закрывает сессию; resume открывает новое
соединение. Не заменяйте `SourceBuffer` на `MediaSource` с фиксированным
MIME: поддержка проверена только для `audio/mpeg`, `audio/aac`,
`audio/mp4; codecs="mp4a.40.2"`, `audio/webm; codecs="opus"`. Ogg и FLAC в
этом WebView2 не поддерживаются. Станции HLS отсекаются в `Station`.

Если меняете движок, перепроверьте: Heart 80s (MP3), Radio Paradise Main Mix
EU (AAC), Christmas Hits NL (зависает → timeout), пауза → тишина → возврат,
переключение станций без утечек старого fetch. `pagehide` должен помечать
сессию остановленной, чтобы перезагрузка не давала ложный console.error.

## Каталог и интерфейс

- `state.rs` — единственное место действий; UI декларативен. Статусы:
  `Idle`, `Loading`, `Playing`, `Paused`, `Error(String)`.
- `api.rs` перебирает три узла Radio Browser, три круга повторов; `join_url`
  и `encode_component` покрыты host-тестами. `hidebroken=true` не спасает от
  мёртвых потоков — это нормально.
- Станции с `hls = 1`, пустым именем и дубли отфильтровываются в `api.rs`.
- Сценарный тест `flow.mjs` ожидает 10 полос эквалайзера (6 слева + 4 справа),
  CSS `text-transform` даёт «В ЭФИРЕ» в `innerText` — проверки регистра
  учитывают это. После изменения разметки обновляйте селекторы и ожидания.
- `window.__neunAudioDebug()` — только диагностика для CDP; не используйте её
  как API приложения.

## Документация и отчёт

После значимых изменений обновляйте `README.md` и `docs/HANDOFF.md`, добавляйте
новые факты проверки, а не предположения. Не коммитьте `target`, `dist`,
`.cache`, `reports/`, `releases/`; финальные скриншоты для документации — в
`docs/assets/`. Git-репозиторий: `Nointoter/neun_radio`, ветка `main`; релизы
публикуются тегами `vX.Y.Z` и GitHub Releases. Временные диагностические
скрипты удаляйте. Итоговый EXE для пользователя — `target\release\neun_radio.exe`.
