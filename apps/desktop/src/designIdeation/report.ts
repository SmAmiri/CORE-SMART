/**
 * Pure report / build-instruction builders for the design ideation page.
 * Mirrors `report()` and the build prompt in
 * docs/design/planidea-page/index.html (BUILD v2 §6.6).
 */

import { translate, type Locale } from "../i18n";
import { stageNames } from "./gates";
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

export const BUILD_PROMPT_PREAMBLE = translate("fa", "di-build-preamble");

function capabilitiesBlock(design: Design, locale: Locale): string {
  if (design.capabilities.length === 0) return "—";
  return design.capabilities
    .map(
      (capability) =>
        `- ${capability.text} (${capabilityStatusLabel(capability.status, locale)})`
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
  designs: DesignSummary[],
  locale: Locale
): string {
  const sharedNames = isSharedPart(part)
    ? sharedWithNames(part, design.id, designs)
    : [];
  const shared =
    sharedNames.length > 0
      ? ` (${translate(locale, "di-report-shared-with", {
          names: sharedNames.join(locale === "fa" ? "، " : ", "),
        })})`
      : "";
  const header = `### ${part.name}${shared}`;
  const items =
    part.items.length === 0
      ? "—"
      : part.items
          .map(
            (item) =>
              `- [${item.done === true ? "x" : " "}] ${itemKindLabel(item.kind, locale)}: ${item.name}`
          )
          .join("\n");
  return `${header}\n${part.role}\n${items}`;
}

function partsBlock(
  design: Design,
  parts: Part[],
  designs: DesignSummary[],
  locale: Locale
): string {
  if (parts.length === 0) return "—";
  return parts
    .map((part) => partBlock(part, design, designs, locale))
    .join("\n\n");
}

function matrixBlock(design: Design, parts: Part[], locale: Locale): string {
  if (design.variants.length === 0 || parts.length === 0) return "—";
  const header = `| ${translate(locale, "di-report-part-column")} | ${design.variants.map((variant) => variant.name).join(" | ")} |`;
  const separator = `|---|${design.variants.map(() => "---").join("|")}|`;
  const same = translate(locale, "di-report-same");
  const rows = parts.map((part) => {
    const cells = design.variants.map((variant) => {
      const text = cellText(design.cells, part.id, variant.id);
      return text.trim() === "" ? same : text;
    });
    return `| ${part.name} | ${cells.join(" | ")} |`;
  });
  return [header, separator, ...rows].join("\n");
}

function notesBlock(design: Design, locale: Locale): string {
  const names = stageNames(locale);
  const lines: string[] = [];
  for (let stage = 0; stage < names.length; stage += 1) {
    const note = design.notes[String(stage)] ?? "";
    if (note.trim() !== "") {
      lines.push(`- ${names[stage]}: ${note}`);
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
  designs: DesignSummary[],
  locale: Locale = "fa"
): string {
  return [
    `# ${design.name || "—"}`,
    "",
    design.product || "—",
    "",
    `## ${translate(locale, "di-report-need")}`,
    design.need || "—",
    "",
    `## ${translate(locale, "di-report-capabilities")}`,
    capabilitiesBlock(design, locale),
    "",
    `## ${translate(locale, "di-report-form")}`,
    design.form || "—",
    "",
    `## ${translate(locale, "di-report-variants")}`,
    variantsBlock(design),
    "",
    `## ${translate(locale, "di-report-parts")}`,
    partsBlock(design, parts, designs, locale),
    "",
    `## ${translate(locale, "di-report-matrix")}`,
    matrixBlock(design, parts, locale),
    "",
    `## ${translate(locale, "di-report-notes")}`,
    notesBlock(design, locale),
    "",
  ].join("\n");
}

/** The build instructions: fixed preamble, blank line, then the report. */
export function buildInstruction(
  design: Design,
  parts: Part[],
  designs: DesignSummary[],
  locale: Locale = "fa"
): string {
  const preamble =
    locale === "fa"
      ? BUILD_PROMPT_PREAMBLE
      : translate(locale, "di-build-preamble");
  return `${preamble}\n\n${buildReport(design, parts, designs, locale)}`;
}
