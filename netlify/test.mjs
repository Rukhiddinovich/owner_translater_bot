import assert from "node:assert/strict";
import test from "node:test";
import { setEnvironmentContext } from "@netlify/blobs";
import handler from "./functions/telegram.mjs";
import { webhookSecret } from "./secret.mjs";

const token = "test-only";
process.env.TELEGRAM_BOT_TOKEN = token;
setEnvironmentContext({
  siteID: "test-site", token: "test-only",
  edgeURL: "https://blobs.test", uncachedEdgeURL: "https://blobs.test",
});

const stored = new Map();
const translations = [];
globalThis.fetch = async (address, request) => {
  const url = new URL(address);
  if (url.hostname === "api.mymemory.translated.net") {
    translations.push(url.searchParams.get("q"));
    return Response.json({
      responseStatus: 200, quotaFinished: false,
      responseData: { translatedText: "Men o&#39;qiyman." },
    });
  }
  assert.equal(url.hostname, "blobs.test");
  if (request.method === "put" || request.method === "PUT") {
    stored.set(url.pathname, request.body);
    return new Response(null, { status: 200 });
  }
  const value = stored.get(url.pathname);
  return new Response(value, { status: value === undefined ? 404 : 200 });
};

function post(update, secret = webhookSecret(token)) {
  return handler(new Request("https://example.test/.netlify/functions/telegram", {
    method: "POST",
    headers: { "x-telegram-bot-api-secret-token": secret },
    body: JSON.stringify(update),
  }));
}

const message = (id, text) => ({ message: { chat: { id, type: "private" }, text } });

test("wrong webhook secret is rejected before processing the request", async () => {
  assert.equal((await post(message(1, "Hi"), "wrong")).status, 403);
});

test("directions are saved separately for private chats", async () => {
  const response = await (await post(message(1, "/lang en uz"))).json();
  assert.match(response.text, /en → uz/);
  assert.match((await (await post(message(2, "/help"))).json()).text, /uz → en/);
  assert.match((await (await post(message(1, "/help"))).json()).text, /en → uz/);
  const answer = await (await post(message(1, "I study."))).json();
  assert.deepEqual(answer, { method: "sendMessage", chat_id: 1, text: "Men o'qiyman." });
});

test("only the latest inline query from the same sender is translated", async () => {
  const query = (id, text) => ({ inline_query: { id, query: text, from: { id: 7 }, chat_type: "private" } });
  const [first, second] = await Promise.all([post(query("1", "uz: I")), post(query("2", "uz: I study."))]);
  assert.deepEqual((await first.json()).results, []);
  const answer = await second.json();
  assert.equal(answer.method, "answerInlineQuery");
  assert.equal(answer.results[0].input_message_content.message_text, "Men o'qiyman.");
  assert.equal(translations.includes("I"), false);
});

test("group messages and inline queries are ignored", async () => {
  const group = { message: { chat: { id: 3, type: "group" }, text: "Salom" } };
  assert.equal((await post(group)).status, 204);
  const result = await post({ inline_query: { chat_type: "group", query: "ru: Salom", id: "3" } });
  assert.deepEqual((await result.json()).results, []);
});
