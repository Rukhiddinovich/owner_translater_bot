//! Netlify Function uchun Rust va JavaScript orasidagi chegarani belgilaydi.
use crate::{Direction, checked_text, telegram, translation_text};
use serde_json::json;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn message_plan(saved: &str, text: &str) -> String {
    let mut direction = Direction::parse(saved).unwrap_or_default();
    let previous = direction.langpair();
    if let Some(reply) = telegram::chat_reply(&mut direction, text) {
        let (from, to) = direction.codes();
        let save = (previous != direction.langpair()).then(|| format!("{from} {to}"));
        return json!({"reply": reply, "save": save}).to_string();
    }
    match checked_text(text) {
        Ok(text) => json!({"pair": direction.langpair(), "text": text}).to_string(),
        Err(error) => json!({"reply": error}).to_string(),
    }
}

#[wasm_bindgen]
pub fn inline_plan(chat_type: &str, query: &str) -> Option<String> {
    let (direction, text) = telegram::inline_input(Some(chat_type), query)?;
    let text = checked_text(text).ok()?;
    let (from, to) = direction.codes();
    Some(
        json!({"pair": direction.langpair(), "text": text, "title": format!("{from} → {to}")})
            .to_string(),
    )
}

#[wasm_bindgen]
pub fn parse_translation(body: &str) -> String {
    let result = serde_json::from_str(body)
        .map_err(|_| "MyMemory javobini o‘qib bo‘lmadi.".to_string())
        .and_then(translation_text);
    match result {
        Ok(text) => json!({"text": text}),
        Err(error) => json!({"error": error}),
    }
    .to_string()
}
