/**
 * In-memory DesignIdeationPort for unit tests and development only.
 * The real Tauri/Rust adapter belongs to the base executor (TODO(base)).
 */

import {
  DesignIdeationError,
  isDesignNameTaken,
  normalizedName,
  sanitizeCells,
  type Capability,
  type CloseTaskInput,
  type Decision,
  type DecisionPatch,
  type Design,
  type DesignChangeEvent,
  type DesignIdeationPort,
  type DesignPatch,
  type DesignSummary,
  type DocLink,
  type IdKind,
  type Item,
  type ItemKind,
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
  type Problem,
  type ProblemPatch,
  type SubPart,
  type SubPartPatch,
  type Task,
  type TaskPatch,
  type Variant,
  type VariantCell,
} from "./model";

const ITEM_KINDS: ItemKind[] = ["task", "decision", "question"];
const VERDICTS = ["pass", "more", "stop"];
const LINK_ROLES = ["reference", "work", "evidence", "archive"];

const ID_PREFIX: Record<IdKind, string> = {
  dsn: "dsn_",
  cap: "cap_",
  var: "var_",
  prt: "prt_",
  itm: "itm_",
  sub: "sub_",
  tsk: "tsk_",
  dec: "dec_",
  prb: "prb_",
  lnk: "lnk_",
};

function cloneVariant(variant: Variant): Variant {
  return { ...variant };
}

function cloneDesign(design: Design): Design {
  return {
    ...design,
    capabilities: design.capabilities.map((capability) => ({ ...capability })),
    variants: design.variants.map(cloneVariant),
    partIds: [...(design.partIds ?? [])],
    cells: design.cells.map((cell) => ({ ...cell })),
    notes: { ...(design.notes ?? {}) },
  };
}

function cloneTask(task: Task): Task {
  return { ...task };
}

function cloneDecision(decision: Decision): Decision {
  return { ...decision };
}

function cloneProblem(problem: Problem): Problem {
  return { ...problem };
}

function cloneLink(link: DocLink): DocLink {
  return { ...link };
}

function cloneSubPart(sub: SubPart): SubPart {
  return {
    ...sub,
    items: (sub.items ?? []).map((item) => ({ ...item })),
    tasks: (sub.tasks ?? []).map(cloneTask),
    decisions: (sub.decisions ?? []).map(cloneDecision),
    problems: (sub.problems ?? []).map(cloneProblem),
    links: (sub.links ?? []).map(cloneLink),
  };
}

function clonePart(part: Part): Part {
  return {
    ...part,
    usedByDesignIds: [...part.usedByDesignIds],
    items: (part.items ?? []).map((item) => ({ ...item })),
    subPartIds: [...(part.subPartIds ?? [])],
    subParts: (part.subParts ?? []).map(cloneSubPart),
    tasks: (part.tasks ?? []).map(cloneTask),
    decisions: (part.decisions ?? []).map(cloneDecision),
    problems: (part.problems ?? []).map(cloneProblem),
    links: (part.links ?? []).map(cloneLink),
  };
}

export interface EmptyDesignOptions {
  id?: string;
  projectId?: string;
  name?: string;
}

export function emptyDesign(options: EmptyDesignOptions = {}): Design {
  return {
    id: options.id ?? "dsn_dev",
    projectId: options.projectId ?? "prj_dev",
    name: options.name ?? "طرح تازه",
    product: "",
    need: "",
    form: "",
    description: "",
    status: "ideation",
    originIdeaId: null,
    capabilities: [],
    variants: [],
    partIds: [],
    cells: [],
    notes: {},
    view: 0,
    showAll: false,
  };
}

export interface InMemoryPortOptions {
  projectId?: string;
  designId?: string;
  designName?: string;
  designs?: Design[];
  parts?: Part[];
}

export class InMemoryDesignIdeationPort implements DesignIdeationPort {
  private designs: Design[];
  private parts: Part[];
  private listeners = new Set<(event: DesignChangeEvent) => void>();
  private counter = 0;

  constructor(options: InMemoryPortOptions = {}) {
    const projectId = options.projectId ?? "prj_dev";
    this.designs = options.designs
      ? options.designs.map(cloneDesign)
      : [
          emptyDesign({
            id: options.designId ?? "dsn_dev",
            projectId,
            name: options.designName ?? "طرح تازه",
          }),
        ];
    this.parts = (options.parts ?? []).map(clonePart);
  }

  private requireDesign(designId: string): Design {
    const design = this.designs.find((item) => item.id === designId);
    if (!design) throw new DesignIdeationError("design-not-found");
    return design;
  }

  private requirePart(partId: string): Part {
    const part = this.parts.find((item) => item.id === partId);
    if (!part) throw new DesignIdeationError("part-not-found");
    return part;
  }

  private withDerived(design: Design): Design {
    const copy = cloneDesign(design);
    copy.partIds = this.parts
      .filter(
        (part) =>
          part.projectId === design.projectId &&
          part.usedByDesignIds.includes(design.id)
      )
      .map((part) => part.id);
    copy.cells = sanitizeCells(copy, copy.partIds);
    return copy;
  }

  private emit(event: DesignChangeEvent): void {
    for (const listener of [...this.listeners]) listener(event);
  }

  async getDesign(designId: string): Promise<Design> {
    return this.withDerived(this.requireDesign(designId));
  }

  async updateDesign(designId: string, patch: DesignPatch): Promise<Design> {
    const design = this.requireDesign(designId);
    if (patch.name !== undefined) {
      const name = patch.name.trim();
      if (!name) throw new DesignIdeationError("design-name-empty");
      const summaries = this.listDesignsSync(design.projectId);
      if (isDesignNameTaken(summaries, name, design.id)) {
        throw new DesignIdeationError("design-name-duplicate");
      }
      design.name = name;
    }
    if (patch.product !== undefined) design.product = patch.product;
    if (patch.need !== undefined) design.need = patch.need;
    if (patch.form !== undefined) design.form = patch.form;
    if (patch.capabilities !== undefined) {
      design.capabilities = patch.capabilities.map(
        (capability): Capability => ({ ...capability })
      );
    }
    if (patch.variants !== undefined) {
      design.variants = patch.variants.map(cloneVariant);
    }
    if (patch.cells !== undefined) {
      design.cells = patch.cells.map(
        (cell): VariantCell => ({ ...cell })
      );
    }
    if (patch.notes !== undefined) {
      design.notes = { ...patch.notes };
    }
    if (patch.view !== undefined) {
      design.view = Math.max(0, Math.min(5, Math.trunc(patch.view)));
    }
    if (patch.showAll !== undefined) design.showAll = Boolean(patch.showAll);
    // U4: removing a variant removes its cells.
    const partIds = this.parts
      .filter(
        (part) =>
          part.projectId === design.projectId &&
          part.usedByDesignIds.includes(design.id)
      )
      .map((part) => part.id);
    design.cells = sanitizeCells(design, partIds);
    design.updatedAt = new Date().toISOString();
    this.emit({
      projectId: design.projectId,
      designId: design.id,
      kind: "design",
    });
    return this.withDerived(design);
  }

  private listDesignsSync(projectId: string): DesignSummary[] {
    return this.designs
      .filter((design) => design.projectId === projectId)
      .map((design) => ({ id: design.id, name: design.name }));
  }

  async listDesigns(projectId: string): Promise<DesignSummary[]> {
    return this.listDesignsSync(projectId);
  }

  async migrate(projectId: string): Promise<MigrationReport> {
    return {
      migrated: false,
      backupDir: null,
      mapping: { projectId, plans: {}, sections: {} },
      warnings: [],
    };
  }

  async createDesign(
    projectId: string,
    input: NewDesignInput
  ): Promise<Design> {
    const name = input.name.trim();
    if (!name) throw new DesignIdeationError("design-name-empty");
    if (isDesignNameTaken(this.listDesignsSync(projectId), name)) {
      throw new DesignIdeationError("design-name-duplicate");
    }
    const timestamp = new Date().toISOString();
    const design: Design = {
      ...emptyDesign({
        id: this.newId("dsn"),
        projectId,
        name,
      }),
      product: input.product ?? "",
      need: input.need ?? "",
      form: input.form ?? "",
      description: input.description ?? "",
      status: input.status ?? "ideation",
      originIdeaId: input.originIdeaId ?? null,
      createdAt: timestamp,
      updatedAt: timestamp,
    };
    this.designs.push(design);
    this.emit({
      projectId,
      designId: design.id,
      kind: "design",
    });
    return this.withDerived(design);
  }

  async deleteDesign(designId: string): Promise<void> {
    const design = this.requireDesign(designId);
    this.designs = this.designs.filter((item) => item.id !== design.id);
    for (const part of this.parts) {
      part.usedByDesignIds = part.usedByDesignIds.filter(
        (id) => id !== design.id
      );
    }
    this.emit({
      projectId: design.projectId,
      designId: design.id,
      kind: "design",
    });
  }

  async listParts(projectId: string): Promise<Part[]> {
    return this.parts
      .filter((part) => part.projectId === projectId)
      .map(clonePart);
  }

  async createPart(designId: string, input: NewPartInput): Promise<Part> {
    const design = this.requireDesign(designId);
    const name = input.name.trim();
    if (!name) throw new DesignIdeationError("part-name-empty");
    const part: Part = {
      id: this.newId("prt"),
      projectId: design.projectId,
      name,
      role: input.role ?? "",
      usedByDesignIds: [design.id],
      items: [],
      status: "empty",
      subPartIds: [],
      subParts: [],
      tasks: [],
      decisions: [],
      problems: [],
      links: [],
    };
    this.parts.push(part);
    this.emit({
      projectId: design.projectId,
      designId: design.id,
      partId: part.id,
      kind: "part",
    });
    return clonePart(part);
  }

  async updatePart(partId: string, patch: PartPatch): Promise<Part> {
    const part = this.requirePart(partId);
    if (part.usedByDesignIds.length > 1) {
      const changesName =
        patch.name !== undefined && patch.name.trim() !== part.name;
      const changesRole =
        patch.role !== undefined && patch.role !== part.role;
      if (changesName || changesRole) {
        throw new DesignIdeationError("part-shared-readonly");
      }
    }
    if (patch.name !== undefined) {
      const name = patch.name.trim();
      if (!name) throw new DesignIdeationError("part-name-empty");
      part.name = name;
    }
    if (patch.role !== undefined) part.role = patch.role;
    part.updatedAt = new Date().toISOString();
    this.emit({
      projectId: part.projectId,
      partId: part.id,
      kind: "part",
    });
    return clonePart(part);
  }

  async attachPart(designId: string, partId: string): Promise<Part> {
    const design = this.requireDesign(designId);
    const part = this.requirePart(partId);
    if (part.projectId !== design.projectId) {
      throw new DesignIdeationError("part-project-mismatch");
    }
    if (!part.usedByDesignIds.includes(design.id)) {
      part.usedByDesignIds.push(design.id);
      part.updatedAt = new Date().toISOString();
    }
    this.emit({
      projectId: design.projectId,
      designId: design.id,
      partId: part.id,
      kind: "part",
    });
    return clonePart(part);
  }

  async detachPart(designId: string, partId: string): Promise<Part> {
    const design = this.requireDesign(designId);
    const part = this.requirePart(partId);
    part.usedByDesignIds = part.usedByDesignIds.filter(
      (id) => id !== design.id
    );
    // U4: detaching removes every cell of this part in this design only.
    design.cells = design.cells.filter((cell) => cell.partId !== partId);
    part.updatedAt = new Date().toISOString();
    this.emit({
      projectId: design.projectId,
      designId: design.id,
      partId: part.id,
      kind: "part",
    });
    return clonePart(part);
  }

  async deletePart(partId: string): Promise<void> {
    const part = this.requirePart(partId);
    if (part.usedByDesignIds.length > 1) {
      throw new DesignIdeationError("part-shared-detach-only");
    }
    this.parts = this.parts.filter((item) => item.id !== partId);
    for (const design of this.designs) {
      design.cells = design.cells.filter((cell) => cell.partId !== partId);
    }
    this.emit({
      projectId: part.projectId,
      partId: part.id,
      kind: "part",
    });
  }

  private targetFor(
    partId: string,
    subPartId?: string | null
  ): { part: Part; target: Part | SubPart } {
    const part = this.requirePart(partId);
    if (!subPartId) return { part, target: part };
    const sub = part.subParts.find((entry) => entry.id === subPartId);
    if (!sub) throw new DesignIdeationError("subpart-not-found");
    return { part, target: sub };
  }

  private touch(part: Part, target: Part | SubPart, kind: DesignChangeEvent["kind"]): Part {
    const timestamp = new Date().toISOString();
    target.updatedAt = timestamp;
    part.updatedAt = timestamp;
    this.emit({
      projectId: part.projectId,
      designId: part.usedByDesignIds[0],
      partId: part.id,
      kind,
    });
    return clonePart(part);
  }

  async addSubPart(partId: string, input: NewSubPartInput): Promise<Part> {
    const part = this.requirePart(partId);
    const name = input.name.trim();
    if (!name) throw new DesignIdeationError("subpart-name-empty");
    const timestamp = new Date().toISOString();
    const sub: SubPart = {
      id: this.newId("sub"),
      name,
      description: input.description ?? "",
      items: [],
      tasks: [],
      decisions: [],
      problems: [],
      links: [],
      status: "empty",
      createdAt: timestamp,
      updatedAt: timestamp,
    };
    part.subParts.push(sub);
    part.subPartIds.push(sub.id);
    return this.touch(part, part, "subpart");
  }

  async updateSubPart(
    partId: string,
    subPartId: string,
    patch: SubPartPatch
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const sub = target as SubPart;
    if (patch.name !== undefined) {
      const name = patch.name.trim();
      if (!name) throw new DesignIdeationError("subpart-name-empty");
      sub.name = name;
    }
    if (patch.description !== undefined) sub.description = patch.description;
    return this.touch(part, sub, "subpart");
  }

  async deleteSubPart(partId: string, subPartId: string): Promise<Part> {
    const part = this.requirePart(partId);
    const before = part.subParts.length;
    part.subParts = part.subParts.filter((sub) => sub.id !== subPartId);
    if (part.subParts.length === before) {
      throw new DesignIdeationError("subpart-not-found");
    }
    part.subPartIds = part.subPartIds.filter((id) => id !== subPartId);
    return this.touch(part, part, "subpart");
  }

  async setStatus(
    partId: string,
    subPartId: string | null,
    status: PartStatus
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const hasTasks =
      target.tasks.length > 0 ||
      (target === part && part.subParts.some((sub) => sub.tasks.length > 0));
    if (hasTasks) throw new DesignIdeationError("status-computed");
    target.status = status;
    return this.touch(part, target, "status");
  }

  async addItem(
    partId: string,
    input: NewItemInput,
    subPartId?: string | null
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const name = input.name.trim();
    if (!name) throw new DesignIdeationError("item-name-empty");
    if (input.kind !== undefined && !ITEM_KINDS.includes(input.kind)) {
      throw new DesignIdeationError("item-kind-invalid");
    }
    const item: Item = {
      id: this.newId("itm"),
      name,
      description: input.description ?? "",
    };
    if (input.kind !== undefined) item.kind = input.kind;
    if (input.done !== undefined) item.done = input.done;
    target.items.push(item);
    if (target.status === "empty") target.status = "working";
    return this.touch(part, target, "item");
  }

  async updateItem(
    partId: string,
    itemId: string,
    patch: ItemPatch,
    subPartId?: string | null
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const item = target.items.find((entry) => entry.id === itemId);
    if (!item) throw new DesignIdeationError("item-not-found");
    if (patch.name !== undefined) {
      const name = patch.name.trim();
      if (!name) throw new DesignIdeationError("item-name-empty");
      item.name = name;
    }
    if (patch.description !== undefined) item.description = patch.description;
    if (patch.kind !== undefined) {
      if (!ITEM_KINDS.includes(patch.kind)) {
        throw new DesignIdeationError("item-kind-invalid");
      }
      item.kind = patch.kind;
    }
    if (patch.done !== undefined) item.done = patch.done;
    return this.touch(part, target, "item");
  }

  async deleteItem(
    partId: string,
    itemId: string,
    subPartId?: string | null
  ): Promise<void> {
    const { part, target } = this.targetFor(partId, subPartId);
    const before = target.items.length;
    target.items = target.items.filter((item) => item.id !== itemId);
    if (target.items.length === before) {
      throw new DesignIdeationError("item-not-found");
    }
    this.touch(part, target, "item");
  }

  async addTask(
    partId: string,
    input: NewTaskInput,
    subPartId?: string | null
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const name = input.name.trim();
    if (!name) throw new DesignIdeationError("task-name-empty");
    const timestamp = new Date().toISOString();
    const task: Task = {
      id: this.newId("tsk"),
      name,
      current: false,
      currentPoint: "",
      result: "",
      evidence: "",
      done: false,
      createdAt: timestamp,
      updatedAt: timestamp,
    };
    target.tasks.push(task);
    return this.touch(part, target, "task");
  }

  async updateTask(
    partId: string,
    taskId: string,
    patch: TaskPatch,
    subPartId?: string | null
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const task = target.tasks.find((entry) => entry.id === taskId);
    if (!task) throw new DesignIdeationError("task-not-found");
    if (patch.name !== undefined) {
      const name = patch.name.trim();
      if (!name) throw new DesignIdeationError("task-name-empty");
      task.name = name;
    }
    if (patch.currentPoint !== undefined) task.currentPoint = patch.currentPoint;
    return this.touch(part, target, "task");
  }

  async deleteTask(
    partId: string,
    taskId: string,
    subPartId?: string | null
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const before = target.tasks.length;
    target.tasks = target.tasks.filter((task) => task.id !== taskId);
    if (target.tasks.length === before) {
      throw new DesignIdeationError("task-not-found");
    }
    return this.touch(part, target, "task");
  }

  async reorderTasks(
    partId: string,
    orderedIds: string[],
    subPartId?: string | null
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const existing = new Set(target.tasks.map((task) => task.id));
    const seen = new Set(orderedIds);
    if (
      orderedIds.length !== target.tasks.length ||
      seen.size !== orderedIds.length ||
      orderedIds.some((id) => !existing.has(id))
    ) {
      throw new DesignIdeationError("reorder-invalid");
    }
    const byId = new Map(target.tasks.map((task) => [task.id, task]));
    target.tasks = orderedIds.map((id) => byId.get(id)!);
    return this.touch(part, target, "task");
  }

  async setCurrentTask(
    partId: string,
    taskId: string,
    subPartId?: string | null
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const chosen = target.tasks.find((task) => task.id === taskId);
    if (!chosen) throw new DesignIdeationError("task-not-found");
    if (chosen.done) throw new DesignIdeationError("task-done-current");
    for (const task of part.tasks) task.current = false;
    for (const sub of part.subParts) {
      for (const task of sub.tasks) task.current = false;
    }
    chosen.current = true;
    return this.touch(part, target, "task");
  }

  async closeTask(
    partId: string,
    taskId: string,
    input: CloseTaskInput,
    subPartId?: string | null
  ): Promise<Part> {
    if (!VERDICTS.includes(input.verdict)) {
      throw new DesignIdeationError("verdict-invalid");
    }
    const result = input.result.trim();
    const evidence = input.evidence.trim();
    if (input.verdict === "pass" && (!result || !evidence)) {
      throw new DesignIdeationError("pass-requires-result-evidence");
    }
    const { part, target } = this.targetFor(partId, subPartId);
    const task = target.tasks.find((entry) => entry.id === taskId);
    if (!task) throw new DesignIdeationError("task-not-found");
    task.result = result;
    task.evidence = evidence;
    task.verdict = input.verdict;
    task.done = input.verdict === "pass";
    if (task.done) task.current = false;
    return this.touch(part, target, "task");
  }

  async reopenTask(
    partId: string,
    taskId: string,
    subPartId?: string | null
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const task = target.tasks.find((entry) => entry.id === taskId);
    if (!task) throw new DesignIdeationError("task-not-found");
    task.done = false;
    delete task.verdict;
    return this.touch(part, target, "task");
  }

  async addDecision(
    partId: string,
    input: NewDecisionInput,
    subPartId?: string | null
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const text = input.text.trim();
    if (!text) throw new DesignIdeationError("decision-text-empty");
    const timestamp = new Date().toISOString();
    target.decisions.push({
      id: this.newId("dec"),
      text,
      answer: input.answer ?? "",
      done: false,
      createdAt: timestamp,
      updatedAt: timestamp,
    });
    return this.touch(part, target, "decision");
  }

  async updateDecision(
    partId: string,
    decisionId: string,
    patch: DecisionPatch,
    subPartId?: string | null
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const decision = target.decisions.find((entry) => entry.id === decisionId);
    if (!decision) throw new DesignIdeationError("decision-not-found");
    if (patch.text !== undefined) {
      const text = patch.text.trim();
      if (!text) throw new DesignIdeationError("decision-text-empty");
      decision.text = text;
    }
    if (patch.answer !== undefined) decision.answer = patch.answer;
    if (patch.done !== undefined) decision.done = patch.done;
    return this.touch(part, target, "decision");
  }

  async deleteDecision(
    partId: string,
    decisionId: string,
    subPartId?: string | null
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const before = target.decisions.length;
    target.decisions = target.decisions.filter((entry) => entry.id !== decisionId);
    if (target.decisions.length === before) {
      throw new DesignIdeationError("decision-not-found");
    }
    return this.touch(part, target, "decision");
  }

  async addProblem(
    partId: string,
    input: NewProblemInput,
    subPartId?: string | null
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const text = input.text.trim();
    if (!text) throw new DesignIdeationError("problem-text-empty");
    const timestamp = new Date().toISOString();
    target.problems.push({
      id: this.newId("prb"),
      text,
      answer: input.answer ?? "",
      done: false,
      createdAt: timestamp,
      updatedAt: timestamp,
    });
    return this.touch(part, target, "problem");
  }

  async updateProblem(
    partId: string,
    problemId: string,
    patch: ProblemPatch,
    subPartId?: string | null
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const problem = target.problems.find((entry) => entry.id === problemId);
    if (!problem) throw new DesignIdeationError("problem-not-found");
    if (patch.text !== undefined) {
      const text = patch.text.trim();
      if (!text) throw new DesignIdeationError("problem-text-empty");
      problem.text = text;
    }
    if (patch.answer !== undefined) problem.answer = patch.answer;
    if (patch.done !== undefined) problem.done = patch.done;
    return this.touch(part, target, "problem");
  }

  async deleteProblem(
    partId: string,
    problemId: string,
    subPartId?: string | null
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const before = target.problems.length;
    target.problems = target.problems.filter((entry) => entry.id !== problemId);
    if (target.problems.length === before) {
      throw new DesignIdeationError("problem-not-found");
    }
    return this.touch(part, target, "problem");
  }

  async addLink(
    partId: string,
    input: NewLinkInput,
    subPartId?: string | null
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    if (!LINK_ROLES.includes(input.role)) {
      throw new DesignIdeationError("link-role-invalid");
    }
    const name = input.name.trim();
    if (!name) throw new DesignIdeationError("link-name-empty");
    const timestamp = new Date().toISOString();
    target.links.push({
      id: this.newId("lnk"),
      role: input.role,
      name,
      target: (input.target ?? "").trim(),
      createdAt: timestamp,
      updatedAt: timestamp,
    });
    return this.touch(part, target, "link");
  }

  async updateLink(
    partId: string,
    linkId: string,
    patch: LinkPatch,
    subPartId?: string | null
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const link = target.links.find((entry) => entry.id === linkId);
    if (!link) throw new DesignIdeationError("link-not-found");
    if (patch.role !== undefined) {
      if (!LINK_ROLES.includes(patch.role)) {
        throw new DesignIdeationError("link-role-invalid");
      }
      link.role = patch.role;
    }
    if (patch.name !== undefined) {
      const name = patch.name.trim();
      if (!name) throw new DesignIdeationError("link-name-empty");
      link.name = name;
    }
    if (patch.target !== undefined) link.target = patch.target.trim();
    return this.touch(part, target, "link");
  }

  async deleteLink(
    partId: string,
    linkId: string,
    subPartId?: string | null
  ): Promise<Part> {
    const { part, target } = this.targetFor(partId, subPartId);
    const before = target.links.length;
    target.links = target.links.filter((entry) => entry.id !== linkId);
    if (target.links.length === before) {
      throw new DesignIdeationError("link-not-found");
    }
    return this.touch(part, target, "link");
  }

  subscribe(listener: (event: DesignChangeEvent) => void): () => void {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  }

  newId(kind: IdKind): string {
    const prefix = ID_PREFIX[kind];
    let id = "";
    do {
      this.counter += 1;
      id = `${prefix}${String(this.counter).padStart(4, "0")}`;
    } while (this.hasId(id));
    return id;
  }

  private hasId(id: string): boolean {
    if (this.designs.some((design) =>
      design.id === id ||
      design.capabilities.some((capability) => capability.id === id) ||
      design.variants.some((variant) => variant.id === id)
    )) return true;
    const targetHas = (target: Part | SubPart): boolean =>
      target.items.some((item) => item.id === id) ||
      target.tasks.some((task) => task.id === id) ||
      target.decisions.some((decision) => decision.id === id) ||
      target.problems.some((problem) => problem.id === id) ||
      target.links.some((link) => link.id === id);
    return this.parts.some((part) =>
      part.id === id ||
      targetHas(part) ||
      part.subParts.some((sub) => sub.id === id || targetHas(sub))
    );
  }
}

export function createInMemoryDesignIdeationPort(
  options: InMemoryPortOptions = {}
): InMemoryDesignIdeationPort {
  return new InMemoryDesignIdeationPort(options);
}

/** Normalized comparison exported for callers that check names before saving. */
export function sameDesignName(a: string, b: string): boolean {
  return normalizedName(a) === normalizedName(b);
}
