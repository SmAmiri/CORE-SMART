import { useEffect, useMemo, useRef, useState } from "react";
import { localeTag, textDirection, translate, type Locale } from "../i18n";
import {
  type CloseTaskInput,
  type DecisionPatch,
  type DesignChangeEvent,
  type DesignIdeationPort,
  type DesignSummary,
  type ItemPatch,
  type NewDecisionInput,
  type NewItemInput,
  type NewLinkInput,
  type NewProblemInput,
  type NewSubPartInput,
  type NewTaskInput,
  type Part,
  type PartStatus,
  type ProblemPatch,
  type SubPart,
  type SubPartPatch,
  type TaskPatch,
} from "../designIdeation/model";
import { createTauriDesignIdeationPort } from "../designIdeation/tauriPort";
import { TEXT_SAVE_DELAY_MS, errorMessage } from "../designIdeation/messages";
import { SectionPage } from "./SectionPage";
import { SECTION_PAGE_CSS } from "./styles";

type WriteResult<T> = { ok: true; value: T } | { ok: false };
type Target = Part | SubPart;

export interface SectionScreenProps {
  projectId: string;
  projectName: string;
  partId: string;
  designId?: string;
  port?: DesignIdeationPort;
  onSelectPart?: (partId: string) => void;
  onOpenIdeation?: (designId: string) => void;
  onHome?: () => void;
  locale?: Locale;
}

/**
 * Stateful container for the section page. Reads and writes go through the
 * typed DesignIdeationPort; text edits are optimistic and debounced, while
 * structural changes flush pending text first and use the stored result.
 */
export function SectionScreen({
  projectId,
  projectName,
  partId,
  designId,
  port,
  onSelectPart,
  onOpenIdeation,
  onHome,
  locale = "fa",
}: SectionScreenProps) {
  const activePort = useMemo(
    () => port ?? createTauriDesignIdeationPort(projectId),
    [port, projectId]
  );
  const portRef = useRef<DesignIdeationPort>(activePort);
  portRef.current = activePort;

  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState(false);
  const [reloadKey, setReloadKey] = useState(0);
  const [error, setError] = useState<unknown>(null);
  const [partsState, setPartsState] = useState<Part[]>([]);
  const [designsState, setDesignsState] = useState<DesignSummary[]>([]);
  const [activePartId, setActivePartId] = useState(partId);
  const [selectedDesignId, setSelectedDesignId] = useState<string | null>(
    designId ?? null
  );

  const partsRef = useRef<Part[]>([]);
  const designsRef = useRef<DesignSummary[]>([]);
  const selectedDesignRef = useRef<string | null>(designId ?? null);
  selectedDesignRef.current = selectedDesignId;
  const preferredDesignRef = useRef<string | undefined>(designId);
  preferredDesignRef.current = designId;
  const activePartIdRef = useRef(partId);
  activePartIdRef.current = activePartId;

  const writeChain = useRef<Promise<void>>(Promise.resolve());
  const writingCount = useRef(0);
  const pending = useRef(
    new Map<
      string,
      { timer: ReturnType<typeof setTimeout>; run: () => Promise<unknown> }
    >()
  );

  function setPartsBoth(next: Part[]): void {
    partsRef.current = next;
    setPartsState(next);
  }

  function setDesignsBoth(next: DesignSummary[]): void {
    designsRef.current = next;
    setDesignsState(next);
  }

  function applyPart(updated: Part): void {
    const exists = partsRef.current.some((part) => part.id === updated.id);
    setPartsBoth(
      exists
        ? partsRef.current.map((part) =>
            part.id === updated.id ? updated : part
          )
        : [...partsRef.current, updated]
    );
  }

  function updateLocalPart(partIdToUpdate: string, updater: (part: Part) => Part): void {
    setPartsBoth(
      partsRef.current.map((part) =>
        part.id === partIdToUpdate ? updater(part) : part
      )
    );
  }

  function updateLocalTarget(
    partIdToUpdate: string,
    subPartId: string | null,
    updater: (target: Target) => Target
  ): void {
    updateLocalPart(partIdToUpdate, (part) => {
      if (!subPartId) return updater(part) as Part;
      return {
        ...part,
        subParts: part.subParts.map((sub) =>
          sub.id === subPartId ? (updater(sub) as SubPart) : sub
        ),
      };
    });
  }

  function readTarget(partIdToRead: string, subPartId: string | null): Target | undefined {
    const part = partsRef.current.find((entry) => entry.id === partIdToRead);
    if (!part) return undefined;
    if (!subPartId) return part;
    return part.subParts.find((sub) => sub.id === subPartId);
  }

  function enqueueWrite<T>(task: () => Promise<T>): Promise<WriteResult<T>> {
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

  function scheduleText(key: string, run: () => Promise<unknown>): void {
    const existing = pending.current.get(key);
    if (existing) clearTimeout(existing.timer);
    const timer = setTimeout(() => {
      const entry = pending.current.get(key);
      if (!entry) return;
      pending.current.delete(key);
      void entry.run();
    }, TEXT_SAVE_DELAY_MS);
    pending.current.set(key, { timer, run });
  }

  async function flushPending(): Promise<void> {
    if (pending.current.size === 0) return;
    const entries = [...pending.current.values()];
    pending.current.clear();
    for (const entry of entries) clearTimeout(entry.timer);
    await Promise.all(entries.map((entry) => entry.run()));
  }

  async function structural<T>(task: () => Promise<T>): Promise<WriteResult<T>> {
    await flushPending();
    return enqueueWrite(task);
  }

  // Load the project's parts and designs; migration is idempotent.
  useEffect(() => {
    let active = true;
    setLoading(true);
    setLoadError(false);
    setError(null);
    void (async () => {
      try {
        await activePort.migrate(projectId);
        const [allParts, allDesigns] = await Promise.all([
          activePort.listParts(projectId),
          activePort.listDesigns(projectId),
        ]);
        if (!active) return;
        setPartsBoth(allParts);
        setDesignsBoth(allDesigns);
        const target =
          allParts.find((part) => part.id === activePartIdRef.current) ??
          allParts.find((part) => part.id === partId);
        const preferred =
          selectedDesignRef.current ?? preferredDesignRef.current ?? null;
        const nextDesign =
          preferred && target?.usedByDesignIds.includes(preferred)
            ? preferred
            : target?.usedByDesignIds[0] ?? null;
        if (nextDesign) setSelectedDesignId(nextDesign);
        setLoading(false);
      } catch {
        if (!active) return;
        setLoadError(true);
        setLoading(false);
      }
    })();
    return () => {
      active = false;
    };
  }, [activePort, projectId, reloadKey]);

  useEffect(() => {
    setActivePartId(partId);
  }, [partId]);

  useEffect(() => {
    if (partsState.length === 0) return;
    const part = partsState.find((entry) => entry.id === activePartId);
    if (!part) return;
    setSelectedDesignId((previous) => {
      if (previous && part.usedByDesignIds.includes(previous)) return previous;
      if (designId && part.usedByDesignIds.includes(designId)) return designId;
      return part.usedByDesignIds[0] ?? null;
    });
  }, [activePartId, partsState, designId]);

  // Refresh on external changes without clobbering pending local edits.
  useEffect(() => {
    return activePort.subscribe((event: DesignChangeEvent) => {
      if (event.projectId !== projectId) return;
      if (writingCount.current > 0 || pending.current.size > 0) return;
      void (async () => {
        try {
          const [allParts, allDesigns] = await Promise.all([
            activePort.listParts(projectId),
            activePort.listDesigns(projectId),
          ]);
          if (writingCount.current > 0 || pending.current.size > 0) return;
          setPartsBoth(allParts);
          setDesignsBoth(allDesigns);
        } catch (err) {
          setError(err);
        }
      })();
    });
  }, [activePort, projectId]);

  // Best-effort flush of pending text when the screen unmounts.
  useEffect(() => {
    return () => {
      const entries = [...pending.current.values()];
      pending.current.clear();
      for (const entry of entries) {
        clearTimeout(entry.timer);
        void entry.run();
      }
    };
  }, []);

  const activePart =
    partsState.find((part) => part.id === activePartId) ?? null;
  const activeDesignId =
    activePart && selectedDesignId && activePart.usedByDesignIds.includes(selectedDesignId)
      ? selectedDesignId
      : activePart?.usedByDesignIds[0] ?? null;
  const activeDesign = designsState.find(
    (design) => design.id === activeDesignId
  );
  const designName = activeDesign?.name ?? "—";
  const designParts =
    activeDesignId !== null
      ? partsState.filter((part) => part.usedByDesignIds.includes(activeDesignId))
      : [];

  function handleSelectPart(nextPartId: string): void {
    if (nextPartId === activePartId) return;
    void flushPending();
    setActivePartId(nextPartId);
    onSelectPart?.(nextPartId);
  }

  function handleOpenIdeation(): void {
    void (async () => {
      await flushPending();
      if (activeDesignId) onOpenIdeation?.(activeDesignId);
    })();
  }

  function handleHome(): void {
    void flushPending();
    onHome?.();
  }

  async function addSubPart(input: NewSubPartInput): Promise<string | null> {
    const beforeIds = new Set(
      partsRef.current
        .find((part) => part.id === activePartId)
        ?.subParts.map((sub) => sub.id) ?? []
    );
    const result = await structural(() =>
      portRef.current.addSubPart(activePartId, input)
    );
    if (!result.ok) return null;
    applyPart(result.value);
    const added = result.value.subParts.find((sub) => !beforeIds.has(sub.id));
    return added?.id ?? null;
  }

  function updateSubPart(subPartId: string, patch: SubPartPatch): void {
    updateLocalTarget(activePartId, subPartId, (target) => ({
      ...target,
      ...patch,
    }) as Target);
    scheduleText(`sub:${activePartId}:${subPartId}`, () => {
      const sub = partsRef.current
        .find((part) => part.id === activePartId)
        ?.subParts.find((entry) => entry.id === subPartId);
      if (!sub) return Promise.resolve({ ok: false } as WriteResult<Part>);
      return enqueueWrite(() =>
        portRef.current.updateSubPart(activePartId, subPartId, {
          name: sub.name,
          description: sub.description,
        })
      );
    });
  }

  async function deleteSubPart(subPartId: string): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.deleteSubPart(activePartId, subPartId)
    );
    if (!result.ok) return false;
    applyPart(result.value);
    return true;
  }

  async function setStatus(
    subPartId: string | null,
    status: PartStatus
  ): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.setStatus(activePartId, subPartId, status)
    );
    if (!result.ok) return false;
    applyPart(result.value);
    return true;
  }

  async function addItem(
    subPartId: string | null,
    input: NewItemInput
  ): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.addItem(activePartId, input, subPartId)
    );
    if (!result.ok) return false;
    applyPart(result.value);
    return true;
  }

  function updateItem(
    itemId: string,
    patch: ItemPatch,
    subPartId: string | null
  ): void {
    updateLocalTarget(activePartId, subPartId, (target) => ({
      ...target,
      items: target.items.map((item) =>
        item.id === itemId ? { ...item, ...patch } : item
      ),
    }) as Target);
    scheduleText(`item:${activePartId}:${subPartId ?? ""}:${itemId}`, () => {
      const item = readTarget(activePartId, subPartId)?.items.find(
        (entry) => entry.id === itemId
      );
      if (!item) return Promise.resolve({ ok: false } as WriteResult<Part>);
      return enqueueWrite(() =>
        portRef.current.updateItem(
          activePartId,
          itemId,
          { name: item.name, description: item.description },
          subPartId
        )
      );
    });
  }

  async function deleteItem(
    itemId: string,
    subPartId: string | null
  ): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.deleteItem(activePartId, itemId, subPartId)
    );
    if (!result.ok) return false;
    updateLocalTarget(activePartId, subPartId, (target) => ({
      ...target,
      items: target.items.filter((item) => item.id !== itemId),
    }) as Target);
    return true;
  }

  async function addTask(
    subPartId: string | null,
    input: NewTaskInput
  ): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.addTask(activePartId, input, subPartId)
    );
    if (!result.ok) return false;
    applyPart(result.value);
    return true;
  }

  function updateTask(
    taskId: string,
    patch: TaskPatch,
    subPartId: string | null
  ): void {
    updateLocalTarget(activePartId, subPartId, (target) => ({
      ...target,
      tasks: target.tasks.map((task) =>
        task.id === taskId ? { ...task, ...patch } : task
      ),
    }) as Target);
    scheduleText(`task:${activePartId}:${subPartId ?? ""}:${taskId}`, () => {
      const task = readTarget(activePartId, subPartId)?.tasks.find(
        (entry) => entry.id === taskId
      );
      if (!task) return Promise.resolve({ ok: false } as WriteResult<Part>);
      return enqueueWrite(() =>
        portRef.current.updateTask(
          activePartId,
          taskId,
          { name: task.name, currentPoint: task.currentPoint },
          subPartId
        )
      );
    });
  }

  async function deleteTask(
    taskId: string,
    subPartId: string | null
  ): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.deleteTask(activePartId, taskId, subPartId)
    );
    if (!result.ok) return false;
    applyPart(result.value);
    return true;
  }

  async function reorderTasks(
    subPartId: string | null,
    orderedIds: string[]
  ): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.reorderTasks(activePartId, orderedIds, subPartId)
    );
    if (!result.ok) return false;
    applyPart(result.value);
    return true;
  }

  async function setCurrentTask(
    taskId: string,
    subPartId: string | null
  ): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.setCurrentTask(activePartId, taskId, subPartId)
    );
    if (!result.ok) return false;
    applyPart(result.value);
    return true;
  }

  async function closeTask(
    taskId: string,
    input: CloseTaskInput,
    subPartId: string | null
  ): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.closeTask(activePartId, taskId, input, subPartId)
    );
    if (!result.ok) return false;
    applyPart(result.value);
    return true;
  }

  async function reopenTask(
    taskId: string,
    subPartId: string | null
  ): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.reopenTask(activePartId, taskId, subPartId)
    );
    if (!result.ok) return false;
    applyPart(result.value);
    return true;
  }

  async function addDecision(
    subPartId: string | null,
    input: NewDecisionInput
  ): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.addDecision(activePartId, input, subPartId)
    );
    if (!result.ok) return false;
    applyPart(result.value);
    return true;
  }

  function updateDecision(
    decisionId: string,
    patch: DecisionPatch,
    subPartId: string | null
  ): void {
    updateLocalTarget(activePartId, subPartId, (target) => ({
      ...target,
      decisions: target.decisions.map((decision) =>
        decision.id === decisionId ? { ...decision, ...patch } : decision
      ),
    }) as Target);
    scheduleText(`decision:${activePartId}:${subPartId ?? ""}:${decisionId}`, () => {
      const decision = readTarget(activePartId, subPartId)?.decisions.find(
        (entry) => entry.id === decisionId
      );
      if (!decision) {
        return Promise.resolve({ ok: false } as WriteResult<Part>);
      }
      return enqueueWrite(() =>
        portRef.current.updateDecision(
          activePartId,
          decisionId,
          { text: decision.text, answer: decision.answer },
          subPartId
        )
      );
    });
  }

  async function toggleDecision(
    decisionId: string,
    done: boolean,
    subPartId: string | null
  ): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.updateDecision(
        activePartId,
        decisionId,
        { done },
        subPartId
      )
    );
    if (!result.ok) return false;
    applyPart(result.value);
    return true;
  }

  async function deleteDecision(
    decisionId: string,
    subPartId: string | null
  ): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.deleteDecision(activePartId, decisionId, subPartId)
    );
    if (!result.ok) return false;
    applyPart(result.value);
    return true;
  }

  async function addProblem(
    subPartId: string | null,
    input: NewProblemInput
  ): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.addProblem(activePartId, input, subPartId)
    );
    if (!result.ok) return false;
    applyPart(result.value);
    return true;
  }

  function updateProblem(
    problemId: string,
    patch: ProblemPatch,
    subPartId: string | null
  ): void {
    updateLocalTarget(activePartId, subPartId, (target) => ({
      ...target,
      problems: target.problems.map((problem) =>
        problem.id === problemId ? { ...problem, ...patch } : problem
      ),
    }) as Target);
    scheduleText(`problem:${activePartId}:${subPartId ?? ""}:${problemId}`, () => {
      const problem = readTarget(activePartId, subPartId)?.problems.find(
        (entry) => entry.id === problemId
      );
      if (!problem) return Promise.resolve({ ok: false } as WriteResult<Part>);
      return enqueueWrite(() =>
        portRef.current.updateProblem(
          activePartId,
          problemId,
          { text: problem.text, answer: problem.answer },
          subPartId
        )
      );
    });
  }

  async function toggleProblem(
    problemId: string,
    done: boolean,
    subPartId: string | null
  ): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.updateProblem(
        activePartId,
        problemId,
        { done },
        subPartId
      )
    );
    if (!result.ok) return false;
    applyPart(result.value);
    return true;
  }

  async function deleteProblem(
    problemId: string,
    subPartId: string | null
  ): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.deleteProblem(activePartId, problemId, subPartId)
    );
    if (!result.ok) return false;
    applyPart(result.value);
    return true;
  }

  async function addLink(
    subPartId: string | null,
    input: NewLinkInput
  ): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.addLink(activePartId, input, subPartId)
    );
    if (!result.ok) return false;
    applyPart(result.value);
    return true;
  }

  async function deleteLink(
    linkId: string,
    subPartId: string | null
  ): Promise<boolean> {
    const result = await structural(() =>
      portRef.current.deleteLink(activePartId, linkId, subPartId)
    );
    if (!result.ok) return false;
    applyPart(result.value);
    return true;
  }

  if (loading) {
    return (
      <section
        className="section-page"
        dir={textDirection(locale)}
        lang={localeTag(locale)}
      >
        <style>{SECTION_PAGE_CSS}</style>
        <p className="sp-loading">{translate(locale, "sp-loading")}</p>
      </section>
    );
  }

  if (loadError) {
    return (
      <section
        className="section-page"
        dir={textDirection(locale)}
        lang={localeTag(locale)}
      >
        <style>{SECTION_PAGE_CSS}</style>
        <div className="sp-app">
          <div role="alert" className="sp-error">
            <span>{translate(locale, "sp-load-error")}</span>
            <button
              type="button"
              className="sp-btn sp-sm"
              onClick={() => setReloadKey((value) => value + 1)}
            >
              {translate(locale, "sp-retry")}
            </button>
          </div>
        </div>
      </section>
    );
  }

  if (!activePart) {
    return (
      <section
        className="section-page"
        dir={textDirection(locale)}
        lang={localeTag(locale)}
      >
        <style>{SECTION_PAGE_CSS}</style>
        <div className="sp-app">
          <div role="alert" className="sp-error">
            <span>{translate(locale, "sp-not-found")}</span>
            {onHome ? (
              <button type="button" className="sp-btn sp-sm" onClick={onHome}>
                {translate(locale, "sp-back-home")}
              </button>
            ) : null}
          </div>
        </div>
      </section>
    );
  }

  return (
    <SectionPage
      projectName={projectName}
      designName={designName}
      activeDesignId={activeDesignId ?? ""}
      part={activePart}
      parts={designParts}
      designs={designsState}
      error={error === null ? null : errorMessage(error, locale)}
      onDismissError={() => setError(null)}
      onSelectPart={handleSelectPart}
      onOpenIdeation={handleOpenIdeation}
      onHome={onHome ? handleHome : undefined}
      onAddSubPart={addSubPart}
      onUpdateSubPart={updateSubPart}
      onDeleteSubPart={deleteSubPart}
      onSetStatus={setStatus}
      onAddItem={addItem}
      onUpdateItem={updateItem}
      onDeleteItem={deleteItem}
      onAddTask={addTask}
      onUpdateTask={updateTask}
      onDeleteTask={deleteTask}
      onReorderTasks={reorderTasks}
      onSetCurrentTask={setCurrentTask}
      onCloseTask={closeTask}
      onReopenTask={reopenTask}
      onAddDecision={addDecision}
      onUpdateDecision={updateDecision}
      onToggleDecision={toggleDecision}
      onDeleteDecision={deleteDecision}
      onAddProblem={addProblem}
      onUpdateProblem={updateProblem}
      onToggleProblem={toggleProblem}
      onDeleteProblem={deleteProblem}
      onAddLink={addLink}
      onDeleteLink={deleteLink}
      locale={locale}
    />
  );
}
