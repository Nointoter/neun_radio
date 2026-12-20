// Финальные скриншоты играющего приложения в docs/assets/: тёмный, светлый и мобильный.
// Запуск: CDP_PORT=9224 APP_MATCH=tauri.localhost node scripts/gallery.mjs
// Скрипт сам включает Heart 80s, проверяет рост currentTime и убирает за собой localStorage.
import fs from 'node:fs';
import { connectApp, sleep } from './cdp.mjs';

const app = await connectApp();
const { send, evaluate, logs } = app;

async function waitFor(expression, timeout = 20000) {
  const deadline = Date.now() + timeout;
  while (Date.now() < deadline) {
    try {
      if (await evaluate(`Boolean(${expression})`)) return true;
    } catch {
      // Страница могла перерисоваться между опросами.
    }
    await sleep(250);
  }
  throw new Error(`Не дождались: ${expression}`);
}

async function shot(name) {
  const response = await send('Page.captureScreenshot', {
    format: 'png',
    fromSurface: true,
    captureBeyondViewport: false,
  });
  fs.mkdirSync('docs/assets', { recursive: true });
  fs.writeFileSync(`docs/assets/${name}`, Buffer.from(response.result.data, 'base64'));
  console.log('saved docs/assets/' + name);
}

try {
  await send('Emulation.setDeviceMetricsOverride', {
    width: 1440,
    height: 1000,
    deviceScaleFactor: 1,
    mobile: false,
  });
  await evaluate(`localStorage.clear(); localStorage.setItem('neun-radio:settings:v1', JSON.stringify({ theme: 'dark', volume: 0.78 }))`);
  await send('Page.reload', { ignoreCache: true });
  await waitFor(
    `document.querySelectorAll('.station-card:not(.skeleton)').length >= 15 && document.querySelectorAll('.skeleton').length === 0`,
    30000
  );
  const clicked = await evaluate(`(() => {
    const card = [...document.querySelectorAll('.station-grid .station-card:not(.skeleton)')]
      .find((node) => (node.querySelector('.station-name')?.textContent ?? '').includes('Heart 80s'));
    if (!card) return false;
    card.querySelector('.station-hit').click();
    return true;
  })()`);
  if (!clicked) throw new Error('В трендах нет Heart 80s');
  await waitFor(`document.querySelector('.player')?.classList.contains('is-playing')`, 15000);
  const before = JSON.parse(await evaluate(`JSON.stringify(window.__neunAudioDebug?.() ?? null)`));
  await sleep(1600);
  const after = JSON.parse(await evaluate(`JSON.stringify(window.__neunAudioDebug?.() ?? null)`));
  if (!before || !after || after.currentTime <= before.currentTime + 0.6) {
    throw new Error(`Звук не подтверждён: ${JSON.stringify({ before, after })}`);
  }
  console.log('audio', JSON.stringify({ before, after }));
  await shot('screenshot-dark.png');

  await evaluate(`document.querySelector('.theme-toggle').click()`);
  await waitFor(`document.documentElement.dataset.theme === 'light'`);
  await sleep(500);
  await shot('screenshot-light.png');

  await evaluate(`document.querySelector('.theme-toggle').click()`);
  await waitFor(`document.documentElement.dataset.theme === 'dark'`);
  await send('Emulation.setDeviceMetricsOverride', {
    width: 390,
    height: 844,
    deviceScaleFactor: 2,
    mobile: true,
    screenWidth: 390,
    screenHeight: 844,
  });
  await sleep(600);
  await shot('screenshot-mobile.png');
} finally {
  try {
    await send('Emulation.setDeviceMetricsOverride', {
      width: 1440,
      height: 1000,
      deviceScaleFactor: 1,
      mobile: false,
    });
    await evaluate(`localStorage.clear()`);
    await send('Page.reload', { ignoreCache: true });
    await sleep(700);
  } catch {
    // Приложение могли закрыть — это не должно скрывать результат галереи.
  }
  const issues = logs.filter((line) => /^EXCEPTION|^ERROR|Uncaught|panicked/i.test(line));
  console.log('JS issues:', issues.length);
  if (issues.length) console.log(issues.join('\n'));
  app.close();
  if (issues.length) process.exitCode = 1;
}
