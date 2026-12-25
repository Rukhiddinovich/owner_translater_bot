//! Telegram shaxsiy chatlarida tarjimonni ishga tushiradi.

use std::collections::HashMap;
use std::env;
use std::thread;
use std::time::{Duration, Instant};

use first_rust_project::{Direction, LANGUAGES, client, translate};
use serde::Deserialize;
use serde::de::{DeserializeOwned, IgnoredAny};
use serde_json::json;
use ureq::Agent;

const HELP: &str = "Tarjima qilish uchun matn yuboring. Matn MyMemory xizmatiga yuboriladi.\n\
    /lang ru — tilni aniqlab, ruschaga tarjima qilish\n\
    /lang uz ru — o‘zbekchadan ruschaga tarjima qilish\n\
    /langs — barcha til kodlari\n\
    /uz — o‘zbekchadan inglizchaga\n\
    /en — inglizchadan o‘zbekchaga\n\n\
    Boshqa shaxsiy chatda @OwnerTranslatorBot ru: Salom deb yozing va tarjimani tanlang.";

// Telegram javobidan faqat ishlatiladigan maydonlarni o‘qiymiz.
#[derive(Deserialize)]
struct ApiResponse<T> {
    ok: bool,
    result: Option<T>,
}

#[derive(Deserialize)]
struct BotInfo {
    username: String,
    #[serde(default)]
    supports_inline_queries: bool,
}

#[derive(Deserialize)]
struct Update {
    update_id: i64,
    message: Option<Message>,
    inline_query: Option<InlineQuery>,
}

#[derive(Deserialize)]
struct InlineQuery {
    id: String,
    from: Sender,
    query: String,
    chat_type: Option<String>,
}

#[derive(Deserialize)]
struct Sender {
    id: i64,
}

#[derive(Deserialize)]
struct Message {
    chat: Chat,
    text: Option<String>,
}

#[derive(Deserialize)]
struct Chat {
    id: i64,
    #[serde(rename = "type")]
    kind: String,
}

// Har bir shaxsiy chat o‘z til juftligini saqlaydi.
fn reply(client: &Agent, chats: &mut HashMap<i64, Direction>, message: &Message) -> Option<String> {
    if message.chat.kind != "private" {
        return None;
    }
    let text = message.text.as_deref().unwrap_or_default().trim();
    let direction = chats.entry(message.chat.id).or_default();

    if let Some(choice) = Direction::from_command(text) {
        return Some(match choice {
            Ok(next) => {
                *direction = next;
                let (from, to) = direction.codes();
                format!("Tarjima yo‘nalishi {from} → {to}. Matn yuboring.")
            }
            Err(error) => error.to_owned(),
        });
    }

    let answer = match text.split_whitespace().next() {
        Some("/start" | "/help") => {
            let (from, to) = direction.codes();
            format!("Hozirgi yo‘nalish {from} → {to}\n\n{HELP}")
        }
        Some("/langs") => LANGUAGES.to_owned(),
        Some(command) if command.starts_with('/') => "Buyruqlar uchun /help yozing.".into(),
        None => "Iltimos, tarjima qilish uchun matn yuboring.".into(),
        _ => match translate(client, direction, text) {
            Ok(result) | Err(result) => result,
        },
    };
    Some(answer)
}

// Telegram bot nomidan keyingi matnni yuboradi. Masalan, "ru: Salom".
fn inline_input(query: &InlineQuery) -> Option<(Direction, &str)> {
    if !matches!(query.chat_type.as_deref(), Some("private" | "sender")) {
        return None;
    }
    let (pair, text) = query.query.split_once(':')?;
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    Some((Direction::parse(pair).ok()?, text))
}

fn answer_inline(client: &Agent, base: &str, query: &InlineQuery) -> Result<(), &'static str> {
    let mut results = Vec::new();
    if let Some((direction, text)) = inline_input(query) {
        match translate(client, &direction, text) {
            Ok(result) => {
                let (from, to) = direction.codes();
                results.push(json!({
                    "type": "article",
                    "id": "translation",
                    "title": format!("{from} → {to}"),
                    "description": result,
                    "input_message_content": { "message_text": result }
                }));
            }
            Err(_) => {
                eprintln!("Inline tarjima topilmadi. Til kodlari va xizmat limitini tekshiring.")
            }
        }
    } else if !matches!(query.chat_type.as_deref(), Some("private" | "sender")) {
        println!("Inline: shaxsiy chat turi tasdiqlanmadi.");
    } else {
        println!("Inline: til kodi va matn kutilmoqda. Masalan, ru: Salom");
    }
    // Foydalanuvchi natijani tanlagandagina Telegram uni suhbatga yuboradi.
    let accepted = telegram::<bool>(
        client,
        base,
        "answerInlineQuery",
        &[
            ("inline_query_id", &query.id),
            ("results", &json!(results).to_string()),
            ("is_personal", "true"),
            ("cache_time", "0"),
        ],
    )?;
    if !accepted {
        return Err("Telegram natijani qabul qilmadi.");
    }
    if !results.is_empty() {
        println!("Inline: Telegram tarjimani qabul qildi.");
    }
    Ok(())
}

// Token URL ichida bo‘ladi. Xato yuz bersa, URL yoki xom HTTP xatosini chiqarmaymiz.
fn telegram<T: DeserializeOwned>(
    client: &Agent,
    base: &str,
    method: &str,
    fields: &[(&str, &str)],
) -> Result<T, &'static str> {
    let mut response = client
        .post(format!("{base}/{method}"))
        .config()
        .timeout_global(Some(Duration::from_secs(40)))
        .build()
        .send_form(fields.iter().copied())
        .map_err(|error| match error {
            ureq::Error::StatusCode(401 | 404) => "Telegram tokenini tekshiring.",
            ureq::Error::StatusCode(409) => "Bot boshqa jarayonda ishlayapti yoki webhook ulangan.",
            ureq::Error::StatusCode(400) => {
                "Telegram so‘rovni rad etdi. So‘rov eskirgan bo‘lishi mumkin."
            }
            ureq::Error::StatusCode(429) => "Telegram so‘rovlar chegarasiga yetildi.",
            _ => "Telegram bilan aloqa uzildi.",
        })?;

    let data: ApiResponse<T> = response
        .body_mut()
        .read_json()
        .map_err(|_| "Telegram javobini o‘qib bo‘lmadi.")?;
    if !data.ok {
        return Err("Telegram so‘rovni rad etdi.");
    }
    data.result.ok_or("Telegram natija qaytarmadi.")
}

fn main() -> Result<(), &'static str> {
    let token = env::var("TELEGRAM_BOT_TOKEN").map_err(|_| "TELEGRAM_BOT_TOKEN ni kiriting.")?;
    let token = token.trim();
    if !token.contains(':')
        || !token
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b":_-".contains(&c))
    {
        return Err("BotFather bergan tokenni tekshiring.");
    }
    let base = format!("https://api.telegram.org/bot{token}");
    let client = client();
    let bot: BotInfo = telegram(&client, &base, "getMe", &[])?;
    println!(
        "https://t.me/{} ishga tushdi. To‘xtatish uchun Ctrl+C bosing.",
        bot.username
    );
    if !bot.supports_inline_queries {
        println!("Boshqa chatlarda ishlatish uchun @BotFather orqali /setinline ni yoqing.");
    } else {
        println!(
            "Inline rejimi yoqilgan. Shaxsiy chatda @{} ru: Salom deb yozing.",
            bot.username
        );
    }

    let mut chats = HashMap::new();
    let mut pending: HashMap<i64, (Instant, InlineQuery)> = HashMap::new();
    let mut offset = 0;
    loop {
        // Yozish davomida faqat har bir foydalanuvchining oxirgi so‘rovini saqlaymiz.
        let timeout = if pending.is_empty() { "25" } else { "1" };
        let updates: Vec<Update> = match telegram(
            &client,
            &base,
            "getUpdates",
            &[
                ("offset", &offset.to_string()),
                ("timeout", timeout),
                ("allowed_updates", r#"["message","inline_query"]"#),
            ],
        ) {
            Ok(updates) => updates,
            Err(error) => {
                eprintln!("{error} 5 soniyadan keyin qayta urinaman.");
                thread::sleep(Duration::from_secs(5));
                continue;
            }
        };

        for update in updates {
            offset = update.update_id + 1;
            if let Some(query) = update.inline_query {
                // Shaxsiy matn, chat ID va token terminalga chiqarilmaydi.
                if !pending.contains_key(&query.from.id) {
                    println!("Inline: Telegramdan so‘rov keldi.");
                }
                pending.insert(query.from.id, (Instant::now(), query));
            }
            let Some(message) = update.message else {
                continue;
            };
            let Some(answer) = reply(&client, &mut chats, &message) else {
                continue;
            };
            if let Err(error) = telegram::<IgnoredAny>(
                &client,
                &base,
                "sendMessage",
                &[("chat_id", &message.chat.id.to_string()), ("text", &answer)],
            ) {
                eprintln!("Javob yuborilmadi. {error}");
            }
        }

        pending.retain(|_, (received, query)| {
            if received.elapsed() < Duration::from_millis(650) {
                return true;
            }
            if let Err(error) = answer_inline(&client, &base, query) {
                eprintln!("Inline javob yuborilmadi. {error}");
            }
            false
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_accepts_target_or_pair_and_keeps_punctuation() {
        for (input, expected, message) in [
            ("ru: Salom!", ("auto", "ru"), "Salom!"),
            ("uz en: Vaqt 12:30", ("uz", "en"), "Vaqt 12:30"),
            ("zh-CN uz: 你好", ("zh-cn", "uz"), "你好"),
        ] {
            let query = InlineQuery {
                id: "1".into(),
                from: Sender { id: 2 },
                query: input.into(),
                chat_type: Some("private".into()),
            };
            let (direction, text) = inline_input(&query).unwrap();
            assert_eq!(direction.codes(), expected);
            assert_eq!(text, message);
        }
    }

    #[test]
    fn inline_skips_unfinished_queries_and_non_private_chats() {
        let mut query = InlineQuery {
            id: "1".into(),
            from: Sender { id: 2 },
            query: String::new(),
            chat_type: Some("private".into()),
        };
        for input in ["", "ru", "ru: ", "uz uz: Salom"] {
            query.query = input.into();
            assert!(inline_input(&query).is_none());
        }
        query.query = "uz ru: Salom".into();
        for kind in ["group", "supergroup", "channel"] {
            query.chat_type = Some(kind.into());
            assert!(inline_input(&query).is_none());
        }
        query.chat_type = Some("sender".into());
        assert!(inline_input(&query).is_some());
    }

    #[test]
    fn private_chats_keep_separate_languages() {
        let client = client();
        let mut chats = HashMap::new();
        for (id, text, expected) in [
            (1, "/lang ru", "auto → ru"),
            (2, "/start", "uz → en"),
            (1, "/lang ru ru", "Ikki xil"),
            (1, "/help", "auto → ru"),
            (2, "/en", "en → uz"),
        ] {
            let message = Message {
                chat: Chat {
                    id,
                    kind: "private".into(),
                },
                text: Some(text.into()),
            };
            assert!(
                reply(&client, &mut chats, &message)
                    .unwrap()
                    .contains(expected)
            );
        }
    }

    #[test]
    fn ignores_groups_and_handles_non_text_messages() {
        let client = client();
        let mut chats = HashMap::new();
        let mut message = Message {
            chat: Chat {
                id: 1,
                kind: "group".into(),
            },
            text: None,
        };
        assert!(reply(&client, &mut chats, &message).is_none());
        message.chat.kind = "private".into();
        assert!(
            reply(&client, &mut chats, &message)
                .unwrap()
                .contains("matn yuboring")
        );
    }
}
