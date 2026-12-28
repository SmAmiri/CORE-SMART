/**
 * Glue between the home graph and the design-ideation store (ADR-0038).
 *
 * The home used to read the legacy Outline store only. Now the plans shown on
 * the home are the project's Designs and the section pills are its Parts, so
 * the circle opens the design's own ideation page and every pill opens that
 * section's page. The legacy Outline still owns the project summary; its
 * plans/sections are migrated once into Designs/Parts by `migrate`.
 */

import type { Outline } from "./generated/Outline";
import type { Design, DesignPatch, Part } from "./designIdeation/model";
import { createTauriDesignIdeationPort } from "./designIdeation/tauriPort";
import { outlineView } from "./outline";

export type HomePartDetail = {
  openItems: number;
  status: Part["status"];
};

export type HomeData = {
  projectSummary: string;
  designs: Design[];
  parts: Part[];
};

/** Count every open item on the part and on its embedded subparts. */
export function openItemCount(part: Part): number {
  const own = part.items.filter((item) => item.done !== true).length;
  const nested = part.subParts.reduce(
    (sum, sub) => sum + sub.items.filter((item) => item.done !== true).length,
    0
  );
  return own + nested;
}

/** Read the home data: legacy summary plus designs and parts. */
export async function loadHomeData(projectId: string, rootPath: string): Promise<HomeData> {
  const legacy = await outlineView(rootPath);
  if (!projectId) {
    return { projectSummary: legacy.project_summary, designs: [], parts: [] };
  }
  const port = createTauriDesignIdeationPort(projectId);
  // Idempotent legacy migration: an existing design-ideation document is a
  // no-op and nothing is written on a project that has no legacy plans.
  await port.migrate(projectId);
  const [summaries, parts] = await Promise.all([
    port.listDesigns(projectId),
    port.listParts(projectId),
  ]);
  const designs = await Promise.all(
    summaries.map((summary) => port.getDesign(summary.id))
  );
  return { projectSummary: legacy.project_summary, designs, parts };
}

/** The Outline shape the home graph renders, derived from Designs/Parts. */
export function homeOutline(data: HomeData): Outline {
  return {
    version: 1,
    project_summary: data.projectSummary,
    plans: data.designs.map((design) => ({
      id: design.id,
      title: design.name,
      summary: design.description,
    })),
    sections: data.parts.map((part) => ({
      id: part.id,
      name: part.name,
      plan_ids: part.usedByDesignIds,
    })),
  };
}

/** The extra section facts the pills show (open items and status). */
export function homePartDetails(parts: Part[]): Record<string, HomePartDetail> {
  const details: Record<string, HomePartDetail> = {};
  for (const part of parts) {
    details[part.id] = { openItems: openItemCount(part), status: part.status };
  }
  return details;
}

/** The home "+" creates a real Design in the design-ideation store. */
export async function createHomeDesign(projectId: string, name: string): Promise<Design> {
  return createTauriDesignIdeationPort(projectId).createDesign(projectId, { name });
}

/** Saving the plan overview edits its Design name and description. */
export async function updateHomeDesign(
  projectId: string,
  designId: string,
  patch: DesignPatch
): Promise<Design> {
  return createTauriDesignIdeationPort(projectId).updateDesign(designId, patch);
}
