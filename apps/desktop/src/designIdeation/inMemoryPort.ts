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
  type Design,
  type DesignChangeEvent,
  type DesignIdeationPort,
  type DesignPatch,
  type DesignSummary,
  type IdKind,
  type Item,
  type ItemKind,
  type ItemPatch,
  type MigrationReport,
  type NewDesignInput,
  type NewItemInput,
  type NewPartInput,
  type Part,
  type PartPatch,
  type Variant,
  type VariantCell,
} from "./model";

const ITEM_KINDS: ItemKind[] = ["task", "decision", "question"];

const ID_PREFIX: Record<IdKind, string> = {
  dsn: "dsn_",
  cap: "cap_",
  var: "var_",
  prt: "prt_",
  itm: "itm_",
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

function clonePart(part: Part): Part {
  return {
    ...part,
    usedByDesignIds: [...part.usedByDesignIds],
    items: part.items.map((item) => ({ ...item })),
    subPartIds: [...(part.subPartIds ?? [])],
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

  async addItem(partId: string, input: NewItemInput): Promise<Part> {
    const part = this.requirePart(partId);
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
    part.items.push(item);
    if (part.status === "empty") part.status = "working";
    part.updatedAt = new Date().toISOString();
    this.emit({
      projectId: part.projectId,
      designId: part.usedByDesignIds[0],
      partId: part.id,
      kind: "item",
    });
    return clonePart(part);
  }

  async updateItem(
    partId: string,
    itemId: string,
    patch: ItemPatch
  ): Promise<Part> {
    const part = this.requirePart(partId);
    const item = part.items.find((entry) => entry.id === itemId);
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
    part.updatedAt = new Date().toISOString();
    this.emit({
      projectId: part.projectId,
      designId: part.usedByDesignIds[0],
      partId: part.id,
      kind: "item",
    });
    return clonePart(part);
  }

  async deleteItem(partId: string, itemId: string): Promise<void> {
    const part = this.requirePart(partId);
    part.items = part.items.filter((item) => item.id !== itemId);
    part.updatedAt = new Date().toISOString();
    this.emit({
      projectId: part.projectId,
      designId: part.usedByDesignIds[0],
      partId: part.id,
      kind: "item",
    });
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
    } while (
      this.designs.some((design) => design.id === id) ||
      this.parts.some(
        (part) =>
          part.id === id ||
          part.items.some((item) => item.id === id)
      ) ||
      this.designs.some(
        (design) =>
          design.capabilities.some((capability) => capability.id === id) ||
          design.variants.some((variant) => variant.id === id)
      )
    );
    return id;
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
