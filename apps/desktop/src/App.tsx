import { useEffect, useState } from "react";
import type { AppInfo } from "./generated/AppInfo";
import { DEFAULT_LOCALE, textDirection, translate, type Locale } from "./i18n";
import { getAppInfo } from "./ipc";

export function App() {
  const [locale, setLocale] = useState<Locale>(DEFAULT_LOCALE);
  const [info, setInfo] = useState<AppInfo | null>(null);

  useEffect(() => {
    let mounted = true;
    void getAppInfo()
      .then((value) => {
        if (mounted) setInfo(value);
      })
      .catch(() => undefined);
    return () => {
      mounted = false;
    };
  }, []);

  const nextLocale: Locale = locale === "fa" ? "en" : "fa";

  return (
    <main className="shell" dir={textDirection(locale)} lang={locale}>
      <header className="shell-header">
        <h1>{translate(locale, "app-name")}</h1>
        <p>{translate(locale, "app-tagline")}</p>
        <button type="button" onClick={() => setLocale(nextLocale)}>
          {translate(locale, "action-switch-locale")}
        </button>
      </header>
      <section className="shell-status">
        <p>{info ? info.version : translate(locale, "status-missing")}</p>
        {info ? <p>{info.data_dir_name}</p> : null}
      </section>
    </main>
  );
}
