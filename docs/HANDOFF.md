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

## Android

- Сгенерирован `src-tauri/gen/android` (Tauri 2, package `com.neun.radio`,
  текущая версия 0.1.1, versionCode 1001; первая 0.1.0/1000 была сломана,
  minSdk 24, target/compileSdk 37).
  В `AndroidManifest.xml` подключён `network_security_config.xml`: cleartext
  запрещён везде, кроме `127.0.0.1` и `localhost` — только для loopback
  ретранслятора. APK содержит `arm64-v8a`, `armeabi-v7a`, `x86`, `x86_64`.
- Сборка: `cargo tauri android build --ci --apk --aab` с `NO_COLOR=false`,
  `GRADLE_OPTS=-Dorg.gradle.daemon=false`, JDK 21, Android SDK platform 37,
  Rust targets для Android. `gen/android` коммитится; `build`, `.gradle`,
  `local.properties`, `tauri.settings.gradle`, `keystore.properties`
  игнорируются.
- Release-подпись условная: `app/build.gradle.kts` читает
  `src-tauri/gen/android/keystore.properties` (поля `storeFile`, `keyAlias`,
  `password`). Без файла получается неподписанный release; секреты в git не
  входят (`git check-ignore` проверен). JKS: `C:\Users\Nointoter\.tauri\neunRadio\upload-keystore.jks`
  (RSA 2048, alias `upload`); резервная копия свойств:
  `C:\Users\Nointoter\.tauri\neunRadio\keystore.properties`. **Ключ и пароль
  нужно сохранить и забэкапить**: без JKS нельзя выпустить обновление.
  SHA-256 сертификата: `88:2F:78:54:6C:08:0A:C3:E6:81:EB:AE:60:B2:CC:EE:01:0C:8B:3F:74:EA:9E:0E:0A:C3:50:45:EC:E5:93:B7`.
- **Исправление краша 0.1.1.** На новом realme RMX5000 (Android 14) 0.1.0
  падала сразу после запуска с `SIGABRT` и `Abort message: 'Expect
  rustls-platform-verifier to be initialized'` в `tokio-rt-worker`: там HTTPS
  доходил до проверки сертификата. В 0.1.1 `MainActivity.onCreate` загружает
  `neun_radio_lib` и до `super.onCreate()` передаёт `applicationContext` в JNI
  `initRustlsVerifier` (`src-tauri/src/lib.rs`), который вызывает
  `rustls_platform_verifier::android::init_with_env`. В зависимости добавлены
  `jni 0.22` и `rustls-platform-verifier 0.7.1`, в Android Gradle — JVM-модуль
  `org.rustls:rustls-platform-verifier:0.2.0` и Maven-архив rustls; ProGuard
  сохраняет `org.rustls.platformverifier.**`. Версия проекта поднята до 0.1.1.
- Финальные Android-артефакты 0.1.1 (локально в `releases/v0.1.1-android/`):
  `neunRadio_0.1.1_android-universal.apk` — 42 669 799 байт, SHA-256
  `2ccaa3dc07e44bcc6faed4b6f030aacc1440d866fa6b343a1acddf2c25987830`;
  `neunRadio_0.1.1_android.aab` — 18 757 943 байта, SHA-256
  `a58735a468780af90cfdbaa0886b617370915870120cb3d49e097a3993e1fb03`.
  `apksigner` подтверждает APK Signature Scheme v2 и тот же сертификат
  `CN=neunRadio`; `jarsigner` подтверждает AAB. Источники — те же release-файлы
  в `src-tauri/gen/android/app/build/outputs/`.
- Архив Android-артефактов 0.1.0 (локально в `releases/v0.1.0-android/`):
  `neunRadio_0.1.0_android-universal.apk` — 42 559 795 байт, SHA-256
  `0d6ceaf0acc793e7d9f6ab4343c261d67a1b6d3514e522728a152308cb671434`;
  `neunRadio_0.1.0_android.aab` — 18 709 434 байт, SHA-256
  `17e69beb0082f5ee7122a501a3b211b588fadb352cb7154e1695380832c2feec`.
  `apksigner` подтверждает APK Signature Scheme v2 и один сертификат
  `CN=neunRadio`; `jarsigner` подтверждает AAB. Источники:
  `src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk`
  и `.../bundle/universalRelease/app-universal-release.aab`.
- **Проверка 0.1.0 на realme RMX3472 (Android 14, WebView 159, serial
  fae628fb)**:
  release APK установлен (`adb install -r`), запущен, каталог загрузился —
  статистика 69 793 станции, 235 стран, 633 языка, тренды видны. 101 SMOOTH
  JAZZ (MP3 192 kbps) показывает «В ЭФИРЕ»; `dumpsys audio` подтверждает
  `AudioPlaybackConfiguration ... com.neun.radio ... state:started`, AAudio,
  44,1 кГц, stereo. После паузы активная дорожка исчезает, после возврата
  создаётся новая (`piid:327`, снова started).
- **Проверка 0.1.1 на realme RMX5000 (Android 14, SDK 34, serial
  7XSOBICUIZJVSGMJ):** APK установлен поверх 0.1.0 (`adb install -r`), после
  12 секунд запуска процесс жив, crash-буфер пуст. Каталог загрузился: 69 795
  станций, 235 стран, 630 языков. «Случайная волна» включила Europe 1 (MP3,
  128 kbps): AAudio 48 кГц, `state:started` (pid 7073). Поиск «Jazz» → 48
  станций, запуск 101 SMOOTH JAZZ (MP3, 192 kbps) → «В ЭФИРЕ», новая AAudio
  дорожка 44,1 кГц, `state:started` (`piid:103655`). Пауза → `state:stopped`,
  возврат → `state:started`; открывались «Поиск» и «Избранное». В release APK
  проверены JNI-символ `Java_com_neun_radio_MainActivity_initRustlsVerifier` и
  классы `org.rustls.platformverifier`.
- **Особенность сети телефона:** Wi‑Fi HUAWEI-Noin: TCP до Radio Browser
  открывается, но HTTPS-рукопожатие `all/de1/fi1.api.radio-browser.info`
  зависает и у системного `curl`, и у WebView; HTTP к тому же хосту отвечает
  200. HTTPS к Google/GitHub работает, с ПК HTTPS Radio Browser — 200.
  Мобильный интернет на телефоне недоступен (после отключения Wi‑Fi сети нет;
  Wi‑Fi восстановлен). Поэтому в `src-tauri/src/lib.rs` добавлена команда
  `radio_api_json`: `src/api.rs` на Android (Tauri + Android UA) вызывает её
  через `window.__TAURI_INTERNALS__.invoke`, Rust `reqwest` перебирает 3 узла
  по 2 круга, сначала HTTPS, затем HTTP (таймаут 9 с на попытку). Это обход
  только для публичного каталога; на десктопе и в веб-сборке путь не изменился,
  звук и дальше идёт через loopback-ретранслятор и `MediaSource`.
- Не проверено: загрузка AAB в Google Play и установка из Play; 0.1.1 на
  RMX3472 и других устройствах; полный автоматический flow на Android.
  Проверка выполнена точечно по обзору, поиску, случайной волне, двум
  MP3-станциям и паузе/возврату.

## Ключевые файлы

- `src-tauri/src/lib.rs` — Tauri-команды `stream_proxy_url`, `radio_api_json`
  и локальный TCP/HTTP-ретранслятор (`reqwest` + `tokio`, loopback, chunked,
  без ICY, CORS `*`, таймауты 10/15/30 с, редиректы до 8).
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
  Windows-релиз 0.1.0 оформлен тегом `v0.1.0` и GitHub Release; Android —
  тегами `v0.1.0-android` (архив) и `v0.1.1-android` (исправление) с
  GitHub Releases; заметки — `docs/releases/v0.1.0.md`,
  `v0.1.0-android.md` и `v0.1.1-android.md`.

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
