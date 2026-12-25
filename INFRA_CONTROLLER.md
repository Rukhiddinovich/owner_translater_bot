# NVIDIA Infra Controller (NICo) loyihasini o‘qish

Tahlil [effa78d](https://github.com/dsx-ai-factory/infra-controller/commit/effa78de44079bc120d05ef52ce5831dbeb6c7ca) holatidagi manba kodi, konfiguratsiya, hujjatlar va testlarga asoslangan. Havolalar shu versiyaga bog‘langan. Amalda sinovdan o‘tgan qism — [first_rust_project](README.md). NICo klasteri va fizik serverlarda sinov o‘tkazilmadi.

## 1. Tizim qanday muammoni yechadi?

Bir provayderda yuzlab fizik server bor. Mijoz server olganda unga kerakli tarmoq, operatsion tizim va kirish huquqlari tayyor bo‘lishi kerak. Mijoz serverni qaytarganda keyingi mijoz uchun uni tozalash kerak. NICo shu jarayonni boshqaradi.

| Bosqich | Server bilan nima bo‘ladi? | Kodni o‘qish uchun joy |
| --- | --- | --- |
| Day 0 | Server topiladi, qurilmalar ro‘yxati olinadi, apparat tekshiriladi, firmware va tarmoq tayyorlanadi. | [Site Explorer](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/site-explorer/src/lib.rs), [Scout](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/scout/Cargo.toml) |
| Day 1 | Mijozga server ajratiladi, tarmoq izolyatsiyasi o‘rnatiladi, tanlangan tizim tarmoq orqali yuklanadi. | [Instance allocation](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-core/src/instance/mod.rs#L2062), [PXE](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/pxe/Cargo.toml) |
| Day 2 | Sog‘liq kuzatiladi, yangilanishlar boshqariladi, bo‘shagan server tozalanib, qayta foydalanishga tayyorlanadi. | [Health](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/health/Cargo.toml), [Machine handler](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/machine-controller/src/handler.rs#L2161) |

[Bosqichlar tavsifi](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/README.md#L188-L221) · [Arxitektura](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/docs/architecture/overview.md)

## 2. Repozitoriy xaritasi

| Joy | Mas’uliyati |
| --- | --- |
| [Cargo.toml](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/Cargo.toml) | Umumiy Rust workspace. `crates/*` va `crates/libnmxc/tests` a’zo sifatida ko‘rsatilgan. `[workspace.dependencies]` kutubxonalar versiyasini markazlashtiradi. |
| [rust-toolchain.toml](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/rust-toolchain.toml) | NICo uchun Rust 1.100.0 belgilanadi. Workspace Rust 2024 nashridan foydalanadi. |
| [crates/api](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api/src/lib.rs) | Jarayonni ishga tushirish. `carbide-api` paketida `carbide` kutubxonasi va `carbide-api` bajariladigan dasturi bor. |
| [crates/api-core](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-core/src/lib.rs) | gRPC so‘rovlar, xizmatlarning ishlashi va resurslarni boshqarish. |
| [crates/api-web](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-web/src/lib.rs) | Administratorning `/admin` sahifalari. |
| [crates/api-model](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-model/src/lib.rs) | Server, tarmoq, mijoz va boshqa obyektlarning Rust turlari. |
| [crates/api-db](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-db/src/lib.rs) | PostgreSQL bilan ishlash, so‘rovlar va migratsiyalar. |
| [crates/rpc](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/rpc/build.rs) | Protobuf shartnomalaridan Rust kodi va gRPC interfeyslarini yaratish. |
| [crates/state-controller](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/state-controller/src/lib.rs) | Turli obyektlar uchun umumiy navbat, holatlarni qayta ishlash va saqlash. |
| [rest-api](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/rest-api/README.md) | Go xizmatlari, HTTP API, Site Agent, Temporal jarayonlari, `nicocli` va NICo Flow. |
| [helm va helm-prereqs](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/README.md#L447-L457) | Kubernetes’ga o‘rnatish va kerakli xizmatlarni tayyorlash. |
| [dev va devspace.yaml](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/README.md#L303-L345) | Mahalliy klaster va simulyatsiya qilingan qurilmalar bilan ishlab chiqish. |
| [bluefield va pxe](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/Makefile#L295-L323) | DPU tasvirlari va tarmoqdan yuklash fayllarini yig‘ish. |
| [tests](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/tests/machine-lifecycle/README.md) | Fizik qurilma bilan to‘liq ishlash siklini sinash. |
| [Makefile.toml](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/Makefile.toml) va [CI](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/.github/workflows/ci.yaml) | Yig‘ish, kodni tekshirish va avtomatik testlar. |

**Paket nomi va import nomi.** `crates/api-db/Cargo.toml` ichida paket `carbide-api-db`, kutubxona esa `db` deb nomlangan. Shuning uchun Rust kodida `db::instance` ko‘rinsa, `crates/api-db/src/instance.rs` ni oching. O‘quv loyihasida Cargo standart nomlashidan foydalandik. [Manifest](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-db/Cargo.toml#L17-L28)

## 3. Xizmatlar o‘zaro qanday gaplashadi?

```text
HTTP mijoz yoki nicocli
       ↓
NICo REST (Go) → Temporal jarayoni → Site Agent
                                         ↓ gRPC
Rust admin CLI ───────────────────────→ NICo Core
                                         ├─ PostgreSQL
                                         ├─ holat boshqaruvchilari
                                         └─ /admin
```

Bu REST orqali keladigan so‘rovning umumiy yo‘li. Site Controller ichida Rust xizmatlari gRPC va o‘zaro TLS orqali bog‘lanadi. REST qatlami bir nechta saytga xizmat qilishi mumkin. Core o‘z bazasiga yozish uchun mas’ul. NICo Flow rack darajasidagi vazifalarini alohida bazada saqlaydi. [Xizmatlar jadvali](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/README.md#L272-L295)

**Qurilma bilan aloqa.** BMC — serverning alohida boshqaruv moduli. Site Explorer Redfish orqali BMC’dan ma’lumot oladi. Scout serverning o‘zida ishlaydi va apparat ma’lumotlarini yig‘adi. DPU agenti BlueField qurilmasida tarmoq sozlamalarini qo‘llaydi. Health xizmati sensorlarni kuzatadi va Core’ga hisobot yuboradi. [Komponentlar](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/docs/architecture/overview.md#L20-L85)

**Tarmoq.** DHCP manzil ajratish jarayonida, PXE tarmoq orqali yuklashda, DNS esa nomni manzilga bog‘lashda qatnashadi. Bu xizmatlar Core’dagi ma’lumotlardan foydalanadi. [Tarmoq xizmatlari](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/README.md#L281-L291)

## 4. Rust dasturi qayerdan boshlanadi?

1. [main.rs](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api/src/main.rs#L26-L105) ichida `main()` Tokio bajarish muhitini yaratadi va `async_main()` ni ishga tushiradi. `match sub_cmd` migratsiya va xizmatni ishga tushirish buyruqlarini ajratadi.
2. [lib.rs](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api/src/lib.rs#L17-L45) `run` funksiyasini tashqariga chiqaradi. Shu yerda Core va admin sahifalarini birlashtirish uchun qaysi crate mas’ul ekanini ham ko‘rish mumkin.
3. [run.rs](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api/src/run.rs#L66-L212) konfiguratsiyani o‘qiydi, tekshiradi, loglar, metrikalar va resurslarni tayyorlaydi. `JoinSet` fon vazifalarini boshqaradi.
4. [setup.rs](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-core/src/setup.rs#L328) ichidagi `start_runtime` Core xizmatlarini ulaydi. [Tayyorlik tekshiruvi](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api/src/run.rs#L297-L308) API ishga tushgach PostgreSQL’ni ham tekshiradi.
5. [readiness.rs](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api/src/readiness.rs#L160-L230) yozish mumkin bo‘lgan ulanishni tekshiradi. [Testlar](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api/src/readiness.rs#L266-L357) baza ishlamay qolganda va tiklanganda natija qanday o‘zgarishini ko‘rsatadi.

Botdagi `main()` ham kirishni tayyorlab, ishni kutubxonaga topshiradi. NICo’da `.await?` asinxron amalni kutadi va xatoni yuqoriga uzatadi. Botda `?` shu vazifani oddiy sinxron o‘qish va yozishda bajaradi.

## 5. Bitta so‘rovni oxirigacha kuzatish

Misol sifatida mijozga bitta server ajratishni olaylik.

1. [forge.proto](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/rpc/proto/forge.proto#L210) dagi `AllocateInstance` kirish va javob turlarini belgilaydi. [build.rs](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/rpc/build.rs#L38-L87) yaratilgan Rust fayllarini Cargo bergan `OUT_DIR` ichiga yozadi.
2. [api.rs](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-core/src/api.rs#L818-L823) dagi `allocate_instance` so‘rovni `handlers::instance::allocate` ga uzatadi.
3. [handlers/instance.rs](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-core/src/handlers/instance.rs#L153-L177) so‘rovni ochadi, tekshiradi va `TryFrom` orqali ichki turga o‘giradi. Natijani gRPC javobiga aylantiradi.
4. [instance/mod.rs](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-core/src/instance/mod.rs#L1813-L1825) bir dona so‘rovni `vec![request]` ko‘rinishida umumiy `batch_allocate_instances` funksiyasiga beradi.
5. [Ajratish bosqichlari](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-core/src/instance/mod.rs#L2062-L2230) parametrlar va mijoz limitlarini tekshiradi, server satrlarini `FOR UPDATE` orqali qulflaydi. Keyin umumiy resurslar, tarmoq va konfiguratsiya tekshiriladi. [Yozish va tranzaksiyani yakunlash](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-core/src/instance/mod.rs#L2684-L2917) yakuniy holatni saqlaydi.
6. [MachineStateHandler](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/machine-controller/src/handler.rs#L3972) serverning keyingi holatini boshqaradi. So‘rovga javob qaytishi bilan serverdagi barcha jismoniy ishlar tugashi orasida vaqt bo‘lishi mumkin.

**Dasturlash sabog‘i.** Bitta va ko‘p server ajratish bir xil tekshiruvlardan foydalanadi. Tarjimon botida ham barcha til juftliklari uchun bitta `translate` funksiyasi ishlaydi.

## 6. Holat qanday boshqariladi?

`ManagedHostState` — `enum`. Masalan, `Validation` tekshiruv jarayonini, `Ready` server ajratishga tayyorligini, `Reset` qayta tayyorlashni ifodalaydi. Ayrim variantlar ichida qo‘shimcha ma’lumot bor. [Holatlar](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-model/src/machine/mod.rs#L1659-L1702)

- [StateHandler](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/state-controller/src/state_handler.rs#L69) obyekt uchun keyingi qarorni tanlaydi. [Natijalar](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/state-controller/src/state_handler.rs#L232-L294) o‘tish, kutish yoki qayta navbatga qo‘yish kabi holatlarni ifodalaydi.
- [StateControllerIO](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/state-controller/src/io.rs#L30-L138) ma’lumotni o‘qish, yangi holatni va tarixni yozish mas’uliyatini belgilaydi.
- [Processor](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/state-controller/src/controller/processor.rs#L688) ishni bajarish tartibini boshqaradi. Vaqt chegarasi va navbat bir nechta vazifani muvofiqlashtiradi. Saqlashdagi raqobatni boshqarish uchun aniq yozish sharti kerak. [Navbat va versiyalar](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/docs/architecture/state_handling.md#L86-L120)

Botning `match` ifodasi ham `enum` bilan ishlaydi. `Status` xizmat javobidagi kodni son yoki matn sifatida ajratadi. Serverda ko‘proq holat va vaqt davomida o‘tishlar bo‘lgani sababli NICo’da alohida boshqaruvchi kerak.

## 7. IP manzilidan host nomi qanday hosil bo‘ladi?

1. [machine_interface.rs](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-db/src/machine_interface.rs#L4506-L4553) da manzil o‘zgarganda `sync_hostname_after_address_change` yangi holatni o‘qiydi, manzillarni tartiblaydi va nomni yangilaydi.
2. [hostname_for](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-db/src/host_naming/mod.rs#L149-L172) sozlangan strategiyani chaqiradi. `Naming::Assign` yangi nom beradi. `Naming::Keep` mavjud nomni saqlaydi.
3. [HostNamingStrategyKind](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-db/src/host_naming/mod.rs#L228-L253) to‘rtta strategiyani ko‘rsatadi. Standart `IpAddress`. Qolganlari seriya raqami, MAC yoki so‘zlardan tuzilgan nom.
4. [preferred_address va ip_or_dormant](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-db/src/host_naming/mod.rs#L476-L489) bir nechta manzildan avval IPv4 ni tanlaydi. Manzil bo‘lmasa, vaqtinchalik nom ishlatiladi.
5. [address_to_hostname](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-db/src/host_naming/mod.rs#L491-L506) IP dan nom yasab, DNS nomi sifatida tekshiradi. [Testlar](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-db/src/host_naming/mod.rs#L854-L887) IPv4, qisqartirilgan IPv6 va IPv6 ichidagi IPv4 holatini qamrab oladi.

O‘quv loyihasining dastlabki versiyasida `hostname` bitta satrni `IpAddr` ga o‘girib, beshinchi bosqichdagi formatni hosil qilgan. Hozirgi [tarjimon botida](src/lib.rs) shu usul til juftligini tanlashda ishlatiladi. IPv4 to‘rtta son, IPv6 sakkizta to‘rt belgili guruhdan iborat. Natijada faqat raqamlar, `a` dan `f` gacha harflar va tire bor. IPv4 uchun uzunlik ko‘pi bilan 15, IPv6 uchun 39 belgi. Shu qat’iy format sababli botga alohida DNS kutubxonasi kerak bo‘lmadi.

## 8. Testlar va ishlab chiqish tartibi

| Qaysi savolga javob kerak? | Tegishli manba |
| --- | --- |
| IP dan to‘g‘ri nom chiqadimi? | [Unit-testlar](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-db/src/host_naming/mod.rs#L854-L887) |
| Bir xil seriya raqami uchrasa nima bo‘ladi? | [PostgreSQL bilan test](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-db/src/host_naming/mod.rs#L1300) |
| Server qulfini kutish paytida mijoz sozlamasi o‘zgarsa nima bo‘ladi? | [Ajratish testlari](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-core/src/tests/instance_allocate.rs#L364) |
| Core xizmatlari birga ishlaydimi? | [Integratsiya testlari](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-core-integration-tests/Cargo.toml#L31-L35) |
| Real server qayta tayyorlanadimi? | [Machine Lifecycle Test](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/tests/machine-lifecycle/README.md#L1-L32). Standart to‘liq rejim serverni zavod sozlamalariga qaytaradi. |
| CI nimani tekshiradi? | [Clippy, format, litsenziya va maxsus lintlar](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/.github/workflows/ci.yaml#L2505-L2535), [Go REST testlari](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/rest-api/README.md#L38-L50) |

Mahalliy NICo muhiti uchun loyiha Docker, kind, kubectl, Helm va DevSpace bilan ishlashni ko‘rsatadi. Klaster ichida PostgreSQL, Vault, Temporal va boshqa xizmatlar kerak. [Mahalliy muhit](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/README.md#L303-L345)

[STYLE_GUIDE.md](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/STYLE_GUIDE.md#L7-L13) dan o‘quv loyihasiga uchta qoida o‘tdi. Kodni sodda yozish, mavjud turlardan foydalanish va kerak bo‘lgandagina yangi abstraksiya kiritish. [Testlar bo‘limi](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/STYLE_GUIDE.md#L208-L248) bir xil funksiyani turli kirish qiymatlari bilan tekshirishni tavsiya qiladi. Botdagi `rejects_failed_or_empty_responses` aynan shu usuldan foydalanadi.

**O‘qish mashqi.** NICo kodida `::ffff:192.168.1.1` ni toping. [NICo testida](https://github.com/dsx-ai-factory/infra-controller/blob/effa78de44079bc120d05ef52ce5831dbeb6c7ca/crates/api-db/src/host_naming/mod.rs#L870-L878) shu manzil nega IPv6 sifatida yozilganini tekshiring. Keyin [tarjimon botidagi testlar](src/lib.rs) qanday qilib turli javoblarni tekshirayotganini kuzating.
