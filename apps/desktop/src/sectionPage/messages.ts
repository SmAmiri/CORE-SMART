/** Localized strings for the section page. */
import { translate, type Locale } from "../i18n";

export const SECTION_LOAD_ERROR_MESSAGE = translate("fa", "sp-load-error");
export const SECTION_NOT_FOUND_MESSAGE = translate("fa", "sp-not-found");

export function sectionLoadErrorMessage(locale: Locale = "fa"): string {
  return translate(locale, "sp-load-error");
}

export function sectionNotFoundMessage(locale: Locale = "fa"): string {
  return translate(locale, "sp-not-found");
}
