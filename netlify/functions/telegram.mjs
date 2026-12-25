import { timingSafeEqual } from "node:crypto";
import { readFileSync } from "node:fs";
import { setTimeout as wait } from "node:timers/promises";
import { getStore } from "@netlify/blobs";
import { webhookSecret } from "../secret.mjs";
import { initSync, message_plan, inline_plan, parse_translation } from "../wasm/translator.js";

initSync({ module: readFileSync("netlify/wasm/translator_bg.wasm") });

async function translate(plan) {
  const url = new URL("https://api.mymemory.translated.net/get");
  url.searchParams.set("q", plan.text);
  url.searchParams.set("langpair", plan.pair);
  try {
    const response = await fetch(url, { signal: AbortSignal.timeout(6000) });
    if (response.ok) return JSON.parse(parse_translation(await response.text()));
  } catch {
    // Telegramga ichki xato yoki shaxsiy matnni qaytarmaymiz.
  }
  return { error: "Tarjima xizmati bilan bog‘lanib bo‘lmadi. Qayta urinib ko‘ring." };
}

async function handleMessage(message, store) {
  const chat_id = message.chat.id;
  const key = `lang-${chat_id}`;
  const saved = await store.get(key, { consistency: "strong" });
  const plan = JSON.parse(message_plan(saved ?? "uz en", message.text ?? ""));
  if (plan.save) await store.set(key, plan.save);
  if (plan.reply) return { method: "sendMessage", chat_id, text: plan.reply };
  const result = await translate(plan);
  return { method: "sendMessage", chat_id, text: result.text ?? result.error };
}

async function handleInline(query, store) {
  const answer = {
    method: "answerInlineQuery",
    inline_query_id: query.id,
    is_personal: true,
    cache_time: 0,
    results: [],
  };
  const raw = inline_plan(query.chat_type ?? "", query.query);
  if (!raw) return answer;
  // Yozish vaqtida kelgan so‘rovlardan oxirgisini tarjima qilamiz.
  const key = `inline-${query.from.id}`;
  await store.set(key, query.id);
  await wait(650);
  if (await store.get(key, { consistency: "strong" }) !== query.id) return answer;
  const plan = JSON.parse(raw);
  const result = await translate(plan);
  if (result.text) {
    answer.results.push({
      type: "article",
      id: "translation",
      title: plan.title,
      description: result.text,
      input_message_content: { message_text: result.text },
    });
  }
  return answer;
}

export default async function handler(request) {
  if (request.method !== "POST") return new Response(null, { status: 405 });
  const token = process.env.TELEGRAM_BOT_TOKEN?.trim();
  if (!token) return new Response(null, { status: 503 });
  const secret = Buffer.from(request.headers.get("x-telegram-bot-api-secret-token") ?? "");
  const expected = Buffer.from(webhookSecret(token));
  if (secret.length !== expected.length || !timingSafeEqual(secret, expected)) {
    return new Response(null, { status: 403 });
  }

  const update = await request.json();
  const store = getStore("owner-translator");
  // Telegram webhook javobidagi method qiymati orqali xabarni o‘zi yuboradi.
  if (update.message?.chat?.type === "private") {
    return Response.json(await handleMessage(update.message, store));
  }
  if (update.inline_query) {
    return Response.json(await handleInline(update.inline_query, store));
  }
  return new Response(null, { status: 204 });
}
