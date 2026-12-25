import { createHmac } from "node:crypto";

// Telegram tokenidan webhook uchun alohida, barqaror qiymat hosil qilamiz.
export function webhookSecret(token) {
  return createHmac("sha256", token).update("owner-translator-telegram-webhook").digest("hex");
}
