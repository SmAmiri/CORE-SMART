import { useEffect, useRef, useState } from "react";
import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";
import type { CompareRow } from "./generated/WorkshopCompareRow";
import type { Idea } from "./generated/WorkshopIdea";
import type { NoteKey } from "./generated/WorkshopNoteKey";
import type { Part } from "./generated/WorkshopPart";
import type { SectionKey } from "./generated/WorkshopSectionKey";
import type { Workshop } from "./generated/Workshop";
import { translate, textDirection, type Locale } from "./i18n";
import {
  workshopAddIdea,
  workshopAddPart,
  workshopCompareRows,
  workshopConvertToPlan,
  workshopDeleteIdea,
  workshopDeletePart,
  workshopExportReport,
  workshopInstructionText,
  workshopLinkIdeas,
  workshopLoad,
  workshopNextState,
  workshopReadImportFile,
  workshopReached,
  workshopRecordConversion,
  workshopRenameIdea,
  workshopRenamePart,
  workshopReport,
  workshopReportLabels,
  workshopSetDescription,
  workshopSetNote,
  workshopSetPartShared,
  workshopSetParked,
  workshopSetPicked,
  workshopSetSectionText,
  workshopSetScores,
  workshopSetTag,
  workshopSuggestPick,
  workshopUnlinkIdeas,
  workshopWithAddedIdea,
  workshopWithAddedPart,
} from "./workshop";

/** What the workshop screen knows about the loaded workshop. */
export type WorkshopState =
  | { status: "loading" }
  | { status: "ready"; workshop: Workshop }
  | { status: "error"; code: string };

const STAGE_KEYS = [
  "start",
  "categorize",
  "score",
  "choose",
  "design",
  "output",
] as const;

const LOCK_KEYS = [
  "",
  "workshop-lock-categorize",
  "workshop-lock-score",
  "workshop-lock-choose",
  "workshop-lock-design",
  "workshop-lock-output",
] as const;

const SUGGESTION_KEYS = [
  "workshop-suggestion-1",
  "workshop-suggestion-2",
  "workshop-suggestion-3",
  "workshop-suggestion-4",
] as const;

const TAG_KEYS = [
  "workshop-tag-feature",
  "workshop-tag-problem",
  "workshop-tag-output",
  "workshop-tag-raw",
] as const;

const NOTE_KEYS: readonly NoteKey[] = [
  "categorize",
  "score_link",
  "choose",
  "design",
  "output",
];

type SectionSpec = {
  key: SectionKey | "parts";
  titleKey: string;
  leadKey: string;
  chipKeys: readonly string[];
};

/** The seven design sections in canvas/mockup order; parts sits at index 3. */
const SECTION_UI: readonly SectionSpec[] = [
  {
    key: "problem_goal",
    titleKey: "workshop-section-problem-goal",
    leadKey: "workshop-section-problem-goal-lead",
    chipKeys: [
      "workshop-section-problem-goal-chip-1",
      "workshop-section-problem-goal-chip-2",
      "workshop-section-problem-goal-chip-3",
    ],
  },
  {
    key: "audience_scenario",
    titleKey: "workshop-section-audience-scenario",
    leadKey: "workshop-section-audience-scenario-lead",
    chipKeys: [
      "workshop-section-audience-scenario-chip-1",
      "workshop-section-audience-scenario-chip-2",
      "workshop-section-audience-scenario-chip-3",
    ],
  },
  {
    key: "scope",
    titleKey: "workshop-section-scope",
    leadKey: "workshop-section-scope-lead",
    chipKeys: [
      "workshop-section-scope-chip-1",
      "workshop-section-scope-chip-2",
      "workshop-section-scope-chip-3",
    ],
  },
  {
    key: "parts",
    titleKey: "workshop-section-parts",
    leadKey: "workshop-section-parts-lead",
    chipKeys: [],
  },
  {
    key: "questions_decisions",
    titleKey: "workshop-section-questions-decisions",
    leadKey: "workshop-section-questions-decisions-lead",
    chipKeys: [
      "workshop-section-questions-decisions-chip-1",
      "workshop-section-questions-decisions-chip-2",
      "workshop-section-questions-decisions-chip-3",
    ],
  },
  {
    key: "roadmap",
    titleKey: "workshop-section-roadmap",
    leadKey: "workshop-section-roadmap-lead",
    chipKeys: [
      "workshop-section-roadmap-chip-1",
      "workshop-section-roadmap-chip-2",
      "workshop-section-roadmap-chip-3",
    ],
  },
  {
    key: "risks",
    titleKey: "workshop-section-risks",
    leadKey: "workshop-section-risks-lead",
    chipKeys: [
      "workshop-section-risks-chip-1",
      "workshop-section-risks-chip-2",
    ],
  },
];

const STAGE_WIDTH = 860;
const CORE_POINT = { left: 430, top: 210 };
const RING_RADIUS_X = 330;
const RING_RADIUS_Y = 160;
const SECTION_POINTS = [
  { left: 710, top: 60 },
  { left: 710, top: 160 },
  { left: 710, top: 260 },
  { left: 710, top: 360 },
  { left: 150, top: 60 },
  { left: 150, top: 160 },
  { left: 150, top: 260 },
] as const;

type ConvertModalState = {
  kind: "convert";
  title: string;
  summary: string;
  confirmed: boolean;
  error: string | null;
  failedPlanId: string | null;
  busy: boolean;
};

type WorkshopModal =
  | null
  | { kind: "compare"; rows: CompareRow[] }
  | { kind: "report"; text: string }
  | { kind: "build"; text: string }
  | ConvertModalState
  | { kind: "converted"; title: string };

type Selection = { kind: "idea"; id: string } | { kind: "section"; index: number };

function errorKey(code: string): string {
  return code.includes("project-path-not-saved")
    ? "workshop-error-path-not-saved"
    : "workshop-error-load";
}

export function parseConvertError(
  error: unknown
):
  | { kind: "record"; planId: string }
  | { kind: "duplicate" }
  | { kind: "other" } {
  let value: unknown = error;
  if (typeof value === "string") {
    const trimmed = value.trim();
    if (trimmed.startsWith("{")) {
      try {
        value = JSON.parse(trimmed);
      } catch {
        value = error;
      }
    }
  }
  if (value && typeof value === "object") {
    const record = value as Record<string, unknown>;
    const planId =
      typeof record.plan_id === "string"
        ? record.plan_id
        : typeof record.planId === "string"
          ? record.planId
          : null;
    if (record.error === "recordConversionFailed" && planId) {
      return { kind: "record", planId };
    }
    if (record.error === "duplicateName") {
      return { kind: "duplicate" };
    }
  }
  return { kind: "other" };
}

/** Where one idea sits on the start stages: a ring around the core. */
export function ideaPoint(
  index: number,
  total: number,
  grid = false
): { left: number; top: number } {
  if (grid) {
    return {
      left: 755 - (index % 4) * 215,
      top: 490 + Math.floor(index / 4) * 80,
    };
  }
  const count = Math.max(total, 1);
  const angle = (index * 2 * Math.PI) / count - Math.PI / 2;
  return {
    left: CORE_POINT.left + RING_RADIUS_X * Math.cos(angle),
    top: CORE_POINT.top + RING_RADIUS_Y * Math.sin(angle),
  };
}

/** One of the seven design section nodes on the design canvas. */
export function sectionPoint(index: number): { left: number; top: number } {
  const point = SECTION_POINTS[index] ?? SECTION_POINTS[0];
  return { left: point.left, top: point.top };
}

/** The curved line between two canvas points, with the mockup's control point. */
export function linkPath(
  from: { left: number; top: number },
  to: { left: number; top: number }
): string {
  const midX = (from.left + to.left) / 2;
  return `M${from.left} ${from.top} Q${midX} ${to.top} ${to.left} ${to.top}`;
}

/** The line from the core to one idea on the canvas. */
export function ideaLink(index: number, total: number, grid = false): string {
  return linkPath(CORE_POINT, ideaPoint(index, total, grid));
}

/** The line from the core to one design section node. */
export function sectionLink(index: number): string {
  return linkPath(CORE_POINT, sectionPoint(index));
}

/** Ring layout height without design sections, or the design grid height. */
export function workshopCanvasHeight(
  ideaCount: number,
  designLayout: boolean
): number {
  return designLayout ? 520 + Math.ceil(ideaCount / 4) * 80 : 430;
}

function sectionFilled(workshop: Workshop, index: number): boolean {
  const spec = SECTION_UI[index];
  if (!spec) return false;
  if (spec.key === "parts") return workshop.parts.length > 0;
  return (workshop.section_texts[spec.key] ?? "").trim() !== "";
}

/** The message key and arguments for the next-work bar. */
export function nextWorkMessage(
  workshop: Workshop
): { key: string; args?: Record<string, string | number> } {
  const next = workshopNextState(workshop);
  if (next.derived >= 6) return { key: "workshop-next-all" };
  return {
    key: `workshop-next-message-${next.next}`,
    args: {
      ideas: next.counts.ideas,
      scored: next.counts.scored,
      filled: next.counts.filled_sections,
    },
  };
}

/**
 * The page itself, separated from the IPC call so a static render can pin
 * its structure without a DOM or a running Tauri shell.
 */
export function WorkshopPage({
  locale,
  projectId = "",
  projectName,
  state,
  onBack,
  onWorkshopChange,
  initialStage = 1,
  initialSelection,
  initialShowAll = false,
}: {
  locale: Locale;
  projectId?: string;
  projectName: string;
  state: WorkshopState;
  onBack: () => void;
  onWorkshopChange?: (workshop: Workshop) => void;
  /** Testing seams only; the screen starts on stage 1 with nothing selected. */
  initialStage?: number;
  initialSelection?: Selection;
  initialShowAll?: boolean;
}) {
  const t = (id: string, args?: Record<string, string | number>) =>
    translate(locale, id, args);
  const workshop = state.status === "ready" ? state.workshop : null;

  const [activeStage, setActiveStage] = useState(initialStage);
  const [showAll, setShowAll] = useState(initialShowAll);
  const [selectedIdeaId, setSelectedIdeaId] = useState<string | null>(
    initialSelection?.kind === "idea" ? initialSelection.id : null
  );
  const [selectedSection, setSelectedSection] = useState<number | null>(
    initialSelection?.kind === "section" ? initialSelection.index : null
  );
  const [descDraft, setDescDraft] = useState(
    workshop ? workshop.description : ""
  );
  const [descSaved, setDescSaved] = useState(workshop ? workshop.description : "");
  const [quickDraft, setQuickDraft] = useState("");
  const [ideaDrafts, setIdeaDrafts] = useState<Record<string, string>>({});
  const [tagDrafts, setTagDrafts] = useState<Record<string, string>>({});
  const [linkDraft, setLinkDraft] = useState("");
  const [noteDrafts, setNoteDrafts] = useState<Record<string, string>>({});
  const [sectionDrafts, setSectionDrafts] = useState<Record<string, string>>({});
  const [partDrafts, setPartDrafts] = useState<Record<string, string>>({});
  const [newPartText, setNewPartText] = useState("");
  const [newPartShared, setNewPartShared] = useState(false);
  const [scoreDrafts, setScoreDrafts] = useState<
    Record<string, { value: number; difficulty: number }>
  >({});
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [modal, setModal] = useState<WorkshopModal>(null);
  const [copied, setCopied] = useState(false);
  const loaded = useRef(workshop !== null);
  const quickInput = useRef<HTMLInputElement>(null);
  const scoreChains = useRef<Record<string, Promise<void>>>({});

  // Loading completes after the first paint in the real app; seed the
  // description draft once the workshop is in.
  useEffect(() => {
    if (state.status === "ready" && !loaded.current) {
      loaded.current = true;
      setDescDraft(state.workshop.description);
      setDescSaved(state.workshop.description);
    }
  }, [state]);

  const descDirty = workshop !== null && descDraft.trim() !== descSaved.trim();
  const ideaDirty = workshop
    ? workshop.ideas.some((idea) => {
        const draft = ideaDrafts[idea.id];
        return draft !== undefined && draft.trim() !== idea.text;
      })
    : false;
  const tagDirty = workshop
    ? workshop.ideas.some((idea) => {
        const draft = tagDrafts[idea.id];
        return draft !== undefined && draft.trim() !== idea.tag.trim();
      })
    : false;
  const sectionDirty = workshop
    ? Object.entries(sectionDrafts).some(
        ([key, draft]) =>
          draft.trim() !== (workshop.section_texts[key] ?? "").trim()
      )
    : false;
  const partDirty = workshop
    ? workshop.parts.some((part) => {
        const draft = partDrafts[part.id];
        return draft !== undefined && draft.trim() !== part.text.trim();
      })
    : false;
  const noteDirtyAny = workshop
    ? NOTE_KEYS.some(
        (key) =>
          (noteDrafts[key] ?? workshop.notes[key] ?? "").trim() !==
          (workshop.notes[key] ?? "").trim()
      )
    : false;
  const dirty =
    descDirty ||
    ideaDirty ||
    tagDirty ||
    sectionDirty ||
    partDirty ||
    noteDirtyAny ||
    newPartText.trim() !== "" ||
    quickDraft.trim() !== "" ||
    linkDraft.trim() !== "";

  // A reload or window close must not swallow text the user has not saved.
  useEffect(() => {
    if (!dirty || typeof window === "undefined") return;
    const warn = (event: BeforeUnloadEvent) => {
      event.preventDefault();
      event.returnValue = "";
    };
    window.addEventListener("beforeunload", warn);
    return () => window.removeEventListener("beforeunload", warn);
  }, [dirty]);

  function clearSelection(): void {
    setSelectedIdeaId(null);
    setSelectedSection(null);
  }

  function requestBack(): void {
    if (
      dirty &&
      typeof window !== "undefined" &&
      typeof window.confirm === "function" &&
      !window.confirm(t("workshop-leave-unsaved"))
    ) {
      return;
    }
    onBack();
  }

  function applySuggestion(prefix: string): void {
    setQuickDraft((current) =>
      current.trim() ? `${current.trimEnd()} ${prefix}` : prefix
    );
    quickInput.current?.focus();
  }

  function noteValue(current: Workshop, key: NoteKey): string {
    return noteDrafts[key] ?? current.notes[key] ?? "";
  }

  function noteDirty(current: Workshop, key: NoteKey): boolean {
    return (
      noteValue(current, key).trim() !== (current.notes[key] ?? "").trim()
    );
  }

  async function saveDescription(): Promise<void> {
    if (!projectId || !workshop) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopSetDescription(
        projectId,
        descDraft.trim() ? descDraft : null
      );
      onWorkshopChange?.(updated);
      setDescDraft(updated.description);
      setDescSaved(updated.description);
      setNotice("workshop-saved");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function addIdea(): Promise<void> {
    if (!projectId || !workshop) return;
    const text = quickDraft.trim();
    if (!text) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const created = await workshopAddIdea(projectId, text);
      onWorkshopChange?.(workshopWithAddedIdea(workshop, created));
      setQuickDraft("");
      setNotice("workshop-idea-added");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function saveIdea(idea: Idea): Promise<void> {
    if (!projectId) return;
    const text = (ideaDrafts[idea.id] ?? idea.text).trim();
    if (!text) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopRenameIdea(projectId, idea.id, text);
      onWorkshopChange?.(updated);
      setIdeaDrafts((current) => {
        const next = { ...current };
        delete next[idea.id];
        return next;
      });
      setNotice("workshop-idea-saved");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function removeIdea(idea: Idea): Promise<void> {
    if (!projectId) return;
    if (
      typeof window !== "undefined" &&
      typeof window.confirm === "function" &&
      !window.confirm(t("workshop-delete-confirm"))
    ) {
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopDeleteIdea(projectId, idea.id);
      onWorkshopChange?.(updated);
      setIdeaDrafts((current) => {
        const next = { ...current };
        delete next[idea.id];
        return next;
      });
      setTagDrafts((current) => {
        const next = { ...current };
        delete next[idea.id];
        return next;
      });
      setScoreDrafts((current) => {
        const next = { ...current };
        delete next[idea.id];
        return next;
      });
      setSelectedIdeaId((current) => (current === idea.id ? null : current));
      setNotice("workshop-idea-deleted");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function setIdeaTag(idea: Idea, tag: string): Promise<void> {
    if (!projectId) return;
    const draft = tagDrafts[idea.id];
    if (
      draft !== undefined &&
      draft.trim() !== idea.tag.trim() &&
      draft.trim() !== tag.trim() &&
      typeof window !== "undefined" &&
      typeof window.confirm === "function" &&
      !window.confirm(t("workshop-discard-unsaved"))
    ) {
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopSetTag(projectId, idea.id, tag);
      onWorkshopChange?.(updated);
      setTagDrafts((current) => {
        const next = { ...current };
        delete next[idea.id];
        return next;
      });
      setNotice("workshop-tag-saved");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function saveCustomTag(idea: Idea): Promise<void> {
    if (!projectId) return;
    const tag = (tagDrafts[idea.id] ?? idea.tag).trim();
    if (tag === idea.tag.trim()) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopSetTag(projectId, idea.id, tag);
      onWorkshopChange?.(updated);
      setTagDrafts((current) => {
        const next = { ...current };
        delete next[idea.id];
        return next;
      });
      setNotice("workshop-tag-saved");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  function changeIdeaScore(idea: Idea, value: number, difficulty: number): void {
    setScoreDrafts((current) => ({
      ...current,
      [idea.id]: { value, difficulty },
    }));
    if (!projectId) return;
    const previous = scoreChains.current[idea.id] ?? Promise.resolve();
    const next = previous
      .catch(() => undefined)
      .then(async () => {
        try {
          const updated = await workshopSetScores(
            projectId,
            idea.id,
            value,
            difficulty
          );
          onWorkshopChange?.(updated);
          setError(null);
          setNotice("workshop-score-saved");
          setScoreDrafts((current) => {
            const draft = current[idea.id];
            if (
              draft &&
              draft.value === value &&
              draft.difficulty === difficulty
            ) {
              const copy = { ...current };
              delete copy[idea.id];
              return copy;
            }
            return current;
          });
        } catch {
          setError("workshop-save-error");
          setScoreDrafts((current) => {
            if (!current[idea.id]) return current;
            const copy = { ...current };
            delete copy[idea.id];
            return copy;
          });
        }
      });
    scoreChains.current[idea.id] = next;
  }

  async function setIdeaParked(idea: Idea, parked: boolean): Promise<void> {
    if (!projectId) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopSetParked(projectId, idea.id, parked);
      onWorkshopChange?.(updated);
      setNotice("workshop-saved");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function setIdeaPicked(idea: Idea, picked: boolean): Promise<void> {
    if (!projectId) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopSetPicked(projectId, idea.id, picked);
      onWorkshopChange?.(updated);
      setNotice("workshop-saved");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function toggleIdeaLink(
    idea: Idea,
    other: Idea,
    linked: boolean
  ): Promise<void> {
    if (!projectId) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = linked
        ? await workshopLinkIdeas(projectId, idea.id, other.id)
        : await workshopUnlinkIdeas(projectId, idea.id, other.id);
      onWorkshopChange?.(updated);
      setNotice("workshop-saved");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function applySuggestedPick(): Promise<void> {
    if (!projectId || !workshop) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const suggested = await workshopSuggestPick(projectId);
      let current = workshop;
      for (const idea of current.ideas) {
        if (idea.picked) {
          current = await workshopSetPicked(projectId, idea.id, false);
        }
      }
      for (const row of suggested) {
        current = await workshopSetPicked(projectId, row.id, true);
      }
      onWorkshopChange?.(current);
      setNotice("workshop-choose-suggested-applied");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function addLinkIdea(): Promise<void> {
    if (!projectId || !workshop) return;
    const url = linkDraft.trim();
    if (!url) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const created = await workshopAddIdea(
        projectId,
        `${t("workshop-link-prefix")}${url}`
      );
      onWorkshopChange?.(workshopWithAddedIdea(workshop, created));
      setLinkDraft("");
      setNotice("workshop-link-added");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function importTextFile(): Promise<void> {
    if (!projectId || !workshop) return;
    setError(null);
    setNotice(null);
    setBusy(true);
    try {
      const selected = await openDialog({
        multiple: false,
        directory: false,
        filters: [{ name: "Text", extensions: ["txt", "md"] }],
      });
      const path = typeof selected === "string" ? selected : null;
      if (!path) return;
      let content: string;
      try {
        content = await workshopReadImportFile(path);
      } catch (readError: unknown) {
        const message =
          readError instanceof Error ? readError.message : String(readError);
        setError(
          message.toLowerCase().includes("larger than 1 mib")
            ? "workshop-file-too-large"
            : "workshop-import-error"
        );
        return;
      }
      const current = descDraft;
      const separator = current.trim()
        ? current.endsWith("\n")
          ? ""
          : "\n"
        : "";
      const combined = `${current}${separator}${content}`;
      setDescDraft(combined);
      try {
        const updated = await workshopSetDescription(
          projectId,
          combined.trim() ? combined : null
        );
        onWorkshopChange?.(updated);
        setDescDraft(updated.description);
        setDescSaved(updated.description);
        setNotice("workshop-file-imported");
      } catch {
        // Keep the appended draft on screen so it is not lost silently.
        setError("workshop-save-error");
      }
    } catch {
      setError("workshop-import-error");
    } finally {
      setBusy(false);
    }
  }

  async function saveNote(key: NoteKey): Promise<void> {
    if (!projectId || !workshop) return;
    const text = noteValue(workshop, key);
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopSetNote(
        projectId,
        key,
        text.trim() ? text : null
      );
      onWorkshopChange?.(updated);
      setNoteDrafts((current) => {
        const next = { ...current };
        delete next[key];
        return next;
      });
      setNotice("workshop-note-saved");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function saveSection(key: SectionKey, value: string): Promise<void> {
    if (!projectId) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopSetSectionText(
        projectId,
        key,
        value.trim() ? value : null
      );
      onWorkshopChange?.(updated);
      setSectionDrafts((current) => {
        const next = { ...current };
        delete next[key];
        return next;
      });
      setNotice("workshop-section-saved");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function addPart(): Promise<void> {
    if (!projectId || !workshop) return;
    const text = newPartText.trim();
    if (!text) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const part = await workshopAddPart(projectId, text, newPartShared);
      onWorkshopChange?.(workshopWithAddedPart(workshop, part));
      setNewPartText("");
      setNewPartShared(false);
      setNotice("workshop-part-added");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function savePart(part: Part): Promise<void> {
    if (!projectId) return;
    const text = (partDrafts[part.id] ?? part.text).trim();
    if (!text || text === part.text.trim()) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopRenamePart(projectId, part.id, text);
      onWorkshopChange?.(updated);
      setPartDrafts((current) => {
        const next = { ...current };
        delete next[part.id];
        return next;
      });
      setNotice("workshop-part-renamed");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function setPartShared(part: Part, shared: boolean): Promise<void> {
    if (!projectId) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopSetPartShared(projectId, part.id, shared);
      onWorkshopChange?.(updated);
      setNotice("workshop-part-shared-saved");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function removePart(part: Part): Promise<void> {
    if (!projectId) return;
    if (
      typeof window !== "undefined" &&
      typeof window.confirm === "function" &&
      !window.confirm(t("workshop-part-delete-confirm"))
    ) {
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await workshopDeletePart(projectId, part.id);
      onWorkshopChange?.(updated);
      setPartDrafts((current) => {
        const next = { ...current };
        delete next[part.id];
        return next;
      });
      setNotice("workshop-part-deleted");
    } catch {
      setError("workshop-save-error");
    } finally {
      setBusy(false);
    }
  }

  async function openCompare(): Promise<void> {
    if (!projectId) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    setCopied(false);
    try {
      const rows = await workshopCompareRows(projectId);
      setModal({ kind: "compare", rows });
    } catch {
      setError("workshop-action-error");
    } finally {
      setBusy(false);
    }
  }

  async function openReport(): Promise<void> {
    if (!projectId) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    setCopied(false);
    try {
      const text = await workshopReport(
        projectId,
        workshopReportLabels(locale, projectName)
      );
      setModal({ kind: "report", text });
    } catch {
      setError("workshop-action-error");
    } finally {
      setBusy(false);
    }
  }

  async function openBuild(): Promise<void> {
    if (!projectId) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    setCopied(false);
    try {
      const text = await workshopInstructionText(
        projectId,
        t("workshop-build-prefix"),
        workshopReportLabels(locale, projectName)
      );
      setModal({ kind: "build", text });
    } catch {
      setError("workshop-action-error");
    } finally {
      setBusy(false);
    }
  }

  async function downloadMarkdown(): Promise<void> {
    if (!projectId) return;
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      const selected = await saveDialog({
        defaultPath: "ideation.md",
        filters: [{ name: "Markdown", extensions: ["md"] }],
      });
      const path = typeof selected === "string" ? selected : null;
      if (!path) return;
      await workshopExportReport(
        projectId,
        path,
        workshopReportLabels(locale, projectName)
      );
      setNotice("workshop-md-exported");
    } catch {
      setError("workshop-md-error");
    } finally {
      setBusy(false);
    }
  }

  function openConvertPreview(): void {
    if (!workshop) return;
    setError(null);
    setNotice(null);
    setCopied(false);
    setModal({
      kind: "convert",
      title: projectName,
      summary: workshop.description,
      confirmed: false,
      error: null,
      failedPlanId: null,
      busy: false,
    });
  }

  function updateConvertModal(
    patch: Partial<Omit<ConvertModalState, "kind">>
  ): void {
    setModal((current) =>
      current && current.kind === "convert"
        ? { ...current, ...patch }
        : current
    );
  }

  async function confirmConvert(): Promise<void> {
    if (!projectId || !modal || modal.kind !== "convert") return;
    const title = modal.title.trim();
    if (!modal.confirmed || !title || modal.busy || modal.failedPlanId) return;
    updateConvertModal({ busy: true, error: null });
    try {
      const result = await workshopConvertToPlan(
        projectId,
        title,
        modal.summary
      );
      onWorkshopChange?.(result.workshop);
      setModal({ kind: "converted", title: result.design.name });
    } catch (convertError: unknown) {
      const parsed = parseConvertError(convertError);
      if (parsed.kind === "record") {
        updateConvertModal({
          busy: false,
          error: "workshop-convert-record-failed",
          failedPlanId: parsed.planId,
        });
      } else if (parsed.kind === "duplicate") {
        updateConvertModal({
          busy: false,
          error: "workshop-convert-duplicate-name",
        });
      } else {
        updateConvertModal({ busy: false, error: "workshop-convert-error" });
      }
    }
  }

  async function retryRecordConversion(planId: string): Promise<void> {
    if (!projectId) return;
    updateConvertModal({ busy: true, error: null });
    try {
      const result = await workshopRecordConversion(projectId, planId);
      onWorkshopChange?.(result.workshop);
      setModal({ kind: "converted", title: result.design.name });
    } catch (convertError: unknown) {
      const parsed = parseConvertError(convertError);
      if (parsed.kind === "record") {
        updateConvertModal({
          busy: false,
          error: "workshop-convert-record-failed",
          failedPlanId: parsed.planId,
        });
      } else {
        updateConvertModal({ busy: false, error: "workshop-convert-error" });
      }
    }
  }

  async function copyOutput(text: string): Promise<void> {
    try {
      if (
        typeof navigator !== "undefined" &&
        navigator.clipboard &&
        typeof navigator.clipboard.writeText === "function"
      ) {
        await navigator.clipboard.writeText(text);
        setCopied(true);
      } else {
        setError("workshop-copy-error");
      }
    } catch {
      setError("workshop-copy-error");
    }
  }

  function closeModal(): void {
    setModal(null);
    setCopied(false);
  }

  const reached = workshop ? workshopReached(workshop) : 1;
  const effectiveReached = showAll ? 6 : reached;
  const designLayout = effectiveReached >= 5;
  const compareVisible = effectiveReached >= 4;
  const outputVisible = effectiveReached >= 6;
  const nextMessage = workshop
    ? showAll
      ? { key: "workshop-next-all" }
      : nextWorkMessage(workshop)
    : null;
  const selectedIdea =
    workshop && selectedIdeaId
      ? workshop.ideas.find((idea) => idea.id === selectedIdeaId) ?? null
      : null;

  function renderStartPanel(current: Workshop) {
    return (
      <section className="workshop-start">
        <h2>{t("workshop-stage-start")}</h2>
        <label className="workshop-field">
          <span>{t("workshop-description-label")}</span>
          <textarea
            aria-label={t("workshop-description-label")}
            placeholder={t("workshop-description-empty")}
            value={descDraft}
            onChange={(event) => setDescDraft(event.target.value)}
          />
        </label>
        <div className="workshop-row">
          <button
            type="button"
            className="workshop-btn workshop-btn-primary"
            disabled={busy || !descDirty}
            onClick={() => void saveDescription()}
          >
            {t("workshop-save-description")}
          </button>
          {descDirty ? (
            <span className="workshop-unsaved">{t("workshop-unsaved")}</span>
          ) : null}
        </div>

        <section className="workshop-suggestion-box">
          <b>{t("workshop-start-suggestions")}</b>
          <p>{t("workshop-start-suggestions-hint")}</p>
          <div className="workshop-chips">
            {SUGGESTION_KEYS.map((key) => (
              <button
                key={key}
                type="button"
                className="workshop-chip"
                onClick={() => applySuggestion(t(key))}
              >
                {t(key)}
              </button>
            ))}
          </div>
        </section>

        <form
          className="workshop-add-form"
          onSubmit={(event) => {
            event.preventDefault();
            void addIdea();
          }}
        >
          <h3>{t("workshop-add-idea-title")}</h3>
          <label className="workshop-field">
            <span>{t("workshop-add-idea-label")}</span>
            <input
              ref={quickInput}
              aria-label={t("workshop-add-idea-label")}
              placeholder={t("workshop-add-idea-placeholder")}
              value={quickDraft}
              onChange={(event) => setQuickDraft(event.target.value)}
            />
          </label>
          <button
            type="submit"
            className="workshop-btn workshop-btn-primary"
            disabled={busy || !quickDraft.trim()}
          >
            {t("workshop-add-idea-button")}
          </button>
        </form>

        <p className="workshop-count">
          {t("workshop-ideas-count", { count: current.ideas.length })}
        </p>
        {current.ideas.length > 0 ? (
          <p className="workshop-help">{t("workshop-ideas-hint")}</p>
        ) : null}
      </section>
    );
  }

  function renderIdeaPanel(current: Workshop, idea: Idea) {
    const draft = ideaDrafts[idea.id] ?? idea.text;
    const ideaIsDirty = draft.trim() !== idea.text;
    const tagDraft = tagDrafts[idea.id] ?? idea.tag;
    const ideaTagDirty =
      tagDrafts[idea.id] !== undefined && tagDraft.trim() !== idea.tag.trim();
    const score = scoreDrafts[idea.id] ?? {
      value: idea.value,
      difficulty: idea.difficulty,
    };
    return (
      <section className="workshop-idea-panel">
        <h2>{t("workshop-idea-title")}</h2>
        <label className="workshop-field">
          <span>{t("workshop-idea-text-label")}</span>
          <textarea
            aria-label={t("workshop-idea-text-label")}
            value={draft}
            onChange={(event) =>
              setIdeaDrafts((current) => ({
                ...current,
                [idea.id]: event.target.value,
              }))
            }
          />
        </label>
        {draft.trim() === "" ? (
          <p className="workshop-error">{t("workshop-idea-empty")}</p>
        ) : null}
        {ideaIsDirty ? (
          <span className="workshop-unsaved">{t("workshop-unsaved")}</span>
        ) : null}
        <div className="workshop-row">
          <button
            type="button"
            className="workshop-btn workshop-btn-primary"
            disabled={busy || !draft.trim() || !ideaIsDirty}
            onClick={() => void saveIdea(idea)}
          >
            {t("workshop-save-idea")}
          </button>
          <button
            type="button"
            className="workshop-btn workshop-btn-danger"
            disabled={busy}
            onClick={() => void removeIdea(idea)}
          >
            {t("workshop-delete-idea")}
          </button>
        </div>

        {effectiveReached >= 2 ? (
          <>
            <div className="workshop-suggestion-box">
              <b>{t("workshop-tag-suggested")}</b>
              <div
                className="workshop-chips"
                role="group"
                aria-label={t("workshop-tag-suggested")}
              >
                {TAG_KEYS.map((key) => {
                  const tag = t(key);
                  return (
                    <button
                      key={key}
                      type="button"
                      className={`workshop-chip${idea.tag === tag ? " on" : ""}`}
                      aria-pressed={idea.tag === tag}
                      disabled={busy}
                      onClick={() => void setIdeaTag(idea, tag)}
                    >
                      {tag}
                    </button>
                  );
                })}
              </div>
            </div>
            <label className="workshop-field">
              <span>{t("workshop-tag-custom-label")}</span>
              <input
                aria-label={`${t("workshop-tag-custom-label")}: ${idea.text}`}
                placeholder={t("workshop-tag-custom-placeholder")}
                value={tagDraft}
                onChange={(event) =>
                  setTagDrafts((drafts) => ({
                    ...drafts,
                    [idea.id]: event.target.value,
                  }))
                }
              />
            </label>
            <div className="workshop-row">
              <button
                type="button"
                className="workshop-btn"
                disabled={busy || !ideaTagDirty}
                onClick={() => void saveCustomTag(idea)}
              >
                {t("workshop-save-tag")}
              </button>
              {ideaTagDirty ? (
                <span className="workshop-unsaved">{t("workshop-unsaved")}</span>
              ) : null}
            </div>
          </>
        ) : null}

        {effectiveReached >= 3 ? (
          <>
            {!idea.scored ? (
              <p className="workshop-warning">{t("workshop-score-unscored")}</p>
            ) : null}
            <label className="workshop-slider">
              <span>{t("workshop-score-value", { value: score.value })}</span>
              <input
                type="range"
                min={1}
                max={5}
                step={1}
                value={score.value}
                disabled={busy}
                aria-label={t("workshop-value-label")}
                onChange={(event) =>
                  changeIdeaScore(idea, Number(event.target.value), score.difficulty)
                }
              />
            </label>
            <label className="workshop-slider">
              <span>
                {t("workshop-score-difficulty", { value: score.difficulty })}
              </span>
              <input
                type="range"
                min={1}
                max={5}
                step={1}
                value={score.difficulty}
                disabled={busy}
                aria-label={t("workshop-difficulty-label")}
                onChange={(event) =>
                  changeIdeaScore(idea, score.value, Number(event.target.value))
                }
              />
            </label>
            <label className="workshop-check">
              <input
                type="checkbox"
                checked={idea.parked}
                disabled={busy}
                onChange={(event) => void setIdeaParked(idea, event.target.checked)}
              />
              <span>{t("workshop-parking-label")}</span>
            </label>
            <h3>{t("workshop-links-title")}</h3>
            {current.ideas
              .filter((other) => other.id !== idea.id)
              .map((other) => {
                const linked =
                  idea.links.includes(other.id) || other.links.includes(idea.id);
                return (
                  <label key={other.id} className="workshop-check">
                    <input
                      type="checkbox"
                      checked={linked}
                      disabled={busy}
                      onChange={(event) =>
                        void toggleIdeaLink(idea, other, event.target.checked)
                      }
                    />
                    <span>{other.text}</span>
                  </label>
                );
              })}
          </>
        ) : null}

        <button
          type="button"
          className="workshop-link-button"
          onClick={() => setSelectedIdeaId(null)}
        >
          {t("workshop-back-to-start")}
        </button>
      </section>
    );
  }

  function renderNote(
    current: Workshop,
    key: NoteKey,
    placeholderKey = "workshop-note-placeholder"
  ) {
    const value = noteValue(current, key);
    const isDirty = noteDirty(current, key);
    return (
      <section className="workshop-note">
        <h3>{t("workshop-note-title")}</h3>
        <label className="workshop-field">
          <textarea
            aria-label={t("workshop-note-title")}
            placeholder={t(placeholderKey)}
            value={value}
            onChange={(event) =>
              setNoteDrafts((drafts) => ({
                ...drafts,
                [key]: event.target.value,
              }))
            }
          />
        </label>
        <div className="workshop-row">
          <button
            type="button"
            className="workshop-btn workshop-btn-primary"
            disabled={busy || !isDirty}
            onClick={() => void saveNote(key)}
          >
            {t("workshop-save-note")}
          </button>
          {isDirty ? (
            <span className="workshop-unsaved">{t("workshop-unsaved")}</span>
          ) : null}
        </div>
      </section>
    );
  }

  function renderCategorizePanel(current: Workshop) {
    return (
      <section className="workshop-categorize">
        <h2>{t("workshop-stage-categorize")}</h2>
        <div className="workshop-suggestion-box">
          <b>{t("workshop-suggestion-title")}</b>
          <p>{t("workshop-categorize-suggestion")}</p>
        </div>

        {current.ideas.length === 0 ? (
          <p className="workshop-help">{t("workshop-categorize-empty")}</p>
        ) : null}

        {current.ideas.map((idea) => {
          const tagDraft = tagDrafts[idea.id] ?? idea.tag;
          const ideaTagDirty =
            tagDrafts[idea.id] !== undefined &&
            tagDraft.trim() !== idea.tag.trim();
          return (
            <div
              key={idea.id}
              className={`workshop-cat-idea${
                selectedIdeaId === idea.id ? " selected" : ""
              }`}
            >
              <b>{idea.text}</b>
              <div
                className="workshop-chips"
                role="group"
                aria-label={t("workshop-tag-suggested")}
              >
                {TAG_KEYS.map((key) => {
                  const tag = t(key);
                  return (
                    <button
                      key={key}
                      type="button"
                      className={`workshop-chip${idea.tag === tag ? " on" : ""}`}
                      aria-pressed={idea.tag === tag}
                      disabled={busy}
                      onClick={() => void setIdeaTag(idea, tag)}
                    >
                      {tag}
                    </button>
                  );
                })}
              </div>
              <label className="workshop-field">
                <span>{t("workshop-tag-custom-label")}</span>
                <input
                  aria-label={`${t("workshop-tag-custom-label")}: ${idea.text}`}
                  placeholder={t("workshop-tag-custom-placeholder")}
                  value={tagDraft}
                  onChange={(event) =>
                    setTagDrafts((drafts) => ({
                      ...drafts,
                      [idea.id]: event.target.value,
                    }))
                  }
                />
              </label>
              <div className="workshop-row">
                <button
                  type="button"
                  className="workshop-btn"
                  disabled={busy || !ideaTagDirty}
                  onClick={() => void saveCustomTag(idea)}
                >
                  {t("workshop-save-tag")}
                </button>
                {ideaTagDirty ? (
                  <span className="workshop-unsaved">{t("workshop-unsaved")}</span>
                ) : null}
              </div>
            </div>
          );
        })}

        <section className="workshop-import">
          <h3>{t("workshop-import-title")}</h3>
          <form
            onSubmit={(event) => {
              event.preventDefault();
              void addLinkIdea();
            }}
          >
            <label className="workshop-field">
              <span>{t("workshop-link-label")}</span>
              <input
                aria-label={t("workshop-link-label")}
                placeholder={t("workshop-link-placeholder")}
                value={linkDraft}
                onChange={(event) => setLinkDraft(event.target.value)}
              />
            </label>
            <button
              type="submit"
              className="workshop-btn"
              disabled={busy || !linkDraft.trim()}
            >
              {t("workshop-add-link")}
            </button>
          </form>

          <h3>{t("workshop-file-title")}</h3>
          <p className="workshop-help">{t("workshop-file-hint")}</p>
          <button
            type="button"
            className="workshop-btn"
            disabled={busy}
            onClick={() => void importTextFile()}
          >
            {t("workshop-file-pick")}
          </button>
        </section>

        {renderNote(current, "categorize")}
      </section>
    );
  }

  function renderScorePanel(current: Workshop) {
    return (
      <section className="workshop-score">
        <h2>{t("workshop-stage-score")}</h2>
        <div className="workshop-suggestion-box">
          <b>{t("workshop-guide-title")}</b>
          <p>{t("workshop-score-guide")}</p>
        </div>
        {current.ideas.length === 0 ? (
          <p className="workshop-help">{t("workshop-score-empty")}</p>
        ) : null}
        {current.ideas.map((idea) => (
          <p key={idea.id} className="workshop-score-idea">
            <button
              type="button"
              className={`workshop-chip${
                selectedIdeaId === idea.id ? " on" : ""
              }`}
              onClick={() => {
                setSelectedIdeaId(idea.id);
                setSelectedSection(null);
              }}
            >
              {idea.scored ? "✓ " : "• "}
              {idea.text}
            </button>
          </p>
        ))}
        {renderNote(current, "score_link")}
      </section>
    );
  }

  function renderChoosePanel(current: Workshop) {
    const candidates = current.ideas
      .filter((idea) => idea.scored && !idea.parked)
      .slice()
      .sort(
        (a, b) =>
          b.value - b.difficulty - (a.value - a.difficulty)
      );
    return (
      <section className="workshop-choose">
        <h2>{t("workshop-stage-choose")}</h2>
        <div className="workshop-suggestion-box">
          <b>{t("workshop-suggestion-title")}</b>
          <p>{t("workshop-choose-guide")}</p>
          <button
            type="button"
            className="workshop-btn"
            disabled={busy}
            onClick={() => void applySuggestedPick()}
          >
            {t("workshop-choose-suggested")}
          </button>
        </div>
        {candidates.length === 0 ? (
          <p className="workshop-help">{t("workshop-choose-empty")}</p>
        ) : null}
        {candidates.map((idea) => (
          <label key={idea.id} className="workshop-check">
            <input
              type="checkbox"
              checked={idea.picked}
              disabled={busy}
              onChange={(event) =>
                void setIdeaPicked(idea, event.target.checked)
              }
            />
            <span>
              {t("workshop-choose-item", {
                text: idea.text,
                value: idea.value,
                difficulty: idea.difficulty,
              })}
            </span>
          </label>
        ))}
        {renderNote(current, "choose", "workshop-note-placeholder-choose")}
      </section>
    );
  }

  function renderDesignPanel(current: Workshop) {
    return (
      <section className="workshop-design">
        <h2>{t("workshop-stage-design")}</h2>
        <div className="workshop-suggestion-box">
          <b>{t("workshop-suggestion-title")}</b>
          <p>{t("workshop-design-guide")}</p>
        </div>
        {SECTION_UI.map((spec, index) => (
          <p key={spec.key} className="workshop-section-line">
            <button
              type="button"
              className={`workshop-chip${
                sectionFilled(current, index) ? " on" : ""
              }${selectedSection === index ? " selected" : ""}`}
              onClick={() => {
                setSelectedSection(index);
                setSelectedIdeaId(null);
              }}
            >
              {sectionFilled(current, index) ? "✓ " : ""}
              {t(spec.titleKey)}
            </button>
          </p>
        ))}
        {renderNote(current, "design")}
      </section>
    );
  }

  function renderSectionTextEditor(
    current: Workshop,
    key: SectionKey,
    spec: SectionSpec
  ) {
    const draft = sectionDrafts[key] ?? current.section_texts[key] ?? "";
    const isDirty =
      draft.trim() !== (current.section_texts[key] ?? "").trim();
    function applySectionSuggestion(prefix: string): void {
      setSectionDrafts((drafts) => {
        const base = drafts[key] ?? current.section_texts[key] ?? "";
        const next =
          base && !base.endsWith("\n") ? `${base}\n${prefix}` : `${base}${prefix}`;
        return { ...drafts, [key]: next };
      });
    }
    return (
      <>
        {spec.chipKeys.length > 0 ? (
          <div className="workshop-suggestion-box">
            <b>{t("workshop-suggestion-title")}</b>
            <p>{t("workshop-section-suggestion-hint")}</p>
            <div className="workshop-chips">
              {spec.chipKeys.map((chipKey) => (
                <button
                  key={chipKey}
                  type="button"
                  className="workshop-chip"
                  onClick={() => applySectionSuggestion(t(chipKey))}
                >
                  {t(chipKey)}
                </button>
              ))}
            </div>
          </div>
        ) : null}
        <label className="workshop-field">
          <span>{t("workshop-section-text-label")}</span>
          <textarea
            aria-label={t(spec.titleKey)}
            value={draft}
            onChange={(event) =>
              setSectionDrafts((drafts) => ({
                ...drafts,
                [key]: event.target.value,
              }))
            }
          />
        </label>
        <div className="workshop-row">
          <button
            type="button"
            className="workshop-btn workshop-btn-primary"
            disabled={busy || !isDirty}
            onClick={() => void saveSection(key, draft)}
          >
            {t("workshop-section-save")}
          </button>
          {isDirty ? (
            <span className="workshop-unsaved">{t("workshop-unsaved")}</span>
          ) : null}
        </div>
      </>
    );
  }

  function renderPartsPanel(current: Workshop) {
    return (
      <div className="workshop-parts-panel">
        {current.parts.length === 0 ? (
          <p className="workshop-help">{t("workshop-parts-empty")}</p>
        ) : null}
        {current.parts.map((part) => {
          const draft = partDrafts[part.id] ?? part.text;
          const isDirty = draft.trim() !== part.text.trim();
          return (
            <div key={part.id} className="workshop-part">
              <label className="workshop-field">
                <span>{t("workshop-part-name-label")}</span>
                <input
                  aria-label={`${t("workshop-part-name-label")}: ${part.text}`}
                  value={draft}
                  onChange={(event) =>
                    setPartDrafts((drafts) => ({
                      ...drafts,
                      [part.id]: event.target.value,
                    }))
                  }
                />
              </label>
              <div className="workshop-row">
                <button
                  type="button"
                  className="workshop-btn"
                  disabled={busy || !draft.trim() || !isDirty}
                  onClick={() => void savePart(part)}
                >
                  {t("workshop-save-part")}
                </button>
                {isDirty ? (
                  <span className="workshop-unsaved">
                    {t("workshop-unsaved")}
                  </span>
                ) : null}
              </div>
              <label className="workshop-check">
                <input
                  type="checkbox"
                  checked={part.shared}
                  disabled={busy}
                  onChange={(event) =>
                    void setPartShared(part, event.target.checked)
                  }
                />
                <span>{t("workshop-part-shared-label")}</span>
              </label>
              <p
                className={
                  part.shared
                    ? "workshop-part-shared"
                    : "workshop-part-exclusive"
                }
              >
                {part.shared
                  ? t("workshop-part-shared")
                  : t("workshop-part-exclusive")}
              </p>
              <button
                type="button"
                className="workshop-btn workshop-btn-danger"
                disabled={busy}
                onClick={() => void removePart(part)}
              >
                {t("workshop-part-delete")}
              </button>
            </div>
          );
        })}

        <div className="workshop-part-add">
          <label className="workshop-field">
            <span>{t("workshop-part-placeholder")}</span>
            <input
              placeholder={t("workshop-part-placeholder")}
              value={newPartText}
              onChange={(event) => setNewPartText(event.target.value)}
            />
          </label>
          <label className="workshop-check">
            <input
              type="checkbox"
              checked={newPartShared}
              onChange={(event) => setNewPartShared(event.target.checked)}
            />
            <span>{t("workshop-part-shared-label")}</span>
          </label>
          <button
            type="button"
            className="workshop-btn workshop-btn-primary"
            disabled={busy || !newPartText.trim()}
            onClick={() => void addPart()}
          >
            {t("workshop-part-add")}
          </button>
        </div>
      </div>
    );
  }

  function renderSectionPanel(current: Workshop, index: number) {
    const spec = SECTION_UI[index];
    if (!spec) return null;
    return (
      <section className="workshop-section-panel">
        <h2>{t(spec.titleKey)}</h2>
        <p className="workshop-help">{t(spec.leadKey)}</p>
        {spec.key === "parts" ? (
          renderPartsPanel(current)
        ) : (
          renderSectionTextEditor(current, spec.key as SectionKey, spec)
        )}
        <button
          type="button"
          className="workshop-link-button"
          onClick={() => setSelectedSection(null)}
        >
          {t("workshop-back-to-design")}
        </button>
      </section>
    );
  }

  function renderOutputPanel(current: Workshop) {
    return (
      <section className="workshop-output">
        <h2>{t("workshop-stage-output")}</h2>
        <div className="workshop-suggestion-box">
          <b>{t("workshop-suggestion-title")}</b>
          <p>{t("workshop-output-guide")}</p>
        </div>
        {renderNote(current, "output", "workshop-note-placeholder-output")}
      </section>
    );
  }

  function renderTextModal(title: string, text: string) {
    return (
      <div
        className="workshop-overlay"
        role="dialog"
        aria-modal="true"
        aria-label={title}
      >
        <div className="workshop-modal">
          <h3>{title}</h3>
          <label className="workshop-field">
            <textarea
              className="workshop-output-text"
              aria-label={title}
              readOnly
              dir="auto"
              value={text}
            />
          </label>
          <div className="workshop-modal-actions">
            <button
              type="button"
              className="workshop-btn workshop-btn-primary"
              onClick={() => void copyOutput(text)}
            >
              {copied ? t("workshop-copied") : t("workshop-copy")}
            </button>
            <button type="button" className="workshop-btn" onClick={closeModal}>
              {t("workshop-close")}
            </button>
          </div>
        </div>
      </div>
    );
  }

  function renderModal() {
    if (!modal) return null;
    if (modal.kind === "report") {
      return renderTextModal(t("workshop-report-modal-title"), modal.text);
    }
    if (modal.kind === "build") {
      return renderTextModal(t("workshop-build-modal-title"), modal.text);
    }
    if (modal.kind === "compare") {
      return (
        <div
          className="workshop-overlay"
          role="dialog"
          aria-modal="true"
          aria-label={t("workshop-compare-title")}
        >
          <div className="workshop-modal">
            <h3>{t("workshop-compare-title")}</h3>
            <div className="workshop-compare-scroll">
              <table className="workshop-compare-table">
                <thead>
                  <tr>
                    <th scope="col">{t("workshop-compare-idea")}</th>
                    <th scope="col">{t("workshop-compare-tag")}</th>
                    <th scope="col">{t("workshop-compare-value")}</th>
                    <th scope="col">{t("workshop-compare-difficulty")}</th>
                    <th scope="col">{t("workshop-compare-difference")}</th>
                  </tr>
                </thead>
                <tbody>
                  {modal.rows.map((row) => (
                    <tr key={row.id}>
                      <td>
                        {row.text}
                        {!row.scored ? (
                          <small> {t("workshop-report-unscored")}</small>
                        ) : null}
                        {row.parked ? (
                          <small> {t("workshop-report-parked-marker")}</small>
                        ) : null}
                        {row.picked ? (
                          <small> {t("workshop-report-selected")}</small>
                        ) : null}
                      </td>
                      <td>{row.tag || t("workshop-report-untagged")}</td>
                      <td dir="ltr">{row.value}</td>
                      <td dir="ltr">{row.difficulty}</td>
                      <td dir="ltr">{row.difference}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
            <div className="workshop-modal-actions">
              <button
                type="button"
                className="workshop-btn"
                onClick={closeModal}
              >
                {t("workshop-close")}
              </button>
            </div>
          </div>
        </div>
      );
    }
    if (modal.kind === "convert") {
      if (!workshop) return null;
      const failedPlanId = modal.failedPlanId;
      const emptySections = SECTION_UI.filter(
        (_spec, index) => !sectionFilled(workshop, index)
      ).map((spec) => t(spec.titleKey));
      const partsText = workshop.parts.map((part) => part.text).join("، ");
      const locked = modal.busy || failedPlanId !== null;
      return (
        <div
          className="workshop-overlay"
          role="dialog"
          aria-modal="true"
          aria-label={t("workshop-convert-title")}
        >
          <div className="workshop-modal">
            <h3>{t("workshop-convert-title")}</h3>
            <label className="workshop-field">
              <span>{t("workshop-convert-name-label")}</span>
              <input
                aria-label={t("workshop-convert-name-label")}
                value={modal.title}
                disabled={locked}
                onChange={(event) =>
                  updateConvertModal({
                    title: event.target.value,
                    error: null,
                  })
                }
              />
            </label>
            <label className="workshop-field">
              <span>{t("workshop-convert-summary-label")}</span>
              <textarea
                aria-label={t("workshop-convert-summary-label")}
                value={modal.summary}
                disabled={locked}
                onChange={(event) =>
                  updateConvertModal({ summary: event.target.value })
                }
              />
            </label>
            <p>
              {workshop.parts.length > 0
                ? t("workshop-convert-parts", { parts: partsText })
                : t("workshop-convert-parts-empty")}
            </p>
            {emptySections.length > 0 ? (
              <p className="workshop-warning">
                {t("workshop-convert-empty-warning", {
                  sections: emptySections.join("، "),
                })}
              </p>
            ) : null}
            <label className="workshop-check">
              <input
                type="checkbox"
                checked={modal.confirmed}
                disabled={locked}
                onChange={(event) =>
                  updateConvertModal({ confirmed: event.target.checked })
                }
              />
              <span>{t("workshop-convert-confirm")}</span>
            </label>
            {!modal.title.trim() ? (
              <p className="workshop-error">
                {t("workshop-convert-title-required")}
              </p>
            ) : null}
            {modal.error ? (
              <p role="alert" className="workshop-error">
                {t(modal.error)}
              </p>
            ) : null}
            <div className="workshop-modal-actions">
              {failedPlanId ? (
                <button
                  type="button"
                  className="workshop-btn workshop-btn-primary"
                  disabled={modal.busy}
                  onClick={() => void retryRecordConversion(failedPlanId)}
                >
                  {t("workshop-convert-retry")}
                </button>
              ) : (
                <button
                  type="button"
                  className="workshop-btn workshop-btn-primary"
                  disabled={
                    modal.busy || !modal.confirmed || !modal.title.trim()
                  }
                  onClick={() => void confirmConvert()}
                >
                  {t("workshop-convert-create")}
                </button>
              )}
              <button
                type="button"
                className="workshop-btn"
                disabled={modal.busy}
                onClick={closeModal}
              >
                {t("workshop-close")}
              </button>
            </div>
          </div>
        </div>
      );
    }
    // Converted success modal.
    return (
      <div
        className="workshop-overlay"
        role="dialog"
        aria-modal="true"
        aria-label={t("workshop-convert-success-title", {
          title: modal.title,
        })}
      >
        <div className="workshop-modal">
          <h3>
            {t("workshop-convert-success-title", { title: modal.title })}
          </h3>
          <p>{t("workshop-convert-success-body")}</p>
          <div className="workshop-modal-actions">
            <button
              type="button"
              className="workshop-btn workshop-btn-primary"
              onClick={closeModal}
            >
              {t("workshop-close")}
            </button>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="home-page workshop-page" dir={textDirection(locale)}>
      <header className="workshop-topbar">
        <h1>{t("workshop-title")}</h1>
        <button type="button" className="workshop-btn" onClick={requestBack}>
          {t("workshop-back")}
        </button>
        <label className="workshop-check workshop-show-all">
          <input
            type="checkbox"
            checked={showAll}
            onChange={(event) => setShowAll(event.target.checked)}
          />
          <span>{t("workshop-show-all")}</span>
        </label>
        <button
          type="button"
          className="workshop-btn"
          data-g="3"
          hidden={!compareVisible}
          disabled={busy}
          onClick={() => void openCompare()}
        >
          {t("workshop-action-compare")}
        </button>
        <button
          type="button"
          className="workshop-btn"
          data-g="5"
          hidden={!outputVisible}
          disabled={busy}
          onClick={() => void openReport()}
        >
          {t("workshop-action-report")}
        </button>
        <button
          type="button"
          className="workshop-btn"
          data-g="5"
          hidden={!outputVisible}
          disabled={busy}
          onClick={() => void openBuild()}
        >
          {t("workshop-action-build")}
        </button>
        <button
          type="button"
          className="workshop-btn"
          data-g="5"
          hidden={!outputVisible}
          disabled={busy}
          onClick={() => void downloadMarkdown()}
        >
          {t("workshop-action-md")}
        </button>
        <button
          type="button"
          className="workshop-btn workshop-btn-primary"
          data-g="5"
          hidden={!outputVisible}
          disabled={busy}
          onClick={openConvertPreview}
        >
          {t("workshop-action-convert")}
        </button>
      </header>

      {state.status === "loading" ? (
        <p role="status" className="workshop-status">
          {t("workshop-loading")}
        </p>
      ) : state.status === "error" ? (
        <p role="alert" className="workshop-error">
          {t(errorKey(state.code))}
        </p>
      ) : workshop ? (
        <>
          <nav className="workshop-steps" aria-label={t("workshop-steps-label")}>
            {STAGE_KEYS.map((key, index) => {
              const stage = index + 1;
              const unlocked = stage <= effectiveReached;
              return (
                <button
                  key={key}
                  type="button"
                  data-stage={stage}
                  className={`workshop-step${stage === activeStage ? " current" : ""}${
                    unlocked ? "" : " locked"
                  }`}
                  disabled={!unlocked}
                  aria-current={stage === activeStage ? "step" : undefined}
                  title={unlocked ? undefined : t(LOCK_KEYS[index])}
                  onClick={() => {
                    if (!unlocked) return;
                    setActiveStage(stage);
                    clearSelection();
                  }}
                >
                  {stage}. {t(`workshop-stage-${key}`)}
                  {unlocked ? null : (
                    <span aria-hidden="true"> 🔒</span>
                  )}
                </button>
              );
            })}
          </nav>

          <div className="workshop-next" role="status">
            <span>
              {nextMessage ? t(nextMessage.key, nextMessage.args) : ""}
            </span>
            {effectiveReached > activeStage ? (
              <button
                type="button"
                className="workshop-btn workshop-btn-primary"
                onClick={() => {
                  setActiveStage(effectiveReached);
                  clearSelection();
                }}
              >
                {t("workshop-go-stage", {
                  stage: t(
                    `workshop-stage-${STAGE_KEYS[effectiveReached - 1]}`
                  ),
                })}
              </button>
            ) : null}
          </div>

          {error ? (
            <p role="alert" className="workshop-error">
              {t(error)}
            </p>
          ) : null}
          {notice ? (
            <p role="status" className="workshop-notice">
              {t(notice)}
            </p>
          ) : null}

          <main className="workshop-main">
            <div className="workshop-canvas-scroll">
              <div
                className="workshop-stage"
                style={{
                  width: STAGE_WIDTH,
                  height: workshopCanvasHeight(
                    workshop.ideas.length,
                    designLayout
                  ),
                }}
              >
                <svg
                  className="workshop-links"
                  width={STAGE_WIDTH}
                  height={workshopCanvasHeight(
                    workshop.ideas.length,
                    designLayout
                  )}
                  viewBox={`0 0 ${STAGE_WIDTH} ${workshopCanvasHeight(
                    workshop.ideas.length,
                    designLayout
                  )}`}
                  aria-hidden="true"
                >
                  {workshop.ideas.map((idea, index) => (
                    <path
                      key={`idea-link-${idea.id}`}
                      d={ideaLink(index, workshop.ideas.length, designLayout)}
                      opacity={0.35}
                    />
                  ))}
                  {effectiveReached >= 3
                    ? workshop.ideas.flatMap((idea, index) =>
                        idea.links.map((otherId) => {
                          const otherIndex = workshop.ideas.findIndex(
                            (other) => other.id === otherId
                          );
                          if (otherIndex < 0 || index >= otherIndex) return null;
                          return (
                            <path
                              key={`link-${idea.id}-${otherId}`}
                              className="workshop-link-line"
                              d={linkPath(
                                ideaPoint(
                                  index,
                                  workshop.ideas.length,
                                  designLayout
                                ),
                                ideaPoint(
                                  otherIndex,
                                  workshop.ideas.length,
                                  designLayout
                                )
                              )}
                            />
                          );
                        })
                      )
                    : null}
                  {designLayout
                    ? SECTION_POINTS.map((_point, index) => (
                        <path
                          key={`section-link-${index}`}
                          d={sectionLink(index)}
                        />
                      ))
                    : null}
                </svg>

                {designLayout
                  ? SECTION_UI.map((spec, index) => {
                      const point = sectionPoint(index);
                      const filled = sectionFilled(workshop, index);
                      return (
                        <button
                          key={`section-${spec.key}`}
                          type="button"
                          className={`workshop-node workshop-section-node${
                            filled ? " done" : ""
                          }${
                            selectedSection === index ? " selected" : ""
                          }`}
                          style={{ left: point.left, top: point.top }}
                          onClick={() => {
                            setSelectedSection(index);
                            setSelectedIdeaId(null);
                          }}
                        >
                          {t(spec.titleKey)}
                          <small>
                            {filled
                              ? t("workshop-section-done")
                              : t("workshop-section-empty")}
                          </small>
                        </button>
                      );
                    })
                  : null}

                {workshop.ideas.map((idea, index) => {
                  const point = ideaPoint(
                    index,
                    workshop.ideas.length,
                    designLayout
                  );
                  const metadata = [
                    effectiveReached >= 2 && idea.tag ? idea.tag : "",
                    effectiveReached >= 3 && idea.scored
                      ? t("workshop-score-summary", {
                          value: idea.value,
                          difficulty: idea.difficulty,
                        })
                      : "",
                    idea.parked ? t("workshop-parked-marker") : "",
                  ]
                    .filter(Boolean)
                    .join(" · ");
                  return (
                    <button
                      key={idea.id}
                      type="button"
                      className={`workshop-node workshop-idea-node${
                        selectedIdeaId === idea.id ? " selected" : ""
                      }${idea.parked ? " parked" : ""}${
                        effectiveReached >= 4 && idea.picked ? " picked" : ""
                      }`}
                      style={{ left: point.left, top: point.top }}
                      onClick={() => {
                        setSelectedIdeaId(idea.id);
                        setSelectedSection(null);
                      }}
                    >
                      <span className="workshop-node-text">{idea.text}</span>
                      {metadata ? <small>{metadata}</small> : null}
                    </button>
                  );
                })}
                <button
                  type="button"
                  className={`workshop-node workshop-core${
                    selectedIdeaId === null && selectedSection === null
                      ? " selected"
                      : ""
                  }`}
                  style={{ left: CORE_POINT.left, top: CORE_POINT.top }}
                  onClick={clearSelection}
                >
                  <b>{projectName}</b>
                  <small>{t("workshop-core-sub")}</small>
                </button>
              </div>
            </div>

            <aside
              className="workshop-side"
              aria-label={t("workshop-panel-label")}
            >
              {selectedIdea
                ? renderIdeaPanel(workshop, selectedIdea)
                : selectedSection !== null
                  ? renderSectionPanel(workshop, selectedSection)
                  : activeStage === 1
                    ? renderStartPanel(workshop)
                    : activeStage === 2
                      ? renderCategorizePanel(workshop)
                      : activeStage === 3
                        ? renderScorePanel(workshop)
                        : activeStage === 4
                          ? renderChoosePanel(workshop)
                          : activeStage === 5
                            ? renderDesignPanel(workshop)
                            : renderOutputPanel(workshop)}
            </aside>
          </main>
        </>
      ) : null}

      {renderModal()}
    </div>
  );
}

/**
 * The project's ideation workshop screen (ADR-0036): reads the existing
 * workshop with `workshop_load` (a read never creates the file) and runs all
 * stages inside the screen, gated by the sticky `reached` counter.
 */
export function WorkshopScreen({
  locale,
  projectId,
  projectName,
  onBack,
}: {
  locale: Locale;
  projectId: string;
  projectName: string;
  onBack: () => void;
}) {
  const [state, setState] = useState<WorkshopState>({ status: "loading" });

  useEffect(() => {
    let active = true;
    setState({ status: "loading" });
    if (!projectId) {
      setState({ status: "error", code: "project-not-found" });
      return () => {
        active = false;
      };
    }
    workshopLoad(projectId)
      .then((workshop) => {
        if (active) setState({ status: "ready", workshop });
      })
      .catch((error: unknown) => {
        if (!active) return;
        const code = error instanceof Error ? error.message : String(error);
        setState({ status: "error", code });
      });
    return () => {
      active = false;
    };
  }, [projectId]);

  return (
    <WorkshopPage
      locale={locale}
      projectId={projectId}
      projectName={projectName}
      state={state}
      onBack={onBack}
      onWorkshopChange={(workshop) =>
        setState({ status: "ready", workshop })
      }
    />
  );
}
