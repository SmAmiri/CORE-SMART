import { translate, type Locale } from "./i18n";
import { CodeValue } from "./bidi";
import { BUILD_STAMP, type BuildStamp as Stamp } from "./buildStamp";

/**
 * The build stamp: which commit this binary was built from, and when.
 *
 * It sits at the bottom of the shell and is deliberately quiet. It is rendered
 * whether or not a project is open, because it describes the binary rather than
 * the workspace, and it never reaches for the backend: the value was fixed when
 * the bundle was built.
 */
export function BuildStamp({
  locale,
  stamp = BUILD_STAMP,
}: {
  locale: Locale;
  stamp?: Stamp;
}) {
  return (
    <footer className="build-stamp">
      <span className="build-stamp-label">{translate(locale, "build-stamp-label")}</span>{" "}
      <CodeValue>{stamp.text}</CodeValue>
    </footer>
  );
}
