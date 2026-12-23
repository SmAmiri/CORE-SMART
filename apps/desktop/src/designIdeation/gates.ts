/**
 * Pure gate logic for the six-stage design ideation flow.
 *
 * TODO(manager): the numbers below (D7) are still awaiting explicit approval.
 * They live in one editable constant and are never buried inside page logic.
 * TODO(base): move this gate logic and its thresholds to the Rust kernel as
 * required by CONTRACT.proposed.md section 7.1; the page will then only render
 * the kernel's result.
 */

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

export const STAGE_COUNT = STAGE_NAMES.length;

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
  parts: Part[]
): string {
  switch (stage) {
    case 1:
      return "محصول نهایی و نیاز را بنویس.";
    case 2:
      return `${faCount(STAGE_THRESHOLDS.capabilities)} توانایی ثبت کن (الان ${design.capabilities.length}).`;
    case 3:
      return `شکل را بنویس و ${faCount(STAGE_THRESHOLDS.variants)} نسخه بساز (الان ${design.variants.length} نسخه).`;
    case 4:
      return `${faCount(STAGE_THRESHOLDS.parts)} بخش ثبت کن (الان ${parts.length}).`;
    case 5:
      return `برای ${faCount(STAGE_THRESHOLDS.partsWithItems)} بخش دست‌کم یک کار یا سؤال بنویس (الان ${parts.filter((part) => part.items.length > 0).length}).`;
    default:
      return "";
  }
}

/** The lock condition text of one stage (1..5). */
export function lockTextFor(stage: number): string {
  switch (stage) {
    case 1:
      return "وقتی محصول نهایی و نیاز نوشته شود";
    case 2:
      return `وقتی ${faCount(STAGE_THRESHOLDS.capabilities)} توانایی ثبت کنی`;
    case 3:
      return `وقتی شکل را بنویسی و ${faCount(STAGE_THRESHOLDS.variants)} نسخه داشته باشی`;
    case 4:
      return `وقتی ${faCount(STAGE_THRESHOLDS.parts)} بخش ثبت کنی`;
    case 5:
      return `وقتی برای ${faCount(STAGE_THRESHOLDS.partsWithItems)} بخش دست‌کم یک کار یا سؤال بنویسی`;
    default:
      return "";
  }
}

/** The full Persian warning shown in the next-work bar for a locked click. */
export function lockMessageFor(stage: number): string {
  if (stage <= 0) return "";
  return `این مرحله هنوز قفل است: ${lockTextFor(stage)} باز می‌شود.`;
}

export interface NextTask {
  /** First locked stage index, or null when everything is open. */
  lockedStage: number | null;
  /** Pure task sentence (without the "کار بعدی" wrapper). */
  taskText: string;
  /** Full next-work bar message. */
  message: string;
  allOpen: boolean;
}

export function nextTask(
  design: Design,
  parts: Part[],
  showAll: boolean
): NextTask {
  if (showAll) {
    return {
      lockedStage: null,
      taskText: "",
      message: "همهٔ مرحله‌ها باز است.",
      allOpen: true,
    };
  }
  for (let stage = 1; stage < STAGE_COUNT; stage += 1) {
    if (!isOpen(stage, design, parts, showAll)) {
      const taskText = taskTextFor(stage, design, parts);
      return {
        lockedStage: stage,
        taskText,
        message: `کار بعدی: ${taskText} بعد از آن مرحلهٔ «${STAGE_NAMES[stage]}» باز می‌شود.`,
        allOpen: false,
      };
    }
  }
  return {
    lockedStage: null,
    taskText: "",
    message: "همهٔ مرحله‌ها باز است.",
    allOpen: true,
  };
}
