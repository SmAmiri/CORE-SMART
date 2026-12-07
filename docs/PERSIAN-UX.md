# Persian UX and localisation

This document is the reference for Persian (fa-IR) text, right-to-left layout and
mixed-direction handling in the CORE-SMART desktop app. It records the approved
product terminology, the typography rules, and the manual visual checklist used
before a Persian change is accepted.

The Persian catalogue is `locales/fa/main.ftl`; English is the reference
catalogue in `locales/en/main.ftl`. Both must always define exactly the same ids
(`node scripts/i18n-check.mjs`, `apps/desktop/src/persianUx.test.tsx`).

## Terminology glossary

Use one term per object, on every screen. The right-hand column lists wording
that must not come back.

| English term | Approved Persian | Where it is used | Terms to avoid |
|---|---|---|---|
| workspace | پوشهٔ پروژه | prose that names the opened folder (`hub-bindings`, `setup-saved`, `wizard-export`, `error-open-workspace`) | فضای کاری |
| board | بورد کارها | board screen title, buttons, states, setup (`action-board`, `board-title`, `action-setup-board`, `board-state-*`) | تخته، برد، نمای کارها (as the object itself) |
| task | کار | task cards, task counts, status change, cockpit slot (`status-change-title`, `board-state-empty`, `cockpit-slot-tasks`, `search-kind-task`) | تسک، وظیفه |
| status | وضعیت | board columns, status form, proposal badges (`setup-map-status`, `status-*`, `board-state-*`) | استاتوس، حالت |
| proposal / change request | پیشنهاد تغییر | creating, applying, rejecting, listing (`action-propose`, `decision-created`, `review-proposals`, `action-apply-proposal`) | درخواست تغییر |
| approve | تأیید کردن / تأیید و اعمال | approve buttons and confirmations (`action-approve`, `approve-confirmation`) | اپروو، تایید (without hamza) |
| reject | رد کردن / ردشده | reject button, proposal status, audit entry (`action-reject`, `status-rejected`, `audit-rejected`) | ریجکت |
| review | بازبینی | review screen and action (`action-review`, `review-title`) | ریویو |
| reason | دلیل | reason field and review list (`status-reason`, `review-reason`) | علت (keep دلیل for user input) |
| diff | تفاوت / پیش‌نمایش تغییرات | diff preview label and status preview heading (`decision-preview`, `status-preview`) | دیف، تفاوت‌سنجی |
| profile | تنظیمات ذخیره‌شده (تنظیمات بورد) | saved board mapping and its states (`setup-confirm`, `board-state-stale-profile`) | پروفایل |
| binding | فایل/جدول/منبع (the concrete object) | hub sections, wizard file list, board diagnostics (`hub-bindings`, `board-state-missing-binding`, `anomaly-missing-binding`) | نگاشت (unless columns are actually mapped) |
| manifest | فایل تنظیمات پروژه (`coresmart.toml`) | errors and advanced areas only (`error-manifest-not-found`, `error-unsafe-path`) | مانیفست in normal screens |
| front matter | فراداده | board setup for key-based boards; explained once in `setup-help-key` | فرانت متر، هدر |
| stale | نیازمند به‌روزرسانی / هماهنگ نیست | proposal state, cockpit freshness, board profile (`status-stale`, `freshness-stale`, `board-state-stale-profile`) | منسوخ |
| ambiguous | مبهم | row/column/profile ambiguity (`status-ambiguous`, `error-decision-ambiguous`, `board-state-ambiguous-status-mapping`) | مهم، مشکل‌دار |
| audit history | تاریخچهٔ تغییرات | review screen section (`review-audit`, `audit-*`) | لاگ حسابرسی |
| source of truth | منبع اصلی / مرجع | documentation only; no user-facing string | مرجع واحد (as a UI label) |
| method pack | بستهٔ روش | manifest wizard and pack lists (`wizard-packs`, `board-state-unresolved-view`) | پک متد |
| candidate table | جدول پیشنهادی | board setup and folder scan (`setup-count`, `onboard-candidates`) | جدول کاندید |
| cockpit | نمای راهبردی | cockpit screen and offline summary (`action-cockpit`, `cockpit-title`) | کابین استراتژیک |
| search index | فهرست جستجو | search states, rebuild and counters (`search-rebuild`, `search-state-*`) | ایندکس (in user-facing text) |

Technical values that stay in Latin script in both locales: file paths, commit
hashes, `coresmart.toml`, binding ids, front-matter keys, `CORE-SMART`, table
headers from the user's own files, and Git terms the maintainer uses directly
(`commit`).

## Typography rules

- Persian comma `،`, question mark `؟`, quotation marks `«…»`; never ASCII `,`
  `;` `?` and never `...` in a Persian message (`…` instead).
- Zero-width non-joiner everywhere it is required: پروژه‌ها، تصمیم‌ها، فایل‌ها،
  جدول‌ها، پوشه‌ها، نمی‌شود، پیش‌نمایش، انتخاب‌شده، اعمال‌شده، ردشده، نگاشت‌شده.
  Do not replace a correct ZWNJ with a space; do not add one where the letters
  do not join (کارهای، پوشه‌ای).
- No direction marks (`U+200E`, `U+200F`, `U+202A…`, `U+2066…`) inside
  translation strings. Direction is handled structurally; see below.
- The Persian UI font stack prefers an installed Persian-capable open font
  (`Vazirmatn`, then `Noto Sans Arabic`, then `Noto Naskh Arabic`) and falls
  back to system faces. No font is downloaded at runtime.
- Code, paths, hashes and diff lines keep a monospace stack.

## Bidi handling

Rule: a value whose direction may differ from the sentence never sits in the
same text node as the sentence.

| Value | Element | Helper |
|---|---|---|
| file path, folder, `path:line` | `<bdi dir="ltr" class="bidi-code bidi-path">` | `PathValue` |
| id, hash, key, Latin status | `<bdi dir="ltr" class="bidi-code">` | `CodeValue` |
| free text (may be Persian) | `<bdi dir="auto">` | `AutoValue` |
| Fluent message with variables | literal text + per-argument `<bdi>` | `BidiText` |
| Markdown diff | block with `dir="ltr"`, each line `<bdi dir="auto">` | `DiffView` |

`BidiText` splits a Fluent message into its literal parts and its placeables, and
isolates only the placeables. That is why the Persian full stop stays at the end
of the sentence even when the last value is a Latin file name. Fluent's own
`FSI`/`PDI` insertion is disabled (`useIsolating: false`) so a value is isolated
exactly once, by the element that also carries the right direction.

The document root (`<html lang dir>`) follows the chosen language on every
switch: `fa`/`rtl` and `en`/`ltr` (`applyDocumentLocale`). The app container
carries the same attributes, but the root is what native controls, the browser
and assistive technology read.

## Layout rules

- CSS logical properties only: `padding-inline`, `margin-block`, `border-inline-start`,
  `text-align: start`, `inset-inline`. Physical `left`/`right` properties are
  forbidden in the shell (`scripts/check-shell.mjs`).
- Board columns, card lists, counters and selects align from the inline start,
  so RTL and LTR mirror correctly.
- Selected cards use a transparent-to-current border so selection does not shift
  the card text.
- Focus outlines stay visible in both directions.
- Technical blocks (diff, manifest preview, code editor) are LTR inside the RTL
  page; their labels remain RTL.

## Manual visual checklist

Each screen was rendered in Persian and English at 1280 px and 900 px wide and
checked for: punctuation position, isolation of paths/ids/numbers, ZWNJ forms,
select and button alignment, empty states, focus outline, and no horizontal
overflow.

| # | Screen | States checked |
|---|---|---|
| 1 | First use | empty recents, language switch, next-step hint |
| 2 | Folder opening and recent folders | open dialog entry point, recent list with hash |
| 3 | Hub and navigation | project name, binding list, diagnostics, empty diagnostics |
| 4 | Board setup | candidate tables, front-matter candidates, selected mapping, help texts, saved/error |
| 5 | Table and front-matter candidates | table headers, hint labels, file/key lists |
| 6 | Task board | valid board, empty table, no binding, ambiguous/stale profile, selected card |
| 7 | Status-change form | no card, selected card, custom value, reason, diff preview, error |
| 8 | Diff preview | added/removed/context lines, Persian and Latin lines |
| 9 | Review and approval | empty queue, pending item with reason, approval confirmation, audit history |
| 10 | Search | idle hint, loading, results, no results per index state, result file view |
| 11 | Errors and confirmations | open failure, manifest not found, wizard error, approval status |

Screenshots for the four key screens are in `docs/persian-ux/` (before and
after, Persian, 1280 px wide).
