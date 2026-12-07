import { FluentBundle, FluentResource } from "@fluent/bundle";
import enSource from "../../../locales/en/main.ftl?raw";
import faSource from "../../../locales/fa/main.ftl?raw";

export type Locale = "en" | "fa";

export const DEFAULT_LOCALE: Locale = "fa";
export const RTL_LOCALE: Locale = "fa";

function bundleFor(locale: Locale): FluentBundle {
  const source = locale === "fa" ? faSource : enSource;
  // Every interpolated value is rendered inside an explicit bdi element, so
  // Fluent's own FSI/PDI marks would add a second, invisible layer that breaks
  // copy/paste and screen readers. Isolation is structural; not typographic.
  const bundle = new FluentBundle(locale, { useIsolating: false });
  bundle.addResource(new FluentResource(source));
  return bundle;
}

const bundles: Record<Locale, FluentBundle> = {
  en: bundleFor("en"),
  fa: bundleFor("fa"),
};

export function textDirection(locale: Locale): "ltr" | "rtl" {
  return locale === RTL_LOCALE ? "rtl" : "ltr";
}

/** The BCP 47 tag the document root carries for each catalogue. */
export function localeTag(locale: Locale): "fa" | "en" {
  return locale === "fa" ? "fa" : "en";
}

/** The part of a document root the shell owns while the language changes. */
export type DocumentRoot = { lang: string; dir: string };

/**
 * Keeps the document root in step with the chosen catalogue, so the browser
 * applies the right writing mode to everything outside the app container and
 * screen readers announce the right language.
 */
export function applyDocumentLocale(
  locale: Locale,
  root: DocumentRoot | null = typeof document === "undefined"
    ? null
    : document.documentElement
): void {
  if (!root) return;
  root.lang = localeTag(locale);
  root.dir = textDirection(locale);
}

export function translate(
  locale: Locale,
  id: string,
  args?: Record<string, string | number>
): string {
  const bundle = bundles[locale];
  const message = bundle.getMessage(id);
  if (!message || message.value === null) return id;
  return bundle.formatPattern(message.value, args) ?? id;
}

export type MessagePart =
  | { kind: "text"; text: string }
  | { kind: "argument"; name: string; text: string };

/**
 * Splits a message into its literal text and its interpolated arguments, each
 * formatted on its own. Callers render the arguments inside bidi isolation
 * elements, so a file path or a number never drags the sentence punctuation
 * out of place.
 */
export function translateParts(
  locale: Locale,
  id: string,
  args?: Record<string, string | number>
): MessagePart[] {
  const bundle = bundles[locale];
  const message = bundle.getMessage(id);
  if (!message || message.value === null) return [{ kind: "text", text: id }];
  const pattern = message.value;
  if (!Array.isArray(pattern)) {
    return [{ kind: "text", text: bundle.formatPattern(pattern, args) }];
  }

  const parts: MessagePart[] = [];
  for (const element of pattern) {
    if (typeof element === "string") {
      if (element.length > 0) parts.push({ kind: "text", text: element });
      continue;
    }
    if (element.type !== "var") {
      // Select expressions and other complex placeables stay one text part.
      return [{ kind: "text", text: bundle.formatPattern(pattern, args) }];
    }
    parts.push({
      kind: "argument",
      name: element.name,
      text: bundle.formatPattern([element], args),
    });
  }
  return parts;
}
