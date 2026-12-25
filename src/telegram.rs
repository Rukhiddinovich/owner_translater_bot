//! Terminaldagi Telegram dasturi va Netlify uchun umumiy buyruqlar.
use crate::{Direction, LANGUAGES};

const HELP: &str = "Tarjima qilish uchun matn yuboring. Matn MyMemory xizmatiga yuboriladi.\n\
    /lang ru — tilni aniqlab, ruschaga tarjima qilish\n\
    /lang uz ru — o‘zbekchadan ruschaga tarjima qilish\n\
    /langs — barcha til kodlari\n\
    /uz — o‘zbekchadan inglizchaga\n\
    /en — inglizchadan o‘zbekchaga\n\n\
    Boshqa shaxsiy chatda @OwnerTranslatorBot ru: Salom deb yozing va tarjimani tanlang.";

/// Buyruq javobini qaytaradi. Oddiy matn tarjimaga yuboriladi.
pub fn chat_reply(direction: &mut Direction, text: &str) -> Option<String> {
    let text = text.trim();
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
        _ => return None,
    };
    Some(answer)
}

// Telegram bot nomidan keyingi matnni yuboradi. Masalan, "ru: Salom".
pub fn inline_input<'a>(chat_type: Option<&str>, query: &'a str) -> Option<(Direction, &'a str)> {
    if !matches!(chat_type, Some("private" | "sender")) {
        return None;
    }
    let (pair, text) = query.split_once(':')?;
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    Some((Direction::parse(pair).ok()?, text))
}
