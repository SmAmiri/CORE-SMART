/**
 * Pure gate logic for the six-stage design ideation flow.
 *
 * TODO(manager): the numbers below (D7) are still awaiting explicit approval.
 * They live in one editable constant and are never buried inside page logic.
 * TODO(base): move this gate logic and its thresholds to the Rust kernel as
 * required by CONTRACT.proposed.md section 7.1; the page will then only render
 * the kernel's result.
 */

import { translate, type Locale } from "../i18n";
import type { Design, Part } from "./model";

export const STAGE_THRESHOLDS = {
  /** Stage 3 opens after this many capabilities. */
  capabilities: 3,
  /** Stage 4 opens after this many variants. */
  variants: 2,
  /** Stage 5 opens after this many parts. */
  parts: 3,
  /** Stage 6 opens after this many parts that each have at least one item. */
  partsWithItems: 3,
} as const;

export const STAGE_NAMES = [
  "محصول نهایی",
  "توانایی‌ها",
  "شکل و نسخه‌ها",
  "بخش‌ها",
  "کارها و ماتریس",
  "خروجی",
] as const;

const STAGE_NAME_KEYS = [
  "di-stage-0",
  "di-stage-1",
  "di-stage-2",
  "di-stage-3",
  "di-stage-4",
  "di-stage-5",
] as const;

export const STAGE_COUNT = STAGE_NAMES.length;

export function stageNames(locale: Locale = "fa"): readonly string[] {
  if (locale === "fa") return STAGE_NAMES;
  return STAGE_NAME_KEYS.map((key) => translate(locale, key));
}

export function stageName(stage: number, locale: Locale = "fa"): string {
  return stageNames(locale)[stage] ?? "";
}

const FA_WORDS = [
  "صفر",
  "یک",
  "دو",
  "سه",
  "چهار",
  "پنج",
  "شش",
  "هفت",
  "هشت",
  "نه",
  "ده",
] as const;

/** Persian number word for counters in messages (falls back to digits). */
export function faCount(count: number): string {
  return FA_WORDS[count] ?? String(count);
}

/** The content condition of one stage, independent of earlier stages. */
export function stageEarned(
  design: Design,
  parts: Part[],
  stage: number
): boolean {
  switch (stage) {
    case 0:
      return true;
    case 1:
      return design.product.trim() !== "" && design.need.trim() !== "";
    case 2:
      return design.capabilities.length >= STAGE_THRESHOLDS.capabilities;
    case 3:
      return (
        design.form.trim() !== "" &&
        design.variants.length >= STAGE_THRESHOLDS.variants
      );
    case 4:
      return parts.length >= STAGE_THRESHOLDS.parts;
    case 5:
      return (
        parts.filter((part) => part.items.length > 0).length >=
        STAGE_THRESHOLDS.partsWithItems
      );
    default:
      return false;
  }
}

/**
 * Stage `stage` (0-based) is open when showAll is on, or every condition of
 * stages 0..stage holds. A later violated condition re-locks later stages.
 */
export function isOpen(
  stage: number,
  design: Design,
  parts: Part[],
  showAll: boolean
): boolean {
  if (stage < 0 || stage >= STAGE_COUNT) return false;
  if (showAll) return true;
  for (let index = 0; index <= stage; index += 1) {
    if (!stageEarned(design, parts, index)) return false;
  }
  return true;
}

/** The highest open stage index (0-based), also the "reached" stage. */
export function reached(
  design: Design,
  parts: Part[],
  showAll: boolean
): number {
  if (showAll) return STAGE_COUNT - 1;
  let highest = 0;
  for (let stage = 0; stage < STAGE_COUNT; stage += 1) {
    if (!stageEarned(design, parts, stage)) break;
    highest = stage;
  }
  return highest;
}

/** If the current stage became locked, fall back to the last open stage. */
export function clampView(
  view: number,
  design: Design,
  parts: Part[],
  showAll: boolean
): number {
  const safeView = Math.max(0, Math.min(STAGE_COUNT - 1, Math.trunc(view || 0)));
  return Math.min(safeView, reached(design, parts, showAll));
}

/** The task text shown for one stage (1..5) with live counters. */
export function taskTextFor(
  stage: number,
  design: Design,
  parts: Part[],
  locale: Locale = "fa"
): string {
  switch (stage) {
    case 1:
      return translate(locale, "di-task-1");
    case 2:
      return translate(locale, "di-task-2", {
        current: String(design.capabilities.length),
        threshold: String(STAGE_THRESHOLDS.capabilities),
      });
    case 3:
      return translate(locale, "di-task-3", {
        current: String(design.variants.length),
        threshold: String(STAGE_THRESHOLDS.variants),
      });
    case 4:
      return translate(locale, "di-task-4", {
        current: String(parts.length),
        threshold: String(STAGE_THRESHOLDS.parts),
      });
    case 5:
      return translate(locale, "di-task-5", {
        current: String(
          parts.filter((part) => part.items.length > 0).length
        ),
        threshold: String(STAGE_THRESHOLDS.partsWithItems),
      });
    default:
      return "";
  }
}

/** The lock condition text of one stage (1..5). */
export function lockTextFor(stage: number, locale: Locale = "fa"): string {
  switch (stage) {
    case 1:
      return translate(locale, "di-lock-1");
    case 2:
      return translate(locale, "di-lock-2");
    case 3:
      return translate(locale, "di-lock-3");
    case 4:
      return translate(locale, "di-lock-4");
    case 5:
      return translate(locale, "di-lock-5");
    default:
      return "";
  }
}

/** The localized warning shown in the next-work bar for a locked click. */
export function lockMessageFor(stage: number, locale: Locale = "fa"): string {
  if (stage <= 0) return "";
  return translate(locale, "di-lock-message", {
    reason: lockTextFor(stage, locale),
  });
}

export interface NextTask {
  /** First locked stage index, or null when everything is open. */
  lockedStage: number | null;
  /** Pure task sentence (without the next-task wrapper). */
  taskText: string;
  /** Full next-work bar message. */
  message: string;
  allOpen: boolean;
}

export function nextTask(
  design: Design,
  parts: Part[],
  showAll: boolean,
  locale: Locale = "fa"
): NextTask {
  if (showAll) {
    return {
      lockedStage: null,
      taskText: "",
      message: translate(locale, "di-all-open"),
      allOpen: true,
    };
  }
  for (let stage = 1; stage < STAGE_COUNT; stage += 1) {
    if (!isOpen(stage, design, parts, showAll)) {
      const taskText = taskTextFor(stage, design, parts, locale);
      return {
        lockedStage: stage,
        taskText,
        message: translate(locale, "di-next-message", {
          task: taskText,
          stage: stageName(stage, locale),
        }),
        allOpen: false,
      };
    }
  }
  return {
    lockedStage: null,
    taskText: "",
    message: translate(locale, "di-all-open"),
    allOpen: true,
  };
}
