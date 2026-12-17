import { translate, type Locale } from "./i18n";
import type { Theme } from "./theme";

const MODES = ["light", "dark"] as const;

/**
 * The two themes, side by side. The shell starts the app on the OS preference
 * (see `theme.ts`); this control is how the user picks the other one.
 */
export function ThemeSwitch({
  locale,
  theme,
  onChange,
}: {
  locale: Locale;
  theme: Theme;
  onChange: (theme: Theme) => void;
}) {
  const t = (id: string) => translate(locale, id);
  return (
    <div className="theme-switch" role="group" aria-label={t("theme-label")}>
      {MODES.map((mode) => (
        <button
          key={mode}
          type="button"
          aria-pressed={theme === mode}
          onClick={() => onChange(mode)}
        >
          {t(mode === "light" ? "theme-light" : "theme-dark")}
        </button>
      ))}
    </div>
  );
}
