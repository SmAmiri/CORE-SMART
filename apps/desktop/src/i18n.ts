import { FluentBundle, FluentResource } from "@fluent/bundle";
import enSource from "../../../locales/en/main.ftl?raw";
import faSource from "../../../locales/fa/main.ftl?raw";

export type Locale = "en" | "fa";

export const DEFAULT_LOCALE: Locale = "fa";
export const RTL_LOCALE: Locale = "fa";

function bundleFor(locale: Locale): FluentBundle {
  const source = locale === "fa" ? faSource : enSource;
  const bundle = new FluentBundle(locale);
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
