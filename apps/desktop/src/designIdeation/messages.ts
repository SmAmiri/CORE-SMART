/**
 * Local Persian strings and error mapping for the design ideation page.
 * These stay inside the page folder until the shared locale catalogue covers
 * this screen (TODO(base)).
 */

/** Text fields auto-save after this many milliseconds (BUILD v2 §6.4). */
export const TEXT_SAVE_DELAY_MS = 500;

export const LOAD_ERROR_MESSAGE = "بارگذاری طرح ناموفق بود.";

const ERROR_TEXT: Record<string, string> = {
  "design-not-found": "طرح پیدا نشد.",
  "design-name-empty": "نام طرح نمی‌تواند خالی باشد.",
  "design-name-duplicate":
    "طرح دیگری با این نام در این پروژه هست؛ نام دیگری انتخاب کن.",
  "part-not-found": "بخش پیدا نشد.",
  "part-name-empty": "نام بخش نمی‌تواند خالی باشد.",
  "part-shared-readonly":
    "نام و نقش بخش مشترک اینجا قابل ویرایش نیست؛ ویرایش اصلی فقط در صفحهٔ بخش است.",
  "part-shared-detach-only":
    "بخش مشترک حذف نمی‌شود؛ فقط می‌شود ارجاعش را از این طرح برداشت.",
  "part-project-mismatch": "این بخش به پروژهٔ دیگری تعلق دارد.",
  "item-not-found": "مورد پیدا نشد.",
  "item-name-empty": "متن مورد نمی‌تواند خالی باشد.",
  "item-kind-invalid": "نوع مورد معتبر نیست.",
  "subpart-not-found": "قسمت پیدا نشد.",
  "subpart-name-empty": "نام قسمت نمی‌تواند خالی باشد.",
  "task-not-found": "کار پیدا نشد.",
  "task-name-empty": "نام کار نمی‌تواند خالی باشد.",
  "verdict-invalid": "وضعیت کار معتبر نیست.",
  "pass-requires-result-evidence": "برای عبور، نتیجه و شاهد لازم است.",
  "task-done-current": "کار تمام‌شده نمی‌تواند کار جاری شود.",
  "decision-not-found": "تصمیم پیدا نشد.",
  "decision-text-empty": "متن تصمیم نمی‌تواند خالی باشد.",
  "problem-not-found": "مشکل پیدا نشد.",
  "problem-text-empty": "متن مشکل نمی‌تواند خالی باشد.",
  "link-not-found": "سند پیدا نشد.",
  "link-name-empty": "نام سند نمی‌تواند خالی باشد.",
  "link-role-invalid": "نوع سند معتبر نیست.",
  "status-computed": "تا وقتی کار هست، وضعیت از کارها حساب می‌شود.",
  "reorder-invalid": "ترتیب کارها معتبر نیست.",
  "design-ideation-invalid": "دادهٔ ذخیره‌شدهٔ ایده‌پردازی طرح معتبر نیست.",
  "design-ideation-encode": "ذخیرهٔ داده‌های طرح ناموفق بود.",
  "migration-source-invalid": "دادهٔ قدیمی برای انتقال معتبر نیست.",
  "migration-conflict": "انتقال دادهٔ قدیمی به‌دلیل تضاد نام ممکن نشد.",
  "backup-failed": "پشتیبان‌گیری پیش از انتقال ناموفق بود.",
  io: "دسترسی به داده‌های طرح ممکن نشد.",
};

export const SAVE_ERROR_MESSAGE =
  "ذخیره نشد؛ داده‌های روی صفحه حفظ شد. دوباره تلاش کن.";

export const COPY_ERROR_MESSAGE =
  "کپی نشد؛ متن را دستی انتخاب و کپی کن.";

/** Map a port error to a Persian message; never expose raw codes to users. */
export function errorMessage(error: unknown): string {
  if (error && typeof error === "object" && "code" in error) {
    const code = String((error as { code?: unknown }).code ?? "");
    if (ERROR_TEXT[code]) return ERROR_TEXT[code];
  }
  return SAVE_ERROR_MESSAGE;
}
