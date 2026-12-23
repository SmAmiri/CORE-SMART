/**
 * Clickable suggestions for the design ideation page.
 * Kept in one data file, generic and unrelated to any project (BUILD v2 §7).
 */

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

export type SuggestionsData = typeof SUGGESTIONS;
