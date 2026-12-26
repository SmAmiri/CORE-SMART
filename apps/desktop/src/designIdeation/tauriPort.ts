/**
 * Real DesignIdeationPort adapter backed by the Tauri/Rust commands of
 * ADR-0038. All persistence and validation live in coresmart-core; this file
 * only marshals typed calls and maps structured errors to stable codes.
 */

import { invoke } from "@tauri-apps/api/core";
import { newPrefixedId } from "./ids";
import {
  DesignIdeationError,
  type CloseTaskInput,
  type DecisionPatch,
  type Design,
  type DesignChangeEvent,
  type DesignIdeationPort,
  type DesignPatch,
  type DesignSummary,
  type IdKind,
  type ItemPatch,
  type LinkPatch,
  type MigrationReport,
  type NewDecisionInput,
  type NewDesignInput,
  type NewItemInput,
  type NewLinkInput,
  type NewPartInput,
  type NewProblemInput,
  type NewSubPartInput,
  type NewTaskInput,
  type Part,
  type PartPatch,
  type PartStatus,
  type ProblemPatch,
  type SubPartPatch,
  type TaskPatch,
} from "./model";

const KEBAB_CODE = /^[a-z][a-z0-9-]*$/;

function errorCode(error: unknown): string {
  if (typeof error === "string") {
    return KEBAB_CODE.test(error) ? error : "design-ideation-error";
  }
  if (error && typeof error === "object" && "code" in error) {
    const code = String((error as { code?: unknown }).code ?? "");
    if (KEBAB_CODE.test(code)) return code;
  }
  return "design-ideation-error";
}

async function call<T>(
  command: string,
  args: Record<string, unknown>
): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw new DesignIdeationError(errorCode(error));
  }
}

export function createTauriDesignIdeationPort(
  projectId: string
): DesignIdeationPort {
  const listeners = new Set<(event: DesignChangeEvent) => void>();

  function emit(event: DesignChangeEvent): void {
    for (const listener of [...listeners]) listener(event);
  }

  function callInProject<T>(
    command: string,
    args: Record<string, unknown>
  ): Promise<T> {
    return call<T>(command, { projectId, ...args });
  }

  return {
    async migrate(project: string): Promise<MigrationReport> {
      return call<MigrationReport>("design_ideation_migrate", {
        projectId: project || projectId,
      });
    },

    async getDesign(designId: string): Promise<Design> {
      return callInProject<Design>("design_ideation_get_design", {
        designId,
      });
    },

    async updateDesign(
      designId: string,
      patch: DesignPatch
    ): Promise<Design> {
      const design = await callInProject<Design>(
        "design_ideation_update_design",
        { designId, patch }
      );
      emit({ projectId, designId, kind: "design" });
      return design;
    },

    async listDesigns(project: string): Promise<DesignSummary[]> {
      return call<DesignSummary[]>("design_ideation_list_designs", {
        projectId: project || projectId,
      });
    },

    async createDesign(
      project: string,
      input: NewDesignInput
    ): Promise<Design> {
      const target = project || projectId;
      const design = await call<Design>("design_ideation_create_design", {
        projectId: target,
        input,
      });
      emit({ projectId: target, designId: design.id, kind: "design" });
      return design;
    },

    async deleteDesign(designId: string): Promise<void> {
      await callInProject<void>("design_ideation_delete_design", {
        designId,
      });
      emit({ projectId, designId, kind: "design" });
    },

    async listParts(project: string): Promise<Part[]> {
      return call<Part[]>("design_ideation_list_parts", {
        projectId: project || projectId,
      });
    },

    async createPart(designId: string, input: NewPartInput): Promise<Part> {
      const part = await callInProject<Part>(
        "design_ideation_create_part",
        { designId, input }
      );
      emit({ projectId, designId, partId: part.id, kind: "part" });
      return part;
    },

    async updatePart(partId: string, patch: PartPatch): Promise<Part> {
      const part = await callInProject<Part>(
        "design_ideation_update_part",
        { partId, patch }
      );
      emit({ projectId, partId, kind: "part" });
      return part;
    },

    async attachPart(designId: string, partId: string): Promise<Part> {
      const part = await callInProject<Part>(
        "design_ideation_attach_part",
        { designId, partId }
      );
      emit({ projectId, designId, partId, kind: "part" });
      return part;
    },

    async detachPart(designId: string, partId: string): Promise<Part> {
      const part = await callInProject<Part>(
        "design_ideation_detach_part",
        { designId, partId }
      );
      emit({ projectId, designId, partId, kind: "part" });
      return part;
    },

    async deletePart(partId: string): Promise<void> {
      await callInProject<void>("design_ideation_delete_part", { partId });
      emit({ projectId, partId, kind: "part" });
    },

    async addItem(
      partId: string,
      input: NewItemInput,
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>("design_ideation_add_item", {
        partId,
        subPartId: subPartId ?? null,
        input,
      });
      emit({ projectId, partId, kind: "item" });
      return part;
    },

    async updateItem(
      partId: string,
      itemId: string,
      patch: ItemPatch,
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>(
        "design_ideation_update_item",
        { partId, subPartId: subPartId ?? null, itemId, patch }
      );
      emit({ projectId, partId, kind: "item" });
      return part;
    },

    async deleteItem(
      partId: string,
      itemId: string,
      subPartId?: string | null
    ): Promise<void> {
      await callInProject<void>("design_ideation_delete_item", {
        partId,
        subPartId: subPartId ?? null,
        itemId,
      });
      emit({ projectId, partId, kind: "item" });
    },

    async addSubPart(partId: string, input: NewSubPartInput): Promise<Part> {
      const part = await callInProject<Part>("design_ideation_add_sub_part", {
        partId,
        input,
      });
      emit({ projectId, partId, kind: "subpart" });
      return part;
    },

    async updateSubPart(
      partId: string,
      subPartId: string,
      patch: SubPartPatch
    ): Promise<Part> {
      const part = await callInProject<Part>(
        "design_ideation_update_sub_part",
        { partId, subPartId, patch }
      );
      emit({ projectId, partId, kind: "subpart" });
      return part;
    },

    async deleteSubPart(partId: string, subPartId: string): Promise<Part> {
      const part = await callInProject<Part>(
        "design_ideation_delete_sub_part",
        { partId, subPartId }
      );
      emit({ projectId, partId, kind: "subpart" });
      return part;
    },

    async setStatus(
      partId: string,
      subPartId: string | null,
      status: PartStatus
    ): Promise<Part> {
      const part = await callInProject<Part>("design_ideation_set_status", {
        partId,
        subPartId: subPartId ?? null,
        status,
      });
      emit({ projectId, partId, kind: "status" });
      return part;
    },

    async addTask(
      partId: string,
      input: NewTaskInput,
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>("design_ideation_add_task", {
        partId,
        subPartId: subPartId ?? null,
        input,
      });
      emit({ projectId, partId, kind: "task" });
      return part;
    },

    async updateTask(
      partId: string,
      taskId: string,
      patch: TaskPatch,
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>("design_ideation_update_task", {
        partId,
        subPartId: subPartId ?? null,
        taskId,
        patch,
      });
      emit({ projectId, partId, kind: "task" });
      return part;
    },

    async deleteTask(
      partId: string,
      taskId: string,
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>("design_ideation_delete_task", {
        partId,
        subPartId: subPartId ?? null,
        taskId,
      });
      emit({ projectId, partId, kind: "task" });
      return part;
    },

    async reorderTasks(
      partId: string,
      orderedIds: string[],
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>(
        "design_ideation_reorder_tasks",
        { partId, subPartId: subPartId ?? null, orderedIds }
      );
      emit({ projectId, partId, kind: "task" });
      return part;
    },

    async setCurrentTask(
      partId: string,
      taskId: string,
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>(
        "design_ideation_set_current_task",
        { partId, subPartId: subPartId ?? null, taskId }
      );
      emit({ projectId, partId, kind: "task" });
      return part;
    },

    async closeTask(
      partId: string,
      taskId: string,
      input: CloseTaskInput,
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>("design_ideation_close_task", {
        partId,
        subPartId: subPartId ?? null,
        taskId,
        input,
      });
      emit({ projectId, partId, kind: "task" });
      return part;
    },

    async reopenTask(
      partId: string,
      taskId: string,
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>("design_ideation_reopen_task", {
        partId,
        subPartId: subPartId ?? null,
        taskId,
      });
      emit({ projectId, partId, kind: "task" });
      return part;
    },

    async addDecision(
      partId: string,
      input: NewDecisionInput,
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>("design_ideation_add_decision", {
        partId,
        subPartId: subPartId ?? null,
        input,
      });
      emit({ projectId, partId, kind: "decision" });
      return part;
    },

    async updateDecision(
      partId: string,
      decisionId: string,
      patch: DecisionPatch,
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>(
        "design_ideation_update_decision",
        { partId, subPartId: subPartId ?? null, decisionId, patch }
      );
      emit({ projectId, partId, kind: "decision" });
      return part;
    },

    async deleteDecision(
      partId: string,
      decisionId: string,
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>(
        "design_ideation_delete_decision",
        { partId, subPartId: subPartId ?? null, decisionId }
      );
      emit({ projectId, partId, kind: "decision" });
      return part;
    },

    async addProblem(
      partId: string,
      input: NewProblemInput,
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>("design_ideation_add_problem", {
        partId,
        subPartId: subPartId ?? null,
        input,
      });
      emit({ projectId, partId, kind: "problem" });
      return part;
    },

    async updateProblem(
      partId: string,
      problemId: string,
      patch: ProblemPatch,
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>(
        "design_ideation_update_problem",
        { partId, subPartId: subPartId ?? null, problemId, patch }
      );
      emit({ projectId, partId, kind: "problem" });
      return part;
    },

    async deleteProblem(
      partId: string,
      problemId: string,
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>(
        "design_ideation_delete_problem",
        { partId, subPartId: subPartId ?? null, problemId }
      );
      emit({ projectId, partId, kind: "problem" });
      return part;
    },

    async addLink(
      partId: string,
      input: NewLinkInput,
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>("design_ideation_add_link", {
        partId,
        subPartId: subPartId ?? null,
        input,
      });
      emit({ projectId, partId, kind: "link" });
      return part;
    },

    async updateLink(
      partId: string,
      linkId: string,
      patch: LinkPatch,
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>("design_ideation_update_link", {
        partId,
        subPartId: subPartId ?? null,
        linkId,
        patch,
      });
      emit({ projectId, partId, kind: "link" });
      return part;
    },

    async deleteLink(
      partId: string,
      linkId: string,
      subPartId?: string | null
    ): Promise<Part> {
      const part = await callInProject<Part>("design_ideation_delete_link", {
        partId,
        subPartId: subPartId ?? null,
        linkId,
      });
      emit({ projectId, partId, kind: "link" });
      return part;
    },

    subscribe(listener: (event: DesignChangeEvent) => void): () => void {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },

    newId(kind: IdKind): string {
      return newPrefixedId(kind);
    },
  };
}
