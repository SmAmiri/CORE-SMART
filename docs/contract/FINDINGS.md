# FINDINGS — بازبینی قرارداد CORE-SMART (v0.1.0)

> این سند یافته‌های بررسی خواندنی (read-only) مخزن را ثبت می‌کند. هیچ فایل موجود، کد، ماکت، ADR، تست یا تنظیمی تغییر نکرده است. تصمیم‌های باز به مدیر پروژه واگذار شده و در این سند تصمیم نهایی گرفته نشده است.
>
> **تبصره:** بخش‌های ۱ تا ۹ گزارش اولیهٔ بازبینی‌اند. تصمیم‌های بعدی مدیر و وضعیت به‌روز در **§۱۰ (به‌ویژه §۱۰.۴)** آمده و بر هر اشارهٔ قدیمی‌تر در بخش‌های ۱ تا ۹ مقدم است.

## ۰. اطلاعات پایه و دامنهٔ بررسی

| مورد | مقدار / شاهد |
|---|---|
| مخزن | `/home/sadegh/mohsen/CORE-SMART` |
| شاخه | `feat/home-two-sections` |
| آخرین کامیت | `cdefe63 chore(devcontainer): build embedded frontend during post-create` |
| سند ورودی بررسی‌شده | `docs/design/CONTRACT.md` (نسخهٔ `0.1.0`، ۵۶۳ خط) |
| راهنمای ورودی | `docs/design/HANDOFF.md` |
| مسیر مورد انتظار در سند/HANDOFF | `docs/contract/CONTRACT.md` و `docs/contract/HANDOFF.md` — **در مخزن وجود ندارند**؛ فایل‌های واقعی زیر `docs/design/` هستند |
| خروجی‌های این بررسی | `docs/contract/FINDINGS.md` و `docs/contract/CONTRACT.proposed.md` |
| وضعیت اولیهٔ Git | فایل‌های untracked از قبل موجود: `AGENTS.md`، `docs/design.zip`، `docs/design/CONTRACT.md`، `docs/design/HANDOFF.md`، `docs/design/files.zip`، `docs/design/mainidea-page/HANDOFFall.md`، `docs/design/mainidea-page/indexAll.html`، `docs/design/planidea-page/`، `docs/design/section-page/` |
| روش بررسی | فقط خواندن فایل‌ها و فرمان‌های خواندنی مانند `git status`، `sed`، `grep`، `ls`، `find`؛ هیچ تست یا build اجرا نشد |

نکتهٔ مسیر: در `docs/design/HANDOFF.md` آمده `CONTRACT.md` را در `docs/contract/` بگذارید، اما خود فایل ورودی در `docs/design/CONTRACT.md` قرار دارد. این اختلاف مسیر در `CR-001` ثبت شده است.

## ۱. خلاصهٔ اجرایی

- برنامهٔ فعلی یک اپلیکیشن دسکتاپ **Tauri 2 + Rust workspace + React 18/TypeScript/Vite** است، نه یک وب‌اپ مرورگری با مسیرهای URL. این پاسخ مبتنی بر شواهد `D1` است.
- ذخیره‌سازی فعلی در **application data** است نه داخل پوشهٔ پروژه: رجیستری `projects.json`، outline در `outlines/<hash>.json`، کارگاه در `workshops/<hash>.json`، پروفایل در `manifests/<hash>.toml` و proposalها. این با پیشنهاد D2 در قرارداد (JSON داخل پوشهٔ پروژه) ناسازگار است (`CR-003`).
- ماکت‌ها ۷ بخش ایده‌پردازی پروژه دارند که در آن‌ها «قطعه‌ها» بخش هفتم است؛ مدل فعلی Rust فقط ۶ کلید متنی `SectionKey` دارد و `parts` جداگانه است (`CR-006`).
- مدل ایده، بخش، مورد، زیرشاخه، طرح، نسخه و توانایی بین قرارداد و کد/ماکت‌ها اختلاف‌های جدی دارد (`CR-008` تا `CR-011`).
- مسیرها و `navigate(route)` در قرارداد وجود دارند ولی در کد فعلی مسیریاب URL و تابع ناوبری مشترکی نیست؛ `App.tsx` با یک union از صفحه‌ها کار می‌کند (`CR-012`).
- بخشی از قابلیت‌های خواسته‌شده (زیرشاخه، مورد با نوع/وضعیت، رویداد subscribe، اجزای مشترک، صفحهٔ بخش و ماتریس) هنوز در کد نیستند و معیار پذیرش ۱۲.۱ بدون تحویل آن‌ها قابل اجرا نیست (`CR-014` تا `CR-018`).
- دو ماکت متفاوت برای صفحهٔ بخش وجود دارد (`docs/design/section-page/index.html` ساده و `core-smart-section-page-v2.html` پیچیده‌تر). انتخاب ماکت مرجع نیاز به تصمیم مدیر دارد (`D8`، `CR-019`).
- هیچ ADR یا وضعیت آن تغییر نکرد. هیچ تصمیم D1–D8 به‌صورت نهایی بسته نشد؛ گزینه‌ها و پیشنهاد هر مورد در بخش ۳ آمده است.

## ۲. شناخت برنامهٔ فعلی (شواهد کد)

### ۲.۱ پشته و ساختار

| لایه | شاهد |
|---|---|
| پوستهٔ دسکتاپ | `apps/desktop/src-tauri/Cargo.toml` و `apps/desktop/src-tauri/tauri.conf.json` (Tauri 2) |
| هستهٔ Rust | workspace در `Cargo.toml`؛ crateهای `crates/coresmart-core`، `crates/coresmart-cli`، `crates/coresmart-mcp` |
| فرانت‌اند | `apps/desktop/package.json` و `apps/desktop/vite.config.ts` (React 18، TypeScript 5.9، Vite 8، Vitest 5) |
| دستورهای ساخت/تست | `README.md` و `apps/desktop/package.json`؛ دستورهای گزارش‌شده: `cargo build --release -p coresmart-desktop`، `cargo test --workspace`، `npm run build`، `npx tsc --noEmit`، `npx vitest run` |
| IPC | `apps/desktop/src-tauri/src/commands.rs`؛ دستورها با `#[tauri::command]` ثبت شده‌اند (نمونه: `list_projects` در خط ۳۲۸، `start_project` در خط ۳۹۳، `outline_*` از خط ۴۴۰، `workshop_*` از خط ۴۸۸) |
| صفحه‌ها | `apps/desktop/src/App.tsx` خط ۱۶۵: union صفحه‌ها (`"home" | "workshop" | "hub" | ...`)؛ هیچ `react-router` یا مسیر URL پیدا نشد |
| صفحهٔ شروع | `apps/desktop/src/ProjectsScreen.tsx`؛ فهرست/ساخت ساده/پوشهٔ موجود، دکمهٔ غیرفعال `data-start="existing"` در خط ۲۰۳ |
| صفحهٔ اصلی | `apps/desktop/src/ProjectHome.tsx`؛ بوم ۱۲۰۰×۶۸۰ در توضیح خط ۸۶، outline فعلی با plans و sections (نه دقیقاً بخش‌های قرارداد) |
| کارگاه ایده‌پردازی | `apps/desktop/src/WorkshopScreen.tsx` و `apps/desktop/src/workshop.ts`؛ متصل به `workshop_*` |

### ۲.۲ ذخیره‌سازی فعلی

| داده | مسیر / شاهد |
|---|---|
| ریشهٔ داده | `crates/coresmart-core/src/workspace.rs::data_dir()`: متغیر `CORESMART_DATA_DIR`، وگرنه `$XDG_DATA_HOME/CORE-SMART Data` یا `$HOME/.local/share/CORE-SMART Data` |
| رجیستری پروژه‌ها | `apps/desktop/src-tauri/src/projects.rs`؛ `REGISTRY_FILE = "projects.json"`، `Registry { version, projects }` |
| پروفایل پروژه | `manifests/<workspace-hash>.toml`؛ `workspace.rs` / `projects.rs::empty_profile` (`coresmart/workspace@1`) |
| Outline | `crates/coresmart-core/src/outline.rs`؛ `OUTLINES_DIR = "outlines"`، `outlines/<hash>.json`، `Outline { version, project_summary, plans, sections }` |
| کارگاه | `crates/coresmart-core/src/workshop.rs`؛ `WORKSHOPS_DIR = "workshops"`، `workshops/<hash>.json`، `Workshop { version, description, ideas, section_texts, parts, notes, reached, conversions }` |
| Proposal/سایر | در application data و زیرپوشه‌های `proposal.rs` / `workspace.rs` |
| نوشتن در پوشهٔ پروژه | `projects.rs` بالای فایل و `outline.rs`/`workshop.rs` صراحتاً می‌گویند هیچ فایلی داخل پروژه نوشته نمی‌شود؛ تنها استثنای ایجاد پروژهٔ تازه، ساخت درخت خالی ایده‌پردازی داخل پوشه توسط `ideation::ensure` است (`projects.rs::create_new` و `ideation.rs`) |

### ۲.۳ پروژه و چرخهٔ حیات در کد

- `ProjectSummary` در `projects.rs` (حدود خطوط ۱۲۵–۱۴۱): `id`, `name`, `origin`, `path_saved`, `last_opened_at`, `start`, `path`, `folder_missing`.
- `ProjectOrigin` (`existing`/`created`)، `StartPath` (`defined-idea`, `partial-idea`, `no-idea`, `existing`)، `NameStatus`، `DocumentsStatus` در `projects.rs`.
- `list()`، `add_existing()`، `open_saved()`، `reconnect()`، `forget_path()`، `remove()`، `create_new()`، `start_new()` در `projects.rs`.
- **رفتار حذف:** `remove(data_dir, id)` فقط رکورد `projects.json` را حذف می‌کند و پوشهٔ پروژه و فایل‌های دادهٔ برنامه را دست‌نمی‌زند (توضیح تابع در `projects.rs` اطراف خط ۴۳۵). بنابراین ادعای «حذف از فهرست، فایل‌ها را پاک نمی‌کند» با کد فعلی سازگار است.
- `create_new()` پوشهٔ تازه می‌سازد، درخت خالی ایده‌پردازی را با `ideation::ensure` ایجاد می‌کند و در صورت خطا rollback می‌کند.
- `new_id()` در `projects.rs` فعلاً شناسه‌ای از پیشوند `workspace_hash` و نانوثانیه می‌سازد؛ در `outline.rs` و `workshop.rs` از `proposal::new_id()` (ULID) استفاده می‌شود. یکدستی شناسه وجود ندارد.

### ۲.۴ مدل‌های موجود در هستهٔ Rust

| موجودیت | فیلدها / مکان |
|---|---|
| `Outline` / `OutlinePlan` / `OutlineSection` | `outline.rs`؛ بخش‌ها `{id,name,plan_ids}` و طرح‌ها `{id,title,summary}`؛ اعتبارسنجی یکتا بودن id و ارجاع‌های معتبر |
| `Workshop` / `Idea` / `Part` | `workshop.rs`؛ `Idea {id,text,tag,value,difficulty,scored,parked,picked,links}`؛ `Part {id,text,shared}` |
| `SectionKey` | `workshop.rs`؛ فقط ۶ کلید: `problem_goal`, `audience_scenario`, `scope`, `questions_decisions`, `roadmap`, `risks` (بدون `parts`) |
| `NoteKey` | `workshop.rs`؛ ۵ کلید: `categorize`, `score_link`, `choose`, `design`, `output` (بدون کلید مرحلهٔ ۱) |
| مرحله‌ها | `Workshop::stage_earned`, `derived_stage`, `next_stage`, `refresh_reached`؛ `reached` چسبنده (۱ تا ۶)؛ آستانه‌ها: ۱ ایده / ۳ ایده / ۲ امتیازدار / ۱ انتخاب‌شده / ۳ بخش پر |
| تبدیل ایده | `Workshop.conversions: Vec<String>` و `workshop_convert_to_plan` / `workshop_record_conversion` در `commands.rs`؛ طرح به `OutlinePlan` (`design` فعلی نامیده می‌شود) تبدیل می‌شود، نه موجودیت `Design` قرارداد |
| مدل‌های قرارداد | هیچ `Design`، `Capability`، `Variant`، `VariantCell` یا `SubPart` در کد فعلی وجود ندارد |

### ۲.۵ فرانت‌اند و i18n

- `App.tsx` صفحه‌ها را با state انتخاب می‌کند؛ برای «صفحهٔ اصلی» و «کارگاه» و ... رندر شرطی دارد (حدود خطوط ۱۸۴۳ و بعد).
- `ProjectsScreen.tsx` صفحهٔ شروع را پیاده کرده است؛ در آن دکمهٔ «باز کردن پوشهٔ پروژه» وجود ندارد (کامنت خط ۲۰۲) و دکمهٔ مسیر existing فعلاً `disabled` است.
- `ProjectHome.tsx` نقشهٔ outline فعلی (plans به‌عنوان دایره و sections به‌صورت pill/پیوند) را نشان می‌دهد؛ این با تعریف قرارداد از `Design` و `Part` و بخش‌ها در صفحهٔ اصلی یکی نیست.
- `styles.css` توکن‌های فعلی: `--paper: #f6f8f5`، `--ivy: #2f6b4f`، `--card: #ffffff` (خطوط ۱۰–۷۵)؛ حالت تاریک هم دارد. این با پالت ماکت‌ها یکی نیست (`CR-017`).
- متن‌ها در `apps/desktop/src/locales/{fa,en}/*.ftl` (Fluent) هستند؛ راهنمای صفحهٔ شروع تأکید کرده متن‌ها از i18n بیایند نه رشتهٔ ثابت.

### ۲.۶ تست‌ها (بدون اجرا)

- آزمون‌های Rust: ۴۴ فایل دارای `#[test]` (حدود ۴۱۵ مورد) در workspace.
- آزمون‌های TS: حدود ۲۷ فایل تست (حدود ۱۶۱ مورد `it/test`) در `apps/desktop`.
- این بررسی تست‌ها را اجرا نکرد؛ فقط ساختار آن‌ها شمرده شد.

## ۳. پاسخ D1–D8 با شواهد، گزینه‌ها و پیشنهاد

> هیچ‌کدام از موارد زیر تصمیم نهایی نیست؛ همه برای تصمیم مدیر پروژه ارائه شده‌اند.

### D1 — زبان، ساختار و محل اجرای برنامه

**شواهد:** `apps/desktop/src-tauri/Cargo.toml` (Tauri 2)، `Cargo.toml` (workspace Rust)، `apps/desktop/package.json` (React/TS/Vite)، `apps/desktop/src/App.tsx` خط ۱۶۵ (union صفحه‌ها، بدون router URL)، `apps/desktop/src-tauri/src/commands.rs` (`#[tauri::command]`).

**نتیجه:** برنامه یک اپ دسکتاپ لینوکسی/چندسکویی با پوستهٔ Tauri است؛ صفحه‌ها در WebView داخل برنامه اجرا می‌شوند، نه مرورگر مستقل. فرانت React/TS است و منطق داده در Rust (`coresmart-core`) قرار دارد.

**گزینه‌ها:**
1. (پیشنهادی) حفظ معماری فعلی: Rust kernel + Tauri IPC + React؛ قرارداد بخش ۵ را از TypeScript `Repository` به قرارداد Rust/IPC بازنویسی کند.
2. نگه‌داشتن قالب TypeScript قرارداد به‌عنوان مستند مفهومی و افزودن یک لایهٔ adapter در فرانت که نام متدها را به `invoke` نگاشت کند (بدون تغییر معماری فعلی).
3. بازنویسی برنامه به معماری دیگر (خارج از دامنه و پرریسک؛ پیشنهاد نمی‌شود).

### D2 — قالب و محل ذخیره‌سازی

**شواهد:** `projects.rs` (رجیستری `projects.json` با نسخه ۱)، `outline.rs` (`outlines/<hash>.json`)، `workshop.rs` (`workshops/<hash>.json`)، `workspace.rs::data_dir()` (application data)، ADR-0028/0031/0033/0036 در توضیحات همان فایل‌ها: «هیچ چیز داخل پروژه نوشته نمی‌شود».

**نتیجه:** پیشنهاد قرارداد (JSON داخل پوشهٔ پروژه) با کد فعلی و تصمیم‌های معماری ثبت‌شده ناسازگار است. داده‌های برنامه در application data و با کلید hash مسیر پروژه ذخیره می‌شوند.

**گزینه‌ها:**
1. (پیشنهادی) تثبیت وضع فعلی: JSON در application data، پروژه فقط پوشهٔ محتوا/درخت ایده‌پردازی؛ قرارداد بخش ۴ و ۵ بر همین اساس اصلاح شود.
2. انتقال داده‌ها به JSON داخل پوشهٔ پروژه طبق پیشنهاد اولیهٔ قرارداد — نیازمند مهاجرت و نقض ADRهای فعلی؛ باید ADR جدید تصویب شود.
3. SQLite در application data — تغییر بزرگ‌تر با مزایای تراکنش؛ فعلاً ضرورتی دیده نمی‌شود.

### D3 — قالب شناسه

**شواهد:** `proposal.rs::new_id()` با crate `ulid = "3"`؛ استفاده در `outline.rs` (plan/section) و `workshop.rs` (idea/part)؛ اما `projects.rs::new_id()` قالب `<hash12>-<nanos hex>` دارد؛ قرارداد `prj_…` با ULID پسوند و پیشوند می‌خواهد.

**گزینه‌ها:**
1. (پیشنهادی) ULID یکدست برای همهٔ موجودیت‌های جدید، با پیشوند نوع (`prj_`, `dsn_`, `ide_`, `prt_`, `sub_`, `var_`, `cap_`, `itm_`)؛ `projects.rs::new_id` هم در گام مهاجرت به ULID تغییر کند.
2. حفظ وضع فعلی و ثبت قالب‌های متفاوت در قرارداد (پروژه با hash-nanos، بقیه ULID بدون پیشوند).
3. شناسه‌های ترتیبی انسانی — رد پیشنهاد می‌شود چون یکتایی و ادغام را سخت می‌کند.

### D4 — قاعدهٔ مالکیت بخش مشترک

**شواهد:** قرارداد §۴.۳ و §۴.۴ قواعد ۱–۳: `ownerDesignId` و `usedByDesignIds` و انتقال مالکیت؛ کد فعلی `Part { shared: bool }` و ماکت `planidea-page/index.html` (خطوط ۱۱۲–۱۱۴) فیلد `sh` به‌عنوان نام طرح مشترک و `in` در صفحهٔ بخش؛ ماکت صفحهٔ بخش `index.html` خطوط ۵۶–۵۸ `in: [0,1]` و نمایش «مشترک با»؛ `HANDOFF` صفحهٔ بخش: «ورودی از ایده‌پردازی کپی باشد یا پیوند زنده (پیشنهاد: پیوند زنده)» و «ویرایش فقط در صفحهٔ بخش».

**گزینه‌ها:**
1. (پیشنهادی) مدل عضویت پروژه‌ای: بخش در پروژه ذخیره می‌شود، `usedByDesignIds` صریح است؛ مالکیت به معنی «اولین طرح سازنده» فقط برای نمایش/انتقال است و قاعدهٔ حذف بخش بی‌استفاده باید در قرارداد روشن شود.
2. حفظ دقیق `ownerDesignId` + انتقال خودکار مالکیت طبق §۴.۴ (نیازمند پیاده‌سازی تراکنشی و آزمون).
3. حذف مفهوم مالک و فقط نگه‌داشتن مجموعهٔ طرح‌های استفاده‌کننده.
**نکتهٔ باز:** تصمیم بین «کپی در برابر پیوند زنده» از ماکت صفحهٔ بخش هنوز گرفته نشده و باید در D4 یا CR جدا ثبت شود.

### D5 — ساختار و عمق زیرشاخهٔ بخش

**شواهد:** ماکتی برای زیرشاخه وجود ندارد؛ `docs/design/section-page/HANDOFF.md` بخش «مرحله‌های بعدی» بند ۱ «زیربخش‌ها» را آینده اعلام کرده؛ در کد فعلی مدلی به نام `SubPart` نیست؛ قرارداد §۴.۳ آن را با `id`, `partId`, `name`, `role`, `items` و «در نسخهٔ ۰.۱ فقط یک سطح» تعریف کرده است.

**وضعیت:** `TODO(manager)` — تصمیم دربارهٔ ساختار (تک‌سطح یا بازگشتی) و اینکه زیرشاخه بخشی از مورد است یا ظرف مستقل، پس از ماکت. در `CONTRACT.proposed.md` ساختار فعلی به‌عنوان «پیشنهاد موقت» با برچسب تصمیم باز آمده و قفل نشده است.

### D6 — داده‌های منتقل‌شده هنگام تبدیل ایده به طرح

**شواهد:** قرارداد §۵.۳: فقط `name = idea.title` و `originIdeaId = idea.id`؛ کد فعلی `Workshop::convert_to_plan` و `workshop_convert_to_plan` در `commands.rs` (خط ۶۶۶) فقط به `OutlinePlan` تبدیل می‌کند و `conversions` را نگه می‌دارد؛ ماکت `mainidea-page` تبدیل را دارد ولی اتصال واقعی را ندارد؛ `planidea-page` ایدهٔ طرح را از `EMPTY` می‌سازد (`D.name` و `product`/`need` خالی).

**گزینه‌ها:**
1. (پیشنهادی) فقط `name` و `originIdeaId` (همان پیشنهاد قرارداد) و تبدیل به `Design` در مدل جدید.
2. انتقال `text`/`description` ایده به `need` یا `product` طرح — باید مشخص شود کدام فیلد.
3. انتقال کامل امتیاز/برچسب/لینک‌ها — معمولاً لازم نیست و مدل را شلوغ می‌کند.
**نکته:** با مدل فعلی، تبدیل به `OutlinePlan` است؛ اگر `Design` جدید ساخته شود، مهاجرت/دوباره‌نویسی مسیر تبدیل لازم است.

### D7 — عددهای قفل مرحله‌ها

**شواهد:** ماکت‌ها:
- ایده‌پردازی پروژه (`docs/design/mainidea-page/index.html` و `HANDOFF.md`): شروع (همیشه)، دسته‌بندی (≥۱ ایده)، امتیاز و ارتباط (≥۳ ایده)، انتخاب (≥۲ ایده امتیازدار)، طراحی (≥۱ انتخاب‌شده)، خروجی (≥۳ بخش از ۷ بخش پر).
- ایده‌پردازی طرح (`docs/design/planidea-page/index.html` خط ۸۶ `U()`): محصول نهایی (همیشه)، توانایی‌ها (`product` و `need` غیرخالی)، شکل و نسخه‌ها (≥۳ توانایی)، بخش‌ها (`form` غیرخالی و ≥۲ نسخه)، کارها و ماتریس (≥۳ بخش)، خروجی (≥۳ بخش که هر کدام ≥۱ مورد دارند).
- کد موجود `Workshop::stage_earned` (workshop.rs) دقیقاً ۱ / ۳ / ۲ / ۱ / ۳ را برای پروژه دارد و `parts` غیرخالی را یک بخش پر حساب می‌کند.

**گزینه‌ها:**
1. (پیشنهادی) حفظ اعداد ماکت‌ها همان‌طور که در قرارداد §۸.۲.۱ و §۸.۳.۱ آمده؛ اما باید در یک ثابت مشترک قابل‌تغییر (مثلاً `STEP_THRESHOLDS`) نگه داشته شود، نه تکرار در UI و Rust.
2. تغییر عددها توسط مدیر (نیازمند به‌روزرسانی ماکت و تست‌ها).

### D8 — مسیر ماکت صفحهٔ بخش و انتخاب نسخهٔ مرجع

**شواهد:** مسیر واقعی `docs/design/section-page/` است (نه `docs/design/part-page/` که در HANDOFF و قرارداد آمده). در این پوشه دو ماکت هست:
- `docs/design/section-page/index.html` (نسخهٔ ساده؛ مطابق `HANDOFF.md` تازه‌ترین تصمیم: «از ساده شروع کنیم»)
- `docs/design/section-page/core-smart-section-page-v2.html` (نسخهٔ پیچیده‌تر با تب/فیلد/جمع)
- `docs/design/section-page/HANDOFF.md` می‌گوید نسخهٔ پیچیدهٔ قبلی کنار گذاشته شده و از ساده شروع کنیم؛ اما هر دو فایل در مخزن مانده‌اند.

**گزینه‌ها:**
1. (پیشنهادی) `docs/design/section-page/index.html` (نسخهٔ ساده) به‌عنوان مرجع فعلی، با مسیر اصلاح‌شدهٔ `docs/design/section-page/`؛ v2 صرفاً آرشیو.
2. انتخاب v2 به‌عنوان مرجع — نیازمند به‌روزرسانی HANDOFF و احتمالاً تصمیم‌های فیلد/جمع.
**نیازمند تأیید صریح مدیر:** مسیر درست در قرارداد `docs/design/section-page/` ثبت شود و انتخاب بین دو نسخه مستند گردد.

## ۴. استخراج دقیق از ماکت‌ها

### ۴.۱ کلیدهای هفت‌گانهٔ بخش‌های ایده‌پردازی پروژه

ترتیب نمایش در ماکت `docs/design/mainidea-page/index.html` و `HANDOFF.md`:
1. مسئله و هدف
2. مخاطب و سناریو
3. محدوده
4. قطعه‌ها
5. سؤال‌ها و تصمیم‌ها
6. نقشهٔ راه
7. ریسک‌ها

کلیدهای انگلیسی پیشنهادی برای هم‌خوانی با مدل موجود: `problem_goal`, `audience_scenario`, `scope`, `parts`, `questions_decisions`, `roadmap`, `risks`. توجه: `SectionKey` فعلی در `workshop.rs` فقط ۶ کلید متنی دارد و «قطعه‌ها» را از طریق آرایهٔ `parts` نگه می‌دارد؛ بنابراین «۷ بخش» در UI نباید به معنای ۷ کلید متنی در `section_texts` باشد (`CR-006`).

### ۴.۲ مراحل ایده‌پردازی پروژه

| # | نام مرحله | شرط باز شدن در ماکت | معادل در کد فعلی |
|---|---|---|---|
| ۱ | شروع | همیشه | همیشه (`stage 1` همیشه `true`) |
| ۲ | دسته‌بندی | ≥۱ ایده | `ideas.len() >= 1` |
| ۳ | امتیاز و ارتباط | ≥۳ ایده | `ideas.len() >= 3` |
| ۴ | انتخاب | ≥۲ ایده امتیازدار | `scored >= 2` |
| ۵ | طراحی | ≥۱ ایدهٔ انتخاب‌شده | `picked >= 1` |
| ۶ | خروجی | ≥۳ بخش از ۷ بخش پر شده | `filled_sections >= 3` (۶ متن + `parts` غیرخالی به‌عنوان یک بخش) |

منابع: `docs/design/mainidea-page/HANDOFF.md`، `docs/design/mainidea-page/index.html`، `docs/design/mainidea-page/indexAll.html` (نسخهٔ همه‌مرحله‌ای قدیمی با همان ۷ بخش)، و `crates/coresmart-core/src/workshop.rs::stage_earned`.

- کادر «نظر تو» در ماکت پروژه از مرحلهٔ ۲ به بعد (`data-n="1"` تا `data-n="5"` در `index.html` خط ۷۵)؛ در کد فعلی `NoteKey` پنج کلید `categorize` تا `output` دارد. قرارداد `Record<StepIndex,string>` را برای همهٔ مراحل گفته که با این دوگانگی نیاز به شفاف‌سازی دارد (`CR-007`).
- «نمایش همه‌چیز» (`showAll`) در ماکت وجود دارد و قفل‌ها را باز می‌کند؛ در `WorkshopScreen.tsx` و `workshop.ts` منطق مرحله/قفل فعلی وجود دارد.
- گزارش خروجی در ماکت با بخش‌های `##` و «نظرهای من» در پایان ساخته می‌شود (`mainidea-page/index.html` و `planidea-page/index.html` توابع گزارش).

### ۴.۳ مراحل ایده‌پردازی طرح

| # | نام مرحله | شرط باز شدن در ماکت (`planidea-page/index.html` خط ۸۶) |
|---|---|---|
| ۱ | محصول نهایی | همیشه |
| ۲ | توانایی‌ها | `product` و `need` غیرخالی |
| ۳ | شکل و نسخه‌ها | ≥۳ توانایی |
| ۴ | بخش‌ها | `form` غیرخالی و ≥۲ نسخه |
| ۵ | کارها و ماتریس | ≥۳ بخش |
| ۶ | خروجی | ≥۳ بخش که هر کدام ≥۱ مورد دارد |

مدل دادهٔ نمونه در ماکت `planidea-page/index.html` (خطوط ۷۲–۷۶):
- `caps: [{t, s}]` که `s` فارسی «لازم / اختیاری / بعداً» است.
- `vars: [{id, n, d}]` با `id` محلی.
- `parts: [{id, n, role, sh, items: [{t, k, done}]}]`؛ `sh` نام طرح مشترک، `k` نوع مورد («کار/سؤال») و `done` وضعیت انجام.
- `cells: {"<partId>-<variantId>": text}` برای ماتریس بخش × نسخه.
- `notes: {<view>: text}` برای همهٔ مراحل (برخلاف ماکت پروژه که از مرحلهٔ ۲ شروع می‌شود).
- در `docs/design/planidea-page/HANDOFF.md` مسیر `docs/design/design-ideation-page/index.html` ذکر شده که در مخزن وجود ندارد؛ مسیر واقعی `docs/design/planidea-page/` است (`CR-001`).

### ۴.۴ صفحهٔ شروع

شواهد: `docs/design/start-page/index.html` و `HANDOFF.md`.
- چهار حالت پنل: با پروژه، خالی، پروژهٔ تازه، خطا.
- ردیف پروژه: نام، مسیر، زمان آخرین باز شدن، دکمهٔ «×».
- فرم پروژهٔ تازه: نام، مسیر پوشه با «انتخاب پوشه»، دکمه‌های «ساخت و باز کردن» و «انصراف».
- دکمهٔ «باز کردن پوشهٔ پروژه» ندارد (تصمیم ثبت‌شده ۲۰۲۶-۱۲-۱۵ در HANDOFF).
- «×» و «حذف از فهرست» فقط رجیستری را تغییر می‌دهند و به پوشه/فایل کاری ندارند.
- متن‌ها باید از i18n برنامه (Fluent) بیایند؛ رشتهٔ ثابت فارسی نه.
- در کد فعلی `ProjectsScreen.tsx` این صفحه وجود دارد، اما دکمهٔ مسیر existing غیرفعال است (`data-start="existing"` خط ۲۰۳) و فرم ساده نیز پیاده شده است.

### ۴.۵ صفحهٔ اصلی

شواهد: `docs/design/main-page/index.html`، `HANDOFF.md`، `STATE.md`، و `apps/desktop/src/ProjectHome.tsx`.
- هستهٔ مرکزی شامل «نمای کلی» قابل ویرایش (نام و توضیح پروژه) و «ایده‌پردازی» (ورود به جریان ایده‌پردازی).
- طرح‌ها به‌صورت دایره‌های کوچک دور هسته‌اند؛ با انتخاب/ورود، دایره رشد می‌کند و رفتار هستهٔ اصلی را می‌گیرد (در ماکت/STATE انیمیشن رشد).
- حداکثر ۵ طرح در نمای فعلی؛ بوم ثابت حدود ۱۲۰۰×۶۸۰؛ بخش‌ها دایره نیستند و هر کدام پیوند مستقیم به صفحهٔ بخش دارند.
- بخش‌ها به‌صورت پیل/برگرفته از outline فعلی در `ProjectHome.tsx` رندر می‌شوند، اما مدل فعلی `OutlineSection` با مدل `Part` قرارداد یکی نیست.
- «کمبودهای شناخته‌شده» در `HANDOFF.md` صفحهٔ اصلی: اندازه ثابت، حداکثر ۵ طرح، هم‌پوشانی بیش از ۲ بخش، عدم ویرایش/افزودن بخش، دکمه‌های بدون عملکرد، پاک شدن با reload، امکانات فعلی برنامه (برد، جستجو، بازبینی) جایی ندارند.
- «تصمیم باز» در HANDOFF: محل ذخیرهٔ اطلاعات نقشه — پیشنهاد «یک فایل کوچک در پوشهٔ خود پروژه» که با D2/CR-003 در تضاد است.

### ۴.۶ صفحهٔ بخش

شواهد: `docs/design/section-page/index.html`، `core-smart-section-page-v2.html`، `HANDOFF.md`.
- نسخهٔ ساده (`index.html`): دادهٔ `SECS` با `{t, in: [designIndexes], st: 'empty'|'working'|'done', items: [{n,d}]}`؛ «مشترک» از `in.length > 1` مشتق می‌شود؛ هر مورد فقط نام و توضیح کوتاه دارد؛ وضعیت بخش جدا از موردهاست؛ برگهٔ رنگی/نشان وضعیت و نشان «مشترک»/«ویژه».
- نسخهٔ v2 (`core-smart-section-page-v2.html`): دارای ساختار پیچیده‌تر (تب/فیلد/جمع) است که در `HANDOFF.md` کنار گذاشته شده، اما فایلش هنوز در مخزن است.
- در `HANDOFF.md` صفحهٔ بخش: «ساختار زیربخش، فیلد، جمع، ارتباط و منبع بیرونی ساخته نشده‌اند» و مرحله‌های بعدی: زیربخش‌ها، فیلدهای هر مورد، جمع‌ها، ارتباط‌ها و منابع بیرونی.
- اتصال «دیدن در ایده‌پردازی»، کلیک هسته و کلیک نام پروژه در ماکت وصل نیست؛ داده فقط در حافظه است.
- مسیر واقعی `docs/design/section-page/` است؛ قرارداد/HANDOFF «part-page» نوشته‌اند.

### ۴.۷ جدول ظاهر و پالت

| مورد | ماکت‌ها | کد فعلی `apps/desktop/src/styles.css` | اختلاف |
|---|---|---|---|
| پس‌زمینه | `#f2f5ee` | `--paper: #f6f8f5` | دارد (`CR-017`) |
| متن اصلی | `#1f2a24` | توکن‌های ink (نیاز به تطبیق کامل) | دارد |
| سبز اصلی | `#2f5d3a` | `--ivy: #2f6b4f` | دارد |
| جوانه/برگ | `#a9cc58` | در توکن‌های فعلی معادل مستقیم پیدا نشد | دارد |
| بخش مشترک | `#9a4d06` روی `#fff1e0` | معادل مستقیم پیدا نشد | باید توکن شود |
| کارت | روشن/سفید | `--card: #ffffff` | تقریباً نزدیک |
| فونت | `Vazirmatn, Tahoma, sans-serif` در ماکت‌ها (بارگذاری Google Fonts در HTML) | `--font-fa` / `--font-ui` با فونت محلی | قرارداد شبکه/فونت محلی را الزام کرده؛ ماکت‌ها بارگذاری Google Fonts دارند که با «هیچ درخواست شبکه‌ای مجاز نیست» سازگار نیست |
| نسخهٔ v2 صفحهٔ بخش | `#f4f6f1`، `#255233`، `#9fc44b` | — | اگر v2 مرجع شود باید یکدست شود |

## ۵. مقایسهٔ قرارداد با کد و ماکت‌ها

| موضوع در قرارداد | متن قرارداد | واقعیت کد/ماکت | وضعیت / CR |
|---|---|---|---|
| مسیر منابع | `docs/design/design-ideation-page/`، `docs/design/part-page/`، `docs/design/main-page` ... و `docs/contract/` | `docs/design/planidea-page/` و `docs/design/section-page/`؛ فایل ورودی `docs/design/CONTRACT.md` | `CR-001` |
| زبان و اجرا | TypeScript-first در §۵؛ اشاره به `navigate(route)` | Rust workspace + Tauri IPC + React/TS SPA؛ بدون router URL | `CR-002`, `CR-012` |
| ذخیره‌سازی | پیشنهاد JSON داخل پوشهٔ هر پروژه | application data (`projects.json`، `outlines/<hash>.json`، `workshops/<hash>.json`، `manifests/<hash>.toml`) | `CR-003` |
| نسخهٔ شِما | `schemaVersion` | `version: 1` در `Registry`/`Outline`/`Workshop`؛ `schema` در پروفایل TOML `coresmart/workspace@1` | `CR-004` |
| شناسه‌ها | `<prefix>_<random>` مثل `prj_01`، `dsn_01` | `outline`/`workshop` از ULID بدون پیشوند؛ `projects` از hash-nanos | `CR-005` |
| بخش‌های پروژه | `Record<SectionKey,string>` با ۷ بخش از جمله قطعه‌ها | ۶ کلید متنی `SectionKey` + `parts` جدا؛ ماکت ۷ بخش نمایش می‌دهد | `CR-006` |
| نظرها | `Record<StepIndex,string>` همهٔ مراحل | `NoteKey` پنج کلیدی از مرحلهٔ ۲؛ ماکت پروژه `data-n=1..5`، ماکت طرح همهٔ مراحل | `CR-007` |
| `Idea` | `title`, `linkedIdeaIds`, `source: IdeaSource`, `convertedToDesignId` | `text`, `links`, `scored`, `parked`, `picked`؛ تبدیل در `Workshop.conversions`؛ ماکت `source` ندارد | `CR-008` |
| `Part` | پروژه‌ای با `ownerDesignId`/`usedByDesignIds`/`items`/`subPartIds` | فعلی `Part {id,text,shared}`؛ ماکت `sh` و `in`؛ بخش با نام/نقش/مشترک | `CR-009` |
| `Item` | `{id,kind,text,done}` | ماکت بخش `{n,d}` نام/توضیح؛ وضعیت بخش جدا (`empty/working/done`)؛ v2 پیچیده‌تر | `CR-010` |
| `SubPart` | تعریف کامل در §۴.۳ | ماکت ندارد؛ HANDOFF آینده اعلام کرده؛ کد ندارد | `CR-011`, D5 |
| `Design` / `Capability` / `Variant` / `VariantCell` | مدل کامل | هیچ‌کدام در کد فعلی نیستند؛ تبدیل فعلی به `OutlinePlan` می‌رود | `CR-014`, `CR-018` |
| مسیرها | `/`، `/p/:projectId`، ... و `navigate` | `App.tsx` union صفحه‌ها؛ بدون URL router؛ ناوبری با state/کال‌بک | `CR-012` |
| رابط `Repository` | متدهای TS با `Promise` | دستورهای Tauri `invoke` با نتیجه/خطای `String` یا enum؛ متدهای `listParts`, `attachPart`, `deleteDesign`, `SubPart` و ... وجود ندارند | `CR-014` |
| خطاها | `NOT_FOUND`, `VALIDATION`, `CONFLICT`, `IO` | `ProjectError::code()` کدهای kebab-case (`project-not-found`, ...)؛ `Error` Rust با variantهای متعدد و پیام‌های انگلیسی | `CR-014` |
| رویدناد/ subscribe | `subscribe(listener)` و `ChangeEvent` | هیچ event bus یا `subscribe` در `commands.rs`/`App.tsx` نیست؛ بارگذاری‌ها دستی/اثر‌محور است | `CR-015` |
| اجزای مشترک §۷ | `PageShell`, `StepBar`, `NextBar`, `StepGate`, `SuggestionChips`, `NoteBox`, `ExportDialog`, `ConfirmPreview`, `TreeCanvas`, `EditableText`, `EmptyState/NotFound` | چنین ماژول مشترکی وجود ندارد؛ UI فعلی inline در `App.tsx`/`ProjectHome.tsx`/`ProjectsScreen.tsx`/`WorkshopScreen.tsx` است؛ منطق قفل در `workshop.ts` و Rust `Workshop` تکرار شده | `CR-016` |
| ظاهر و پالت | پالت ثابت `#f2f5ee`, `#1f2a24`, `#2f5d3a`, `#a9cc58`, `#9a4d06` | `styles.css` مقادیر دیگر (`#f6f8f5`, `#2f6b4f`); v2 صفحهٔ بخش پالت سوم؛ ماکت‌ها Google Fonts دارند | `CR-017` |
| مسئولیت صفحه‌ها | شروع/اصلی/ایده‌پردازی پروژه برای A؛ طرح/بخش/زیرشاخه برای B | بخشی از UI موجود است (`ProjectsScreen`, `ProjectHome`, `WorkshopScreen`)؛ تطبیق مدل و صفحه‌های طرح/بخش/زیرشاخه انجام نشده | `CR-013` |
| پذیرش §۱۲ | سناریوی کامل با `Design`، `Part`، `SubPart`، `convertIdeaToDesign` | بخشی از موجودیت‌ها و APIها هنوز وجود ندارند؛ برخی گام‌ها با مدل فعلی `OutlinePlan` متفاوت است | `CR-018` |
| i18n | رشته‌های فارسی و قواعد متن | پروژه از Fluent (`locales/{fa,en}/*.ftl`) استفاده می‌کند؛ راهنمای صفحهٔ شروع تأکید بر عدم رشتهٔ ثابت دارد | `CR-021` |
| ADRها | سند دربارهٔ ADRها تصمیم نمی‌گیرد | ADR-0029، 0032–0037 وضعیت Proposed؛ 0001–0028 و 0030/0031 Accepted؛ این بررسی وضعیتی را تغییر نداد | `CR-022` (فقط ثبت وضعیت) |

### ۵.۱ پوشش داده‌ها به تفکیک صفحه (Repository/دادهٔ موجود)

| صفحه | داده/عملیات مورد انتظار قرارداد | در کد فعلی چه چیزی هست | شکاف |
|---|---|---|---|
| شروع | `listProjects`, `createProject`, `removeProjectFromList` | `list_projects`, `create_project`, `add_existing_project`, `start_project`, `remove_project`, `forget_project_path`, `rename_project` در `commands.rs`؛ `ProjectsScreen.tsx` | صفحه هست اما مسیر existing غیرفعال است؛ برخی فیلدهای D2/D3 متفاوت؛ بازکردن/حذف رفتار فعلی باید در قرارداد دقیق‌تر شود |
| اصلی | `getProject`, `listDesigns`, `listParts`, `updateProject`, `subscribe` | `outline_view`, `outline_save_summary`, `outline_add_plan`, `outline_save_plan`, `outline_*`؛ `ProjectHome.tsx` از `Outline` استفاده می‌کند | `Design`/`Part`/`subscribe` وجود ندارد؛ صفحهٔ اصلی فعلی plan/section را نشان می‌دهد نه مدل جدید |
| ایده‌پردازی پروژه | `getIdeation`, `saveIdeation`, `convertIdeaToDesign` | `workshop_load`, `workshop_*` (ایده، امتیاز، لینک، بخش، قطعه، نظر، تبدیل)، `WorkshopScreen.tsx`/`workshop.ts` | `ProjectIdeation` و `convertIdeaToDesign` با `Workshop`/`Workshop.conversions` یکی نیستند؛ notes/keys اختلاف دارند |
| ایده‌پردازی طرح | `getDesign`, `updateDesign`, `listParts`, `createPart`, `attachPart`, `detachPart` | `planidea-page` فقط ماکت است؛ در `commands.rs` هیچ command طراحی طرح/بخش جدید نیست | کل صفحه و APIهای `Design`/`Capability`/`Variant`/`VariantCell`/`Part` جدید پیاده نشده‌اند |
| بخش | `getPart`, `updatePart`, `createSubPart` | مدل `Part {id,text,shared}` در workshop هست؛ صفحهٔ بخش در `App.tsx`/کد وجود ندارد | صفحهٔ بخش، `SubPart` و موردهای ساخت‌یافته پیاده نشده‌اند |
| زیرشاخهٔ بخش | `updateSubPart` | هیچ مدل/API/صفحه‌ای نیست؛ ماکت هم ندارد | کاملاً باز (D5) |

## ۶. فهرست Change Requestها

> هر CR در `CONTRACT.proposed.md` هم با همان شناسه علامت‌گذاری شده است. هیچ‌کدام تصمیم نهایی مدیر نیستند مگر در متن CR صریحاً گفته شود که فقط اصلاح واقعیت کد است و تصمیم مدیر در بخش باز مانده است.

| کد | عنوان | چه چیزی / چرا / تأثیر | اولویت |
|---|---|---|---|
| `CR-001` | اصلاح مسیرهای واقعی فایل‌ها | مسیرهای قرارداد (`design-ideation-page`، `part-page`) و `docs/contract/` با فایل‌های واقعی (`docs/design/planidea-page/`، `docs/design/section-page/`، `docs/design/CONTRACT.md`) هم‌خوان باشد؛ ارجاع به مسیر اشتباه باعث گمراهی مجری‌ها می‌شود | بالا |
| `CR-002` | تثبیت معماری Tauri + Rust + React | §۵ از TypeScript `Repository` و §۶ از `navigate` حرف می‌زند، در حالی که §۷۰۲/`D1` واقعیت Tauri/Rust است؛ قرارداد باید قرارداد IPC و مدل هسته را توضیح دهد | بالا |
| `CR-003` | اصلاح محل/قالب ذخیره‌سازی | D2 قرارداد JSON داخل پوشهٔ پروژه را پیشنهاد کرده اما کد در application data ذخیره می‌کند (`projects.rs`, `workspace.rs`, ADR-0028/0031/0033/0036)؛ این باید به‌عنوان تصمیم باز یا واقعیت تثبیت شود | بالا |
| `CR-004` | یکدست‌سازی نسخهٔ شِما | قرارداد `schemaVersion` دارد؛ کد `version: 1` و profile `schema` دارد؛ نام فیلد و محل نگهداری باید مشخص شود | متوسط |
| `CR-005` | یکدست‌سازی شناسه‌ها | پیشوندهای قرارداد با ULID فعلی و hash-nanos پروژه‌ها هم‌خوان نیستند | متوسط |
| `CR-006` | تفکیک ۷ بخش نمایشی از ۶ کلید متنی + `parts` | قرارداد یک `Record` با ۷ کلید می‌خواهد اما کد ۶ کلید متنی و آرایهٔ قطعات دارد؛ UI باید ۷ بخش را نشان دهد ولی ذخیره‌سازی را روشن تعریف کند | بالا |
| `CR-007` | شفاف‌سازی کلیدهای «نظر تو» | ماکت پروژه نظر را از مرحلهٔ ۲ دارد و کد ۵ کلید دارد؛ قرارداد نظر را برای همهٔ مراحل/هر دو ایده‌پردازی یکسان گفته است | متوسط |
| `CR-008` | هم‌ترازی مدل `Idea` | اختلاف `title`/`text`، `linkedIdeaIds`/`links`، نبود `source` و `convertedToDesignId` در کد و ماکت؛ مسیر تبدیل فعلی `Workshop.conversions` است | بالا |
| `CR-009` | مدل مالکیت/اشتراک `Part` | `Part.shared` فعلی و `in`/`sh` ماکت با `ownerDesignId`/`usedByDesignIds` قرارداد و قواعد ۲/۳/۷ اختلاف دارند؛ نیاز به انتخاب مدل و قاعدهٔ حذف/انتقال | بالا |
| `CR-010` | هم‌ترازی `Item` | جزئیات ماکت (`n,d`، وضعیت جدا، بدون `kind`/`done`) با `Item {id,kind,text,done}` قرارداد متفاوت است؛ باید مدل ذخیره‌سازی و نمایش یکی شود | بالا |
| `CR-011` | تعلیق `SubPart` تا ماکت | هیچ ماکت/مدل/API برای زیرشاخه نیست؛ HANDOFF آن را آینده اعلام کرده؛ قرارداد نباید ساختار قطعی برای آن تحمیل کند | بالا |
| `CR-012` | جایگزینی مسیرهای URL با ناوبری صفحه‌ای برنامه | `App.tsx` router ندارد و ناوبری با union صفحه‌هاست؛ باید قرارداد مسیرهای درون‌برنامه‌ای (state/route object) یا الزام افزودن router روشن شود | بالا |
| `CR-013` | به‌روزرسانی مسئولیت و وضعیت فعلی صفحه‌ها | `ProjectsScreen`/`ProjectHome`/`WorkshopScreen` بخشی از کار را دارند؛ §۸ نباید مثل ساخت از صفر باشد و باید فهرست تحویلی/شکاف را دقیق بدهد | متوسط |
| `CR-014` | تکمیل و نگاشت APIهای ذخیره‌سازی/خطاها | متدهای `Design`/`Part`/`SubPart`/`Item` و خطاهای `NOT_FOUND`/... در کد نیستند؛ باید commandهای Tauri و کدهای خطای kebab-case یا نگاشت آن‌ها تعریف شود | بالا |
| `CR-015` | تعریف مکانیزم رویداد/تازه‌سازی | `subscribe`/`ChangeEvent` در Tauri IPC فعلی وجود ندارد؛ باید event یا refetch مشخص شود | متوسط |
| `CR-016` | تحویل اجزای مشترک و یک منبع منطق قفل | اجزای §۷ و `StepGate` ساخته نشده‌اند و منطق قفل در `workshop.ts` و Rust تکرار شده؛ باید مالکیت Base و منبع واحد مشخص شود | بالا |
| `CR-017` | هم‌ترازی پالت ظاهری و فونت محلی | مقادیر `styles.css` با ماکت‌ها و v2 فرق دارد و ماکت‌ها Google Fonts دارند در حالی که قرارداد شبکه را ممنوع کرده | متوسط |
| `CR-018` | بازبینی معیار پذیرش با وضعیت واقعی | سناریوی §۱۲ به مدل‌هایی نیاز دارد که هنوز نیستند؛ همچنین رفتار `remove()` فعلی (فقط رجیستری) باید در معیارها دقیق بیاید | بالا |
| `CR-019` | ثبت تعارض دو ماکت صفحهٔ بخش | `section-page/index.html` و `core-smart-section-page-v2.html` هر دو موجودند؛ `HANDOFF` ساده را ترجیح می‌دهد؛ بعداً D8 با انتخاب نسخهٔ ساده بسته شد (§۱۰.۴) | بالا (بسته‌شده) |
| `CR-020` | یکدست‌سازی `docs/contract` و `docs/design` | HANDOFF گفته قرارداد را در `docs/contract/` بگذارید ولی ورودی در `docs/design/` است و خروجی‌های این بررسی در `docs/contract/` ساخته شده‌اند؛ باید مسیر نهایی سند مشخص شود | متوسط |
| `CR-021` | الزام i18n با Fluent | قرارداد متن‌ها را فارسی فرض کرده ولی منبع متن (Fluent) و کلیدها را تعریف نکرده؛ راهنمای صفحهٔ شروع استفاده از FTL را الزام کرده است | متوسط |
| `CR-022` | ثبت وضعیت ADRها و عدم تغییر آن | ADR-0029، 0032–0037 در وضعیت Proposed و 0001–0028 و 0030/0031 در وضعیت Accepted هستند؛ این سند فقط ثبت می‌کند و تغییری نمی‌دهد | اطلاع‌رسانی |

## ۷. ریسک‌ها و تناقض‌های مهم

1. **تناقض ذخیره‌سازی و محل داده:** قرارداد D2 می‌گوید داخل پوشهٔ پروژه، اما کد و ADRها می‌گویند application data. اجرای هم‌زمان هر دو مدل باعث دو منبع حقیقت، داده‌های یتیم و شکست سناریوی «حذف از فهرست بدون دست‌زدن به فایل‌ها» می‌شود (`CR-003`).
2. **شکاف مدل داده بین قرارداد و کد/ماکت:** `Design`/`Part`/`SubPart`/`Item`/`Capability`/`Variant`/`VariantCell` یا وجود ندارند یا شکل متفاوتی دارند (`Part.shared`، `Item {n,d}`، `Idea`). اگر مجری‌ها بر اساس قرارداد شروع کنند، یا باید مدل فعلی را بازنویسی کنند یا داده‌ها دچار ناسازگاری می‌شوند (`CR-006` تا `CR-011`).
3. **نبود زیرساخت ناوبری/IPC/رویداد و اجزای مشترک:** قرارداد `navigate`، `subscribe`، `Repository` TypeScript و اجزای §۷ را الزام کرده که در کد نیستند؛ دیر تحویل شدن M0 باعث انسداد A و B و دوباره‌کاری می‌شود (`CR-012`, `CR-014`–`CR-016`).

ریسک‌های فرعی: تعارض دو ماکت صفحهٔ بخش و انتخاب نشدن مرجع (`CR-019`)، عدم تطابق پالت/فونت با قواعد آفلاین (`CR-017`)، نامشخص بودن ساختار زیرشاخه (`D5`) و معیار پذیرش بلندپروازانه نسبت به وضعیت فعلی (`CR-018`).

## ۸. پرسش‌های مدیر پروژه (برای تصمیم)

1. **D1 / معماری (CR-002):** آیا قرارداد به‌صورت رسمی بر معماری فعلی Tauri + Rust + React با IPC بازنویسی شود؟ پیشنهاد: بله، رابط §۵ به قرارداد Rust/IPC نگاشت شود.
2. **D2 / ذخیره‌سازی (CR-003):** آیا وضع فعلی (JSON در application data) به‌عنوان مدل رسمی تثبیت شود یا انتقال به JSON داخل پوشهٔ هر پروژه انجام شود؟ پیشنهاد: تثبیت وضع فعلی.
3. **D8 / ماکت بخش (CR-019):** کدام مسیر و کدام نسخه مرجع است؟ پیشنهاد: `docs/design/section-page/index.html` نسخهٔ ساده.
4. **D5 / زیرشاخه (CR-011):** آیا تا ساخت ماکت، `SubPart` در قرارداد به‌صورت «تعریف‌نشده/TODO» بماند یا همان ساختار پیشنهادی موقت بپذیریم؟ پیشنهاد: برچسب TODO بدون قفل ساختار.
5. **D4 / بخش مشترک (CR-009):** مدل مالکیت و واژه‌نامه (`ownerDesignId` یا مجموعهٔ استفاده‌کنندگان) و قاعدهٔ انتقال/حذف بخش بی‌استفاده چه باشد؟ پیشنهاد: مدل عضویت پروژه‌ای با انتقال مالکیت فقط در صورت تصمیم صریح.
6. **D6 / تبدیل ایده (CR-008):** هنگام تبدیل ایده به طرح چه فیلدهایی منتقل شود و کدام موجودیت مقصد باشد (`Design` جدید یا `OutlinePlan` فعلی)؟ پیشنهاد: `Design` جدید با `name` و `originIdeaId`، و نقشهٔ مهاجرت از `OutlinePlan`.
7. **D7 / آستانه‌های قفل:** آیا اعداد فعلی ماکت‌ها (۱، ۳، ۲، ۱، ۳ و ۳ توانایی/۲ نسخه/۳ بخش) ثابت می‌مانند؟ پیشنهاد: بله و قرار دادن در ثابت مشترک.
8. **مدل `Item` و `Part` (CR-009/CR-010):** آیا مدل ذخیره‌سازی مطابق ماکت ساده (`{n,d}` با وضعیت بخش جدا) اصلاح شود یا `ItemKind`/`done` قرارداد حفظ گردد؟ پیشنهاد: اصلاح به مدل ماکت ساده و افزودن `kind` فقط در صورت نیاز واقعی.
9. **رویداد و ناوبری (CR-012/CR-015):** آیا Base باید یک لایهٔ رویداد/تازه‌سازی و ناوبری صفحه‌ای استاندارد اضافه کند یا فعلاً با state موجود و refetch کار شود؟ پیشنهاد: لایهٔ سبک مشترک در M0.
10. **مسیر سند و i18n (CR-020/CR-021):** آیا `CONTRACT.md` نهایی در `docs/contract/` می‌ماند و الزام Fluent برای همهٔ متن‌ها در قرارداد ثبت شود؟ پیشنهاد: بله برای هر دو.

## ۹. خروجی‌ها و وضعیت نهایی Git

- `docs/contract/FINDINGS.md` — همین سند.
- `docs/contract/CONTRACT.proposed.md` — نسخهٔ پیشنهادی `0.2.0-proposed` با علامت‌گذاری همهٔ `CR-###` و حفظ تصمیم‌های باز به‌صورت گزینه.

وضعیت Git پس از نگارش این دو فایل (فقط دو فایل جدید در `docs/contract/` اضافه شده‌اند؛ فایل‌های untracked قبلی دست‌نخورده‌اند):

```text
?? AGENTS.md
?? docs/contract/
?? docs/design.zip
?? docs/design/CONTRACT.md
?? docs/design/HANDOFF.md
?? docs/design/files.zip
?? docs/design/mainidea-page/HANDOFFall.md
?? docs/design/mainidea-page/indexAll.html
?? docs/design/planidea-page/
?? docs/design/section-page/
```

بررسی نهایی: هیچ فایل tracked تغییر نکرده، هیچ ADR/کد/ماکت/تست/تنظیمی ویرایش نشده و هیچ کامیت یا push انجام نشده است.

---

## ۱۰. به‌روزرسانی پس از تصمیم‌های مدیر پروژه (2026-12-22)

> این بخش تاریخچهٔ بخش‌های ۳ و ۸ را به‌روز می‌کند. سند `CONTRACT.proposed.md` همچنان **Proposed** است تا تأیید صریح مدیر؛ کدی نوشته/تغییر داده نشد و A/B پیش از تثبیت رابط‌های M0 شروع نمی‌کنند.

### ۱۰.۱ تصمیم‌های ثبت‌شده

| موضوع | تصمیم |
|---|---|
| معماری (D1) | تأیید Tauri + Rust + React با IPC؛ دسترسی به داده فقط از لایهٔ Repository |
| ذخیره‌سازی (D2) | JSON در application data؛ دسترسی فقط از Repository؛ نسخهٔ schema؛ امکان خروجی/پشتیبان |
| صفحهٔ بخش (D8) | **تصمیم: مبنای صفحهٔ بخش `docs/design/section-page/index.html` (نسخهٔ ساده) است؛ `core-smart-section-page-v2.html` مبنا نیست و فعلاً حذف/جابه‌جا نمی‌شود** |
| `SubPart` (D5) | با `TODO(manager)` می‌ماند؛ مانع M0 نیست؛ تا تأیید ماکت صفحه ساخته نمی‌شود |
| بخش مشترک (D4) | بخش متعلق به پروژه؛ `usedByDesignIds` تنها منبع عضویت؛ بدون مالک؛ پیوند زنده نه کپی؛ حذف طرح بخش مورداستفادهٔ دیگران را حذف نمی‌کند |
| `Item` | **تصمیم گزینهٔ ب:** `{id, name, description, kind?, done?}`؛ صفحه‌ای که `kind`/`done` را نمایش نمی‌دهد هنگام ذخیره حفظشان می‌کند؛ وضعیت بخش جدا در `Part.status` می‌ماند |
| تبدیل ایده به طرح (D6) | `Design` جدید با `name` و `originIdeaId` + انتقال توضیح؛ ایدهٔ اصلی حذف نمی‌شود؛ مهاجرت از `OutlinePlan` با پشتیبان و حفظ داده |
| شناسه‌ها (D3) | ULID با پیشوند نوع؛ مهاجرت دادهٔ موجود با پشتیبان و حفظ همهٔ ارجاع‌ها |
| قفل مرحله‌ها (D7) | هنوز تأیید نشده؛ جدول منشأ هر عدد در §۷.۳ سند پیشنهادی آمده؛ منطق قفل فقط در Rust |
| ناوبری/رویداد/سند/i18n | لایهٔ سبک M0، سند در `docs/contract/` و i18n با Fluent تأیید شد |

### ۱۰.۲ رفع شکاف مدل `Item` با تصمیم گزینهٔ ب

- **پوشش کامل:** مدل `Item { id, name, description, kind?, done? }` و وضعیت جدا در `Part.status` هم فهرست سادهٔ صفحهٔ بخش و ماتریس بخش × نسخه (`VariantCell`/`cells`) و هم نوع مورد (`kind`) و تیک انجام/شمارش مورد باز (`done`) در ماکت `planidea-page` را پوشش می‌دهد.
- **قاعدهٔ حفظ فیلد پنهان:** صفحهٔ سادهٔ بخش (`section-page/index.html`) فقط نام و توضیح را نمایش می‌دهد، اما هنگام ویرایش/ذخیرهٔ مورد باید مقادیر موجود `kind` و `done` را دست‌نخورده حفظ کند و حذف نکند.
- گزینه‌های قبلی (الف/ب/ج) با انتخاب مدیر بسته شد؛ جزئیات در §۴.۳ و §۴.۳.۱ سند پیشنهادی.

### ۱۰.۳ گزارش فایل‌ها: بیرون از پروژه، تکراری‌ها و قدیمی‌ها

- **بیرون از پروژه:** بررسی `/home/sadegh/mohsen` نشان داد فایل مرتبطی بیرون از `CORE-SMART` وجود ندارد؛ دو خروجی این کار داخل `docs/contract/` هستند. سند \(0.1.0\) در `docs/design/CONTRACT.md` دست‌نخورده است تا پس از تأیید نهایی آرشیو/جایگزین شود.
- **تکراری‌ها/بسته‌های آرشیوی:** `docs/design.zip` (بستهٔ ۱۴ فایل قدیمی‌تر تا 2026-12-15)، `docs/design/files.zip` (کپی `CONTRACT.md`/`HANDOFF.md`)، `docs/design/section-page/files.zip` (کپی `index.html`/`HANDOFF.md`) — پیشنهاد آرشیو/حذف پس از تأیید.
- **قدیمی‌های دارای تناقض با Design:** `docs/design/main-page-mockup.html` (نسخهٔ 2026-12-13 در برابر `main-page/index.html` 2026-12-15)، `docs/design/mainidea-page/indexAll.html` و `HANDOFFall.md` (نسخهٔ همه‌مرحله‌ای قدیمی در برابر `index.html` مرحله‌ای)، `core-smart-section-page-v2.html` (طبق D8 مبنا نیست اما طبق تصمیم مدیر فعلاً حذف/جابه‌جا نمی‌شود). راهنماهای دارای مسیر قدیمی (`part-page`, `design-ideation-page`, `ideation-page`) نیز نیازمند اصلاح/آرشیو هستند.
- **موارد قدیمی/اضافه بدون تناقض مستقیم با ماکت‌های Design (منتظر تصمیم مدیر):** `IdeaSource`، `DesignStatus`، قاعدهٔ «نظر تو» از مرحلهٔ ۲ یا همه مراحل، دکمهٔ حذف‌شدهٔ «باز کردن پوشهٔ پروژه» و وضعیت فعلی `data-start="existing"`، و جای قابلیت‌های فعلی برنامه (برد/جستجو/بازبینی) زیر «ابزارها». مورد `Item` با گزینهٔ ب حل شد. جزئیات و پیشنهاد/اثر هر گزینه در §۱۵.۳ سند پیشنهادی آمده است.

### ۱۰.۴ وضعیت فعلی (آخرین تصمیم‌ها — 2026-12-22)

- **D8 بسته شد:** مبنای صفحهٔ بخش `docs/design/section-page/index.html` (نسخهٔ ساده)؛ `core-smart-section-page-v2.html` مرجع نیست و فعلاً حذف/جابه‌جا نمی‌شود.
- **`Item` بسته شد (گزینهٔ ب):** `kind?` و `done?` اختیاری؛ صفحهٔ بدون نمایش این فیلدها هنگام ذخیره حفظشان می‌کند.
- **D7 هنوز باز است:** جدول کامل عدد/منشأ در §۷.۳ سند پیشنهادی آمده؛ اعداد از شرط‌های کد ماکت‌اند نه دادهٔ نمونه، ولی تأیید نهایی نشده‌اند.
- **فایل‌های قدیمی/تکراری:** طبق تصمیم مدیر فعلاً هیچ‌کدام حذف یا جابه‌جا نشدند.
- **موارد §۱۵.۳:** موارد ۱ (`IdeaSource`)، ۲ (`DesignStatus`)، ۴ (`SubPart`)، ۵ («نظر تو»)، ۶ (دکمهٔ پوشهٔ موجود) و ۷ (جای قابلیت‌های فعلی) با گزینه‌ها، پیشنهاد و اثر در سند آمده‌اند و منتظر تصمیم مدیرند.

### ۱۰.۵ به‌روزرسانی پس از پاسخ مدیر (2026-12-22، دور دوم)

- **ماکت‌ها/گیت:** چهار فایل مجاز (`planidea-page/index.html`, `planidea-page/HANDOFF.md`, `section-page/index.html`, `section-page/HANDOFF.md`) در commit `992b646` روی `feat/home-two-sections` ثبت شدند؛ push به‌دلیل timeout شبکه ناموفق بود و بقیهٔ zipها/v2/دارایی‌ها/قدیمی‌ها دست‌نخورده‌اند. `mainidea-page/index.html` + `HANDOFF.md` مبناست و `indexAll.html`/`HANDOFFall.md` مبنا نیست.
- **تصمیم‌های بسته‌شده:** `Idea.source`/`IdeaSource` حذف (گزینهٔ ب)؛ `DesignStatus` تأیید/حفظ در صورت وجود؛ `originIdeaId` اختیاری/`nullable` و مبدأ نامشخص = `null` + گزارش؛ D4 بدون تغییر با مهاجرت عضویت فقط برای ارجاع بدون ابهام و `shared=true` بدون عضویت؛ `OutlineSection`→`Part` با `usedByDesignIds` از `plan_ids`؛ پاسخ‌های شروع قدیمی legacy و `ADR-0031`/`ensure_ideation` خارج از مبنا؛ قابلیت‌های خارج از ماکت `[خارج از مبنا]` و بدون «ابزارها» و کد/داده حفظ؛ خروجی Markdown فقط با پنجرهٔ انتخاب مسیر/نام پیش‌فرض/تأیید بازنویسی/نوشتن اتمیک؛ بازیابی مسیر فقط در ردیف «پوشهٔ گم‌شده» یا بدون مسیر با `reconnect_project` و حذف `add_existing_project`/`forget_project_path` از UI/قرارداد.
- **ماکت شروع:** `docs/design/start-page/index.html` و `HANDOFF.md` به‌روزرسانی شدند (ردیف «پوشهٔ گم‌شده» + دکمهٔ «انتخاب پوشهٔ جدید») و تا تأیید مدیر کامیت نمی‌شوند.
- **موارد باز/پیشنهادی:** D7 همچنان تأیید نشده؛ مورد ۵ («نظر تو») باز؛ فیلدهای آیندهٔ بخش/`SubPart` با `TODO(manager)`؛ پیشنهاد «۵ جوانه» به‌عنوان سقف نمایش/چیدمان و پیشنهاد جریان بازگردانی پشتیبان در §۱۵.۴ سند پیشنهادی نیازمند تأیید مدیر/ماکت‌اند.
- **ADR:** تا تشکیل ADR جدید با وضعیت `Proposed`، وضعیت ADRهای فعلی تغییر نمی‌کند و ADRهای ناسازگار (proposal/review، manifest/profile، search/index، ideation folders) فقط `[خارج از مبنا]` علامت خورده‌اند.
- **وضعیت سند:** همچنان `Proposed`؛ تغییر کد انجام نشد. ردیف `outline_view` در سند/گزارش با نویسه‌های سالم ASCII/فارسی بازنویسی شد و بازبینی هیچ نویسهٔ CJK نشان نداد.

هیچ‌کدام از فایل‌های قدیمی/تکراری بدون تأیید مدیر حذف یا جابه‌جا نشدند؛ فقط چهار فایل مجاز ماکت‌ها کامیت شدند (push ناموفق) و سند/ماکت شروع به‌روزرسانی شدند.

### ۱۰.۶ به‌روزرسانی دور سوم و پاسخ مدیر به §۱۵.۵: افزودن پروژه‌ی موجود (2026-12-22)

- **رفتار ثبت‌شده در قرارداد (§۵.۱.۳):** دکمه‌ی ثانویه‌ی «افزودن پروژه‌ی موجود» کنار «پروژه‌ی تازه»؛ `add_existing_project` به قرارداد برگشت (به‌همراه پیشنهاد `inspect_existing_project` فقط‌خواندنی). پوشه‌ی معتبر CORE-SMART/تکراری فقط به فهرست اضافه/نشان داده می‌شود و چیزی در پوشه نوشته نمی‌شود؛ پوشه‌ی معمولی پیش از نوشتن، پیش‌نمایش مسیر/نام پیشنهادی از نام پوشه (قابل ویرایش)/فهرست دقیق فایل‌ها را نشان می‌دهد و فقط با تأیید صریح، `coresmart.toml` حداقلی را آخر از همه می‌سازد. هیچ فایل موجودی تغییر نمی‌کند؛ برخورد نام/نبود دسترسی/تکراری بودن با پیام روشن متوقف می‌شود؛ rollback فقط ساخته‌های همان عملیات است؛ از محتوای پوشه توضیح/طرح/بخش حدس زده نمی‌شود. این استثنای صریح بر قاعده‌ی «ساخت پروژه فقط در پوشه‌ی تازه» است.
- **پاسخ‌های نهایی مدیر (2026-12-22، §۱۵.۵):**
  1. `coresmart.toml` **فقط در شکل حداقلی** (`schema`، `project.name`، `project.root`) نشانگر پروژهٔ معتبر و داخل مبناست؛ بقیهٔ manifest/profile همچنان `[خارج از مبنا]` و legacy است.
  2. «پروژه‌ی تازه» هم همان `coresmart.toml` حداقلی (`schema = "coresmart/workspace@1"`، `project.name`، `project.root = "."`) را به‌عنوان آخرین فایل در پوشهٔ تازه می‌سازد؛ بدون `lang`، بدون binding و بدون فیلد دیگر.
  3. هنگام افزودن پوشهٔ موجود (و ساخت پروژه‌ی تازه) درخت «ایده‌پردازی»/`ensure_ideation` ساخته نمی‌شود؛ `ADR-0031` خارج از مبنا می‌ماند.
  4. فقط `remove_project` می‌ماند و ردیف رجیستری را برمی‌دارد؛ پوشه دست‌نخورده. `forget_project_path` برنمی‌گردد و خارج از UI/قرارداد است.
  5. پیش‌نمایش نام فایل‌های application data را فهرست نمی‌کند؛ فقط `coresmart.toml` و توضیح «پروژه به فهرست برنامه اضافه می‌شود» را نشان می‌دهد.
  6. **ابهام صریح‌شده:** اگر پروژه در رجیستری ثبت شده باشد ولی `coresmart.toml` آن موجود و خراب یا با نسخهٔ پشتیبانی‌نشده باشد، **خطا اولویت دارد**؛ پوشه و ردیف رجیستری دست‌نخورده می‌مانند، ردیف جدید ساخته نمی‌شود و پوشه هرگز پوشهٔ معمولی فرض نمی‌شود. ترتیب طبقه‌بندی §۵.۱.۳ بر همین اساس اصلاح شد.
- **فایل‌های ساخته‌شده برای پوشهٔ معمولی:** فقط `coresmart.toml` حداقلی در پوشهٔ انتخابی (آخرین فایل نوشته‌شده) + افزودن ردیف به رجیستری `CORE-SMART Data/projects.json` در application data؛ هیچ پوشه‌ای (از جمله درخت «ایده‌پردازی») در پوشه ساخته نمی‌شود.
- **حذف از فهرست:** دکمهٔ `×` و `remove_project` باقی‌اند و فقط ردیف رجیستری را برمی‌دارند؛ پوشه دست‌نخورده می‌ماند. `forget_project_path` طبق پاسخ مدیر برنمی‌گردد و خارج است.
- **ماکت شروع:** `docs/design/start-page/index.html` و `HANDOFF.md` با دکمهٔ «افزودن پروژه‌ی موجود»، حالت‌های افزودن/پیش‌نمایش/خطای manifest، متن پیش‌نمایش بدون نام فایل‌های application data و یادداشت `coresmart.toml` حداقلی برای پروژه‌ی تازه به‌روزرسانی شدند؛ طبق دستور مدیر این دو فایل تا تأیید او کامیت نمی‌شوند.
- **سند:** `docs/contract/CONTRACT.proposed.md` و `FINDINGS.md` با پاسخ‌ها و ابهام اولویت خطا هم‌راستا شدند؛ سند همچنان `Proposed`، بدون تغییر کد برنامه و بدون تغییر وضعیت ADRهای فعلی است؛ ADR جدید در صورت نیاز با وضعیت `Proposed` ثبت خواهد شد.
- **git:** فقط فایل‌های `docs/contract/` روی `feat/home-two-sections` کامیت می‌شوند؛ `docs/design/start-page` و هیچ فایل untracked دیگری اضافه/حذف نمی‌شود. push بدون force از آدرس پورت ۴۴۳ انجام و سپس با `git ls-remote` بررسی می‌شود (نتیجه در گزارش نهایی ثبت می‌شود).
