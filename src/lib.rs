//! MyMemory orqali tanlangan til juftligi bo‘yicha tarjima qilish.

use serde::Deserialize;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
#[cfg(not(target_arch = "wasm32"))]
use ureq::{Agent, Body};

#[cfg(target_arch = "wasm32")]
mod netlify;
pub mod telegram;

#[cfg(not(target_arch = "wasm32"))]
const API_URL: &str = "https://api.mymemory.translated.net/get";
const MAX_BYTES: usize = 500;

/// MyMemory ro‘yxatidagi kodlar. Cargo faylni dasturga yig‘ish vaqtida qo‘shadi.
pub const LANGUAGES: &str = include_str!("languages.txt");

/// Tanlangan til kodlari keyingi so‘rovlar uchun saqlanadi.
pub struct Direction {
    from: String,
    to: String,
}

impl Default for Direction {
    fn default() -> Self {
        Self::parse("uz en").expect("Standart til juftligi")
    }
}

impl Direction {
    /// Terminal va Telegram uchun umumiy til buyruqlari.
    /// Oddiy matn bo‘lsa None, buyruq bo‘lsa uning natijasini qaytaradi.
    pub fn from_command(text: &str) -> Option<Result<Self, &'static str>> {
        let text = text.trim();
        let (command, args) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
        let choice = match command {
            "/uz" => "uz en",
            "/en" => "en uz",
            "/lang" => args,
            _ => return None,
        };
        Some(Self::parse(choice))
    }

    /// Bitta kod berilsa manba tili aniqlanadi. Ikkita kod berilsa ikkala til ham tayinlanadi.
    pub fn parse(args: &str) -> Result<Self, &'static str> {
        let mut words = args.split_whitespace();
        let (from, to) = match (words.next(), words.next(), words.next()) {
            (Some(to), None, None) => ("auto", to),
            (Some(from), Some(to), None) => (from, to),
            _ => return Err("Misol: /lang ru yoki /lang uz ru. Til kodlari uchun /langs yozing."),
        };

        let from = from.to_ascii_lowercase();
        let to = to.to_ascii_lowercase();
        if !valid_code(&from) || !valid_code(&to) || to == "auto" {
            return Err("Til kodini tekshiring. Masalan, /lang uz en yoki /lang zh-CN uz.");
        }
        if from == to {
            return Err("Ikki xil tilni tanlang. Masalan, /lang uz ru.");
        }
        Ok(Self { from, to })
    }

    /// Terminal uchun manba va natija tillari.
    pub fn codes(&self) -> (&str, &str) {
        (&self.from, &self.to)
    }

    fn langpair(&self) -> String {
        // MyMemory avtomatik aniqlash uchun aynan “Autodetect” qiymatini kutadi.
        let from = if self.from == "auto" {
            "Autodetect"
        } else {
            &self.from
        };
        format!("{from}|{}", self.to)
    }
}

// Masalan, uz, ceb, zh-CN yoki pt-BR. Tilni xizmatning o‘zi tekshiradi.
fn valid_code(code: &str) -> bool {
    let mut parts = code.split('-');
    let language = parts.next().unwrap_or_default();
    (2..=8).contains(&language.len())
        && language.bytes().all(|c| c.is_ascii_alphabetic())
        && parts.all(|part| {
            (1..=8).contains(&part.len()) && part.bytes().all(|c| c.is_ascii_alphanumeric())
        })
}

/// Bir marta yaratib, keyingi so‘rovlarda ham shu mijozni ishlatamiz.
#[cfg(not(target_arch = "wasm32"))]
pub fn client() -> Agent {
    let tls = TlsConfig::builder()
        .provider(TlsProvider::NativeTls)
        .root_certs(RootCerts::PlatformVerifier)
        .build();

    Agent::config_builder()
        .tls_config(tls)
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .into()
}

fn checked_text(text: &str) -> Result<&str, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("Tarjima uchun matn yozing.".into());
    }
    // MyMemory chegarasi belgilar soniga emas, UTF-8 baytlariga qo‘yilgan.
    if text.len() > MAX_BYTES {
        return Err(format!(
            "Matn {} bayt. Uni har biri ko‘pi bilan {MAX_BYTES} bayt bo‘lgan qismlarga ajrating.",
            text.len()
        ));
    }

    Ok(text)
}

/// Matnni MyMemory xizmatiga yuboradi va tarjima yoki xato xabarini qaytaradi.
#[cfg(not(target_arch = "wasm32"))]
pub fn translate(client: &Agent, direction: &Direction, text: &str) -> Result<String, String> {
    let text = checked_text(text)?;
    let mut response = client
        .get(API_URL)
        .query("q", text)
        .query("langpair", direction.langpair())
        .call()
        .map_err(|error| match error {
            ureq::Error::Timeout(_) => {
                "Tarjima uchun kutish vaqti tugadi. Qayta urinib ko‘ring.".to_string()
            }
            ureq::Error::StatusCode(code) => format!("MyMemory HTTP {code} xatosini qaytardi."),
            _ => "MyMemory bilan bog‘lanib bo‘lmadi. Internet aloqasini tekshiring.".to_string(),
        })?;

    read_translation(response.body_mut())
}

// JSON ichidan faqat kerakli maydonlarni olamiz.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApiResponse {
    response_status: Status,
    quota_finished: Option<bool>,
    response_data: Option<Translation>,
}

// Xizmat ba’zan 200 sonini, ba’zan esa "403" kabi matnni qaytaradi.
#[derive(Deserialize)]
#[serde(untagged)]
enum Status {
    Number(u16),
    Text(String),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Translation {
    translated_text: Option<String>,
}

#[cfg(not(target_arch = "wasm32"))]
fn read_translation(body: &mut Body) -> Result<String, String> {
    let response: ApiResponse = body
        .read_json()
        .map_err(|_| "MyMemory javobini o‘qib bo‘lmadi.".to_string())?;

    translation_text(response)
}

fn translation_text(response: ApiResponse) -> Result<String, String> {
    if response.quota_finished == Some(true) {
        return Err("MyMemory kunlik limiti tugadi. Ertaga qayta urinib ko‘ring.".into());
    }
    let status = match response.response_status {
        Status::Number(number) => number,
        Status::Text(text) => text.parse().map_err(|_| "MyMemory javobi tushunarsiz.")?,
    };
    if status == 403 {
        return Err("MyMemory so‘rovni rad etdi. Til kodlarini /langs orqali tekshiring.".into());
    }
    if status != 200 {
        return Err(format!("Tarjima bajarilmadi. MyMemory kodi {status}"));
    }

    let translation = response
        .response_data
        .and_then(|data| data.translated_text)
        .unwrap_or_default();
    // Masalan, o&#39;zbek so‘zini o'zbek ko‘rinishiga qaytaramiz.
    let text = html_escape::decode_html_entities(translation.trim());
    if text.trim().is_empty() {
        return Err(
            "Tarjima topilmadi. Manba tilini aniq kiriting yoki boshqa juftlikni sinang.".into(),
        );
    }
    Ok(text.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direction_accepts_language_pairs_and_autodetection() {
        for (input, expected) in [
            ("uz en", "uz|en"),
            ("EN  uz", "en|uz"),
            ("ja ru", "ja|ru"),
            ("zh-CN pt-BR", "zh-cn|pt-br"),
            ("ru", "Autodetect|ru"),
            ("auto uz", "Autodetect|uz"),
        ] {
            assert_eq!(Direction::parse(input).unwrap().langpair(), expected);
        }
    }

    #[test]
    fn rejects_invalid_language_choices() {
        for input in [
            "",
            "uz uz",
            "en auto",
            "auto",
            "uz|ru",
            "uz ru en",
            "zh--CN fr",
            "7",
        ] {
            assert!(Direction::parse(input).is_err(), "{input}");
        }
    }

    #[test]
    fn every_listed_code_can_be_selected() {
        for line in LANGUAGES.lines() {
            let code = line.split_whitespace().next().unwrap();
            assert!(Direction::parse(code).is_ok(), "{code}");
        }
    }

    #[test]
    fn rejects_empty_and_oversized_text_before_network_request() {
        let client = client();
        let direction = Direction::parse("uz en").unwrap();
        for text in ["   ".to_owned(), "é".repeat(251)] {
            assert!(translate(&client, &direction, &text).is_err());
        }
    }

    #[test]
    fn decodes_escaped_apostrophe() {
        let mut body = Body::builder().data(
            r#"{"responseStatus":200,"quotaFinished":false,"responseData":{"translatedText":"Men o&#39;qiyman."}}"#,
        );
        assert_eq!(read_translation(&mut body).unwrap(), "Men o'qiyman.");
    }

    #[test]
    fn rejects_failed_or_empty_responses() {
        for json in [
            r#"{"responseStatus":403,"quotaFinished":true,"responseData":null}"#,
            r#"{"responseStatus":400,"quotaFinished":false,"responseData":null}"#,
            r#"{"responseStatus":200,"quotaFinished":false,"responseData":{"translatedText":""}}"#,
            r#"{"responseStatus":200,"quotaFinished":false,"responseData":{"translatedText":null}}"#,
            "invalid JSON",
        ] {
            let mut body = Body::builder().data(json);
            assert!(read_translation(&mut body).is_err());
        }
    }

    #[test]
    fn interprets_invalid_language_error_from_api() {
        let mut body = Body::builder().data(
            r#"{"responseStatus":"403","quotaFinished":null,"responseData":{"translatedText":"INVALID LANGUAGE"}}"#,
        );
        assert!(read_translation(&mut body).unwrap_err().contains("/langs"));
    }
}
