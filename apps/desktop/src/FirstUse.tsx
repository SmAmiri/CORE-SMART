import { shortHash } from "./hub";
import { translate, textDirection, type Locale } from "./i18n";
import type { RecentWorkspace } from "./generated/RecentWorkspace";
import { AutoValue, CodeValue } from "./bidi";

/** The first screen: choose a folder, switch language, see what happens next. */
export function FirstUse({
  locale,
  recent,
  onOpen,
  onLocale,
}: {
  locale: Locale;
  recent: RecentWorkspace[];
  onOpen: () => void;
  onLocale: (locale: Locale) => void;
}) {
  return (
    <section className="shell-status first-use" dir={textDirection(locale)}>
      <h2>{translate(locale, "firstuse-title")}</h2>
      <p>{translate(locale, "firstuse-help")}</p>
      <button type="button" onClick={onOpen}>
        {translate(locale, "action-open-folder")}
      </button>
      <p>{translate(locale, "firstuse-zero")}</p>
      <p>{translate(locale, "firstuse-next")}</p>
      <label>
        {translate(locale, "language-label")}
        <select
          value={locale}
          onChange={(event) => onLocale(event.target.value as Locale)}
        >
          <option value="fa">{translate(locale, "language-fa")}</option>
          <option value="en">{translate(locale, "language-en")}</option>
        </select>
      </label>
      {recent.length > 0 ? (
        <ul>
          {recent.map((item) => (
            <li key={item.hash}>
              <AutoValue>{item.name}</AutoValue> ·{" "}
              <CodeValue>{shortHash(item.hash)}</CodeValue>
            </li>
          ))}
        </ul>
      ) : null}
    </section>
  );
}
