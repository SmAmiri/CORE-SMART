import { useEffect, useMemo, useRef, useState } from "react";
import { localeTag, textDirection, translate, type Locale } from "../i18n";
import {
  partsOfDesign,
  sanitizeCells,
  withoutPartCells,
  withoutVariant,
  type CapabilityStatus,
  type Design,
  type DesignChangeEvent,
  type DesignIdeationPort,
  type DesignPatch,
  type DesignSummary,
  type ItemKind,
  type Part,
} from "./model";
import { clampView, isOpen } from "./gates";
import { createTauriDesignIdeationPort } from "./tauriPort";
import { TEXT_SAVE_DELAY_MS, errorMessage } from "./messages";
import { DESIGN_IDEATION_CSS } from "./styles";
import { DesignIdeationPage } from "./DesignIdeationPage";

export interface DesignIdeationScreenProps {
  projectName: string;
  projectId?: string;
  designId?: string;
  port?: DesignIdeationPort;
  onOpenPart?: (partId: string) => void;
  onDesignLoaded?: (designId: string) => void;
  onBack?: () => void;
  locale?: Locale;
}

type WriteResult<T> = { ok: true; value: T } | { ok: false };

function designSnapshotPatch(design: Design): DesignPatch {
  return {
    name: design.name,
    product: design.product,
    need: design.need,
    form: design.form,
    capabilities: design.capabilities.map((capability) => ({
      ...capability,
    })),
    variants: design.variants.map((variant) => ({ ...variant })),
    cells: design.cells.map((cell) => ({ ...cell })),
    notes: { ...design.notes },
    view: design.view,
    showAll: design.showAll,
  };
}

function derivedDesign(design: Design, parts: Part[]): Design {
  const designPartIds = partsOfDesign(parts, design.id).map((part) => part.id);
  return {
    ...design,
    partIds: designPartIds,
    cells: sanitizeCells(design, designPartIds),
  };
}

/**
 * Stateful container for the design ideation page. Every read and write goes
 * through DesignIdeationPort; local state is updated first for text fields
 * (saved after 500 ms) and kept on-screen when a save fails.
 */
export function DesignIdeationScreen({
  projectName,
  projectId,
  designId,
  port,
  onOpenPart,
  onDesignLoaded,
  onBack,
  locale = "fa",
}: DesignIdeationScreenProps) {
  const activeProjectId = projectId ?? "";
  const activePort = useMemo(
    () => port ?? createTauriDesignIdeationPort(activeProjectId),
    [port, activeProjectId]
  );
  const portRef = useRef<DesignIdeationPort>(activePort);
  portRef.current = activePort;
  const localeRef = useRef<Locale>(locale);
  localeRef.current = locale;

  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState(false);
  const [reloadKey, setReloadKey] = useState(0);
  const [error, setError] = useState<unknown>(null);

  const [designState, setDesignState] = useState<Design | null>(null);
  const [partsState, setPartsState] = useState<Part[]>([]);
  const [designsState, setDesignsState] = useState<DesignSummary[]>([]);
  const [viewState, setViewState] = useState(0);
  const [selectedPartId, setSelectedPartId] = useState<string | null>(null);

  const designRef = useRef<Design | null>(null);
  const partsRef = useRef<Part[]>([]);
  const designsRef = useRef<DesignSummary[]>([]);
  const viewRef = useRef(0);

  const saveTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const partTimers = useRef(new Map<string, ReturnType<typeof setTimeout>>());
  const designSeq = useRef(0);
  const designSavedSeq = useRef(0);
  const partSeq = useRef(new Map<string, number>());
  const partSavedSeq = useRef(new Map<string, number>());
  const partBlocked = useRef(new Set<string>());
  const writeChain = useRef<Promise<void>>(Promise.resolve());
  const writingCount = useRef(0);
  const onDesignLoadedRef = useRef(onDesignLoaded);
  onDesignLoadedRef.current = onDesignLoaded;

  function setDesignBoth(next: Design | null): void {
    designRef.current = next;
    setDesignState(next);
  }

  function setPartsBoth(next: Part[]): void {
    partsRef.current = next;
    setPartsState(next);
  }

  function setDesignsBoth(next: DesignSummary[]): void {
    designsRef.current = next;
    setDesignsState(next);
  }

  function setViewBoth(next: number): void {
    viewRef.current = next;
    setViewState(next);
  }

  function enqueueWrite<T>(
    task: () => Promise<T>
  ): Promise<WriteResult<T>> {
    writingCount.current += 1;
    const run = writeChain.current.then(async (): Promise<WriteResult<T>> => {
      try {
        const value = await task();
        setError(null);
        return { ok: true, value };
      } catch (err) {
        setError(err);
        return { ok: false };
      } finally {
        writingCount.current -= 1;
      }
    });
    writeChain.current = run.then(
      () => undefined,
      () => undefined
    );
    return run;
  }

  function flushDesignSnapshot(): void {
    const current = designRef.current;
    if (!current) return;
    const seq = designSeq.current;
    const currentId = current.id;
    const patch = designSnapshotPatch(current);
    void enqueueWrite(() =>
      portRef.current.updateDesign(currentId, patch)
    ).then((result) => {
      if (result.ok && seq > designSavedSeq.current) {
        designSavedSeq.current = seq;
      }
    });
  }

  function scheduleDesignFlush(): void {
    if (saveTimer.current !== null) clearTimeout(saveTimer.current);
    saveTimer.current = setTimeout(() => {
      saveTimer.current = null;
      flushDesignSnapshot();
    }, TEXT_SAVE_DELAY_MS);
  }

  function flushDesignNow(): void {
    if (saveTimer.current !== null) {
      clearTimeout(saveTimer.current);
      saveTimer.current = null;
    }
    flushDesignSnapshot();
  }

  function cancelPartTimer(partId: string): void {
    const timer = partTimers.current.get(partId);
    if (timer !== undefined) {
      clearTimeout(timer);
      partTimers.current.delete(partId);
    }
  }

  function flushPart(partId: string): void {
    const current = partsRef.current.find((part) => part.id === partId);
    if (!current) return;
    const seq = partSeq.current.get(partId) ?? 0;
    const patch = { name: current.name, role: current.role };
    void enqueueWrite(() =>
      portRef.current.updatePart(partId, patch)
    ).then((result) => {
      if (result.ok) {
        const previous = partSavedSeq.current.get(partId) ?? 0;
        if (seq > previous) partSavedSeq.current.set(partId, seq);
      }
    });
  }

  function schedulePartFlush(partId: string): void {
    cancelPartTimer(partId);
    partTimers.current.set(
      partId,
      setTimeout(() => {
        partTimers.current.delete(partId);
        flushPart(partId);
      }, TEXT_SAVE_DELAY_MS)
    );
  }

  function flushAllPending(): void {
    if (saveTimer.current !== null) flushDesignNow();
    for (const partId of [...partTimers.current.keys()]) {
      cancelPartTimer(partId);
      flushPart(partId);
    }
  }

  function hasDirtyLocal(): boolean {
    if (designSeq.current !== designSavedSeq.current) return true;
    if (partBlocked.current.size > 0) return true;
    for (const [partId, seq] of partSeq.current) {
      if (seq !== (partSavedSeq.current.get(partId) ?? 0)) return true;
    }
    return false;
  }

  function applyDesign(
    updater: (current: Design) => Design,
    save: "debounced" | "immediate" | "none"
  ): Design | null {
    const current = designRef.current;
    if (!current) return null;
    let next = updater(current);
    const designParts = partsOfDesign(partsRef.current, next.id);
    const designPartIds = designParts.map((part) => part.id);
    next = {
      ...next,
      partIds: designPartIds,
      cells: sanitizeCells(next, designPartIds),
    };
    const clamped = clampView(
      viewRef.current,
      next,
      designParts,
      next.showAll
    );
    if (clamped !== viewRef.current) {
      next = { ...next, view: clamped };
      setViewBoth(clamped);
    } else {
      next = { ...next, view: viewRef.current };
    }
    setDesignBoth(next);
    if (save !== "none") {
      designSeq.current += 1;
      if (save === "immediate") flushDesignNow();
      else scheduleDesignFlush();
    }
    return next;
  }

  function syncDesignPartIds(): void {
    const current = designRef.current;
    if (!current) return;
    setDesignBoth(derivedDesign(current, partsRef.current));
  }

  function replacePartLocal(
    partId: string,
    updater: (part: Part) => Part
  ): Part | null {
    const current = partsRef.current.find((part) => part.id === partId);
    if (!current) return null;
    const nextPart = updater(current);
    setPartsBoth(
      partsRef.current.map((part) => (part.id === partId ? nextPart : part))
    );
    return nextPart;
  }

  // Initial load, one-time legacy migration and explicit retry.
  useEffect(() => {
    let active = true;
    if (saveTimer.current !== null) {
      clearTimeout(saveTimer.current);
      saveTimer.current = null;
    }
    for (const timer of partTimers.current.values()) clearTimeout(timer);
    partTimers.current.clear();
    designSeq.current = 0;
    designSavedSeq.current = 0;
    partSeq.current.clear();
    partSavedSeq.current.clear();
    partBlocked.current.clear();
    setError(null);
    setLoading(true);
    setLoadError(false);

    void (async () => {
      try {
        await activePort.migrate(activeProjectId);
        let targetId = designId;
        if (!targetId) {
          const summaries = await activePort.listDesigns(activeProjectId);
          if (summaries.length === 0) {
            const created = await activePort.createDesign(activeProjectId, {
              name: translate(localeRef.current, "di-new-plan-name"),
            });
            targetId = created.id;
          } else {
            targetId = summaries[0].id;
          }
        }
        const loaded = await activePort.getDesign(targetId);
        const [allParts, allDesigns] = await Promise.all([
          activePort.listParts(loaded.projectId),
          activePort.listDesigns(loaded.projectId),
        ]);
        if (!active) return;
        const ownParts = partsOfDesign(allParts, loaded.id);
        const clampedView = clampView(
          loaded.view,
          loaded,
          ownParts,
          loaded.showAll
        );
        const ready = {
          ...derivedDesign(loaded, allParts),
          view: clampedView,
        };
        setDesignBoth(ready);
        setPartsBoth(allParts);
        setDesignsBoth(allDesigns);
        setViewBoth(clampedView);
        setSelectedPartId(ownParts[0]?.id ?? null);
        setLoading(false);
        onDesignLoadedRef.current?.(ready.id);
      } catch {
        if (!active) return;
        setLoadError(true);
        setLoading(false);
      }
    })();

    return () => {
      active = false;
    };
  }, [activePort, activeProjectId, designId, reloadKey]);

  // Refresh on external changes, never clobbering unsaved or failed local data.
  useEffect(() => {
    const unsubscribe = activePort.subscribe((event: DesignChangeEvent) => {
      const current = designRef.current;
      if (!current || event.projectId !== current.projectId) return;
      if (writingCount.current > 0) return;
      if (hasDirtyLocal()) return;
      const currentId = current.id;
      void (async () => {
        try {
          const fresh = await activePort.getDesign(currentId);
          const [freshParts, freshDesigns] = await Promise.all([
            activePort.listParts(fresh.projectId),
            activePort.listDesigns(fresh.projectId),
          ]);
          if (writingCount.current > 0 || hasDirtyLocal()) return;
          const ownParts = partsOfDesign(freshParts, fresh.id);
          const clampedView = clampView(
            fresh.view,
            fresh,
            ownParts,
            fresh.showAll
          );
          const next = {
            ...derivedDesign(fresh, freshParts),
            view: clampedView,
          };
          setDesignBoth(next);
          setPartsBoth(freshParts);
          setDesignsBoth(freshDesigns);
          setViewBoth(clampedView);
          setSelectedPartId((previous) =>
            previous && ownParts.some((part) => part.id === previous)
              ? previous
              : ownParts[0]?.id ?? null
          );
        } catch (err) {
          setError(err);
        }
      })();
    });
    return unsubscribe;
  }, [activePort]);

  // Flush pending text saves when leaving the page.
  useEffect(() => {
    return () => {
      flushAllPending();
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  function handleGoStage(stage: number): void {
    const current = designRef.current;
    if (!current) return;
    const designParts = partsOfDesign(partsRef.current, current.id);
    if (!isOpen(stage, current, designParts, current.showAll)) return;
    if (stage === viewRef.current) return;
    const next = {
      ...current,
      view: stage,
      partIds: designParts.map((part) => part.id),
    };
    setDesignBoth(next);
    setViewBoth(stage);
    designSeq.current += 1;
    flushDesignNow();
  }

  function handleSelectPart(partId: string): void {
    if (
      partsOfDesign(partsRef.current, designRef.current?.id ?? "").some(
        (part) => part.id === partId
      )
    ) {
      setSelectedPartId(partId);
    }
  }

  function handleToggleShowAll(showAll: boolean): void {
    const current = designRef.current;
    if (!current) return;
    const designParts = partsOfDesign(partsRef.current, current.id);
    const nextView = clampView(
      viewRef.current,
      current,
      designParts,
      showAll
    );
    const next = {
      ...current,
      showAll,
      view: nextView,
      partIds: designParts.map((part) => part.id),
    };
    setDesignBoth(next);
    if (nextView !== viewRef.current) setViewBoth(nextView);
    designSeq.current += 1;
    flushDesignNow();
  }

  function handleDesignField(
    field: "name" | "product" | "need" | "form",
    value: string
  ): void {
    applyDesign((current) => ({ ...current, [field]: value }), "debounced");
  }

  function handleNote(stage: number, value: string): void {
    applyDesign(
      (current) => ({
        ...current,
        notes: { ...current.notes, [String(stage)]: value },
      }),
      "debounced"
    );
  }

  function handleCapabilityStatus(
    id: string,
    status: CapabilityStatus
  ): void {
    applyDesign(
      (current) => ({
        ...current,
        capabilities: current.capabilities.map((capability) =>
          capability.id === id ? { ...capability, status } : capability
        ),
      }),
      "immediate"
    );
  }

  function handleAddCapability(text: string): void {
    const trimmed = text.trim();
    if (!trimmed) return;
    const id = activePort.newId("cap");
    applyDesign(
      (current) => ({
        ...current,
        capabilities: [
          ...current.capabilities,
          { id, text: trimmed, status: "required" },
        ],
      }),
      "immediate"
    );
  }

  function handleRemoveCapability(id: string): void {
    applyDesign(
      (current) => ({
        ...current,
        capabilities: current.capabilities.filter(
          (capability) => capability.id !== id
        ),
      }),
      "immediate"
    );
  }

  function handleVariantField(
    id: string,
    field: "name" | "description",
    value: string
  ): void {
    applyDesign(
      (current) => ({
        ...current,
        variants: current.variants.map((variant) =>
          variant.id === id ? { ...variant, [field]: value } : variant
        ),
      }),
      "debounced"
    );
  }

  function handleAddVariant(variant?: {
    name: string;
    description: string;
  }): void {
    const id = activePort.newId("var");
    applyDesign(
      (current) => ({
        ...current,
        variants: [
          ...current.variants,
          {
            id,
            name:
              variant?.name ??
              translate(localeRef.current, "di-new-variant-default"),
            description: variant?.description ?? "",
          },
        ],
      }),
      "immediate"
    );
  }

  function handleDeleteVariant(id: string): void {
    applyDesign((current) => withoutVariant(current, id), "immediate");
  }

  function handlePartField(
    id: string,
    field: "name" | "role",
    value: string
  ): void {
    const currentPart = partsRef.current.find((part) => part.id === id);
    if (!currentPart) return;
    // Shared part name/role is read-only on this page (decision 5).
    if (currentPart.usedByDesignIds.length > 1) return;
    replacePartLocal(id, (part) => ({ ...part, [field]: value }));
    const nextSeq = (partSeq.current.get(id) ?? 0) + 1;
    partSeq.current.set(id, nextSeq);
    schedulePartFlush(id);
  }

  async function handleAddPart(input: {
    name: string;
    role?: string;
  }): Promise<boolean> {
    const name = input.name.trim();
    const current = designRef.current;
    if (!name || !current) return false;
    const result = await enqueueWrite(() =>
      portRef.current.createPart(current.id, {
        name,
        role: input.role ?? "",
      })
    );
    if (!result.ok) return false;
    setPartsBoth([...partsRef.current, result.value]);
    syncDesignPartIds();
    setSelectedPartId(result.value.id);
    return true;
  }

  function handleAttachPart(partId: string): void {
    const current = designRef.current;
    if (!current) return;
    void (async () => {
      const result = await enqueueWrite(() =>
        portRef.current.attachPart(current.id, partId)
      );
      if (!result.ok) return;
      const attached = result.value;
      setPartsBoth(
        partsRef.current.map((part) =>
          part.id === attached.id ? attached : part
        )
      );
      syncDesignPartIds();
      setSelectedPartId(attached.id);
    })();
  }

  function handleDetachPart(partId: string): void {
    const current = designRef.current;
    if (!current) return;
    void (async () => {
      const result = await enqueueWrite(() =>
        portRef.current.detachPart(current.id, partId)
      );
      if (!result.ok) return;
      const detached = result.value;
      cancelPartTimer(partId);
      partSeq.current.delete(partId);
      partSavedSeq.current.delete(partId);
      partBlocked.current.delete(partId);
      setPartsBoth(
        partsRef.current.map((part) =>
          part.id === detached.id ? detached : part
        )
      );
      setSelectedPartId((previous) =>
        previous === partId ? null : previous
      );
      applyDesign(
        (design) => withoutPartCells(design, partId),
        "immediate"
      );
    })();
  }

  function handleDeletePart(partId: string): void {
    const current = designRef.current;
    if (!current) return;
    void (async () => {
      const result = await enqueueWrite(() =>
        portRef.current.deletePart(partId)
      );
      if (!result.ok) return;
      cancelPartTimer(partId);
      partSeq.current.delete(partId);
      partSavedSeq.current.delete(partId);
      partBlocked.current.delete(partId);
      setPartsBoth(partsRef.current.filter((part) => part.id !== partId));
      setSelectedPartId((previous) =>
        previous === partId ? null : previous
      );
      applyDesign(
        (design) => withoutPartCells(design, partId),
        "immediate"
      );
    })();
  }

  function handleItemDone(
    partId: string,
    itemId: string,
    done: boolean
  ): void {
    replacePartLocal(partId, (part) => ({
      ...part,
      items: part.items.map((item) =>
        item.id === itemId ? { ...item, done } : item
      ),
    }));
    partBlocked.current.add(partId);
    void enqueueWrite(() =>
      portRef.current.updateItem(partId, itemId, { done })
    ).then((result) => {
      if (result.ok) partBlocked.current.delete(partId);
    });
  }

  async function handleAddItem(
    partId: string,
    input: { name: string; kind: ItemKind }
  ): Promise<boolean> {
    const name = input.name.trim();
    if (!name) return false;
    const result = await enqueueWrite(() =>
      portRef.current.addItem(partId, {
        name,
        description: "",
        kind: input.kind,
      })
    );
    if (!result.ok) return false;
    const local = partsRef.current.find((part) => part.id === partId);
    if (local) {
      const existing = new Set(local.items.map((item) => item.id));
      const added = result.value.items.filter((item) => !existing.has(item.id));
      if (added.length > 0) {
        replacePartLocal(partId, (part) => ({
          ...part,
          items: [...part.items, ...added.map((item) => ({ ...item }))],
        }));
      }
    }
    return true;
  }

  function handleCell(
    partId: string,
    variantId: string,
    text: string
  ): void {
    applyDesign((current) => {
      const index = current.cells.findIndex(
        (cell) => cell.partId === partId && cell.variantId === variantId
      );
      const cells =
        index >= 0
          ? current.cells.map((cell, cellIndex) =>
              cellIndex === index ? { ...cell, text } : cell
            )
          : [...current.cells, { partId, variantId, text }];
      return { ...current, cells };
    }, "debounced");
  }

  function handleBack(): void {
    flushAllPending();
    onBack?.();
  }

  if (loading) {
    return (
      <section
        className="design-ideation"
        dir={textDirection(locale)}
        lang={localeTag(locale)}
      >
        <style>{DESIGN_IDEATION_CSS}</style>
        <header className="di-header">
          <h1>
            {translate(locale, "di-title")}
            <small>
              {translate(locale, "di-project", { name: projectName || "—" })}
            </small>
          </h1>
        </header>
        <div className="di-wrap">
          <p className="di-g">{translate(locale, "di-loading")}</p>
        </div>
      </section>
    );
  }

  if (loadError || !designState) {
    return (
      <section
        className="design-ideation"
        dir={textDirection(locale)}
        lang={localeTag(locale)}
      >
        <style>{DESIGN_IDEATION_CSS}</style>
        <header className="di-header">
          <h1>
            {translate(locale, "di-title")}
            <small>
              {translate(locale, "di-project", { name: projectName || "—" })}
            </small>
          </h1>
        </header>
        <div className="di-wrap">
          <div role="alert" className="di-error" style={{ margin: 0 }}>
            <span>{translate(locale, "di-load-error")}</span>
            <button
              type="button"
              className="di-btn di-btn-sm"
              onClick={() => setReloadKey((value) => value + 1)}
            >
              {translate(locale, "di-retry")}
            </button>
          </div>
        </div>
      </section>
    );
  }

  return (
    <DesignIdeationPage
      projectName={projectName}
      design={designState}
      parts={partsState}
      designs={designsState}
      view={viewState}
      selectedPartId={selectedPartId}
      error={error === null ? null : errorMessage(error, locale)}
      onDismissError={() => setError(null)}
      onGoStage={handleGoStage}
      onSelectPart={handleSelectPart}
      onToggleShowAll={handleToggleShowAll}
      onDesignField={handleDesignField}
      onNote={handleNote}
      onCapabilityStatus={handleCapabilityStatus}
      onAddCapability={handleAddCapability}
      onRemoveCapability={handleRemoveCapability}
      onVariantField={handleVariantField}
      onAddVariant={handleAddVariant}
      onDeleteVariant={handleDeleteVariant}
      onPartField={handlePartField}
      onAddPart={handleAddPart}
      onAttachPart={handleAttachPart}
      onDetachPart={handleDetachPart}
      onDeletePart={handleDeletePart}
      onItemDone={handleItemDone}
      onAddItem={handleAddItem}
      onCell={handleCell}
      onOpenPart={
        onOpenPart
          ? (partId) => {
              flushAllPending();
              onOpenPart(partId);
            }
          : undefined
      }
      onBack={onBack ? handleBack : undefined}
      locale={locale}
    />
  );
}
