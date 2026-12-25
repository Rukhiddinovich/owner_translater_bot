import { webhookSecret } from "./secret.mjs";

const token = process.env.TELEGRAM_BOT_TOKEN?.trim();
const site = process.argv[2];
if (!token || !/^https:\/\/[a-z0-9-]+\.netlify\.app\/?$/i.test(site ?? "")) {
  console.error("TELEGRAM_BOT_TOKEN va Netlify loyihasining HTTPS manzilini kiriting.");
  process.exit(1);
}

const url = new URL("/.netlify/functions/telegram", site).href;
const secret_token = webhookSecret(token);

async function telegram(method, data = {}) {
  const response = await fetch(`https://api.telegram.org/bot${token}/${method}`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify(data),
    signal: AbortSignal.timeout(15000),
  });
  const result = await response.json();
  if (!result.ok) throw new Error(`${method} bajarilmadi. Telegram kodi ${response.status}.`);
  return result.result;
}

try {
  const bot = await telegram("getMe");
  if (bot.username.toLowerCase() !== "ownertranslatorbot") {
    throw new Error("Token OwnerTranslatorBot ga tegishli emas.");
  }
  const check = await fetch(url, {
    method: "POST",
    headers: { "content-type": "application/json", "x-telegram-bot-api-secret-token": secret_token },
    body: JSON.stringify({ update_id: 0 }),
    signal: AbortSignal.timeout(15000),
  });
  if (check.status !== 204) {
    throw new Error(`Netlify tekshiruvi HTTP ${check.status}. Funksiya va tokenni tekshiring.`);
  }
  await telegram("setWebhook", { url, secret_token, allowed_updates: ["message", "inline_query"] });
  const info = await telegram("getWebhookInfo");
  if (info.url !== url) throw new Error("Telegram webhook manzilini tasdiqlamadi.");
  console.log("OwnerTranslatorBot Netlify’ga ulandi. Telegram’da /help yuboring.");
} catch (error) {
  console.error(error.name === "Error" ? error.message : "Ulanish amalga oshmadi.");
  process.exitCode = 1;
}
