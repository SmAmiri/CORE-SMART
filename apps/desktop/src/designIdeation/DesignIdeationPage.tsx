import { useEffect, useRef, useState } from "react";
import {
  CAPABILITY_STATUS_LABEL,
  ITEM_KIND_LABEL,
  cellText,
  isSharedPart,
  itemKindLabel,
  openItemCount,
  partDesignNames,
  partsOfDesign,
  sharedWithNames,
  type CapabilityStatus,
  type Design,
  type DesignSummary,
  type ItemKind,
  type Part,
} from "./model";
import {
  STAGE_COUNT,
  STAGE_NAMES,
  isOpen,
  lockMessageFor,
  nextTask,
  reached,
} from "./gates";
import {
  CAPABILITIES_POINT,
  CORE_POINT,
  FORM_POINT,
  STAGE_WIDTH,
  treeEdge,
  treeLayout,
} from "./layout";
import { SUGGESTIONS } from "./suggestions";
import { buildInstruction, buildReport } from "./report";
import { COPY_ERROR_MESSAGE } from "./messages";
import { DESIGN_IDEATION_CSS } from "./styles";

const CAPABILITY_STATUSES: CapabilityStatus[] = [
  "required",
  "optional",
  "later",
];

const ITEM_KINDS: ItemKind[] = ["task", "decision", "question"];

const STAGE_GUIDES = [
  "محصول نهایی چیزی است که در پایان تحویل می‌شود. یک جمله بنویس یا یکی از پیشنهادها را بزن.",
  "این طرح چه کارهایی باید بتواند بکند؟ برای هر کدام بگو لازم است، اختیاری است یا برای بعد.",
  "اول شکل کلی را توصیف کن، بعد اندازه‌ها و شکل‌های مختلف همین طرح را به‌صورت نسخه بساز.",
  "طرح از چه بخش‌هایی ساخته می‌شود؟ هر بخش اینجا فقط یک کارت است و کار اصلی‌اش در صفحهٔ جدا انجام می‌شود.",
  "برای هر بخش بنویس چه کاری باید انجام شود، چه تصمیمی گرفته‌ای و چه سؤالی باز است. فرق بخش‌ها بین نسخه‌ها را در ماتریس پایین صفحه بنویس.",
] as const;

type ModalKind = "report" | "build" | "md";

type ConfirmState =
  | { kind: "variant"; id: string; name: string }
  | { kind: "part"; id: string; name: string; shared: boolean };

export interface DesignIdeationPageProps {
  projectName: string;
  design: Design;
  /** Every part of the project; the design's own parts derive from it. */
  parts: Part[];
  designs: DesignSummary[];
  view: number;
  selectedPartId: string | null;
  error: string | null;
  onDismissError?: () => void;
  onGoStage: (stage: number) => void;
  onSelectPart: (partId: string) => void;
  onToggleShowAll: (showAll: boolean) => void;
  onDesignField: (
    field: "name" | "product" | "need" | "form",
    value: string
  ) => void;
  onNote: (stage: number, value: string) => void;
  onCapabilityStatus: (id: string, status: CapabilityStatus) => void;
  onAddCapability: (text: string) => void;
  onRemoveCapability: (id: string) => void;
  onVariantField: (
    id: string,
    field: "name" | "description",
    value: string
  ) => void;
  onAddVariant: (variant?: { name: string; description: string }) => void;
  onDeleteVariant: (id: string) => void;
  onPartField: (id: string, field: "name" | "role", value: string) => void;
  onAddPart: (input: { name: string; role?: string }) => Promise<boolean> | boolean;
  onAttachPart: (partId: string) => void;
  onDetachPart: (partId: string) => void;
  onDeletePart: (partId: string) => void;
  onItemDone: (partId: string, itemId: string, done: boolean) => void;
  onAddItem: (
    partId: string,
    input: { name: string; kind: ItemKind }
  ) => Promise<boolean> | boolean;
  onCell: (partId: string, variantId: string, text: string) => void;
  onOpenPart?: (partId: string) => void;
  onBack?: () => void;
}

/**
 * Presentational design ideation page. It owns only transient UI (modal,
 * confirmation, drafts, lock warning); all data comes through props so it can
 * be rendered statically in tests with a chosen state.
 */
export function DesignIdeationPage(props: DesignIdeationPageProps) {
  const {
    projectName,
    design,
    parts,
    designs,
    view,
    selectedPartId,
    error,
    onDismissError,
    onGoStage,
    onSelectPart,
    onToggleShowAll,
    onDesignField,
    onNote,
    onCapabilityStatus,
    onAddCapability,
    onRemoveCapability,
    onVariantField,
    onAddVariant,
    onDeleteVariant,
    onPartField,
    onAddPart,
    onAttachPart,
    onDetachPart,
    onDeletePart,
    onItemDone,
    onAddItem,
    onCell,
    onOpenPart,
    onBack,
  } = props;

  const designParts = partsOfDesign(parts, design.id);
  const selectedPart =
    designParts.find((part) => part.id === selectedPartId) ??
    designParts[0] ??
    null;

  const [warning, setWarning] = useState("");
  const [modalKind, setModalKind] = useState<ModalKind | null>(null);
  const [copied, setCopied] = useState(false);
  const [copyError, setCopyError] = useState<string | null>(null);
  const [confirm, setConfirm] = useState<ConfirmState | null>(null);
  const [newCapability, setNewCapability] = useState("");
  const [newPart, setNewPart] = useState("");
  const [attachPartId, setAttachPartId] = useState("");
  const [newItem, setNewItem] = useState("");
  const [newItemKind, setNewItemKind] = useState<ItemKind>("task");
  const outputRef = useRef<HTMLTextAreaElement>(null);

  // A lock warning belongs to that interaction only; any real change clears it.
  useEffect(() => {
    setWarning("");
  }, [view, design]);

  useEffect(() => {
    if (!modalKind && !confirm) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      setModalKind(null);
      setConfirm(null);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [modalKind, confirm]);

  const reachedStage = reached(design, designParts, design.showAll);
  const next = nextTask(design, designParts, design.showAll);
  const reportText = buildReport(design, designParts, designs);
  const modalText =
    modalKind === "build"
      ? buildInstruction(design, designParts, designs)
      : reportText;
  const modalTitle =
    modalKind === "build"
      ? "دستور ساخت برای مدل کدنویس"
      : modalKind === "md"
        ? "متن Markdown"
        : "گزارش طرح";

  const attachCandidates = parts.filter(
    (part) =>
      part.projectId === design.projectId &&
      !part.usedByDesignIds.includes(design.id) &&
      part.usedByDesignIds.length > 0
  );
  const selectedAttachCandidate = attachCandidates.find(
    (part) => part.id === attachPartId
  );

  function goStage(stage: number): void {
    if (stage < 0 || stage >= STAGE_COUNT) return;
    if (isOpen(stage, design, designParts, design.showAll)) {
      setWarning("");
      onGoStage(stage);
    } else {
      setWarning(lockMessageFor(stage));
    }
  }

  function openModal(kind: ModalKind): void {
    setModalKind(kind);
    setCopied(false);
    setCopyError(null);
  }

  function fallbackCopy(text: string): boolean {
    const area = outputRef.current;
    if (!area) return false;
    try {
      area.focus();
      area.select();
      area.setSelectionRange(0, text.length);
      return document.execCommand("copy");
    } catch {
      return false;
    }
  }

  async function copyOutput(): Promise<void> {
    let ok = false;
    try {
      if (
        typeof navigator !== "undefined" &&
        navigator.clipboard &&
        typeof navigator.clipboard.writeText === "function"
      ) {
        await navigator.clipboard.writeText(modalText);
        ok = true;
      } else {
        ok = fallbackCopy(modalText);
      }
    } catch {
      ok = fallbackCopy(modalText);
    }
    if (ok) {
      setCopied(true);
      setCopyError(null);
    } else {
      setCopyError(COPY_ERROR_MESSAGE);
    }
  }

  function appendSuggestion(
    field: "product" | "need" | "form",
    suggestion: string
  ): void {
    const current = design[field];
    const value = current.trim() ? `${current.trim()} ${suggestion}` : suggestion;
    onDesignField(field, value);
  }

  async function submitNewPart(): Promise<void> {
    const name = newPart.trim();
    if (!name) return;
    const ok = await onAddPart({ name });
    if (ok) setNewPart("");
  }

  async function submitNewItem(partId: string): Promise<void> {
    const name = newItem.trim();
    if (!name) return;
    const ok = await onAddItem(partId, { name, kind: newItemKind });
    if (ok) setNewItem("");
  }

  function confirmDelete(): void {
    if (!confirm) return;
    if (confirm.kind === "variant") onDeleteVariant(confirm.id);
    else if (confirm.shared) onDetachPart(confirm.id);
    else onDeletePart(confirm.id);
    setConfirm(null);
  }

  const layout = treeLayout(designParts.length);
  const partNodeStage = view === 4 ? 4 : 3;
  const sharedPart = selectedPart ? isSharedPart(selectedPart) : false;
  const sharedNames = selectedPart
    ? sharedWithNames(selectedPart, design.id, designs)
    : [];
  const openParts = designParts.filter((part) => openItemCount(part) > 0);

  return (
    <section className="design-ideation" dir="rtl" lang="fa">
      <style>{DESIGN_IDEATION_CSS}</style>
      {/* TODO(base): move the step bar, next-work bar, note box and output modal to the shared section 7 components once they exist. */}
      <header className="di-header">
        <h1>
          ایده‌پردازی طرح
          <small>پروژه: {projectName || "—"}</small>
        </h1>
        <label className="di-all">
          <input
            type="checkbox"
            checked={design.showAll}
            onChange={(event) => onToggleShowAll(event.target.checked)}
          />
          نمایش همه‌چیز
        </label>
        {reachedStage >= 5 ? (
          <>
            <button
              type="button"
              className="di-btn"
              data-output="report"
              onClick={() => openModal("report")}
            >
              گزارش
            </button>
            <button
              type="button"
              className="di-btn"
              data-output="build"
              onClick={() => openModal("build")}
            >
              دستور ساخت
            </button>
            <button
              type="button"
              className="di-btn"
              data-output="md"
              onClick={() => openModal("md")}
            >
              متن Markdown
            </button>
          </>
        ) : null}
        {onBack ? (
          <button
            type="button"
            className="di-btn di-btn-sm"
            onClick={onBack}
          >
            بازگشت به خانه
          </button>
        ) : null}
      </header>

      {error ? (
        <div role="alert" className="di-error" data-error="save">
          <span>{error}</span>
          {onDismissError ? (
            <button
              type="button"
              className="di-btn di-btn-sm"
              onClick={onDismissError}
            >
              بستن
            </button>
          ) : null}
        </div>
      ) : null}

      <div className="di-steps" id="steps">
        {STAGE_NAMES.map((name, index) => {
          const open = isOpen(index, design, designParts, design.showAll);
          return (
            <button
              key={name}
              type="button"
              data-stage={index + 1}
              className={`di-step${index === view ? " di-step-cur" : ""}${
                open ? "" : " di-step-lock"
              }`}
              aria-current={index === view ? "step" : undefined}
              onClick={() => goStage(index)}
            >
              {index + 1}. {name}
              {open ? "" : " 🔒"}
            </button>
          );
        })}
      </div>

      <div className="di-next" id="next">
        <span>
          {warning ? `${warning} ` : ""}
          {next.message}
        </span>
        {reachedStage > view ? (
          <button
            type="button"
            className="di-btn di-btn-pri"
            onClick={() => goStage(reachedStage)}
          >
            برو به مرحلهٔ «{STAGE_NAMES[reachedStage]}»
          </button>
        ) : null}
      </div>

      <div className="di-wrap">
        <main className="di-main">
          <aside className="di-card di-panel" id="panel">
            {view === 0 ? (
              <>
                <h3>۱. محصول نهایی</h3>
                <p className="di-g">{STAGE_GUIDES[0]}</p>
                <label className="di-field">
                  نام طرح
                  <input
                    data-field="name"
                    aria-label="نام طرح"
                    value={design.name}
                    onChange={(event) =>
                      onDesignField("name", event.target.value)
                    }
                  />
                </label>
                <textarea
                  data-field="product"
                  aria-label="محصول نهایی"
                  placeholder="محصول نهایی…"
                  value={design.product}
                  onChange={(event) =>
                    onDesignField("product", event.target.value)
                  }
                />
                <div className="di-chips">
                  {SUGGESTIONS.product.map((suggestion) => (
                    <button
                      key={suggestion}
                      type="button"
                      className="di-chip"
                      onClick={() => appendSuggestion("product", suggestion)}
                    >
                      {suggestion}
                    </button>
                  ))}
                </div>
                <h3>نیازی که برطرف می‌کند</h3>
                <textarea
                  data-field="need"
                  aria-label="نیازی که برطرف می‌کند"
                  placeholder="چه نیازی را برطرف می‌کند؟"
                  value={design.need}
                  onChange={(event) =>
                    onDesignField("need", event.target.value)
                  }
                />
                <div className="di-chips">
                  {SUGGESTIONS.need.map((suggestion) => (
                    <button
                      key={suggestion}
                      type="button"
                      className="di-chip"
                      onClick={() => appendSuggestion("need", suggestion)}
                    >
                      {suggestion}
                    </button>
                  ))}
                </div>
              </>
            ) : null}

            {view === 1 ? (
              <>
                <h3>۲. توانایی‌ها</h3>
                <p className="di-g">{STAGE_GUIDES[1]}</p>
                {design.capabilities.length === 0 ? (
                  <p className="di-g">هنوز توانایی‌ای ثبت نشده.</p>
                ) : (
                  design.capabilities.map((capability) => (
                    <div key={capability.id} className="di-cap-row">
                      <span>{capability.text}</span>
                      <div className="di-chips">
                        {CAPABILITY_STATUSES.map((status) => (
                          <button
                            key={status}
                            type="button"
                            className={`di-chip${
                              capability.status === status
                                ? " di-chip-fill"
                                : ""
                            }`}
                            onClick={() =>
                              onCapabilityStatus(capability.id, status)
                            }
                          >
                            {CAPABILITY_STATUS_LABEL[status]}
                          </button>
                        ))}
                        <button
                          type="button"
                          className="di-chip"
                          onClick={() => onRemoveCapability(capability.id)}
                        >
                          حذف
                        </button>
                      </div>
                    </div>
                  ))
                )}
                <input
                  id="nc"
                  data-add="capability"
                  aria-label="توانایی جدید"
                  placeholder="توانایی جدید و Enter"
                  value={newCapability}
                  onChange={(event) => setNewCapability(event.target.value)}
                  onKeyDown={(event) => {
                    if (event.key !== "Enter") return;
                    event.preventDefault();
                    const text = newCapability.trim();
                    if (!text) return;
                    onAddCapability(text);
                    setNewCapability("");
                  }}
                />
                <button
                  type="button"
                  className="di-btn di-btn-pri di-btn-sm"
                  onClick={() => {
                    const text = newCapability.trim();
                    if (!text) return;
                    onAddCapability(text);
                    setNewCapability("");
                  }}
                >
                  افزودن
                </button>
                <p className="di-g" style={{ marginTop: 8 }}>
                  پیشنهادها:
                </p>
                <div className="di-chips">
                  {SUGGESTIONS.capabilities
                    .filter(
                      (text) =>
                        !design.capabilities.some(
                          (capability) => capability.text === text
                        )
                    )
                    .map((text) => (
                      <button
                        key={text}
                        type="button"
                        className="di-chip"
                        onClick={() => onAddCapability(text)}
                      >
                        {text}
                      </button>
                    ))}
                </div>
              </>
            ) : null}

            {view === 2 ? (
              <>
                <h3>۳. شکل و نسخه‌ها</h3>
                <p className="di-g">{STAGE_GUIDES[2]}</p>
                <textarea
                  data-field="form"
                  aria-label="شکل و فرم کلی"
                  placeholder="شکل و فرم کلی…"
                  value={design.form}
                  onChange={(event) =>
                    onDesignField("form", event.target.value)
                  }
                />
                <div className="di-chips">
                  {SUGGESTIONS.form.map((suggestion) => (
                    <button
                      key={suggestion}
                      type="button"
                      className="di-chip"
                      onClick={() => appendSuggestion("form", suggestion)}
                    >
                      {suggestion}
                    </button>
                  ))}
                </div>
                <h3>نسخه‌ها</h3>
                {design.variants.length === 0 ? (
                  <p className="di-g">هنوز نسخه‌ای ساخته نشده.</p>
                ) : (
                  design.variants.map((variant) => (
                    <div key={variant.id} className="di-var">
                      <input
                        data-variant={variant.id}
                        data-variant-field="name"
                        aria-label="نام نسخه"
                        value={variant.name}
                        onChange={(event) =>
                          onVariantField(
                            variant.id,
                            "name",
                            event.target.value
                          )
                        }
                      />
                      <input
                        data-variant={variant.id}
                        data-variant-field="description"
                        aria-label="ابعاد و شکل"
                        value={variant.description}
                        onChange={(event) =>
                          onVariantField(
                            variant.id,
                            "description",
                            event.target.value
                          )
                        }
                      />
                      <button
                        type="button"
                        className="di-btn di-btn-sm"
                        onClick={() =>
                          setConfirm({
                            kind: "variant",
                            id: variant.id,
                            name: variant.name,
                          })
                        }
                      >
                        حذف
                      </button>
                    </div>
                  ))
                )}
                <button
                  type="button"
                  className="di-btn di-btn-sm"
                  onClick={() =>
                    onAddVariant({ name: "نسخهٔ جدید", description: "" })
                  }
                >
                  + نسخهٔ خالی
                </button>
                <p className="di-g" style={{ marginTop: 8 }}>
                  پیشنهادها:
                </p>
                <div className="di-chips">
                  {SUGGESTIONS.variants
                    .filter(
                      (suggestion) =>
                        !design.variants.some(
                          (variant) => variant.name === suggestion.name
                        )
                    )
                    .map((suggestion) => (
                      <button
                        key={suggestion.name}
                        type="button"
                        className="di-chip"
                        onClick={() => onAddVariant({ ...suggestion })}
                      >
                        {suggestion.name}
                      </button>
                    ))}
                </div>
              </>
            ) : null}

            {view === 3 ? (
              <>
                <h3>۴. بخش‌ها</h3>
                <p className="di-g">{STAGE_GUIDES[3]}</p>
                {designParts.length === 0 ? (
                  <p className="di-g">هنوز بخشی ثبت نشده است.</p>
                ) : (
                  <div className="di-chips">
                    {designParts.map((part) => (
                      <button
                        key={part.id}
                        type="button"
                        className={`di-chip${
                          selectedPart && selectedPart.id === part.id
                            ? " di-chip-fill"
                            : ""
                        }`}
                        onClick={() => onSelectPart(part.id)}
                      >
                        {part.name}
                      </button>
                    ))}
                  </div>
                )}

                {selectedPart ? (
                  <>
                    <h3>ویرایش بخش</h3>
                    <input
                      data-part="name"
                      aria-label="نام بخش"
                      value={selectedPart.name}
                      readOnly={sharedPart}
                      aria-readonly={sharedPart ? "true" : undefined}
                      onChange={(event) => {
                        if (sharedPart) return;
                        onPartField(
                          selectedPart.id,
                          "name",
                          event.target.value
                        );
                      }}
                    />
                    <input
                      data-part="role"
                      aria-label="نقش این بخش"
                      placeholder="نقش این بخش"
                      value={selectedPart.role}
                      readOnly={sharedPart}
                      aria-readonly={sharedPart ? "true" : undefined}
                      onChange={(event) => {
                        if (sharedPart) return;
                        onPartField(
                          selectedPart.id,
                          "role",
                          event.target.value
                        );
                      }}
                    />
                    {sharedPart ? (
                      <p className="di-shared-note">
                        این بخش با طرح{" "}
                        {sharedNames
                          .map((name) => `«${name}»`)
                          .join("، ")}{" "}
                        مشترک است؛ نام و نقش اینجا فقط‌خواندنی است و ویرایش
                        اصلی فقط در صفحهٔ بخش انجام می‌شود.
                      </p>
                    ) : null}
                    {onOpenPart ? (
                      <p>
                        <button
                          type="button"
                          className="di-btn di-btn-sm"
                          onClick={() => onOpenPart(selectedPart.id)}
                        >
                          باز کردن صفحهٔ بخش
                        </button>
                      </p>
                    ) : null}
                    <button
                      type="button"
                      className="di-btn di-btn-sm"
                      onClick={() =>
                        setConfirm({
                          kind: "part",
                          id: selectedPart.id,
                          name: selectedPart.name,
                          shared: sharedPart,
                        })
                      }
                    >
                      حذف بخش
                    </button>
                  </>
                ) : null}

                <h3>بخش جدید</h3>
                <input
                  id="np"
                  data-add="part"
                  aria-label="نام بخش جدید"
                  placeholder="نام بخش و Enter"
                  value={newPart}
                  onChange={(event) => setNewPart(event.target.value)}
                  onKeyDown={(event) => {
                    if (event.key !== "Enter") return;
                    event.preventDefault();
                    void submitNewPart();
                  }}
                />
                <button
                  type="button"
                  className="di-btn di-btn-pri di-btn-sm"
                  onClick={() => void submitNewPart()}
                >
                  افزودن
                </button>
                <p className="di-g" style={{ marginTop: 8 }}>
                  پیشنهادها:
                </p>
                <div className="di-chips">
                  {SUGGESTIONS.parts
                    .filter(
                      (suggestion) =>
                        !designParts.some(
                          (part) => part.name === suggestion.name
                        )
                    )
                    .map((suggestion) => (
                      <button
                        key={suggestion.name}
                        type="button"
                        className="di-chip"
                        onClick={() =>
                          void onAddPart({
                            name: suggestion.name,
                            role: suggestion.role,
                          })
                        }
                      >
                        {suggestion.name}
                      </button>
                    ))}
                </div>

                <h3>بخش مشترک از طرح دیگر</h3>
                {attachCandidates.length === 0 ? (
                  <p className="di-g">
                    بخش دیگری از طرح‌های این پروژه برای افزودن نیست.
                  </p>
                ) : (
                  <div className="di-actions">
                    <select
                      aria-label="بخش مشترک از پروژه"
                      data-attach-select="true"
                      value={selectedAttachCandidate ? attachPartId : ""}
                      onChange={(event) =>
                        setAttachPartId(event.target.value)
                      }
                    >
                      <option value="">انتخاب بخش از طرح‌های دیگر…</option>
                      {attachCandidates.map((part) => (
                        <option key={part.id} value={part.id}>
                          {part.name} —{" "}
                          {partDesignNames(part, designs).join("، ")}
                        </option>
                      ))}
                    </select>
                    <button
                      type="button"
                      className="di-btn di-btn-sm"
                      disabled={!selectedAttachCandidate}
                      onClick={() => {
                        if (!selectedAttachCandidate) return;
                        onAttachPart(selectedAttachCandidate.id);
                        setAttachPartId("");
                      }}
                    >
                      افزودن به این طرح
                    </button>
                  </div>
                )}
              </>
            ) : null}

            {view === 4 ? (
              <>
                <h3>۵. کارها و ماتریس</h3>
                <p className="di-g">{STAGE_GUIDES[4]}</p>
                {designParts.length === 0 ? (
                  <p className="di-g">هنوز بخشی ثبت نشده است.</p>
                ) : (
                  <div className="di-chips">
                    {designParts.map((part) => (
                      <button
                        key={part.id}
                        type="button"
                        className={`di-chip${
                          selectedPart && selectedPart.id === part.id
                            ? " di-chip-fill"
                            : ""
                        }`}
                        onClick={() => onSelectPart(part.id)}
                      >
                        {part.name} ({openItemCount(part)})
                      </button>
                    ))}
                  </div>
                )}

                {selectedPart ? (
                  <>
                    <h3>{selectedPart.name}</h3>
                    {selectedPart.items.length === 0 ? (
                      <p className="di-g">هنوز موردی نیست.</p>
                    ) : (
                      selectedPart.items.map((item) => (
                        <label key={item.id} className="di-chk">
                          {/* TODO(manager): absent kind shows «بدون نوع» and absent done means open until the exact rule is confirmed. */}
                          <input
                            type="checkbox"
                            checked={item.done === true}
                            onChange={(event) =>
                              onItemDone(
                                selectedPart.id,
                                item.id,
                                event.target.checked
                              )
                            }
                          />
                          <span className="di-chip">
                            {itemKindLabel(item.kind)}
                          </span>
                          <span>{item.name}</span>
                        </label>
                      ))
                    )}
                    <label className="di-field">
                      نوع مورد
                      <select
                        aria-label="نوع مورد"
                        value={newItemKind}
                        onChange={(event) =>
                          setNewItemKind(event.target.value as ItemKind)
                        }
                      >
                        {ITEM_KINDS.map((kind) => (
                          <option key={kind} value={kind}>
                            {ITEM_KIND_LABEL[kind]}
                          </option>
                        ))}
                      </select>
                    </label>
                    <input
                      id="it"
                      data-add="item"
                      aria-label="مورد جدید"
                      placeholder="مورد جدید و Enter"
                      value={newItem}
                      onChange={(event) => setNewItem(event.target.value)}
                      onKeyDown={(event) => {
                        if (event.key !== "Enter") return;
                        event.preventDefault();
                        void submitNewItem(selectedPart.id);
                      }}
                    />
                    <button
                      type="button"
                      className="di-btn di-btn-sm"
                      onClick={() => void submitNewItem(selectedPart.id)}
                    >
                      افزودن
                    </button>
                    <p className="di-g">پیشنهادها:</p>
                    <div className="di-chips">
                      {SUGGESTIONS.items.map((suggestion) => (
                        <button
                          key={suggestion.kind}
                          type="button"
                          className="di-chip"
                          title={suggestion.text}
                          onClick={() =>
                            void onAddItem(selectedPart.id, {
                              name: suggestion.text,
                              kind: suggestion.kind,
                            })
                          }
                        >
                          {suggestion.label}
                        </button>
                      ))}
                    </div>
                    <p>
                      {onOpenPart ? (
                        <button
                          type="button"
                          className="di-btn di-btn-pri"
                          onClick={() => onOpenPart(selectedPart.id)}
                        >
                          باز کردن صفحهٔ بخش
                        </button>
                      ) : (
                        <button
                          type="button"
                          className="di-btn di-btn-pri"
                          disabled
                          title="به‌زودی"
                          aria-describedby="di-part-soon"
                        >
                          باز کردن صفحهٔ بخش
                        </button>
                      )}
                    </p>
                    {!onOpenPart ? (
                      <p id="di-part-soon" className="di-g di-soon">
                        به‌زودی
                      </p>
                    ) : null}
                  </>
                ) : null}
              </>
            ) : null}

            {view === 5 ? (
              <>
                <h3>۶. خروجی</h3>
                <p className="di-g">
                  {openParts.length > 0
                    ? "این بخش‌ها هنوز مورد باز دارند:"
                    : "همهٔ موردها بسته است."}
                </p>
                {openParts.map((part) => (
                  <p key={part.id} className="di-open-line">
                    • {part.name}: {openItemCount(part)} مورد باز
                  </p>
                ))}
                <p className="di-actions">
                  <button
                    type="button"
                    className="di-btn di-btn-pri"
                    onClick={() => openModal("report")}
                  >
                    گزارش
                  </button>
                  <button
                    type="button"
                    className="di-btn"
                    onClick={() => openModal("build")}
                  >
                    دستور ساخت
                  </button>
                  <button
                    type="button"
                    className="di-btn"
                    onClick={() => openModal("md")}
                  >
                    متن Markdown
                  </button>
                </p>
              </>
            ) : null}

            <h3>نظر تو</h3>
            <textarea
              data-note={view}
              aria-label={`نظر تو برای مرحلهٔ ${STAGE_NAMES[view]}`}
              placeholder="هر چیزی که پیشنهادها نگفتند اینجا بنویس (اختیاری)."
              value={design.notes[String(view)] ?? ""}
              onChange={(event) => onNote(view, event.target.value)}
            />
          </aside>

          <section className="di-card di-canvas-card di-scroll">
            <div
              className="di-stage"
              id="stage"
              style={{ width: STAGE_WIDTH, height: layout.height }}
            >
              <svg
                width={STAGE_WIDTH}
                height={layout.height}
                viewBox={`0 0 ${STAGE_WIDTH} ${layout.height}`}
                aria-hidden="true"
              >
                <path
                  d={treeEdge(CORE_POINT, CAPABILITIES_POINT)}
                  fill="none"
                  stroke="#8fb3c9"
                  strokeWidth="3"
                />
                <path
                  d={treeEdge(CORE_POINT, FORM_POINT)}
                  fill="none"
                  stroke="#8fb3c9"
                  strokeWidth="3"
                />
                {layout.parts.map((point, index) => (
                  <path
                    key={designParts[index]?.id ?? index}
                    d={treeEdge(CORE_POINT, point)}
                    fill="none"
                    stroke="#a9cc58"
                    strokeWidth="3"
                  />
                ))}
              </svg>

              <button
                type="button"
                className={`di-node di-info${
                  view === 1 ? " di-sel" : ""
                }`}
                style={{
                  left: CAPABILITIES_POINT.left,
                  top: CAPABILITIES_POINT.top,
                }}
                data-node="capabilities"
                onClick={() => goStage(1)}
              >
                نیاز و توانایی‌ها
                <small>{design.capabilities.length} توانایی</small>
              </button>

              <button
                type="button"
                className={`di-node di-info${view === 2 ? " di-sel" : ""}`}
                style={{ left: FORM_POINT.left, top: FORM_POINT.top }}
                data-node="form"
                onClick={() => goStage(2)}
              >
                شکل و فرم
                <small>{design.variants.length} نسخه</small>
              </button>

              {designParts.map((part, index) => {
                const point = layout.parts[index];
                if (!point) return null;
                return (
                  <button
                    key={part.id}
                    type="button"
                    className={`di-node${isSharedPart(part) ? " di-sh" : ""}${
                      (view === 3 || view === 4) &&
                      selectedPart &&
                      selectedPart.id === part.id
                        ? " di-sel"
                        : ""
                    }`}
                    style={{ left: point.left, top: point.top }}
                    data-node="part"
                    data-part-node={part.id}
                    onClick={() => {
                      if (!isOpen(partNodeStage, design, designParts, design.showAll)) {
                        setWarning(lockMessageFor(partNodeStage));
                        return;
                      }
                      setWarning("");
                      onSelectPart(part.id);
                      onGoStage(partNodeStage);
                    }}
                  >
                    {part.name}
                    <small>
                      {isSharedPart(part) ? "مشترک · " : ""}
                      {openItemCount(part)} مورد باز
                    </small>
                  </button>
                );
              })}

              <button
                type="button"
                className={`di-node di-core${view === 0 ? " di-sel" : ""}`}
                style={{ left: CORE_POINT.left, top: CORE_POINT.top }}
                data-node="core"
                onClick={() => goStage(0)}
              >
                <b>{design.name || "—"}</b>
                <small>محصول نهایی</small>
              </button>
            </div>
          </section>
        </main>

        {reachedStage >= 4 && designParts.length > 0 ? (
          <div className="di-card" id="mxcard">
            <h3 style={{ marginTop: 0 }}>ماتریس بخش × نسخه</h3>
            <p className="di-g">
              هر خانه می‌گوید آن بخش در آن نسخه چه فرقی دارد. خانهٔ خالی یعنی
              «مثل بقیه».
            </p>
            <div className="di-scroll" id="mx">
              <table className="di-table">
                <thead>
                  <tr>
                    <th>بخش</th>
                    {design.variants.map((variant) => (
                      <th key={variant.id}>{variant.name}</th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {designParts.map((part) => (
                    <tr key={part.id}>
                      <th>{part.name}</th>
                      {design.variants.map((variant) => (
                        <td key={variant.id}>
                          <input
                            data-cell={`${part.id}|${variant.id}`}
                            aria-label={`${part.name} در ${variant.name}`}
                            value={cellText(
                              design.cells,
                              part.id,
                              variant.id
                            )}
                            onChange={(event) =>
                              onCell(
                                part.id,
                                variant.id,
                                event.target.value
                              )
                            }
                          />
                        </td>
                      ))}
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        ) : null}
      </div>

      {modalKind ? (
        <div className="di-over">
          <div
            className="di-box"
            role="dialog"
            aria-modal="true"
            aria-labelledby="di-modal-title"
          >
            <h3 id="di-modal-title" style={{ marginTop: 0 }}>
              {modalTitle}
            </h3>
            <textarea
              ref={outputRef}
              className="di-output"
              readOnly
              dir="auto"
              value={modalText}
              aria-label={modalTitle}
            />
            {copyError ? (
              <p role="alert" className="di-copy-error">
                {copyError}
              </p>
            ) : null}
            <div className="di-actions">
              <button
                type="button"
                className="di-btn di-btn-pri"
                onClick={() => void copyOutput()}
              >
                {copied ? "کپی شد" : "کپی"}
              </button>
              <button
                type="button"
                className="di-btn"
                onClick={() => setModalKind(null)}
              >
                بستن
              </button>
            </div>
          </div>
        </div>
      ) : null}

      {confirm ? (
        <div className="di-over">
          <div
            className="di-box di-confirm"
            role="alertdialog"
            aria-modal="true"
            aria-labelledby="di-confirm-title"
          >
            <h3 id="di-confirm-title" style={{ marginTop: 0 }}>
              {confirm.kind === "variant" ? "حذف نسخه" : "حذف بخش"}
            </h3>
            <p>
              {confirm.kind === "variant"
                ? `نسخهٔ «${confirm.name}» و ستون و خانه‌های ماتریس آن حذف می‌شود.`
                : confirm.shared
                  ? `بخش مشترک «${confirm.name}» فقط از این طرح برداشته می‌شود و در طرح‌های دیگر می‌ماند؛ موردهایش هم حذف نمی‌شوند.`
                  : `بخش اختصاصی «${confirm.name}» و موردهایش حذف می‌شوند و خانه‌های ماتریس آن هم پاک می‌شود.`}
            </p>
            <div className="di-actions">
              <button
                type="button"
                className="di-btn di-btn-danger"
                onClick={confirmDelete}
              >
                حذف
              </button>
              <button
                type="button"
                className="di-btn"
                onClick={() => setConfirm(null)}
              >
                انصراف
              </button>
            </div>
          </div>
        </div>
      ) : null}
    </section>
  );
}
