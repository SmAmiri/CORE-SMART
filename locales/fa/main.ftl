# CORE-SMART — Persian (fa-IR) locale.
# Every id here must also exist in locales/en/main.ftl (checked by CI).

app-name = CORE-SMART
app-tagline = مرکز فرماندهی هوشمند پروژه

nav-dashboard = داشبورد
nav-decisions = تصمیم‌ها
nav-current-plan = طرح جاری
nav-blockers = موانع
nav-reports = گزارش‌ها

action-open-workspace = باز کردن پروژه
action-inspect = بازرسی
action-switch-locale = English
action-apply-proposal = اعمال پیشنهاد
action-reject-proposal = رد پیشنهاد

status-ok = موجود
status-missing = ناموجود
status-proposed = پیشنهادی

error-manifest-not-found = هیچ coresmart.toml در این پوشه پیدا نشد.
error-unsafe-path = مانیفست یک مسیر ناامن تعریف کرده است.

hub-recent = پروژههای اخیر
hub-recent-empty = هنوز پروژهای اخیر وجود ندارد
hub-recent-hint = مسیرها ذخیره نمیشوند؛ برای باز کردن مجدد، پوشه را دوباره انتخاب کن.
hub-back = بازگشت
hub-bindings = نگاشتها
hub-status = وضعیت
hub-diagnostics = تشخیصها
hub-no-diagnostics = تشخیصی وجود ندارد
hub-binding-count = { $present } موجود، { $missing } ناموجود
error-open-workspace = نتوانستیم این پروژه را باز کنیم.
decision-title = فرم تصمیم
decision-binding = نگاشت
decision-preview = پیشنمایش تفاوت
action-propose = ساخت پیشنهاد
action-approve = تأیید و اعمال
decision-created = پیشنهاد
error-decision-stale = فایل بعد از ساخت پیشنهاد تغییر کرده؛ چیزی نوشته نشد.
error-decision-not-found = پیشنهاد پیدا نشد.
error-decision-not-pending = پیشنهاد دیگر در انتظار تأیید نیست.
error-decision-failed = تصمیم تکمیل نشد.
action-review = صف بررسی
review-title = صف بررسی
review-proposals = پیشنهادها
review-audit = لاگ حسابرسی
review-empty = هنوز پیشنهادی وجود ندارد
status-pending = در انتظار
status-applied = اعمالشده
status-stale = منسوخ
status-rejected = ردشده
audit-proposed = پیشنهاد شد
audit-applied = اعمال شد
audit-stale = منسوخ شد
audit-rejected = رد شد
action-new-manifest = مانیفست جدید
wizard-title = جادوگر مانیفست
wizard-name = نام پروژه
wizard-lang = زبان محتوا
wizard-packs = بستههای روش
wizard-bindings = نگاشتها
wizard-build = اعتبارسنجی و پیشنمایش
wizard-save = ذخیره در CORE-SMART Data
wizard-export = صدور به پروژه (اختیاری)
wizard-empty = هنوز نگاشتهای وجود ندارد
error-wizard = جادوگر تکمیل نشد.

action-cockpit = کابین استراتژیک
cockpit-title = کابین استراتژیک
cockpit-counts = { $fresh } تازه، { $stale } راکد، { $unknown } نامشخص
cockpit-entries = { $count } مورد
cockpit-date = تاریخ: { $date }
cockpit-slot-current-plan = طرح جاری
cockpit-slot-current-point = نقطهٔ فعلی
cockpit-slot-problems = مسائل
cockpit-slot-obstacles = موانع
cockpit-slot-decisions = تصمیمها
cockpit-slot-tasks = وظایف
cockpit-slot-reports = گزارشها
freshness-fresh = تازه
freshness-stale = راکد
freshness-unknown = نامشخص
anomaly-missing-binding = نگاشتی وجود ندارد
anomaly-missing-file = فایل مربوطه پیدا نشد
anomaly-empty-slot = هنوز محتوایی ندارد
error-cockpit-failed = نتوانستیم کابین را بسازیم.

action-board = نمای کارها
board-title = نمای کارها
board-loading = در حال بارگذاری نمای کارها...
board-card-count = { $count } کارت
board-state-valid = نمای معتبر
board-state-empty = کاری در جدول مربوطه وجود ندارد
board-state-missing-binding = هیچ نگاشت جدولی با ستون وضعیت وجود ندارد
board-state-missing-file = فایل مربوطه پیدا نشد
board-state-missing-status-mapping = ستون وضعیت نگاشته نشده است
board-state-malformed-table = جدول مربوطه نامعتبر است
board-state-unreadable-file = فایل مربوطه قابل خواندن نیست
board-state-ambiguous-binding = چند نگاشت وضعیت موجود است
board-state-ambiguous-status-mapping = ستون وضعیت مهم است
error-board = نتوانستیم نمای کارها را بارگذاری کنیم.
