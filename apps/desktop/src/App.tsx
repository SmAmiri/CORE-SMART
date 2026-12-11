import { useEffect, useRef, useState } from "react";
import type { BoardCard } from "./generated/BoardCard";
import type { CellDiffView } from "./generated/CellDiffView";
import type { BoardView } from "./generated/BoardView";
import type { CockpitView } from "./generated/CockpitView";
import type { AppInfo } from "./generated/AppInfo";
import type { DecisionTarget } from "./generated/DecisionTarget";
import type { ProposalView } from "./generated/ProposalView";
import type { HubView } from "./generated/HubView";
import type { ProjectSummary } from "./generated/ProjectSummary";
import type { OpenedProject } from "./generated/OpenedProject";
import type { ReviewQueue } from "./generated/ReviewQueue";
import type { BindingInput } from "./generated/BindingInput";
import type { ManifestDraft } from "./generated/ManifestDraft";
import type { PackChoice } from "./generated/PackChoice";
import { getBoard } from "./board";
import { BoardPanel } from "./BoardPanel";
import { BoardSetup } from "./BoardSetup";
import {
  ActiveProject,
  IdeationNotice,
  ProjectStartCard,
  ProjectsScreen,
  type ProjectRowError,
} from "./ProjectsScreen";
import type { ProjectStart } from "./generated/ProjectStart";
import type { StartRequest } from "./generated/StartRequest";
import type { IdeationView } from "./generated/IdeationView";
import { IdeationSpace } from "./IdeationSpace";
import { getFolderBoard } from "./folderBoard";
import { askCompanion, getDecisionMemory, getSession } from "./m7";
import type { SessionView } from "./generated/SessionView";
import type { DecisionMemoryView } from "./generated/DecisionMemoryView";
import type { CompanionAnswer } from "./generated/CompanionAnswer";
import type { OnboardReport } from "./generated/OnboardReport";
import type { StatusPreview } from "./generated/StatusPreview";
import type { TableCandidate } from "./generated/TableCandidate";
import {
  candidateKey,
  diagnosticKey,
  diagnosticLabelKey,
  getDistinctStatuses,
  getOnboardPreview,
  getOnboardReport,
  reasonLabelKey,
  selectionFor,
  usableCandidates,
} from "./onboard";
import { bindingCounts } from "./hub";
import { anomalyKey, cockpitCounts, freshnessKey, getCockpit, slotKey } from "./cockpit";
import { bindingsForPacks, buildWizardManifest, exportWizardManifest, listWizardPacks, saveWizardManifest } from "./wizard";
import { CodeEditor } from "./CodeEditor";
import { DashboardPanel } from "./DashboardPanel";
import { getDashboard } from "./dashboard";
import type { DashboardView } from "./generated/DashboardView";
import {
  approveDecision,
  decisionTarget,
  proposeDecision,
  proposeStatus,
  rejectDecision,
  statusPreview,
} from "./decision";
import { CUSTOM_STATUS, formatCount, gitIndicatorMessage, gitIndicatorTone, originKey, statusChoices } from "./status";
import { DiffView } from "./DiffView";
import { auditKindKey, gitIndicator, reviewQueue, statusKey } from "./review";
import {
  applyDocumentLocale,
  DEFAULT_LOCALE,
  textDirection,
  translate,
  type Locale,
} from "./i18n";
import { AutoValue, BidiText, CodeValue, PathValue } from "./bidi";
import { getAppInfo } from "./ipc";
import { openWorkspace, pickDirectory } from "./workspace";
import {
  addExistingProject,
  ensureIdeation,
  ideationStatus,
  renameProject,
  startProject,
  updateProjectStart,
  createSessionGate,
  forgetProjectPath,
  listProjects,
  needsFolder,
  openSavedProject,
  projectErrorCode,
  projectErrorKey,
  reconnectProject,
} from "./projects";
import { searchOpen, searchRebuild, searchView } from "./search";
import { SearchPanel } from "./SearchPanel";
import type { SearchView } from "./generated/SearchView";
import type { SearchHitView } from "./generated/SearchHitView";

/**
 * One project's dashboard. The shell mounts it with a fresh key for every
 * project it opens, so no state of a previous project (search, board,
 * selections, drafts) survives a switch, and a response that arrives after
 * the switch lands on an unmounted component and changes nothing.
 */
/**
 * Projects CORE-SMART created, and folders without a manifest, open on the
 * ideation space (ADR-0032, proposed); other set-up projects keep opening on
 * their dashboard (ADR-0029).
 */
export function opensOnIdeation(view: HubView, project?: ProjectSummary): boolean {
  return !view.has_manifest || project?.origin === "created";
}

function Dashboard({
  locale,
  initialRoot,
  initialView,
  activeName,
  project,
  onChangeProject,
  onRename,
  onUpdateStart,
}: {
  locale: Locale;
  initialRoot: string;
  initialView: HubView;
  activeName: string;
  project?: ProjectSummary;
  onChangeProject: () => void;
  onRename?: (name: string) => void;
  onUpdateStart?: (start: ProjectStart) => void;
}) {
  const [view, setView] = useState<HubView>(initialView);
  const [rootPath] = useState<string | null>(initialRoot);
  const [bindingId, setBindingId] = useState("");
  const [target, setTarget] = useState<DecisionTarget | null>(null);
  const [draft, setDraft] = useState("");
  const [proposal, setProposal] = useState<ProposalView | null>(null);
  const [decisionError, setDecisionError] = useState<string | null>(null);
  const [review, setReview] = useState<ReviewQueue | null>(null);
  const [wizardOpen, setWizardOpen] = useState(false);
  const [packs, setPacks] = useState<PackChoice[]>([]);
  const [selectedPacks, setSelectedPacks] = useState<string[]>([]);
  const [bindings, setBindings] = useState<BindingInput[]>([]);
  const [projectName, setProjectName] = useState("");
  const [wizardLang, setWizardLang] = useState<Locale>("fa");
  const [manifestDraft, setManifestDraft] = useState<ManifestDraft | null>(null);
  const [wizardError, setWizardError] = useState<string | null>(null);
  const [cockpit, setCockpit] = useState<CockpitView | null>(null);
  const [cockpitError, setCockpitError] = useState<string | null>(null);
  const [screen, setScreen] = useState<
    "hub" | "dashboard" | "cockpit" | "board" | "onboard" | "folder-board" | "thinking" | "search" | "ideation"
  >(opensOnIdeation(initialView, project) ? "ideation" : "hub");
  const [board, setBoard] = useState<BoardView | null>(null);
  const [boardError, setBoardError] = useState<string | null>(null);
  const [setupOpen, setSetupOpen] = useState(false);
  const [folderBoard, setFolderBoard] = useState<BoardView | null>(null);
  const [folderBoardError, setFolderBoardError] = useState<string | null>(null);
  const [session, setSession] = useState<SessionView | null>(null);
  const [memory, setMemory] = useState<DecisionMemoryView | null>(null);
  const [question, setQuestion] = useState("");
  const [answer, setAnswer] = useState<CompanionAnswer | null>(null);
  const [thinkingError, setThinkingError] = useState<string | null>(null);
  const [onboardReport, setOnboardReport] = useState<OnboardReport | null>(null);
  const [onboardError, setOnboardError] = useState<string | null>(null);
  const [selectedTable, setSelectedTable] = useState("");
  const [statusHeader, setStatusHeader] = useState("");
  const [titleHeader, setTitleHeader] = useState("");
  const [distinct, setDistinct] = useState<StatusPreview | null>(null);
  const [onboardView, setOnboardView] = useState<BoardView | null>(null);
  const [onboardViewError, setOnboardViewError] = useState<string | null>(null);
  const [searchQuery, setSearchQuery] = useState("");
  const [searchData, setSearchData] = useState<SearchView | null>(null);
  const [searchLoading, setSearchLoading] = useState(false);
  const [searchError, setSearchError] = useState(false);
  const [searchMessage, setSearchMessage] = useState("");
  const [searchActive, setSearchActive] = useState(-1);
  const [selectedCard, setSelectedCard] = useState<BoardCard | null>(null);
  const [statusValue, setStatusValue] = useState("");
  const [customStatus, setCustomStatus] = useState("");
  const [statusReason, setStatusReason] = useState("");
  const [cellDiff, setCellDiff] = useState<CellDiffView | null>(null);
  const [statusError, setStatusError] = useState<string | null>(null);
  const [approval, setApproval] = useState<{ file: string; value: string } | null>(null);
  const [gitStates, setGitStates] = useState<Record<string, Awaited<ReturnType<typeof gitIndicator>>>>({});
  const [dashboard, setDashboard] = useState<DashboardView | null>(null);
  const [dashboardError, setDashboardError] = useState<string | null>(null);
  const [dashboardFile, setDashboardFile] = useState<{ relative: string; text: string } | null>(null);
  const [searchFile, setSearchFile] = useState<{ relative: string; text: string; line: number } | null>(null);
  const searchInput = useRef<HTMLInputElement>(null);


  // A set-up project opens on its dashboard (ADR-0029).
  // Ideation space (ADR-0031): read on open; created only on request.
  const [ideation, setIdeation] = useState<IdeationView | null>(null);
  const [ideationBusy, setIdeationBusy] = useState(false);
  useEffect(() => {
    if (!rootPath) return;
    void ideationStatus(rootPath)
      .then(setIdeation)
      .catch(() => setIdeation(null));
  }, [rootPath]);

  function handleCreateIdeation(): void {
    if (!rootPath) return;
    setIdeationBusy(true);
    void ensureIdeation(rootPath)
      .then(setIdeation)
      .catch(() => undefined)
      .finally(() => setIdeationBusy(false));
  }

  useEffect(() => {
    if (rootPath && initialView.has_manifest && !opensOnIdeation(initialView, project)) void loadDashboard(rootPath);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    function onShortcut(event: KeyboardEvent): void {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        setScreen("search");
        searchInput.current?.focus();
      }
    }
    document.addEventListener("keydown", onShortcut);
    return () => document.removeEventListener("keydown", onShortcut);
  }, []);

  useEffect(() => {
    if (!rootPath || !board || !selectedCard) {
      setCellDiff(null);
      return;
    }
    const value = statusValue === CUSTOM_STATUS ? customStatus.trim() : statusValue;
    if (!value) {
      setCellDiff(null);
      return;
    }
    let active = true;
    void statusPreview(
      rootPath,
      board.binding,
      selectedCard.row,
      value,
      board.kind === "frontmatter" ? selectedCard.relative : null
    )
      .then((preview) => {
        if (active) setCellDiff(preview);
      })
      .catch(() => {
        if (active) setCellDiff(null);
      });
    return () => {
      active = false;
    };
  }, [rootPath, board, selectedCard, statusValue, customStatus]);

  useEffect(() => {
    if (!rootPath || !bindingId) {
      setTarget(null);
      return;
    }
    let active = true;
    void decisionTarget(rootPath, bindingId)
      .then((loaded) => {
        if (!active) return;
        setTarget(loaded);
        setDraft(loaded.current);
        setProposal(null);
        setDecisionError(null);
      })
      .catch(() => {
        if (active) setDecisionError("failed");
      });
    return () => {
      active = false;
    };
  }, [rootPath, bindingId]);

  const writableBindings = view?.bindings.filter(
    (binding) => binding.kind === "field" || binding.kind === "table"
  ) ?? [];

  async function handleOpenWizard(): Promise<void> {
    if (!rootPath) return;
    try {
      const available = await listWizardPacks();
      const defaults = available.filter((pack) => pack.source === "builtin").map((pack) => pack.id);
      setPacks(available);
      setSelectedPacks(defaults);
      setBindings(bindingsForPacks(available, defaults));
      setWizardOpen(true);
      setManifestDraft(null);
      setWizardError(null);
    } catch {
      setWizardError("failed");
    }
  }

  async function handleBuildManifest(): Promise<void> {
    try {
      setManifestDraft(await buildWizardManifest(projectName, wizardLang, selectedPacks, bindings));
      setWizardError(null);
    } catch {
      setWizardError("failed");
    }
  }

  async function handleSaveManifest(): Promise<void> {
    if (!rootPath || !manifestDraft) return;
    try {
      await saveWizardManifest(rootPath, manifestDraft.text);
      setView(await openWorkspace(rootPath));
      setWizardError(null);
    } catch {
      setWizardError("failed");
    }
  }

  async function handleExportManifest(): Promise<void> {
    if (!rootPath || !manifestDraft) return;
    try {
      await exportWizardManifest(rootPath, manifestDraft.text);
      setView(await openWorkspace(rootPath));
      setWizardError(null);
    } catch {
      setWizardError("failed");
    }
  }

  function updateBinding(index: number, field: keyof BindingInput, value: string): void {
    setBindings((current) => current.map((row, position) => position === index ? { ...row, [field]: value } : row));
  }

  async function loadGitIndicator(proposalId: string): Promise<void> {
    if (!rootPath) return;
    try {
      const state = await gitIndicator(rootPath, proposalId);
      setGitStates((current) => ({ ...current, [proposalId]: state }));
    } catch {
      setGitStates((current) => {
        const next = { ...current };
        delete next[proposalId];
        return next;
      });
    }
  }

  function forgetGitIndicator(proposalId: string): void {
    setGitStates((current) => {
      const next = { ...current };
      delete next[proposalId];
      return next;
    });
  }

  async function handleReview(): Promise<void> {
    if (!rootPath) return;
    try {
      const queue = await reviewQueue(rootPath);
      setReview(queue);
      setDecisionError(null);
      await Promise.all(
        queue.items.filter((item) => item.status === "pending").map((item) => loadGitIndicator(item.id))
      );
    } catch {
      setDecisionError("failed");
    }
  }

  async function handleApproveFromReview(id: string): Promise<void> {
    if (!rootPath) return;
    try {
      const approved = await approveDecision(rootPath, id);
      setApproval({ file: approved.file, value: approved.value });
      forgetGitIndicator(id);
      setReview(await reviewQueue(rootPath));
      setView(await openWorkspace(rootPath));
      setDecisionError(null);
    } catch (error) {
      setDecisionError(typeof error === "string" ? error : "failed");
    }
  }

  function selectedStatusValue(): string {
    return statusValue === CUSTOM_STATUS ? customStatus.trim() : statusValue;
  }

  async function handleSelectCard(card: BoardCard): Promise<void> {
    setSelectedCard(card);
    setStatusValue("");
    setCustomStatus("");
    setStatusReason("");
    setCellDiff(null);
  }

  async function handleProposeStatus(): Promise<void> {
    if (!rootPath || !board || !selectedCard) return;
    const value = selectedStatusValue();
    if (!value || !statusReason.trim()) {
      setStatusError("missing-reason");
      return;
    }
    try {
      await proposeStatus(
        rootPath,
        board.binding,
        selectedCard.row,
        value,
        statusReason.trim(),
        board.kind === "frontmatter" ? selectedCard.relative : null
      );
      setStatusError(null);
      setApproval(null);
      setReview(await reviewQueue(rootPath));
    } catch {
      setStatusError("failed");
    }
  }

  async function handleRejectFromReview(id: string): Promise<void> {
    if (!rootPath) return;
    try {
      await rejectDecision(rootPath, id);
      setReview(await reviewQueue(rootPath));
      setDecisionError(null);
    } catch (error) {
      setDecisionError(typeof error === "string" ? error : "failed");
    }
  }

  async function handlePropose(): Promise<void> {
    if (!rootPath || !target) return;
    try {
      const created = await proposeDecision(rootPath, target.binding, draft);
      setProposal(created);
      setDecisionError(null);
      void loadGitIndicator(created.id);
    } catch {
      setDecisionError("failed");
    }
  }

  async function handleApprove(): Promise<void> {
    if (!rootPath || !proposal) return;
    const binding = proposal.binding;
    try {
      const approved = await approveDecision(rootPath, proposal.id);
      setApproval({ file: approved.file, value: approved.value });
      forgetGitIndicator(proposal.id);
      setProposal(null);
      setDecisionError(null);
      setView(await openWorkspace(rootPath));
      const refreshed = await decisionTarget(rootPath, binding);
      setTarget(refreshed);
      setDraft(refreshed.current);
    } catch (error) {
      setDecisionError(typeof error === "string" ? error : "failed");
    }
  }

  async function loadDashboard(root: string): Promise<void> {
    setDashboardFile(null);
    setScreen("dashboard");
    try {
      const [loaded, health] = await Promise.all([getDashboard(root), getCockpit(root).catch(() => null)]);
      setDashboard(loaded);
      setCockpit(health);
      setDashboardError(null);
    } catch {
      setDashboardError("failed");
    }
  }

  async function handleDashboardFile(relative: string): Promise<void> {
    if (!rootPath) return;
    try {
      setDashboardFile({ relative, text: await searchOpen(rootPath, relative) });
    } catch {
      setDashboardError("file");
    }
  }

  function handleDashboardTool(tool: "board" | "review" | "thinking" | "search" | "edit" | "cockpit"): void {
    if (tool === "board") void handleBoard();
    else if (tool === "review") { setScreen("hub"); void handleReview(); }
    else if (tool === "thinking") void handleThinking();
    else if (tool === "search") void handleSearchScreen();
    else if (tool === "cockpit") void handleCockpit();
    else setScreen("hub");
  }

  async function handleCockpit(): Promise<void> {
    if (!rootPath) return;
    try {
      setCockpit(await getCockpit(rootPath));
      setCockpitError(null);
      setScreen("cockpit");
    } catch {
      setCockpitError("failed");
      setScreen("cockpit");
    }
  }

  async function handleBoard(): Promise<void> {
    if (!rootPath) return;
    setBoard(null);
    setBoardError(null);
    setScreen("board");
    try {
      setBoard(await getBoard(rootPath));
    } catch {
      setBoardError("failed");
    }
  }

  async function handleSetupDone(): Promise<void> {
    setSetupOpen(false);
    if (!rootPath) return;
    try {
      setBoard(await getBoard(rootPath));
    } catch {
      setBoardError("failed");
    }
  }

  async function handleFolderBoard(): Promise<void> {
    if (!rootPath) return;
    setFolderBoard(null);
    setFolderBoardError(null);
    setScreen("folder-board");
    try {
      setFolderBoard(await getFolderBoard(rootPath));
    } catch {
      setFolderBoardError("failed");
    }
  }

  async function handleOnboard(): Promise<void> {
    if (!rootPath) return;
    setScreen("onboard");
    setOnboardReport(null);
    setOnboardError(null);
    setSelectedTable("");
    setStatusHeader("");
    setTitleHeader("");
    setDistinct(null);
    setOnboardView(null);
    setOnboardViewError(null);
    try {
      setOnboardReport(await getOnboardReport(rootPath));
    } catch {
      setOnboardError("failed");
    }
  }

  async function handleThinking(): Promise<void> {
    if (!rootPath) return;
    setSession(null);
    setMemory(null);
    setAnswer(null);
    setThinkingError(null);
    setScreen("thinking");
    try {
      setSession(await getSession(rootPath));
      setMemory(await getDecisionMemory(rootPath));
    } catch {
      setThinkingError("failed");
    }
  }

  async function handleSearch(): Promise<void> {
    if (!rootPath || !searchQuery.trim()) return;
    setSearchLoading(true);
    setSearchError(false);
    setSearchMessage("");
    try {
      setSearchData(await searchView(rootPath, searchQuery.trim()));
      setSearchActive(-1);
    } catch {
      setSearchError(true);
      setSearchData(null);
    } finally {
      setSearchLoading(false);
    }
  }

  async function handleSearchScreen(): Promise<void> {
    if (!rootPath) return;
    setScreen("search");
    setSearchFile(null);
    setSearchError(false);
    setSearchData(null);
    try {
      setSearchData(await searchView(rootPath, searchQuery.trim()));
    } catch {
      setSearchError(true);
    }
  }

  async function handleSearchRebuild(): Promise<void> {
    if (!rootPath) return;
    setSearchLoading(true);
    setSearchMessage("");
    try {
      setSearchMessage(await searchRebuild(rootPath));
      await handleSearch();
    } catch {
      setSearchError(true);
    } finally {
      setSearchLoading(false);
    }
  }

  async function handleOpenHit(hit: SearchHitView): Promise<void> {
    if (!rootPath) return;
    try {
      const text = await searchOpen(rootPath, hit.location.relative_path);
      setSearchFile({ relative: hit.location.relative_path, text, line: hit.location.line });
    } catch {
      setSearchMessage(translate(locale, "search-open-error"));
    }
  }

  function handleSearchBack(): void {
    setSearchFile(null);
    setScreen("hub");
  }

  async function handleAsk(): Promise<void> {
    if (!rootPath || !question.trim()) return;
    setAnswer(null);
    setThinkingError(null);
    try {
      setAnswer(await askCompanion(rootPath, question.trim()));
    } catch {
      setThinkingError("companion");
    }
  }

  function currentCandidate(): TableCandidate | null {
    return (
      onboardReport?.candidates.find((item) => candidateKey(item) === selectedTable) ?? null
    );
  }

  function selectTable(candidate: TableCandidate): void {
    setSelectedTable(candidateKey(candidate));
    setStatusHeader(candidate.status_hint ?? "");
    setTitleHeader(
      candidate.headers.find((header) => header.toLowerCase() === "title") ?? ""
    );
    setDistinct(null);
    setOnboardView(null);
    setOnboardViewError(null);
  }

  async function handleCount(): Promise<void> {
    const candidate = currentCandidate();
    if (!rootPath || !candidate || !statusHeader) return;
    setDistinct(null);
    setOnboardView(null);
    try {
      setDistinct(
        await getDistinctStatuses(rootPath, selectionFor(candidate, statusHeader, titleHeader))
      );
      setOnboardViewError(null);
    } catch {
      setOnboardViewError("count");
    }
  }

  async function handleRender(): Promise<void> {
    const candidate = currentCandidate();
    if (!rootPath || !candidate || !statusHeader) return;
    setOnboardView(null);
    setOnboardViewError(null);
    try {
      setOnboardView(
        await getOnboardPreview(rootPath, selectionFor(candidate, statusHeader, titleHeader))
      );
    } catch {
      setOnboardViewError("preview");
    }
  }

  return (
        <section className="shell-status">
          <ActiveProject locale={locale} name={activeName} />
          {project && onRename && onUpdateStart ? (
            <ProjectStartCard
              locale={locale}
              project={project}
              onRename={onRename}
              onUpdateStart={onUpdateStart}
            />
          ) : null}
          <IdeationNotice
            locale={locale}
            view={ideation}
            busy={ideationBusy}
            onCreate={handleCreateIdeation}
          />
          <h2>
            {view.has_manifest ? (
              <AutoValue>{view.name}</AutoValue>
            ) : (
              <BidiText
                locale={locale}
                id="error-manifest-not-found"
                args={{ file: "coresmart.toml" }}
                dirs={{ file: "ltr" }}
              />
            )}
          </h2>
          <button type="button" onClick={onChangeProject}>
            {translate(locale, "action-change-project")}
          </button>
          {view.has_manifest ? (
            <button type="button" onClick={() => void handleReview()}>
              {translate(locale, "action-review")}
            </button>
          ) : null}
          {view.has_manifest && rootPath ? (
            <button type="button" onClick={() => void loadDashboard(rootPath)}>
              {translate(locale, "action-dashboard")}
            </button>
          ) : null}
          {view.has_manifest ? (
            <button type="button" onClick={() => void handleCockpit()}>
              {translate(locale, "action-cockpit")}
            </button>
          ) : null}
          {/* Always reachable: the project's ideation board (ADR-0032, proposed). */}
          <button
            type="button"
            className={screen === "ideation" ? "is-current" : undefined}
            onClick={() => setScreen("ideation")}
          >
            {translate(locale, "action-ideation")}
          </button>
          {/* Always reachable: a folder without a manifest sets up a board here. */}
          <button type="button" onClick={() => void handleBoard()}>
            {translate(locale, "action-board")}
          </button>
          {view.has_manifest ? (
            <button type="button" onClick={() => void handleFolderBoard()}>
              {translate(locale, "action-folder-board")}
            </button>
          ) : null}
          {view.has_manifest ? (
            <button type="button" onClick={() => void handleThinking()}>
              {translate(locale, "action-thinking")}
            </button>
          ) : null}
          <button type="button" onClick={() => void handleOpenWizard()}>
            {translate(locale, "action-new-manifest")}
          </button>
          <button type="button" onClick={() => void handleSearchScreen()}>
            {translate(locale, "action-search")}
          </button>
          <button type="button" onClick={() => void handleOnboard()}>
            {translate(locale, "action-onboard")}
          </button>
          {view.has_manifest && screen !== "dashboard" && screen !== "ideation" ? (
            <div>
              <p>
                <BidiText
                  locale={locale}
                  id="hub-binding-count"
                  args={{ present: bindingCounts(view).present, missing: bindingCounts(view).missing }}
                />
              </p>
              <h3>{translate(locale, "hub-bindings")}</h3>
              <ul>
                {view.bindings.map((binding) => (
                  <li key={binding.id}>
                    <CodeValue>{binding.id}</CodeValue> · <CodeValue>{binding.kind}</CodeValue> ·{" "}
                    <PathValue>{binding.relative}</PathValue> ·{" "}
                    {translate(locale, binding.present ? "status-ok" : "status-missing")}
                  </li>
                ))}
              </ul>
              <h3>{translate(locale, "hub-diagnostics")}</h3>
              {view.diagnostics.length === 0 ? (
                <p>{translate(locale, "hub-no-diagnostics")}</p>
              ) : (
                <ul>
                  {view.diagnostics.map((diagnostic) => (
                    <li key={diagnostic}>
                      <AutoValue>{diagnostic}</AutoValue>
                    </li>
                  ))}
                </ul>
              )}
              {writableBindings.length > 0 ? (
                <section className="decision-form">
                  <h3>{translate(locale, "decision-title")}</h3>
                  <label>
                    {translate(locale, "decision-binding")}
                    <select value={bindingId} onChange={(event) => setBindingId(event.target.value)}>
                      {writableBindings.map((binding) => (
                        <option key={binding.id} value={binding.id}>
                          <CodeValue>{binding.id}</CodeValue> (<CodeValue>{binding.kind}</CodeValue>)
                        </option>
                      ))}
                    </select>
                  </label>
                  <CodeEditor key={bindingId} value={draft} dir={textDirection(locale)} onChange={setDraft} />
                  <h4>{translate(locale, "decision-preview")}</h4>
                  <DiffView before={target?.current ?? ""} after={draft} />
                  <button type="button" onClick={() => void handlePropose()}>
                    {translate(locale, "action-propose")}
                  </button>
                  {proposal ? (
                    <div>
                      <p>
                        {translate(locale, "decision-created")} <CodeValue>{proposal.id}</CodeValue> ·{" "}
                        <CodeValue>{proposal.base_hash.slice(0, 8)}</CodeValue>
                      </p>
                      {gitStates[proposal.id] ? <p className={`git-indicator tone-${gitIndicatorTone(gitStates[proposal.id].state)}`} role="status"><bdi dir="auto">{gitIndicatorMessage(locale, gitStates[proposal.id])}</bdi></p> : null}
                      <button type="button" onClick={() => void handleApprove()}>
                        {translate(locale, "action-approve")}
                      </button>
                    </div>
                  ) : null}
                  {decisionError ? (
                    <p role="alert">{translate(locale, "error-decision-" + decisionError)}</p>
                  ) : null}
                </section>
              ) : null}
            {review ? (
              <section className="review-queue">
                <h3>{translate(locale, "review-title")}</h3>
                {approval ? (
                  <p role="status" className="approval-confirmation">
                    <BidiText
                      locale={locale}
                      id="approve-confirmation"
                      args={approval}
                      dirs={{ file: "ltr" }}
                    />
                  </p>
                ) : null}
                <h4>{translate(locale, "review-proposals")}</h4>
                {review.items.length === 0 ? (
                  <p>{translate(locale, "review-empty")}</p>
                ) : (
                  <ul>
                    {review.items.map((item) => (
                      <li key={item.id}>
                        <CodeValue>{item.id}</CodeValue> · <PathValue>{item.binding}</PathValue> ·{" "}
                        {translate(locale, statusKey(item.status))} ·{" "}
                        {translate(locale, originKey(item.origin))}
                        {item.preview ? (
                          <span>
                            {" "}
                            · <AutoValue>{item.preview}</AutoValue>
                          </span>
                        ) : null}
                        {item.reason ? (
                          <span>
                            {" "}
                            · {translate(locale, "review-reason")}: <AutoValue>{item.reason}</AutoValue>
                          </span>
                        ) : null}
                        {item.status === "pending" ? (
                          <>
                            {gitStates[item.id] ? <p className={`git-indicator tone-${gitIndicatorTone(gitStates[item.id].state)}`} role="status"><bdi dir="auto">{gitIndicatorMessage(locale, gitStates[item.id])}</bdi></p> : null}
                            <button type="button" onClick={() => void handleApproveFromReview(item.id)}>
                              {translate(locale, "action-approve")}
                            </button>
                            <button type="button" onClick={() => void handleRejectFromReview(item.id)}>
                              {translate(locale, "action-reject")}
                            </button>
                          </>
                        ) : null}
                      </li>
                    ))}
                  </ul>
                )}
                <h4>{translate(locale, "review-audit")}</h4>
                <ul>
                  {review.audit.map((entry) => (
                    <li key={entry.proposal_id + entry.kind + entry.timestamp}>
                      {translate(locale, auditKindKey(entry.kind))} ·{" "}
                      <CodeValue>{entry.proposal_id}</CodeValue> ·{" "}
                      <PathValue>{entry.binding}</PathValue> ·{" "}
                      {translate(locale, originKey(entry.origin))}
                    </li>
                  ))}
                </ul>
                {decisionError ? (
                  <p role="alert">{translate(locale, "error-decision-" + decisionError)}</p>
                ) : null}
              </section>
            ) : null}
            </div>
          ) : null}
            {wizardOpen ? (
              <section className="wizard">
                <h3>{translate(locale, "wizard-title")}</h3>
                <label>
                  {translate(locale, "wizard-name")}
                  <input value={projectName} onChange={(event) => setProjectName(event.target.value)} />
                </label>
                <label>
                  {translate(locale, "wizard-lang")}
                  <select value={wizardLang} onChange={(event) => setWizardLang(event.target.value as Locale)}>
                    <option value="fa">fa</option>
                    <option value="en">en</option>
                  </select>
                </label>
                <h4>{translate(locale, "wizard-packs")}</h4>
                <ul>
                  {packs.map((pack) => (
                    <li key={pack.source + pack.id}>
                      <label>
                        <input
                          type="checkbox"
                          checked={selectedPacks.includes(pack.id)}
                          onChange={(event) => setSelectedPacks((current) => event.target.checked ? [...current, pack.id] : current.filter((id) => id !== pack.id))}
                        />
                        <CodeValue>{pack.id}</CodeValue> <CodeValue>{pack.version}</CodeValue> (
                        <CodeValue>{pack.source}</CodeValue>)
                      </label>
                    </li>
                  ))}
                </ul>
                <h4>{translate(locale, "wizard-bindings")}</h4>
                {bindings.length === 0 ? (
                  <p>{translate(locale, "wizard-empty")}</p>
                ) : (
                  <ul>
                    {bindings.map((row, index) => (
                      <li key={row.id}>
                        <CodeValue>{row.id}</CodeValue> (<CodeValue>{row.kind}</CodeValue>)
                        <input
                          aria-label={row.id}
                          value={row.path}
                          placeholder={row.kind === "folder" ? "folder" : "file.md"}
                          onChange={(event) => updateBinding(index, "path", event.target.value)}
                        />
                      </li>
                    ))}
                  </ul>
                )}
                <button type="button" onClick={() => void handleBuildManifest()}>
                  {translate(locale, "wizard-build")}
                </button>
                {manifestDraft ? (
                  <div>
                    <pre dir="ltr">{manifestDraft.text}</pre>
                    <button type="button" onClick={() => void handleSaveManifest()}>
                      {translate(locale, "wizard-save")}
                    </button>
                    <button type="button" onClick={() => void handleExportManifest()}>
                      {translate(locale, "wizard-export")}
                    </button>
                  </div>
                ) : null}
                {wizardError ? <p role="alert">{translate(locale, "error-wizard")}</p> : null}
              </section>
            ) : null}
            {screen === "board" ? (
              <section className="board">
                <h3>{translate(locale, "board-title")}</h3>
                <button type="button" onClick={() => setScreen("hub")}>
                  {translate(locale, "hub-back")}
                </button>
                <BoardPanel
                  view={board}
                  error={boardError}
                  loading={board === null}
                  locale={locale}
                  onSelectCard={(card) => void handleSelectCard(card)}
                  selectedId={selectedCard?.id ?? null}
                  onSetupBoard={() => setSetupOpen(true)}
                />
                {setupOpen && rootPath ? (
                  <BoardSetup root={rootPath} locale={locale} onDone={() => void handleSetupDone()} />
                ) : null}
                {board && board.state === "valid" && board.binding ? (
                  <section className="decision-form status-form">
                    <h4>{translate(locale, "status-change-title")}</h4>
                    <p className="help">{translate(locale, "status-help-select")}</p>
                    {selectedCard ? (
                      <p>
                        {translate(locale, "status-selected")} <AutoValue>{selectedCard.title}</AutoValue>
                      </p>
                    ) : (
                      <p>{translate(locale, "status-select-hint")}</p>
                    )}
                    <label>
                      {translate(locale, "status-new-value")}
                      <select
                        value={statusValue}
                        onChange={(event) => setStatusValue(event.target.value)}
                      >
                        <option value="">{translate(locale, "status-choose")}</option>
                        {statusChoices(board).map((choice) => (
                          <option key={choice} value={choice}>
                            <AutoValue>{choice}</AutoValue>
                          </option>
                        ))}
                        <option value={CUSTOM_STATUS}>
                          {translate(locale, "status-custom")}
                        </option>
                      </select>
                    </label>
                    {statusValue === CUSTOM_STATUS ? (
                      <label>
                        {translate(locale, "status-custom-value")}
                        <input
                          type="text"
                          value={customStatus}
                          onChange={(event) => setCustomStatus(event.target.value)}
                        />
                      </label>
                    ) : null}
                    <p className="help">{translate(locale, "status-help-value")}</p>
                    <label>
                      {translate(locale, "status-reason")}
                      <textarea
                        value={statusReason}
                        onChange={(event) => setStatusReason(event.target.value)}
                      />
                    </label>
                    <p className="help">{translate(locale, "status-help-reason")}</p>
                    <h4>{translate(locale, "status-preview")}</h4>
                    {cellDiff ? (
                      <DiffView before={cellDiff.before} after={cellDiff.after} live />
                    ) : (
                      <div className="diff" dir="ltr" aria-live="polite" />
                    )}
                    <p className="help">{translate(locale, "status-help-preview")}</p>
                    <button
                      type="button"
                      disabled={!selectedCard || !selectedStatusValue() || !statusReason.trim()}
                      onClick={() => void handleProposeStatus()}
                    >
                      {translate(locale, "status-create-proposal")}
                    </button>
                    {statusError ? (
                      <p role="alert">{translate(locale, "error-status-" + statusError)}</p>
                    ) : null}
                  </section>
                ) : null}
              </section>
            ) : null}
            {screen === "folder-board" ? (
              <section className="board">
                <h3>{translate(locale, "folder-board-title")}</h3>
                <button type="button" onClick={() => setScreen("hub")}>
                  {translate(locale, "hub-back")}
                </button>
                <BoardPanel
                  view={folderBoard}
                  error={folderBoardError}
                  loading={folderBoard === null}
                  locale={locale}
                />
              </section>
            ) : null}
            {screen === "onboard" ? (
              <section className="board">
                <h3>{translate(locale, "onboard-title")}</h3>
                <button type="button" onClick={() => setScreen("hub")}>
                  {translate(locale, "hub-back")}
                </button>
                {onboardError ? <p role="alert">{translate(locale, "onboard-error")}</p> : null}
                {onboardReport === null ? (
                  <p role="status">{translate(locale, "onboard-loading")}</p>
                ) : (
                  <div>
                    <p>
                      <BidiText
                        locale={locale}
                        id="onboard-scanned"
                        args={{ count: onboardReport.scanned_files }}
                      />
                    </p>
                    <p>
                      <BidiText
                        locale={locale}
                        id="onboard-candidates"
                        args={{ count: usableCandidates(onboardReport).length }}
                      />
                    </p>
                    {onboardReport.truncated ? (
                      <p role="status">{translate(locale, "onboard-truncated")}</p>
                    ) : null}
                    <ul>
                      {usableCandidates(onboardReport).map((item) => (
                        <li key={candidateKey(item)}>
                          <button type="button" onClick={() => selectTable(item)}>
                            <PathValue>{item.relative}</PathValue> ·{" "}
                            <CodeValue>{formatCount(locale, item.line)}</CodeValue> ·{" "}
                            <BidiText
                              locale={locale}
                              id="onboard-rows"
                              args={{ count: item.rows }}
                            />
                          </button>
                          <ul>
                            {item.reasons.map((reason) => (
                              <li key={reason}>{translate(locale, reasonLabelKey(reason))}</li>
                            ))}
                          </ul>
                        </li>
                      ))}
                    </ul>
                    {usableCandidates(onboardReport).length === 0 ? (
                      <p role="status">{translate(locale, "onboard-no-candidates")}</p>
                    ) : null}
                    {currentCandidate() ? (
                      <div>
                        <label>
                          {translate(locale, "onboard-status-column")}
                          <select
                            value={statusHeader}
                            onChange={(event) => {
                              setStatusHeader(event.target.value);
                              setDistinct(null);
                              setOnboardView(null);
                            }}
                          >
                            <option value="">{translate(locale, "onboard-none")}</option>
                            {currentCandidate()?.headers.map((header) => (
                              <option key={header} value={header}>
                                <AutoValue>{header}</AutoValue>
                              </option>
                            ))}
                          </select>
                        </label>
                        <label>
                          {translate(locale, "onboard-title-column")}
                          <select
                            value={titleHeader}
                            onChange={(event) => {
                              setTitleHeader(event.target.value);
                              setDistinct(null);
                              setOnboardView(null);
                            }}
                          >
                            <option value="">{translate(locale, "onboard-none")}</option>
                            {currentCandidate()?.headers.map((header) => (
                              <option key={header} value={header}>
                                <AutoValue>{header}</AutoValue>
                              </option>
                            ))}
                          </select>
                        </label>
                        <button type="button" disabled={!statusHeader} onClick={() => void handleCount()}>
                          {translate(locale, "onboard-count")}
                        </button>
                        {distinct ? (
                          <p role="status">
                            <BidiText
                              locale={locale}
                              id="onboard-distinct"
                              args={{ distinct: distinct.distinct, rows: distinct.rows }}
                            />
                          </p>
                        ) : null}
                        <button type="button" disabled={!statusHeader} onClick={() => void handleRender()}>
                          {translate(locale, "onboard-render")}
                        </button>
                        <p>{translate(locale, "onboard-temporary-note")}</p>
                        {onboardViewError ? (
                          <p role="alert">
                            {translate(
                              locale,
                              onboardViewError === "count" ? "onboard-count-error" : "onboard-preview-error"
                            )}
                          </p>
                        ) : null}
                        <BoardPanel view={onboardView} error={null} loading={false} locale={locale} />
                      </div>
                    ) : null}
                    {onboardReport.diagnostics.length > 0 ? (
                      <div>
                        <h4>{translate(locale, "hub-diagnostics")}</h4>
                        <ul>
                          {Array.from(
                            new Map(
                              onboardReport.diagnostics.map((item) => [diagnosticKey(item), item])
                            ).values()
                          ).map((item) => (
                            <li key={diagnosticKey(item)}>
                              {translate(locale, diagnosticLabelKey(item.code))} ·{" "}
                              {item.relative ? (
                                <PathValue>
                                  {item.relative}
                                  {item.line > 0 ? ":" + formatCount(locale, item.line) : ""}
                                </PathValue>
                              ) : (
                                <AutoValue>{translate(locale, "onboard-workspace")}</AutoValue>
                              )}
                            </li>
                          ))}
                        </ul>
                      </div>
                    ) : null}
                  </div>
                )}
              </section>
            ) : null}
            {screen === "thinking" ? (
              <section className="board">
                <h3>{translate(locale, "thinking-title")}</h3>
                <button type="button" onClick={() => setScreen("hub")}>
                  {translate(locale, "hub-back")}
                </button>
                {thinkingError ? <p role="alert">{translate(locale, "thinking-error")}</p> : null}
                {session?.steps.map((step, index) => (
                  <p key={step.id}>
                    <CodeValue>{formatCount(locale, index + 1)}</CodeValue>.{" "}
                    {translate(locale, step.prompt_key)}
                    {step.focus_slot ? (
                      <>
                        {" "}
                        · <CodeValue>{step.focus_slot}</CodeValue>
                      </>
                    ) : null}
                  </p>
                ))}
                <h4>{translate(locale, "thinking-memory")}</h4>
                <ul>
                  {memory?.records.map((record) => (
                    <li key={record.id}>
                      <AutoValue>{record.title}</AutoValue> ·{" "}
                      <PathValue>
                        {record.relative}:{formatCount(locale, record.line)}
                      </PathValue>
                    </li>
                  ))}
                </ul>
                <label>
                  {translate(locale, "thinking-question")}
                  <input value={question} onChange={(event) => setQuestion(event.target.value)} />
                </label>
                <button type="button" disabled={!question.trim()} onClick={() => void handleAsk()}>
                  {translate(locale, "thinking-ask")}
                </button>
                {answer ? (
                  <div>
                    <p>{translate(locale, answer.mode === "ai" ? "thinking-mode-ai" : "thinking-mode-offline")}</p>
                    <p>
                      <AutoValue>{answer.text}</AutoValue>
                    </p>
                    <ul>
                      {answer.citations.map((item) => (
                        <li key={item}>
                          <AutoValue>{item}</AutoValue>
                        </li>
                      ))}
                    </ul>
                    <p>{translate(locale, "thinking-no-apply")}</p>
                  </div>
                ) : null}
              </section>
            ) : null}
            {screen === "ideation" && rootPath ? (
              <IdeationSpace
                locale={locale}
                root={rootPath}
                ideation={ideation}
                ideationBusy={ideationBusy}
                onCreateFolders={handleCreateIdeation}
              />
            ) : null}
            {screen === "search" ? (
              <section className="board">
                {searchFile ? (
                  <div>
                    <h4>
                      <PathValue>{searchFile.relative}</PathValue>
                    </h4>
                    <button type="button" onClick={() => setSearchFile(null)}>
                      {translate(locale, "search-back-results")}
                    </button>
                    <CodeEditor
                      value={searchFile.text}
                      dir={textDirection(locale)}
                      line={searchFile.line}
                      readOnly
                      onChange={() => undefined}
                    />
                  </div>
                ) : (
                  <SearchPanel
                    locale={locale}
                    root={rootPath ?? ""}
                    query={searchQuery}
                    onQuery={setSearchQuery}
                    view={searchData}
                    loading={searchLoading}
                    error={searchError}
                    message={searchMessage}
                    active={searchActive}
                    onActive={setSearchActive}
                    onSearch={() => void handleSearch()}
                    onRebuild={() => void handleSearchRebuild()}
                    onOpen={(hit) => void handleOpenHit(hit)}
                    onBack={handleSearchBack}
                    inputRef={searchInput}
                  />
                )}
              </section>
            ) : null}
            {screen === "dashboard" ? (
              <div className="dashboard-screen">
                {dashboardError ? (
                  <p role="alert">{translate(locale, "error-dashboard-" + dashboardError)}</p>
                ) : null}
                {dashboardFile ? (
                  <div>
                    <h4>
                      <PathValue>{dashboardFile.relative}</PathValue>
                    </h4>
                    <button type="button" onClick={() => setDashboardFile(null)}>
                      {translate(locale, "hub-back")}
                    </button>
                    <CodeEditor value={dashboardFile.text} dir={textDirection(locale)} readOnly onChange={() => undefined} />
                  </div>
                ) : dashboard ? (
                  <DashboardPanel
                    locale={locale}
                    projectName={view.name}
                    view={dashboard}
                    cockpit={cockpit}
                    onOpenFile={(relative) => void handleDashboardFile(relative)}
                    onTool={handleDashboardTool}
                    onRefresh={() => { if (rootPath) void loadDashboard(rootPath); }}
                  />
                ) : null}
              </div>
            ) : null}
            {screen === "cockpit" ? (
              <section className="cockpit">
                <h3>{translate(locale, "cockpit-title")}</h3>
                <button type="button" onClick={() => setScreen("hub")}>
                  {translate(locale, "hub-back")}
                </button>
                {cockpitError ? <p role="alert">{translate(locale, "error-cockpit-failed")}</p> : null}
                {cockpit && cockpit.has_manifest ? (
                  <div>
                    <p>
                      <BidiText
                        locale={locale}
                        id="cockpit-counts"
                        args={cockpitCounts(cockpit)}
                      />
                    </p>
                    <ul>
                      {cockpit.slots.map((slot) => (
                        <li key={slot.id}>
                          <b>{translate(locale, slotKey(slot.id))}</b>
                          {" · "}{translate(locale, freshnessKey(slot.freshness))}
                          {" · "}
                          <BidiText
                            locale={locale}
                            id="cockpit-entries"
                            args={{ count: slot.entries }}
                          />
                          {slot.date ? (
                            <>
                              {" · "}
                              <BidiText
                                locale={locale}
                                id="cockpit-date"
                                args={{ date: slot.date }}
                                dirs={{ date: "ltr" }}
                              />
                            </>
                          ) : null}
                          {slot.anomalies.length > 0 ? (
                            <ul>
                              {slot.anomalies.map((code) => (
                                <li key={code}>{translate(locale, anomalyKey(code))}</li>
                              ))}
                            </ul>
                          ) : null}
                        </li>
                      ))}
                    </ul>
                    <h4>{translate(locale, "hub-diagnostics")}</h4>
                    {cockpit.anomalies.length === 0 ? (
                      <p>{translate(locale, "hub-no-diagnostics")}</p>
                    ) : (
                      <ul>
                        {cockpit.anomalies.map((code) => (
                          <li key={code}>{translate(locale, anomalyKey(code))}</li>
                        ))}
                      </ul>
                    )}
                  </div>
                ) : (
                  <BidiText
                    locale={locale}
                    id="error-manifest-not-found"
                    args={{ file: "coresmart.toml" }}
                    dirs={{ file: "ltr" }}
                  />
                )}
              </section>
            ) : null}
        </section>
  );
}

type Active = { key: number; opened: OpenedProject };

/**
 * The shell: the project list, the language switch and the one dashboard of
 * the active project. Every open or switch takes a ticket from the session
 * gate; a result whose ticket is stale is dropped, so a slow response for one
 * project can never replace the project the user chose after it.
 */
export function App() {
  const [locale, setLocale] = useState<Locale>(DEFAULT_LOCALE);
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [projects, setProjects] = useState<ProjectSummary[]>([]);
  const [active, setActive] = useState<Active | null>(null);
  const [busy, setBusy] = useState(false);
  const [rowError, setRowError] = useState<ProjectRowError | null>(null);
  const [listError, setListError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const gate = useRef(createSessionGate());

  async function refreshProjects(): Promise<void> {
    try {
      setProjects(await listProjects());
    } catch (error) {
      setListError(projectErrorKey(error));
    }
  }

  useEffect(() => {
    let mounted = true;
    void getAppInfo()
      .then((value) => {
        if (mounted) setInfo(value);
      })
      .catch(() => undefined);
    void listProjects()
      .then((items) => {
        if (mounted) setProjects(items);
      })
      .catch((error) => {
        if (mounted) setListError(projectErrorKey(error));
      });
    return () => {
      mounted = false;
    };
  }, []);

  // The document root owns lang and dir, not only the app container: the
  // browser, native controls and screen readers all read it from there.
  useEffect(() => {
    applyDocumentLocale(locale);
  }, [locale]);

  function resetMessages(): void {
    setRowError(null);
    setListError(null);
    setNotice(null);
  }

  /** Run one project-opening call; apply it only if it is still current. */
  async function run(
    call: () => Promise<OpenedProject | null>,
    onError: (error: unknown) => void
  ): Promise<void> {
    const ticket = gate.current.next();
    resetMessages();
    setBusy(true);
    try {
      const opened = await call();
      if (!gate.current.isCurrent(ticket)) return;
      if (opened) setActive({ key: ticket, opened });
    } catch (error) {
      if (gate.current.isCurrent(ticket)) onError(error);
    } finally {
      if (gate.current.isCurrent(ticket)) {
        setBusy(false);
        await refreshProjects();
      }
    }
  }

  function rowFailure(project: ProjectSummary) {
    return (error: unknown) => {
      const code = projectErrorCode(error);
      setRowError({ id: project.id, key: projectErrorKey(error), reselect: needsFolder(code) });
    };
  }

  function handleAddExisting(remember: boolean): void {
    void run(async () => {
      const path = await pickDirectory();
      return path ? addExistingProject(path, remember) : null;
    }, (error) => setListError(projectErrorKey(error)));
  }

  function handleReselect(project: ProjectSummary, remember: boolean): void {
    void run(async () => {
      const path = await pickDirectory();
      return path ? reconnectProject(project.id, path, remember) : null;
    }, rowFailure(project));
  }

  function handleOpen(project: ProjectSummary, remember: boolean): void {
    if (!project.path_saved) {
      // No saved location: ask for the folder, as the user chose.
      handleReselect(project, remember);
      return;
    }
    void run(() => openSavedProject(project.id), rowFailure(project));
  }

  function handleForget(project: ProjectSummary): void {
    resetMessages();
    void forgetProjectPath(project.id)
      .then(() => {
        setNotice(translate(locale, "projects-forgotten", { name: project.name }));
        return refreshProjects();
      })
      .catch(rowFailure(project));
  }

  function handleStart(request: StartRequest, parent: string, remember: boolean): void {
    void run(
      () => startProject(parent, request, locale, remember),
      (error) => setListError(projectErrorKey(error))
    );
  }

  /** Replace the open project's summary without remounting its dashboard. */
  function updateActive(summary: ProjectSummary): void {
    setActive((current) =>
      current && current.opened.project.id === summary.id
        ? { ...current, opened: { ...current.opened, project: summary } }
        : current
    );
  }

  function handleRename(project: ProjectSummary, name: string): void {
    resetMessages();
    void renameProject(project.id, name)
      .then((summary) => {
        updateActive(summary);
        return refreshProjects();
      })
      .catch((error) => {
        if (active) setNotice(translate(locale, projectErrorKey(error)));
        else rowFailure(project)(error);
      });
  }

  function handleUpdateStart(project: ProjectSummary, start: ProjectStart): void {
    void updateProjectStart(project.id, start)
      .then((summary) => {
        updateActive(summary);
        return refreshProjects();
      })
      .catch((error) => setNotice(translate(locale, projectErrorKey(error))));
  }

  function handleChangeProject(): void {
    // A new ticket makes every pending open stale before the list returns.
    gate.current.next();
    setBusy(false);
    setActive(null);
    resetMessages();
    void refreshProjects();
  }

  return (
    <main className="shell" dir={textDirection(locale)} lang={locale}>
      <header className="shell-header">
        <h1>{translate(locale, "app-name")}</h1>
        <p>{translate(locale, "app-tagline")}</p>
        <label className="language-switch">
          {translate(locale, "language-label")}
          <select value={locale} onChange={(event) => setLocale(event.target.value as Locale)}>
            <option value="fa">{translate(locale, "language-fa")}</option>
            <option value="en">{translate(locale, "language-en")}</option>
          </select>
        </label>
      </header>
      {active === null ? (
        <div>
          <ProjectsScreen
            locale={locale}
            projects={projects}
            busy={busy}
            rowError={rowError}
            error={listError}
            notice={notice}
            onAddExisting={handleAddExisting}
            onOpen={handleOpen}
            onReselect={handleReselect}
            onForget={handleForget}
            onRename={handleRename}
            onPickLocation={pickDirectory}
            onStart={handleStart}
          />
          {info ? (
            <p>
              <CodeValue>{info.version}</CodeValue>
            </p>
          ) : null}
        </div>
      ) : (
        <Dashboard
          key={active.key}
          locale={locale}
          initialRoot={active.opened.path}
          initialView={active.opened.view}
          activeName={active.opened.project.name}
          project={active.opened.project}
          onChangeProject={handleChangeProject}
          onRename={(name) => handleRename(active.opened.project, name)}
          onUpdateStart={(start) => handleUpdateStart(active.opened.project, start)}
        />
      )}
    </main>
  );
}
