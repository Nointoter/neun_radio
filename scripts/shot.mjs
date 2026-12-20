// Скриншот и короткий отчёт о состоянии приложения.
// Запуск: node scripts/shot.mjs <width> <height> <dpr> <out.png> [theme]
// Нужен запущенный Edge с --remote-debugging-port=9222 и открытым http://127.0.0.1:1422/.
// Для Tauri: CDP_PORT=9224 APP_MATCH=tauri.localhost node scripts/shot.mjs ...
import { writeFileSync } from 'node:fs';

const [width, height, dpr, out, theme] = process.argv.slice(2);
const cdpPort = process.env.CDP_PORT ?? '9222';
const appMatch = process.env.APP_MATCH ?? '127.0.0.1:1422';
const targets = await (await fetch(`http://127.0.0.1:${cdpPort}/json/list`)).json();
const page = targets.find((t) => t.type === 'page' && t.url.includes(appMatch));
if (!page) {
  console.error(`нет вкладки с приложением ${appMatch} на CDP ${cdpPort}`);
  process.exit(1);
}
const ws = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener('open', r, { once: true }));
let id = 1;
const pending = new Map();
const logs = [];
ws.addEventListener('message', (ev) => {
  const m = JSON.parse(ev.data);
  if (m.id && pending.has(m.id)) {
    pending.get(m.id)(m);
    pending.delete(m.id);
    return;
  }
  if (m.method === 'Runtime.exceptionThrown') {
    const d = m.params.exceptionDetails;
    logs.push(`EXCEPTION: ${d.exception?.description ?? d.text}`);
  } else if (m.method === 'Runtime.consoleAPICalled') {
    logs.push(`${m.params.type.toUpperCase()}: ${m.params.args.map((a) => a.value ?? a.description).join(' ')}`);
  } else if (m.method === 'Log.entryAdded' && m.params.entry.level === 'error') {
    logs.push(`LOG: ${m.params.entry.text}`);
  } else if (m.method === 'Network.loadingFailed' && !m.params.canceled) {
    logs.push(`NET: ${m.params.errorText} (${m.params.type})`);
  }
});
const send = (method, params = {}) =>
  new Promise((res) => {
    const myId = id++;
    pending.set(myId, res);
    ws.send(JSON.stringify({ id: myId, method, params }));
  });
const evaluate = async (expression) => {
  const res = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
  if (res.result?.exceptionDetails) {
    throw new Error(res.result.exceptionDetails.exception?.description ?? res.result.exceptionDetails.text);
  }
  return res.result?.result?.value;
};
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

await send('Runtime.enable');
await send('Log.enable');
await send('Network.enable');
await send('Page.enable');
await send('Emulation.setDeviceMetricsOverride', {
  width: Number(width),
  height: Number(height),
  deviceScaleFactor: Number(dpr ?? 1),
  mobile: Number(width) <= 960,
});
if (theme) {
  await evaluate(
    `(() => {
      const key = 'neun-radio:settings:v1';
      let settings = {};
      try { settings = JSON.parse(localStorage.getItem(key) ?? '{}'); } catch {}
      settings.theme = ${JSON.stringify(theme)};
      localStorage.setItem(key, JSON.stringify(settings));
    })()`,
  );
}

await send('Page.reload', { ignoreCache: true });
await sleep(4500);
const report = await evaluate(`JSON.stringify({
  title: document.title,
  theme: document.documentElement.dataset.theme,
  cards: document.querySelectorAll('.station-card:not(.skeleton)').length,
  skeletons: document.querySelectorAll('.skeleton').length,
  countries: document.querySelectorAll('.country-tile').length,
  tags: document.querySelectorAll('.tag-pill').length,
  heroStats: [...document.querySelectorAll('.hero-stat strong')].map(n => n.textContent.trim()),
  notice: document.querySelector('.notice')?.innerText.trim() ?? null,
  viewport: [window.innerWidth, window.innerHeight],
  scrollWidth: document.documentElement.scrollWidth,
  mainScrollWidth: document.querySelector('.content')?.scrollWidth,
  mainClientWidth: document.querySelector('.content')?.clientWidth,
})`);
console.log(report);
if (logs.length) console.log('BROWSER LOGS:\n' + logs.join('\n'));
const shot = await send('Page.captureScreenshot', { format: 'png' });
writeFileSync(out, Buffer.from(shot.result.data, 'base64'));
console.log('saved', out, theme ?? 'as-is');
ws.close();
