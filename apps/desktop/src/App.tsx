import { useEffect, useState } from "react";
import type { AppInfo } from "./generated/AppInfo";
import type { HubView } from "./generated/HubView";
import type { RecentWorkspace } from "./generated/RecentWorkspace";
import { bindingCounts, shortHash } from "./hub";
import { DEFAULT_LOCALE, textDirection, translate, type Locale } from "./i18n";
import { getAppInfo } from "./ipc";
import { listRecentWorkspaces, openWorkspace, pickDirectory } from "./workspace";

export function App() {
  const [locale, setLocale] = useState<Locale>(DEFAULT_LOCALE);
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [view, setView] = useState<HubView | null>(null);
  const [recent, setRecent] = useState<RecentWorkspace[]>([]);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    let mounted = true;
    void getAppInfo()
      .then((value) => {
        if (mounted) setInfo(value);
      })
      .catch(() => undefined);
    void listRecentWorkspaces()
      .then((items) => {
        if (mounted) setRecent(items);
      })
      .catch(() => undefined);
    return () => {
      mounted = false;
    };
  }, []);

  const nextLocale: Locale = locale === "fa" ? "en" : "fa";

  async function handleOpen(): Promise<void> {
    setFailed(false);
    const path = await pickDirectory();
    if (!path) return;
    try {
      const opened = await openWorkspace(path);
      setView(opened);
      setRecent(await listRecentWorkspaces());
    } catch {
      setFailed(true);
    }
  }

  return (
    <main className="shell" dir={textDirection(locale)} lang={locale}>
      <header className="shell-header">
        <h1>{translate(locale, "app-name")}</h1>
        <p>{translate(locale, "app-tagline")}</p>
        <button type="button" onClick={() => setLocale(nextLocale)}>
          {translate(locale, "action-switch-locale")}
        </button>
      </header>
      {failed ? <p role="alert">{translate(locale, "error-open-workspace")}</p> : null}
      {view === null ? (
        <section className="shell-status">
          <h2>{translate(locale, "hub-recent")}</h2>
          <button type="button" onClick={() => void handleOpen()}>
            {translate(locale, "action-open-workspace")}
          </button>
          {recent.length === 0 ? (
            <p>{translate(locale, "hub-recent-empty")}</p>
          ) : (
            <ul>
              {recent.map((item) => (
                <li key={item.hash}>
                  {item.name} · {shortHash(item.hash)}
                </li>
              ))}
            </ul>
          )}
          <p>{translate(locale, "hub-recent-hint")}</p>
          {info ? <p>{info.version}</p> : null}
        </section>
      ) : (
        <section className="shell-status">
          <h2>{view.has_manifest ? view.name : translate(locale, "error-manifest-not-found")}</h2>
          <button type="button" onClick={() => setView(null)}>
            {translate(locale, "hub-back")}
          </button>
          {view.has_manifest ? (
            <div>
              <p>
                {translate(locale, "hub-binding-count", {
                  present: bindingCounts(view).present,
                  missing: bindingCounts(view).missing,
                })}
              </p>
              <h3>{translate(locale, "hub-bindings")}</h3>
              <ul>
                {view.bindings.map((binding) => (
                  <li key={binding.id}>
                    {binding.id} · {binding.kind} · {binding.relative} · {" "}
                    {translate(locale, binding.present ? "status-ok" : "status-missing")}
                  </li>
                ))}
              </ul>
              <h3>{translate(locale, "hub-diagnostics")}</h3>
              {view.diagnostics.length === 0 ? (
                <p>{translate(locale, "hub-no-diagnostics")}</p>
              ) : (
                <ul>
                  {view.diagnostics.map((diagnostic) => (
                    <li key={diagnostic}>{diagnostic}</li>
                  ))}
                </ul>
              )}
            </div>
          ) : null}
        </section>
      )}
    </main>
  );
}
