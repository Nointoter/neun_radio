// Минимальный CDP-клиент для проверок интерфейса (Edge или WebView2 Tauri).
export async function connectApp({
  port = process.env.CDP_PORT ?? '9222',
  match = process.env.APP_MATCH ?? '127.0.0.1:1422',
} = {}) {
  const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
  const page = targets.find((t) => t.type === 'page' && t.url.includes(match));
  if (!page) throw new Error(`нет вкладки ${match} на CDP ${port}`);
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => {
    ws.addEventListener('open', resolve, { once: true });
    ws.addEventListener('error', () => reject(new Error('CDP WebSocket error')), { once: true });
  });
  let nextId = 1;
  const pending = new Map();
  const logs = [];
  ws.addEventListener('message', (ev) => {
    const message = JSON.parse(ev.data);
    if (message.id && pending.has(message.id)) {
      pending.get(message.id)(message);
      pending.delete(message.id);
      return;
    }
    if (message.method === 'Runtime.exceptionThrown') {
      const d = message.params.exceptionDetails;
      logs.push(`EXCEPTION: ${d.exception?.description ?? d.text}`);
    } else if (message.method === 'Runtime.consoleAPICalled') {
      const text = message.params.args.map((a) => a.value ?? a.description ?? '').join(' ');
      logs.push(`${message.params.type.toUpperCase()}: ${text}`);
    } else if (message.method === 'Log.entryAdded' && message.params.entry.level === 'error') {
      logs.push(`LOG: ${message.params.entry.text}`);
    } else if (message.method === 'Network.loadingFailed' && !message.params.canceled) {
      logs.push(`NET: ${message.params.errorText} (${message.params.type})`);
    }
  });
  const send = (method, params = {}) =>
    new Promise((resolve) => {
      const id = nextId++;
      pending.set(id, resolve);
      ws.send(JSON.stringify({ id, method, params }));
    });
  for (const domain of ['Runtime', 'Log', 'Network', 'Page']) await send(`${domain}.enable`);
  const evaluate = async (expression) => {
    const response = await send('Runtime.evaluate', {
      expression,
      returnByValue: true,
      awaitPromise: true,
      userGesture: true,
    });
    if (response.result?.exceptionDetails) {
      const details = response.result.exceptionDetails;
      throw new Error(details.exception?.description ?? details.text);
    }
    return response.result?.result?.value;
  };
  return { send, evaluate, logs, close: () => ws.close() };
}

export const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

export const appReport = `JSON.stringify({
  theme: document.documentElement.dataset.theme,
  heading: document.querySelector('h1')?.innerText.trim() ?? null,
  cards: document.querySelectorAll('.station-card:not(.skeleton)').length,
  skeletons: document.querySelectorAll('.skeleton').length,
  countries: document.querySelectorAll('.country-tile').length,
  tags: document.querySelectorAll('.tag-pill').length,
  empty: document.querySelector('.empty-state h2')?.textContent ?? null,
  notice: document.querySelector('.notice')?.innerText.trim() ?? null,
  player: document.querySelector('.player')?.innerText.replace(/\\s+/g, ' ').trim() ?? null,
  playerClasses: document.querySelector('.player')?.className ?? null,
  favorites: document.querySelectorAll('.nav-item .nav-badge')[0]?.textContent ?? null,
  recent: document.querySelectorAll('.nav-item .nav-badge')[1]?.textContent ?? null,
})`;
