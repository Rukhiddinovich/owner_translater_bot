# owner_translater_bot

Owner Translator — Rust’da yozilgan terminal va Telegram tarjimoni.

Bot MyMemory qo‘llaydigan tillar orasida tarjima qiladi. Boshlang‘ich yo‘nalish o‘zbekchadan inglizchaga. Har bir satr alohida so‘rov. Tarjima uchun internet kerak. Bot matnni MyMemory xizmatiga yuboradi.

## Netlify’da ishga tushirish

Netlify’da Telegram xabarlarini `/.netlify/functions/telegram` webhook’i qabul qiladi. [netlify.toml](netlify.toml) yig‘ish va joylashtirish sozlamalarini belgilaydi. [Rust kodi](src/netlify.rs) WebAssembly’ga yig‘iladi. [Netlify Function](netlify/functions/telegram.mjs) til tanlovini Netlify Blobs’da saqlaydi va MyMemory’ga so‘rov yuboradi.

1. Netlify’da GitHub’dagi `Rukhiddinovich/owner_translater_bot` loyihasining `main` tarmog‘ini tanlang. [Netlify qo‘llanmasi](https://docs.netlify.com/build/functions/overview/)
2. Project configuration → Environment variables bo‘limida `TELEGRAM_BOT_TOKEN` qiymatini maxfiy o‘zgaruvchi sifatida kiriting. Tokenni Git’ga qo‘shmang. O‘zgaruvchi keyingi deployda qo‘llanadi. [Netlify muhit o‘zgaruvchilari](https://docs.netlify.com/build/functions/environment-variables/)
3. Joylashtirish tugagach, terminalda quyidagi buyruqlarni bajaring. `https://example.netlify.app` o‘rniga loyihangizning haqiqiy manzilini yozing. Token so‘ralganda uni yashirin kiriting.

```zsh
(
  cd /Users/Jamshid/StudioProjects/first_rust_project || exit 1
  read -rs 'bot_token?BotFather tokenini kiriting: '
  echo
  TELEGRAM_BOT_TOKEN="$bot_token" npm run connect -- https://example.netlify.app
)
```

Skript bot nomi va Netlify’ga yuborilgan sinov so‘rovini tekshiradi. Keyin Telegram’da webhook’ni yoqadi. Telegram’da `/help` bilan tekshiring. Webhook faol bo‘lganda mahalliy `getUpdates` ishlamaydi. [Telegram webhook](https://core.telegram.org/bots/api#setwebhook)

## Telegram botni Mac’da ulash

1. Telegram’da [@BotFather](https://t.me/BotFather) ga `/newbot` yuboring. Bot nomi va foydalanuvchi nomini tanlang. BotFather yuborgan tokenni nusxalang. [Telegram qo‘llanmasi](https://core.telegram.org/bots/tutorial#obtain-your-bot-token)
2. Mac terminalida quyidagi buyruqlarni bajaring. Token so‘ralganda uni joylashtirib Enter bosing. Kiritilgan belgilar ekranda ko‘rinmaydi. Tokenni kodga yoki chatga yozmang.
3. Terminalda bot havolasi chiqqach, uni Telegram’da oching va **Start** tugmasini bosing. Masalan, avval `/lang ru`, keyin `Bugun havo yaxshi.` deb yuboring.

```sh
cd /Users/Jamshid/StudioProjects/first_rust_project
read -rs 'bot_token?BotFather tokeni '
echo
TELEGRAM_BOT_TOKEN="$bot_token" cargo run --quiet --bin telegram
unset bot_token
```

Mac ishlayotgan va dastur ochiq turgan paytda bot javob beradi. **Ctrl+C** bilan to‘xtating. Bot shaxsiy chatlarda ishlaydi. Har bir chat o‘z til juftligini tanlaydi. Dastur qayta ishga tushirilsa, hamma uchun boshlang‘ich yo‘nalish `uz → en` bo‘ladi.

`/start` va `/help` joriy yo‘nalish hamda buyruqlarni ko‘rsatadi. `/langs`, `/lang`, `/uz` va `/en` terminaldagi kabi ishlaydi. Tarjima matni MyMemory xizmatiga yuboriladi. Anonim limitni barcha chatlar birga ishlatadi.

### Boshqa odam bilan shaxsiy suhbatda tarjima qilish

1. [@BotFather](https://t.me/BotFather) ga `/setinline` yuboring va `@OwnerTranslatorBot` ni tanlang. Namuna matni so‘ralganda `ru: Salom yoki uz en: Bugun havo yaxshi` deb yuboring. [Telegram inline rejimi](https://core.telegram.org/bots/inline)
2. Oldingi bot ishlayotgan terminalda **Ctrl+C** bosing. Yuqoridagi ishga tushirish buyruqlari bilan botni qayta ishga tushiring.
3. Do‘stingiz bilan oddiy shaxsiy chatda xabar yozish maydoniga `@OwnerTranslatorBot ru: Bugun havo yaxshi.` deb yozing. **Enter bosmasdan**, tarjima chiqquncha kuting va natijani tanlang. Shunda suhbatga tarjima yuboriladi.

Bitta til kodi manba tilini avtomatik aniqlaydi. Ikki kod bilan yo‘nalishni aniq belgilaysiz. Masalan, `@OwnerTranslatorBot uz en: Ertaga uchrashamiz.` yoki `@OwnerTranslatorBot en uz: See you tomorrow.` Til kodlaridan keyin ikki nuqta qo‘ying.

Bot suhbat tarixini o‘qimaydi. Faqat bot nomidan keyin yozgan so‘rovingizni oladi. Telegram yozish davomida ham so‘rov yuboradi. Bot qisqa tanaffusdan keyin matnni MyMemory’ga yuboradi. Telegram so‘rovni 256 belgi bilan, MyMemory tarjima matnini 500 bayt bilan cheklaydi. [InlineQuery](https://core.telegram.org/bots/api#inlinequery) · [MyMemory API](https://mymemory.translated.net/doc/spec.php)

### Telegram kodi qanday ishlaydi?

[src/bin/telegram.rs](src/bin/telegram.rs) — alohida bajariladigan dastur. `Cargo.toml` dagi `default-run` tufayli oddiy `cargo run` terminal tarjimonini ishga tushiradi.

1. `env::var` tokenni muhitdan o‘qiydi. `getMe` orqali token tekshiriladi va botning foydalanuvchi nomi olinadi. [getMe](https://core.telegram.org/bots/api#getme)
2. `getUpdates` yangi xabarlarni kutadi. `offset` keyingi xabar raqamini belgilaydi. Bu usul uchun botda faol webhook bo‘lmasligi kerak. [getUpdates](https://core.telegram.org/bots/api#getupdates)
3. `reply` chat identifikatorini `HashMap<i64, Direction>` ichidan topadi. `Direction::from_command` til buyrug‘ini ajratadi. Oddiy matnni `lib.rs` dagi `translate` funksiyasiga uzatadi.
4. `sendMessage` natijani shu chatga yuboradi. [sendMessage](https://core.telegram.org/bots/api#sendmessage)

Inline rejimida `getUpdates` orqali `inline_query` ham keladi. `pending` har bir foydalanuvchining oxirgi so‘rovini saqlaydi. `inline_input` til kodlari va matnni ajratadi. `answer_inline` tarjimani `serde_json` bilan Telegram kutgan formatga o‘giradi. `answerInlineQuery` tanlash uchun natijani qaytaradi. [answerInlineQuery](https://core.telegram.org/bots/api#answerinlinequery)

## Terminalda ishga tushirish

```sh
cd /Users/Jamshid/StudioProjects/first_rust_project
cargo run --quiet
```

Birinchi ishga tushirishda Cargo kerakli paketlarni yuklab, kodni yig‘adi. Keyin ekranda til juftligi va matn kiritish joyi ko‘rinadi.

```text
Tarjimon · Matn MyMemory xizmatiga yuboriladi.
/lang ru      Tilni aniqlab, rus tiliga tarjima qilish
/lang uz ru   O‘zbekchadan ruschaga tarjima qilish
/langs  Til kodlari   /exit  Chiqish
uz → en > /lang ru
auto → ru > Bugun havo juda yaxshi.
Сегодня погода очень хорошая.
auto → ru > /lang ja uz
ja → uz > こんにちは
Salom
ja → uz > /exit
```

Buyruqni alohida satrda yozing. Keyingi satrga tarjima qilinadigan matnni kiriting. Tanlangan yo‘nalish uni almashtirguningizcha saqlanadi.

| Buyruq | Vazifasi |
| --- | --- |
| `/langs` | [151 ta til va hudud varianti](src/languages.txt) ro‘yxatini chiqaradi. |
| `/lang uz` | Manba tilini avtomatik aniqlaydi va o‘zbekchaga tarjima qiladi. |
| `/lang uz ru` | O‘zbekchadan ruschaga tarjima qiladi. |
| `/lang zh-CN uz` | Soddalashtirilgan xitoychadan o‘zbekchaga tarjima qiladi. |
| `/lang fr de` | Fransuzchadan nemischaga tarjima qiladi. |
| `/uz` va `/en` | Avvalgi qisqa buyruqlar. Mos ravishda `uz → en` va `en → uz`. |
| `/exit` yoki Ctrl+D | Chiqish. |

Ro‘yxat [MyMemory til tanlash sahifasi](https://mymemory.translated.net/) asosida tuzilgan. Bot boshqa ISO til kodlarini ham qabul qiladi. Xizmat tarjima borligini so‘rov vaqtida aniqlaydi. Ayrim juftliklarda natija bo‘sh yoki asl matn bilan bir xil bo‘lishi mumkin. Qisqa jumla uchun tilni aniq ko‘rsatish foydali.

MyMemory API kalitisiz ishlaydi. Bitta so‘rovga 500 UTF-8 baytgacha, anonim foydalanishda kuniga 5 000 belgigacha ruxsat beriladi. Tarjima javobi vaqt o‘tishi bilan o‘zgarishi mumkin. [API tavsifi](https://mymemory.translated.net/doc/spec.php) · [Kunlik limit](https://mymemory.translated.net/doc/usagelimits.php)

## Kodni o‘qish tartibi

1. [Cargo.toml](Cargo.toml) — paket nomi, Rust 2024 nashri va platformaga mos kutubxonalar.
2. [src/main.rs](src/main.rs) — terminaldagi suhbat va buyruqlar.
3. [src/lib.rs](src/lib.rs) — til tanlash, HTTP so‘rovi, javobni o‘qish va testlar.
4. [Cargo.lock](Cargo.lock) — Cargo tanlagan aniq versiyalar. Bu faylni Git’da saqlang. [.gitignore](.gitignore) yig‘ilgan `target/` katalogini Git’dan chiqaradi.

Bitta Cargo paketi ichida uchta *crate* bor. `main.rs` va `bin/telegram.rs` bajariladigan dasturlar, `lib.rs` umumiy kutubxona. `use first_rust_project::{Direction, LANGUAGES, client, translate};` orqali dastur kutubxonaning `pub` bilan belgilangan qismlarini ishlatadi.

## Bitta jumlaning yo‘li

### 1. main.rs — terminaldan o‘qish

`let mut direction = Direction::default();` boshlang‘ich yo‘nalishni saqlaydi. `mut` bu qiymatni keyinroq almashtirishga ruxsat beradi. `client()` bir marta chaqiriladi va keyingi so‘rovlarda ham shu HTTP mijozidan foydalaniladi.

`loop` ichida `write!` til juftligini chiqaradi. `flush()?` matnni kutishdan oldin uni ekranga yuboradi. `is_terminal()` tekshiruvi tufayli fayldan matn uzatilganda chiqishda faqat tarjimalar qoladi.

`line` — matnga egalik qiladigan `String`. `line.clear()` oldingi satrni tozalaydi. `read_line(&mut line)?` shu joyga yangi matn yozadi. `&mut` vaqtincha o‘zgartirish huquqini beradi. O‘qilgan baytlar soni nol bo‘lsa, `break` siklni tugatadi.

`line.trim()` chetdagi bo‘sh joylarni olib tashlaydi. `Direction::from_command` ichidagi `split_once` birinchi so‘zni qolgan matndan ajratadi. `match command` til buyrug‘ini tanlaydi. Bo‘sh satrda `continue` keyingi aylanishga o‘tadi. Qolgan matn `translate(&client, &direction, text)` ga uzatiladi.

### 2. lib.rs — til juftligini tanlash

`Direction` ikki maydonli `struct`. `from` va `to` til kodlarini `String` sifatida saqlaydi. `Direction::parse` argumentlarni `split_whitespace()` orqali ajratadi. Bitta kod bo‘lsa, masalan, `ru`, natija `auto → ru` bo‘ladi. Ikki kod bo‘lsa, birinchisi manba tili.

`valid_code` kod shaklini tekshiradi. `Direction::parse` xato qaytarsa, `main` avvalgi yo‘nalishni saqlaydi. `codes(&self)` kodlarni ekranga chiqarish uchun qarzga beradi. `langpair` ularni API uchun `uz|ru` yoki `Autodetect|ru` shakliga keltiradi.

`include_str!("languages.txt")` til ro‘yxatini dastur yig‘ilayotganda ichiga qo‘shadi. Shu sababli `/langs` internetga ulanmasdan ishlaydi.

### 3. lib.rs — so‘rovni yuborish

```rust
pub fn translate(client: &Agent, direction: &Direction, text: &str) -> Result<String, String>
```

`&Agent` HTTP mijozini, `&Direction` til juftligini, `&str` matnni vaqtincha qarzga oladi. `Result<String, String>` muvaffaqiyatli tarjimani `Ok` ichida, xato xabarini `Err` ichida qaytaradi.

`text.len()` UTF-8 baytlarini sanaydi. Masalan, `é` ikki bayt. 251 ta `é` 502 bayt bo‘lgani uchun bot so‘rovni yuborishdan oldin xato qaytaradi.

`ureq` HTTPS so‘rovini quradi. `client()` tizim sertifikatlari bilan TLS ulanishini sozlaydi va 15 soniyalik vaqt chegarasini belgilaydi. `.query("q", text)` matnni, `.query("langpair", ...)` esa `uz|en` kabi til juftligini qo‘shadi. `.call()` so‘rovni yuboradi. `map_err` ulanish xatosini o‘zbekcha xabarga aylantiradi. `?` xatoni chaqiruvchiga qaytaradi.

### 4. lib.rs — JSON javobini o‘qish

`ApiResponse` va `Translation` — maydonlari nomlangan `struct` turlari. `serde` kutubxonasi `#[derive(Deserialize)]` yordamida JSON ni shu turlarga o‘qiydi. `#[serde(rename_all = "camelCase")]` orqali `translatedText` maydoni Rust’dagi `translated_text` ga mos keladi.

`Status` — `enum`. Xizmat kodni son yoki matn shaklida yuborishi mumkin. `#[serde(untagged)]` ikkala shaklni o‘qiydi. `Option<Translation>` mavjud qiymatni `Some`, yo‘q qiymatni `None` bilan ifodalaydi. `and_then` tarjima matnini oladi. Bo‘sh javobda bot xabar chiqaradi. `html-escape` kutubxonasi `o&#39;zbek` kabi yozuvni `o'zbek` ga aylantiradi.

### 5. main.rs — natijani chiqarish

`Ok(result)` tarjimani `stdout` ga, `Err(message)` xabarni `stderr` ga yozadi. Ikkala holatda ham sikl davom etadi. Terminalni o‘qish yoki unga yozish xatosi bo‘lsa, `?` uni `main` dan qaytaradi. Oddiy chiqishda `Ok(())` muvaffaqiyatni bildiradi.

## Tekshirish

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo doc --no-deps --open
cargo build --release
```

`#[cfg(test)]` test modulini faqat sinov paytida qo‘shadi. `#[test]` har bir testni belgilaydi. Yettita kutubxona testi internetga ulanmasdan til kodlari, avtomatik aniqlash uchun so‘rov formati, matn uzunligi, apostrof va xato javoblarni tekshiradi. `Body::builder().data(...)` bilan test uchun sun’iy javob yaratiladi. Telegram dasturidagi to‘rtta test chatlar mustaqilligini, guruhlar, matnsiz xabarlar va inline so‘rovlar bilan ishlashni tekshiradi.

**Mashq.** `decodes_escaped_apostrophe` testida `Men o&#39;qiyman.` matnini `Men o&#39;rganyapman.` ga almashtiring. Kutilgan natijani ham moslang va `cargo test decodes_escaped_apostrophe` ni bajaring.

## Keyingi loyihani shu asosda boshlash

Quyidagi buyruqlar macOS’da `next_bot` nomli yangi loyiha yaratadi. `cargo new` yangi papkada Git tarixini boshlaydi. `sed` paket nomini va Rust importini o‘zgartiradi.

```sh
cd /Users/Jamshid/StudioProjects
cargo new --bin --edition 2024 next_bot
cd next_bot
sed 's/first_rust_project/next_bot/g' ../first_rust_project/Cargo.toml > Cargo.toml
sed 's/first_rust_project/next_bot/g' ../first_rust_project/src/main.rs > src/main.rs
cp ../first_rust_project/src/lib.rs ../first_rust_project/src/languages.txt src/
cp ../first_rust_project/src/telegram.rs ../first_rust_project/src/netlify.rs src/
mkdir -p src/bin
sed 's/first_rust_project/next_bot/g' ../first_rust_project/src/bin/telegram.rs > src/bin/telegram.rs
cargo test
```

Yangi vazifaga mos kirish va chiqish turini tanlang. Avval `lib.rs` da test va funksiyani yozing, keyin `main.rs` dan chaqiring. Ishlatilmaydigan kutubxonalarni `Cargo.toml` dan olib tashlang. `cargo test` va `cargo run` bilan tekshiring.

[NICo arxitekturasi va Rust kodini o‘qish bo‘yicha tahlil](INFRA_CONTROLLER.md)
