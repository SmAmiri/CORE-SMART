/**
 * Data model of the design ideation page, aligned with CONTRACT.proposed.md
 * section 4.3 (Design, Capability, Variant, VariantCell, Part, Item).
 *
 * The page never touches a file or database directly: every read and write
 * goes through the typed DesignIdeationPort below.
 */

export type StepIndex = 0 | 1 | 2 | 3 | 4 | 5;

export type CapabilityStatus = "required" | "optional" | "later";
export type ItemKind = "task" | "decision" | "question";
export type DesignStatus = "ideation" | "active" | "archived";
export type PartStatus = "empty" | "working" | "done";

export const CAPABILITY_STATUS_LABEL: Record<CapabilityStatus, string> = {
  required: "لازم",
  optional: "اختیاری",
  later: "بعداً",
};

export const ITEM_KIND_LABEL: Record<ItemKind, string> = {
  task: "کار",
  decision: "تصمیم",
  question: "سؤال",
};

export const NO_KIND_LABEL = "بدون نوع";

export interface Capability {
  id: string;
  text: string;
  status: CapabilityStatus;
}

export interface Variant {
  id: string;
  name: string;
  /** اندازه یا شکل این نسخه. */
  description: string;
}

export interface VariantCell {
  partId: string;
  variantId: string;
  text: string;
}

export interface Item {
  id: string;
  name: string;
  description: string;
  /** اختیاری: نبودش یعنی «بدون نوع» (TODO(manager): تأیید رفتار نمایشی). */
  kind?: ItemKind;
  /** اختیاری: نبودش یعنی «باز» (TODO(manager): تأیید رفتار نمایشی). */
  done?: boolean;
}

export interface Part {
  id: string;
  projectId: string;
  name: string;
  role: string;
  /** تنها منبع عضویت بخش در طرح‌ها (قرارداد D4). */
  usedByDesignIds: string[];
  items: Item[];
  status: PartStatus;
  subPartIds: string[];
  createdAt?: string;
  updatedAt?: string;
}

export interface Design {
  id: string;
  projectId: string;
  name: string;
  product: string;
  need: string;
  form: string;
  description: string;
  status?: DesignStatus;
  originIdeaId: string | null;
  capabilities: Capability[];
  variants: Variant[];
  /** نمای مشتق و فقط‌خواندنی؛ منبع عضویت Part.usedByDesignIds است. */
  partIds: string[];
  cells: VariantCell[];
  /** کادر «نظر تو» برای هر شش مرحله (کلید ۰ تا ۵). */
  notes: Record<string, string>;
  view: number;
  showAll: boolean;
  createdAt?: string;
  updatedAt?: string;
}

export interface DesignSummary {
  id: string;
  name: string;
}

export type DesignPatch = Partial<
  Pick<
    Design,
    | "name"
    | "product"
    | "need"
    | "form"
    | "description"
    | "capabilities"
    | "variants"
    | "cells"
    | "notes"
    | "view"
    | "showAll"
  >
>;

export interface NewDesignInput {
  name: string;
  product?: string;
  need?: string;
  form?: string;
  description?: string;
  status?: DesignStatus;
  originIdeaId?: string | null;
}

export interface MigrationMapping {
  projectId: string;
  plans: Record<string, string>;
  sections: Record<string, string>;
}

export interface MigrationReport {
  migrated: boolean;
  backupDir: string | null;
  mapping: MigrationMapping;
  warnings: string[];
}

export interface NewPartInput {
  name: string;
  role?: string;
}

export type PartPatch = Partial<Pick<Part, "name" | "role">>;

export interface NewItemInput {
  name: string;
  description?: string;
  kind?: ItemKind;
  done?: boolean;
}

export type ItemPatch = Partial<Pick<Item, "name" | "description" | "kind" | "done">>;

export type IdKind = "dsn" | "cap" | "var" | "prt" | "itm";

export interface DesignChangeEvent {
  projectId: string;
  designId?: string;
  partId?: string;
  kind: "design" | "part" | "item" | "designs";
}

/** Persian error shown when a port write fails; never drops local data. */
export class DesignIdeationError extends Error {
  code: string;

  constructor(code: string) {
    super(code);
    this.name = "DesignIdeationError";
    this.code = code;
  }
}

/**
 * The one gateway between this page and application storage.
 *
 * TODO(base): the real Tauri/Rust adapter implementing this interface is
 * owned by the base executor (CONTRACT.proposed.md sections 4.3, 5.2, 8.1).
 * The in-memory adapter in this folder exists only for tests and development.
 */
export interface DesignIdeationPort {
  /**
   * Run the idempotent legacy outline migration for this project. Called
   * once when the design ideation page loads, never by the home screen.
   */
  migrate(projectId: string): Promise<MigrationReport>;
  /** Read one design by id, with its derived `partIds` and hidden fields intact. */
  getDesign(designId: string): Promise<Design>;
  /** TODO(base): atomically validate and save the editable fields of one design. */
  updateDesign(designId: string, patch: DesignPatch): Promise<Design>;
  /** List the designs of one project (for shared-part labels and name checks). */
  listDesigns(projectId: string): Promise<DesignSummary[]>;
  /** Create one design in a project with a real Rust-issued prefixed ULID. */
  createDesign(projectId: string, input: NewDesignInput): Promise<Design>;
  /** Delete a design and remove only its id from every part's membership. */
  deleteDesign(designId: string): Promise<void>;
  /** TODO(base): list all parts of one project; membership lives in `usedByDesignIds`. */
  listParts(projectId: string): Promise<Part[]>;
  /** TODO(base): create a dedicated part owned by this design and return the stored record. */
  createPart(designId: string, input: NewPartInput): Promise<Part>;
  /** TODO(base): update a dedicated part's name/role, preserving all items and links. */
  updatePart(partId: string, patch: PartPatch): Promise<Part>;
  /** TODO(base): live-attach an existing project part to a design (`usedByDesignIds`). */
  attachPart(designId: string, partId: string): Promise<Part>;
  /** TODO(base): remove only this design's reference and its matrix cells; keep the part. */
  detachPart(designId: string, partId: string): Promise<Part>;
  /** TODO(base): delete a dedicated part and its matrix cells after explicit confirmation; reject shared parts (use detachPart). */
  deletePart(partId: string): Promise<void>;
  /** TODO(base): add an item to a part; omitted kind/done stay undefined and mean kind-less/open. */
  addItem(partId: string, input: NewItemInput): Promise<Part>;
  /** TODO(base): update an item while preserving every untouched field, including hidden ones. */
  updateItem(partId: string, itemId: string, patch: ItemPatch): Promise<Part>;
  /** TODO(base): delete one item from a part. */
  deleteItem(partId: string, itemId: string): Promise<void>;
  /** TODO(base): subscribe to change events from storage; return an unsubscribe function. */
  subscribe(listener: (event: DesignChangeEvent) => void): () => void;
  /** TODO(base): generate a prefixed ULID (`cap_`, `var_`, `prt_`, `itm_`). */
  newId(kind: IdKind): string;
}

export function capabilityStatusLabel(status: CapabilityStatus | string): string {
  return CAPABILITY_STATUS_LABEL[status as CapabilityStatus] ?? String(status);
}

export function itemKindLabel(kind: ItemKind | undefined | null): string {
  return kind ? ITEM_KIND_LABEL[kind] ?? String(kind) : NO_KIND_LABEL;
}

export function isItemOpen(item: Item): boolean {
  // TODO(manager): absent `done` counts as open (contract item 4 of section 4.3).
  return item.done !== true;
}

export function openItemCount(part: Part): number {
  return part.items.filter(isItemOpen).length;
}

export function isSharedPart(part: Part): boolean {
  return part.usedByDesignIds.length > 1;
}

/** Names of the OTHER designs using this part, in reference order. */
export function sharedWithNames(
  part: Part,
  currentDesignId: string,
  designs: DesignSummary[]
): string[] {
  if (part.usedByDesignIds.length <= 1) return [];
  const byId = new Map(designs.map((design) => [design.id, design.name]));
  return part.usedByDesignIds
    .filter((id) => id !== currentDesignId)
    .map((id) => byId.get(id) ?? id);
}

/** Names of the designs using this part, including the current one. */
export function partDesignNames(part: Part, designs: DesignSummary[]): string[] {
  const byId = new Map(designs.map((design) => [design.id, design.name]));
  return part.usedByDesignIds.map((id) => byId.get(id) ?? id);
}

export function partsOfDesign(parts: Part[], designId: string): Part[] {
  return parts.filter((part) => part.usedByDesignIds.includes(designId));
}

export function cellText(
  cells: VariantCell[],
  partId: string,
  variantId: string
): string {
  return (
    cells.find((cell) => cell.partId === partId && cell.variantId === variantId)
      ?.text ?? ""
  );
}

/** U4: removing a variant removes both the variant and every cell of it. */
export function withoutVariant(design: Design, variantId: string): Design {
  return {
    ...design,
    variants: design.variants.filter((variant) => variant.id !== variantId),
    cells: design.cells.filter((cell) => cell.variantId !== variantId),
  };
}

/** U4: detaching/deleting a part removes every matrix cell of that part. */
export function withoutPartCells(design: Design, partId: string): Design {
  return {
    ...design,
    cells: design.cells.filter((cell) => cell.partId !== partId),
  };
}

/** Only cells whose part and variant both still belong to the design. */
export function sanitizeCells(
  design: Pick<Design, "variants" | "cells">,
  partIds: string[]
): VariantCell[] {
  const variants = new Set(design.variants.map((variant) => variant.id));
  const parts = new Set(partIds);
  return design.cells.filter(
    (cell) => variants.has(cell.variantId) && parts.has(cell.partId)
  );
}

/** Case-insensitive, trimmed name comparison used for duplicate design names. */
export function normalizedName(name: string): string {
  return name.trim().toLocaleLowerCase();
}

export function isDesignNameTaken(
  designs: DesignSummary[],
  name: string,
  exceptId?: string
): boolean {
  const target = normalizedName(name);
  if (!target) return false;
  return designs.some(
    (design) => design.id !== exceptId && normalizedName(design.name) === target
  );
}
