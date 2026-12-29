/**
 * Clickable suggestions for the design ideation page.
 * Kept in one data file, generic and unrelated to any project (BUILD v2 §7).
 */

import { translate, type Locale } from "../i18n";
import type { ItemKind } from "./model";

export interface VariantSuggestion {
  name: string;
  description: string;
}

export interface PartSuggestion {
  name: string;
  role: string;
}

export interface ItemSuggestion {
  kind: ItemKind;
  label: string;
  text: string;
}

export const SUGGESTIONS = {
  product: [
    "یک … که … را برای … ساده می‌کند.",
    "یک محصول که کاربر می‌تواند با آن … را انجام دهد.",
  ],
  need: [
    "کاربر می‌خواهد … بدون اینکه …",
    "نیاز به … که سریع، ساده و بدون دردسر باشد.",
  ],
  capabilities: [
    "نمایش اطلاعات",
    "ذخیره و بازیابی",
    "کنترل از راه دور",
    "اعلان و هشدار",
    "خروجی گرفتن",
  ],
  form: [
    "یک … با … که … در آن قرار می‌گیرد.",
    "ساختاری ساده و قابل‌گسترش که برای … مناسب است.",
  ],
  variants: [
    { name: "کوچک", description: "" },
    { name: "متوسط", description: "" },
    { name: "بزرگ", description: "" },
  ] satisfies VariantSuggestion[],
  parts: [
    { name: "ساختار", role: "" },
    { name: "کنترل", role: "" },
    { name: "ظاهر", role: "" },
    { name: "محتوا", role: "" },
  ] satisfies PartSuggestion[],
  items: [
    {
      kind: "task",
      label: "کار",
      text: "فهرست چیزهایی که این بخش لازم دارد را بنویس",
    },
    {
      kind: "decision",
      label: "تصمیم",
      text: "جنس یا نوع این بخش را انتخاب کن",
    },
    {
      kind: "question",
      label: "سؤال",
      text: "آیا این بخش بین همهٔ نسخه‌ها یکی است؟",
    },
  ] satisfies ItemSuggestion[],
} as const;

export type SuggestionsData = {
  product: readonly string[];
  need: readonly string[];
  capabilities: readonly string[];
  form: readonly string[];
  variants: readonly VariantSuggestion[];
  parts: readonly PartSuggestion[];
  items: readonly ItemSuggestion[];
};

/** Localized suggestions; Persian stays the default for callers without a locale. */
export function suggestionsFor(locale: Locale = "fa"): SuggestionsData {
  if (locale === "fa") return SUGGESTIONS;
  const t = (id: string): string => translate(locale, id);
  return {
    product: [t("di-sug-product-1"), t("di-sug-product-2")],
    need: [t("di-sug-need-1"), t("di-sug-need-2")],
    capabilities: [
      t("di-sug-capability-1"),
      t("di-sug-capability-2"),
      t("di-sug-capability-3"),
      t("di-sug-capability-4"),
      t("di-sug-capability-5"),
    ],
    form: [t("di-sug-form-1"), t("di-sug-form-2")],
    variants: [
      { name: t("di-sug-variant-1"), description: "" },
      { name: t("di-sug-variant-2"), description: "" },
      { name: t("di-sug-variant-3"), description: "" },
    ],
    parts: [
      { name: t("di-sug-part-1"), role: "" },
      { name: t("di-sug-part-2"), role: "" },
      { name: t("di-sug-part-3"), role: "" },
      { name: t("di-sug-part-4"), role: "" },
    ],
    items: [
      {
        kind: "task",
        label: t("di-item-kind-task"),
        text: t("di-sug-item-task"),
      },
      {
        kind: "decision",
        label: t("di-item-kind-decision"),
        text: t("di-sug-item-decision"),
      },
      {
        kind: "question",
        label: t("di-item-kind-question"),
        text: t("di-sug-item-question"),
      },
    ],
  };
}
