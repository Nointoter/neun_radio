// Выполнить выражение на странице приложения: node scripts/eval.mjs "document.title"
import { connectApp } from './cdp.mjs';

const app = await connectApp();
try {
  const value = await app.evaluate(process.argv[2] ?? 'document.title');
  console.log(typeof value === 'string' ? value : JSON.stringify(value, null, 2));
} finally {
  app.close();
}
