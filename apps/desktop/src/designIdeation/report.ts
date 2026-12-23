/**
 * Pure report / build-instruction builders for the design ideation page.
 * Mirrors `report()` and the build prompt in
 * docs/design/planidea-page/index.html (BUILD v2 §6.6).
 */

import { STAGE_NAMES } from "./gates";
import {
  capabilityStatusLabel,
  cellText,
  isSharedPart,
  itemKindLabel,
  sharedWithNames,
  type Design,
  type DesignSummary,
  type Part,
} from "./model";

export const BUILD_PROMPT_PREAMBLE = [
  "تو مدل کدنویس این پروژه‌ای. صفحهٔ طرح زیر را بر اساس این توضیح بساز.",
  "- هر بخش فقط یک کارت است و کار اصلی‌اش در صفحهٔ جدا انجام می‌شود.",
  "- بخش مشترک در هر دو طرح دیده می‌شود و فقط یک جا ویرایش می‌شود.",
  "- صفحه مرحله‌به‌مرحله است و مرحله‌ها با شرط باز می‌شوند.",
  "- اگر چیزی مبهم است، پیش از کدنویسی بپرس و اول برنامهٔ مرحله‌ای بده.",
].join("\n");

function capabilitiesBlock(design: Design): string {
  if (design.capabilities.length === 0) return "—";
  return design.capabilities
    .map(
      (capability) =>
        `- ${capability.text} (${capabilityStatusLabel(capability.status)})`
    )
    .join("\n");
}

function variantsBlock(design: Design): string {
  if (design.variants.length === 0) return "—";
  return design.variants
    .map((variant) => `- ${variant.name}: ${variant.description}`)
    .join("\n");
}

function partBlock(
  part: Part,
  design: Design,
  designs: DesignSummary[]
): string {
  const shared =
    isSharedPart(part) &&
    sharedWithNames(part, design.id, designs).length > 0;
  const header = `### ${part.name}${
    shared
      ? ` (مشترک با ${sharedWithNames(part, design.id, designs).join("، ")})`
      : ""
  }`;
  const items =
    part.items.length === 0
      ? "—"
      : part.items
          .map(
            (item) =>
              `- [${item.done === true ? "x" : " "}] ${itemKindLabel(item.kind)}: ${item.name}`
          )
          .join("\n");
  return `${header}\n${part.role}\n${items}`;
}

function partsBlock(
  design: Design,
  parts: Part[],
  designs: DesignSummary[]
): string {
  if (parts.length === 0) return "—";
  return parts
    .map((part) => partBlock(part, design, designs))
    .join("\n\n");
}

function matrixBlock(design: Design, parts: Part[]): string {
  if (design.variants.length === 0 || parts.length === 0) return "—";
  const header = `| بخش | ${design.variants.map((variant) => variant.name).join(" | ")} |`;
  const separator = `|---|${design.variants.map(() => "---").join("|")}|`;
  const rows = parts.map((part) => {
    const cells = design.variants.map((variant) => {
      const text = cellText(design.cells, part.id, variant.id);
      return text.trim() === "" ? "مثل بقیه" : text;
    });
    return `| ${part.name} | ${cells.join(" | ")} |`;
  });
  return [header, separator, ...rows].join("\n");
}

function notesBlock(design: Design): string {
  const lines: string[] = [];
  for (let stage = 0; stage < STAGE_NAMES.length; stage += 1) {
    const note = design.notes[String(stage)] ?? "";
    if (note.trim() !== "") {
      lines.push(`- ${STAGE_NAMES[stage]}: ${note}`);
    }
  }
  return lines.length === 0 ? "—" : lines.join("\n");
}

/**
 * Build the Markdown report. `parts` is the list of that design's parts in
 * display order; `designs` resolves shared-part names from real project data.
 */
export function buildReport(
  design: Design,
  parts: Part[],
  designs: DesignSummary[]
): string {
  return [
    `# ${design.name || "—"}`,
    "",
    design.product || "—",
    "",
    "## نیاز",
    design.need || "—",
    "",
    "## توانایی‌ها",
    capabilitiesBlock(design),
    "",
    "## شکل و فرم",
    design.form || "—",
    "",
    "## نسخه‌ها",
    variantsBlock(design),
    "",
    "## بخش‌ها",
    partsBlock(design, parts, designs),
    "",
    "## ماتریس بخش × نسخه",
    matrixBlock(design, parts),
    "",
    "## نظرهای من",
    notesBlock(design),
    "",
  ].join("\n");
}

/** The build instructions: fixed preamble, blank line, then the report. */
export function buildInstruction(
  design: Design,
  parts: Part[],
  designs: DesignSummary[]
): string {
  return `${BUILD_PROMPT_PREAMBLE}\n\n${buildReport(design, parts, designs)}`;
}
