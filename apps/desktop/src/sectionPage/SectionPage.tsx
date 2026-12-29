import { useEffect, useId, useRef, useState } from "react";
import { localeTag, textDirection, translate, type Locale } from "../i18n";
import {
  linkRoleLabel,
  openDecisionCount,
  openProblemCount,
  openTaskCount,
  partEffectiveStatus,
  partStatusLabel,
  targetEffectiveStatus,
  verdictLabel,
  type CloseTaskInput,
  type DecisionPatch,
  type DesignSummary,
  type ItemPatch,
  type LinkRole,
  type NewDecisionInput,
  type NewItemInput,
  type NewLinkInput,
  type NewProblemInput,
  type NewSubPartInput,
  type NewTaskInput,
  type Part,
  type PartStatus,
  type ProblemPatch,
  type SubPartPatch,
  type TaskPatch,
  type Verdict,
} from "../designIdeation/model";
import { SECTION_PAGE_CSS } from "./styles";

const LINK_ROLES: LinkRole[] = ["reference", "work", "evidence", "archive"];
const MANUAL_STATUSES: PartStatus[] = ["empty", "working", "done"];

export interface SectionPageProps {
  projectName: string;
  designName: string;
  activeDesignId: string;
  part: Part;
  parts: Part[];
  designs: DesignSummary[];
  error: string | null;
  onDismissError?: () => void;
  onSelectPart: (partId: string) => void;
  onOpenIdeation: () => void;
  onHome?: () => void;
  onAddSubPart: (input: NewSubPartInput) => Promise<string | null>;
  onUpdateSubPart: (subPartId: string, patch: SubPartPatch) => void;
  onDeleteSubPart: (subPartId: string) => Promise<boolean>;
  onSetStatus: (subPartId: string | null, status: PartStatus) => Promise<boolean>;
  onAddItem: (subPartId: string | null, input: NewItemInput) => Promise<boolean>;
  onUpdateItem: (itemId: string, patch: ItemPatch, subPartId: string | null) => void;
  onDeleteItem: (itemId: string, subPartId: string | null) => Promise<boolean>;
  onAddTask: (subPartId: string | null, input: NewTaskInput) => Promise<boolean>;
  onUpdateTask: (taskId: string, patch: TaskPatch, subPartId: string | null) => void;
  onDeleteTask: (taskId: string, subPartId: string | null) => Promise<boolean>;
  onReorderTasks: (subPartId: string | null, orderedIds: string[]) => Promise<boolean>;
  onSetCurrentTask: (taskId: string, subPartId: string | null) => Promise<boolean>;
  onCloseTask: (
    taskId: string,
    input: CloseTaskInput,
    subPartId: string | null
  ) => Promise<boolean>;
  onReopenTask: (taskId: string, subPartId: string | null) => Promise<boolean>;
  onAddDecision: (
    subPartId: string | null,
    input: NewDecisionInput
  ) => Promise<boolean>;
  onUpdateDecision: (
    decisionId: string,
    patch: DecisionPatch,
    subPartId: string | null
  ) => void;
  onToggleDecision: (
    decisionId: string,
    done: boolean,
    subPartId: string | null
  ) => Promise<boolean>;
  onDeleteDecision: (
    decisionId: string,
    subPartId: string | null
  ) => Promise<boolean>;
  onAddProblem: (
    subPartId: string | null,
    input: NewProblemInput
  ) => Promise<boolean>;
  onUpdateProblem: (
    problemId: string,
    patch: ProblemPatch,
    subPartId: string | null
  ) => void;
  onToggleProblem: (
    problemId: string,
    done: boolean,
    subPartId: string | null
  ) => Promise<boolean>;
  onDeleteProblem: (
    problemId: string,
    subPartId: string | null
  ) => Promise<boolean>;
  onAddLink: (
    subPartId: string | null,
    input: NewLinkInput
  ) => Promise<boolean>;
  onDeleteLink: (
    linkId: string,
    subPartId: string | null
  ) => Promise<boolean>;
  locale?: Locale;
}

type GroupKey = "items" | "task" | "ask" | "prob" | "link";
type CloseFormState = {
  taskId: string;
  verdict: Verdict | null;
  result: string;
  evidence: string;
  error: string;
};

function Leaf({
  status,
  shared,
  width,
}: {
  status: PartStatus;
  shared: boolean;
  width: number;
}) {
  const rawId = useId();
  const clipId = `sp-leaf-${rawId.replace(/[^a-zA-Z0-9_-]/g, "")}`;
  const p = status === "done" ? 1 : status === "working" ? 0.5 : 0;
  const stroke = shared ? "#9a4d06" : "#2f5d3a";
  const fill = status === "done" ? "#2f5d3a" : "#a9cc58";
  const rib = status === "done" ? "#a9cc58" : stroke;
  const d = "M60 6 C112 50 112 112 60 154 C8 112 8 50 60 6 Z";
  return (
    <svg
      width={width}
      height={Math.round(width * 1.35)}
      viewBox="0 0 120 160"
      aria-hidden="true"
    >
      <defs>
        <clipPath id={clipId}>
          <rect x="0" y={160 - 160 * p} width="120" height={160 * p} />
        </clipPath>
      </defs>
      <path d={d} fill="#fff" />
      <path d={d} fill={fill} clipPath={`url(#${clipId})`} />
      <path d={d} fill="none" stroke={stroke} strokeWidth="6" />
      <path
        d="M60 154 L60 50"
        stroke={rib}
        strokeWidth="3"
        fill="none"
        opacity="0.7"
      />
    </svg>
  );
}

/**
 * Presentational section page. It owns transient UI only (selected subpart,
 * open groups, drafts, close form, two-step delete); all data and persistence
 * live in SectionScreen behind the DesignIdeationPort.
 */
export function SectionPage(props: SectionPageProps) {
  const {
    projectName,
    designName,
    activeDesignId,
    part,
    parts,
    designs,
    error,
    onDismissError,
    onSelectPart,
    onOpenIdeation,
    onHome,
    onAddSubPart,
    onUpdateSubPart,
    onDeleteSubPart,
    onSetStatus,
    onAddItem,
    onUpdateItem,
    onDeleteItem,
    onAddTask,
    onUpdateTask,
    onDeleteTask,
    onReorderTasks,
    onSetCurrentTask,
    onCloseTask,
    onReopenTask,
    onAddDecision,
    onUpdateDecision,
    onToggleDecision,
    onDeleteDecision,
    onAddProblem,
    onUpdateProblem,
    onToggleProblem,
    onDeleteProblem,
    onAddLink,
    onDeleteLink,
    locale = "fa",
  } = props;

  const [selectedSubPartId, setSelectedSubPartId] = useState<string | null>(null);
  const [openGroups, setOpenGroups] = useState<Record<GroupKey, boolean>>({
    task: true,
    items: false,
    ask: false,
    prob: false,
    link: false,
  });
  const [deleteKey, setDeleteKey] = useState<string | null>(null);
  const [closeForm, setCloseForm] = useState<CloseFormState | null>(null);
  const [submittingClose, setSubmittingClose] = useState(false);

  const [newSubPart, setNewSubPart] = useState("");
  const [itemName, setItemName] = useState("");
  const [itemDescription, setItemDescription] = useState("");
  const [newTask, setNewTask] = useState("");
  const [newDecision, setNewDecision] = useState("");
  const [newProblem, setNewProblem] = useState("");
  const [linkRole, setLinkRole] = useState<LinkRole>("reference");
  const [linkName, setLinkName] = useState("");
  const [linkTarget, setLinkTarget] = useState("");

  const topRef = useRef<HTMLDivElement>(null);
  const coreRef = useRef<HTMLButtonElement>(null);
  const buttonRefs = useRef(new Map<string, HTMLButtonElement>());
  const [vinePaths, setVinePaths] = useState<{ d: string; width: number }[]>([]);
  const [svgSize, setSvgSize] = useState({ width: 0, height: 0 });

  useEffect(() => {
    setSelectedSubPartId(null);
    setDeleteKey(null);
    setCloseForm(null);
    setItemName("");
    setItemDescription("");
    setNewTask("");
    setNewDecision("");
    setNewProblem("");
    setLinkName("");
    setLinkTarget("");
    setNewSubPart("");
  }, [part.id]);

  useEffect(() => {
    if (
      selectedSubPartId &&
      !part.subParts.some((sub) => sub.id === selectedSubPartId)
    ) {
      setSelectedSubPartId(null);
    }
  }, [part.subParts, selectedSubPartId]);

  useEffect(() => {
    setDeleteKey(null);
    setCloseForm(null);
    setItemName("");
    setItemDescription("");
    setNewTask("");
    setNewDecision("");
    setNewProblem("");
    setLinkName("");
    setLinkTarget("");
  }, [selectedSubPartId]);

  useEffect(() => {
    if (typeof window === "undefined") return;
    function draw(): void {
      const top = topRef.current;
      const core = coreRef.current;
      if (!top || !core) return;
      if (parts.length > 7) {
        setVinePaths([]);
        return;
      }
      const T = top.getBoundingClientRect();
      const C = core.getBoundingClientRect();
      const isNarrow = window.innerWidth < 760;
      const cx = C.left + C.width / 2 - T.left;
      const cy = C.bottom - T.top;
      const widthFor = (id: string): number => (id === part.id ? 5 : 3);
      const nextPaths: { d: string; width: number }[] = [];
      if (!isNarrow) {
        for (const entry of parts) {
          const button = buttonRefs.current.get(entry.id);
          if (!button) continue;
          const r = button.getBoundingClientRect();
          const bx = r.left + r.width / 2 - T.left;
          const by = r.top - T.top;
          const k = (by - cy) * 0.6;
          nextPaths.push({
            d: `M${cx} ${cy} C${cx} ${cy + k} ${bx} ${by - k} ${bx} ${by}`,
            width: widthFor(entry.id),
          });
        }
      } else {
        const sx = T.width - 14;
        const lastButton = buttonRefs.current.get(parts[parts.length - 1]?.id ?? "");
        if (lastButton) {
          const last = lastButton.getBoundingClientRect();
          const lastY = last.top + last.height / 2 - T.top;
          nextPaths.push({
            d: `M${cx} ${cy} C${cx} ${cy + 24} ${sx} ${cy + 8} ${sx} ${cy + 32} L${sx} ${lastY}`,
            width: 3,
          });
          for (const entry of parts) {
            const button = buttonRefs.current.get(entry.id);
            if (!button) continue;
            const r = button.getBoundingClientRect();
            const y = r.top + r.height / 2 - T.top;
            nextPaths.push({
              d: `M${sx} ${y} L${r.right - T.left} ${y}`,
              width: widthFor(entry.id),
            });
          }
        }
      }
      setSvgSize({ width: T.width, height: T.height });
      setVinePaths(nextPaths);
    }
    draw();
    window.addEventListener("resize", draw);
    let observer: ResizeObserver | null = null;
    if (typeof ResizeObserver !== "undefined" && topRef.current) {
      observer = new ResizeObserver(draw);
      observer.observe(topRef.current);
    }
    return () => {
      window.removeEventListener("resize", draw);
      observer?.disconnect();
    };
  }, [parts, part.id]);

  const selectedSubPart =
    part.subParts.find((sub) => sub.id === selectedSubPartId) ?? null;
  const targetSubPartId = selectedSubPart ? selectedSubPart.id : null;
  const scope = selectedSubPart ?? part;
  const shared = part.usedByDesignIds.length > 1;
  const otherDesignNames = designs
    .filter(
      (design) =>
        design.id !== activeDesignId &&
        part.usedByDesignIds.includes(design.id)
    )
    .map((design) => design.name);
  const missingOtherIds = part.usedByDesignIds
    .filter(
      (id) =>
        id !== activeDesignId &&
        !designs.some((design) => design.id === id)
    );
  const sharedWith = [...otherDesignNames, ...missingOtherIds];
  const partStatus = partEffectiveStatus(part);
  const autoStatus = selectedSubPart
    ? selectedSubPart.tasks.length > 0
    : part.tasks.length > 0 || part.subParts.some((sub) => sub.tasks.length > 0);
  const statusForText = targetEffectiveStatus(part, targetSubPartId);
  const manualStatus = selectedSubPart ? selectedSubPart.status : part.status;

  function toggleGroup(key: GroupKey, open: boolean): void {
    setOpenGroups((previous) =>
      previous[key] === open ? previous : { ...previous, [key]: open }
    );
  }

  async function runDelete(key: string, action: () => Promise<boolean>): Promise<void> {
    if (deleteKey !== key) {
      setDeleteKey(key);
      return;
    }
    const ok = await action();
    setDeleteKey(null);
    if (ok) setCloseForm(null);
  }

  async function submitSubPart(): Promise<void> {
    const name = newSubPart.trim();
    if (!name) return;
    const id = await onAddSubPart({ name, description: "" });
    if (id) {
      setNewSubPart("");
      setSelectedSubPartId(id);
    }
  }

  async function submitItem(): Promise<void> {
    const name = itemName.trim();
    if (!name) return;
    const ok = await onAddItem(targetSubPartId, {
      name,
      description: itemDescription.trim(),
    });
    if (ok) {
      setItemName("");
      setItemDescription("");
    }
  }

  async function submitTask(): Promise<void> {
    const name = newTask.trim();
    if (!name) return;
    const ok = await onAddTask(targetSubPartId, { name });
    if (ok) setNewTask("");
  }

  async function submitDecision(): Promise<void> {
    const text = newDecision.trim();
    if (!text) return;
    const ok = await onAddDecision(targetSubPartId, { text, answer: "" });
    if (ok) setNewDecision("");
  }

  async function submitProblem(): Promise<void> {
    const text = newProblem.trim();
    if (!text) return;
    const ok = await onAddProblem(targetSubPartId, { text, answer: "" });
    if (ok) setNewProblem("");
  }

  async function submitLink(): Promise<void> {
    const name = linkName.trim();
    if (!name) return;
    const ok = await onAddLink(targetSubPartId, {
      role: linkRole,
      name,
      target: linkTarget.trim(),
    });
    if (ok) {
      setLinkName("");
      setLinkTarget("");
    }
  }

  async function moveTask(index: number, delta: number): Promise<void> {
    const target = index + delta;
    if (target < 0 || target >= scope.tasks.length) return;
    const ids = scope.tasks.map((task) => task.id);
    [ids[index], ids[target]] = [ids[target], ids[index]];
    await onReorderTasks(targetSubPartId, ids);
  }

  async function submitClose(taskId: string): Promise<void> {
    if (!closeForm || closeForm.taskId !== taskId || submittingClose) return;
    const result = closeForm.result.trim();
    const evidence = closeForm.evidence.trim();
    if (!closeForm.verdict) {
      setCloseForm({
        ...closeForm,
        error: "sp-close-form-verdict-required",
      });
      return;
    }
    if (
      closeForm.verdict === "pass" &&
      !(result.length > 0 && evidence.length > 0)
    ) {
      setCloseForm({
        ...closeForm,
        error: "sp-close-form-pass-required",
      });
      return;
    }
    setSubmittingClose(true);
    const ok = await onCloseTask(
      taskId,
      { verdict: closeForm.verdict, result, evidence },
      targetSubPartId
    );
    setSubmittingClose(false);
    if (ok) setCloseForm(null);
  }

  function renderDeleteButton(
    key: string,
    label: string,
    action: () => Promise<boolean>,
    className = "sp-btn sp-sm"
  ) {
    const armed = deleteKey === key;
    return (
      <button
        type="button"
        className={className}
        onClick={() => void runDelete(key, action)}
      >
        {armed ? translate(locale, "sp-confirm-delete") : label}
      </button>
    );
  }

  const linkRoleRows = (role: LinkRole) => {
    const roleLinks = scope.links.filter((link) => link.role === role);
    if (roleLinks.length === 0) return null;
    const rows = roleLinks.map((link) => {
      const external = /^https?:\/\//i.test(link.target);
      return (
        <div key={link.id} className="sp-tcard">
          {external ? (
            <a href={link.target} target="_blank" rel="noopener noreferrer">
              {link.name}
            </a>
          ) : (
            <span>
              {link.name}
              {link.target ? ` — ${link.target}` : ""}
            </span>
          )}
          <div className="sp-row">
            {renderDeleteButton(
              `link:${link.id}`,
              translate(locale, "sp-delete"),
              () => onDeleteLink(link.id, targetSubPartId)
            )}
          </div>
        </div>
      );
    });
    if (role === "archive") {
      return (
        <details key={role}>
          <summary>{linkRoleLabel(role, locale)}</summary>
          {rows}
        </details>
      );
    }
    return (
      <div key={role} className="sp-link-role">
        <small>{linkRoleLabel(role, locale)}</small>
        {rows}
      </div>
    );
  };

  const itemsGroup = (
    <details
      className="sp-fold"
      open={openGroups.items}
      onToggle={(event) => toggleGroup("items", event.currentTarget.open)}
    >
      <summary>
        {selectedSubPart
          ? translate(locale, "sp-subpart-items-title")
          : translate(locale, "sp-part-items-title")}
        {scope.items.length ? ` (${scope.items.length})` : ""}
      </summary>
      {scope.items.length === 0 ? (
        <div className="sp-empty">
          {translate(locale, "sp-items-empty")}
        </div>
      ) : (
        scope.items.map((item) => (
          <div key={item.id} className="sp-item">
            <input
              aria-label={translate(locale, "sp-name")}
              dir="auto"
              value={item.name}
              onChange={(event) =>
                onUpdateItem(item.id, { name: event.target.value }, targetSubPartId)
              }
            />
            <input
              aria-label={translate(locale, "sp-description")}
              dir="auto"
              placeholder={translate(locale, "sp-short-description")}
              value={item.description}
              onChange={(event) =>
                onUpdateItem(
                  item.id,
                  { description: event.target.value },
                  targetSubPartId
                )
              }
            />
            {renderDeleteButton(
              `item:${item.id}`,
              "×",
              () => onDeleteItem(item.id, targetSubPartId),
              "sp-x"
            )}
          </div>
        ))
      )}
      <div className="sp-item">
        <input
          aria-label={translate(locale, "sp-new-item-name")}
          placeholder={translate(locale, "sp-item-name-placeholder")}
          dir="auto"
          value={itemName}
          onChange={(event) => setItemName(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault();
              void submitItem();
            }
          }}
        />
        <input
          aria-label={translate(locale, "sp-short-description")}
          placeholder={translate(locale, "sp-new-item-description-placeholder")}
          dir="auto"
          value={itemDescription}
          onChange={(event) => setItemDescription(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault();
              void submitItem();
            }
          }}
        />
        <button
          type="button"
          className="sp-btn sp-sm"
          onClick={() => void submitItem()}
        >
          {translate(locale, "sp-add")}
        </button>
      </div>
    </details>
  );

  const tasksGroup = (
    <details
      className="sp-fold"
      open={openGroups.task}
      onToggle={(event) => toggleGroup("task", event.currentTarget.open)}
    >
      <summary>
        {translate(locale, "sp-tasks-title")}
        {openTaskCount(scope.tasks) ? ` (${openTaskCount(scope.tasks)})` : ""}
      </summary>
      {scope.tasks.map((task, index) => {
        const now = task.current && !task.done;
        const statusLine = task.done
          ? translate(locale, "sp-task-done")
          : now
            ? translate(locale, "sp-task-current")
            : translate(locale, "sp-task-upcoming");
        const gate = task.verdict ? verdictLabel(task.verdict, locale) : "";
        const detail = task.verdict
          ? [gate, task.result, task.evidence].filter(Boolean).join(" · ")
          : "";
        return (
          <div
            key={task.id}
            className={`sp-tcard${now ? " sp-now" : ""}`}
          >
            <input
              aria-label={translate(locale, "sp-task-name")}
              placeholder={translate(locale, "sp-task-name")}
              dir="auto"
              value={task.name}
              onChange={(event) =>
                onUpdateTask(task.id, { name: event.target.value }, targetSubPartId)
              }
            />
            <small>
              {statusLine}
              {detail ? ` · ${detail}` : ""}
            </small>
            {now ? (
              <input
                aria-label={translate(locale, "sp-current-point")}
                placeholder={translate(
                  locale,
                  "sp-current-point-placeholder"
                )}
                dir="auto"
                value={task.currentPoint}
                onChange={(event) =>
                  onUpdateTask(
                    task.id,
                    { currentPoint: event.target.value },
                    targetSubPartId
                  )
                }
              />
            ) : null}
            <div className="sp-row">
              {task.done ? (
                <button
                  type="button"
                  className="sp-btn sp-sm"
                  onClick={() => void onReopenTask(task.id, targetSubPartId)}
                >
                  {translate(locale, "sp-reopen")}
                </button>
              ) : now ? (
                <button
                  type="button"
                  className="sp-btn sp-sm"
                  onClick={() =>
                    setCloseForm({
                      taskId: task.id,
                      verdict: null,
                      result: "",
                      evidence: "",
                      error: "",
                    })
                  }
                >
                  {translate(locale, "sp-close-task")}
                </button>
              ) : (
                <button
                  type="button"
                  className="sp-btn sp-sm"
                  onClick={() => void onSetCurrentTask(task.id, targetSubPartId)}
                >
                  {translate(locale, "sp-make-current")}
                </button>
              )}
              <button
                type="button"
                className="sp-btn sp-sm"
                disabled={index === 0}
                aria-label={translate(locale, "sp-move-up")}
                onClick={() => void moveTask(index, -1)}
              >
                ↑
              </button>
              <button
                type="button"
                className="sp-btn sp-sm"
                disabled={index === scope.tasks.length - 1}
                aria-label={translate(locale, "sp-move-down")}
                onClick={() => void moveTask(index, 1)}
              >
                ↓
              </button>
              {renderDeleteButton(
                `task:${task.id}`,
                translate(locale, "sp-delete"),
                () => onDeleteTask(task.id, targetSubPartId)
              )}
            </div>
            {closeForm && closeForm.taskId === task.id ? (
              <div className="sp-close-form">
                <input
                  aria-label={translate(locale, "sp-result")}
                  placeholder={translate(locale, "sp-result-placeholder")}
                  dir="auto"
                  value={closeForm.result}
                  onChange={(event) =>
                    setCloseForm({
                      ...closeForm,
                      result: event.target.value,
                      error: "",
                    })
                  }
                />
                <input
                  aria-label={translate(locale, "sp-evidence")}
                  placeholder={translate(locale, "sp-evidence-placeholder")}
                  dir="auto"
                  value={closeForm.evidence}
                  onChange={(event) =>
                    setCloseForm({
                      ...closeForm,
                      evidence: event.target.value,
                      error: "",
                    })
                  }
                />
                <div className="sp-row">
                  {(["pass", "more", "stop"] as Verdict[]).map((verdict) => (
                    <button
                      key={verdict}
                      type="button"
                      className="sp-btn sp-sm"
                      aria-pressed={closeForm.verdict === verdict}
                      onClick={() =>
                        setCloseForm({
                          ...closeForm,
                          verdict,
                          error: "",
                        })
                      }
                    >
                      {verdictLabel(verdict, locale)}
                    </button>
                  ))}
                </div>
                {closeForm.error ? (
                  <p role="alert">{translate(locale, closeForm.error)}</p>
                ) : null}
                <div className="sp-row">
                  <button
                    type="button"
                    className="sp-btn sp-sm"
                    disabled={submittingClose}
                    onClick={() => void submitClose(task.id)}
                  >
                    {translate(locale, "sp-record-decision")}
                  </button>
                  <button
                    type="button"
                    className="sp-btn sp-sm"
                    onClick={() => setCloseForm(null)}
                  >
                    {translate(locale, "sp-cancel")}
                  </button>
                </div>
              </div>
            ) : null}
          </div>
        );
      })}
      <div className="sp-item">
        <input
          aria-label={translate(locale, "sp-new-task")}
          placeholder={translate(locale, "sp-new-task")}
          dir="auto"
          value={newTask}
          onChange={(event) => setNewTask(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault();
              void submitTask();
            }
          }}
        />
        <button
          type="button"
          className="sp-btn sp-sm"
          onClick={() => void submitTask()}
        >
          {translate(locale, "sp-add")}
        </button>
      </div>
    </details>
  );

  const decisionsGroup = (
    <details
      className="sp-fold"
      open={openGroups.ask}
      onToggle={(event) => toggleGroup("ask", event.currentTarget.open)}
    >
      <summary>
        {translate(locale, "sp-decisions-title")}
        {openDecisionCount(scope.decisions)
          ? ` (${openDecisionCount(scope.decisions)})`
          : ""}
      </summary>
      {scope.decisions.map((decision) => (
        <div key={decision.id} className="sp-tcard">
          <input
            aria-label={translate(locale, "sp-decision")}
            placeholder={translate(locale, "sp-decisions-title")}
            dir="auto"
            value={decision.text}
            onChange={(event) =>
              onUpdateDecision(
                decision.id,
                { text: event.target.value },
                targetSubPartId
              )
            }
          />
          <input
            aria-label={translate(locale, "sp-my-decision")}
            placeholder={translate(locale, "sp-my-decision")}
            dir="auto"
            value={decision.answer}
            onChange={(event) =>
              onUpdateDecision(
                decision.id,
                { answer: event.target.value },
                targetSubPartId
              )
            }
          />
          <div className="sp-row">
            <button
              type="button"
              className="sp-btn sp-sm"
              aria-pressed={decision.done}
              onClick={() =>
                void onToggleDecision(
                  decision.id,
                  !decision.done,
                  targetSubPartId
                )
              }
            >
              {decision.done
                ? translate(locale, "sp-closed")
                : translate(locale, "sp-open")}
            </button>
            {renderDeleteButton(
              `decision:${decision.id}`,
              translate(locale, "sp-delete"),
              () => onDeleteDecision(decision.id, targetSubPartId)
            )}
          </div>
        </div>
      ))}
      <div className="sp-item">
        <input
          aria-label={translate(locale, "sp-new-decision")}
          placeholder={translate(locale, "sp-new-decision")}
          dir="auto"
          value={newDecision}
          onChange={(event) => setNewDecision(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault();
              void submitDecision();
            }
          }}
        />
        <button
          type="button"
          className="sp-btn sp-sm"
          onClick={() => void submitDecision()}
        >
          {translate(locale, "sp-add")}
        </button>
      </div>
    </details>
  );

  const problemsGroup = (
    <details
      className="sp-fold"
      open={openGroups.prob}
      onToggle={(event) => toggleGroup("prob", event.currentTarget.open)}
    >
      <summary>
        {translate(locale, "sp-problems-title")}
        {openProblemCount(scope.problems)
          ? ` (${openProblemCount(scope.problems)})`
          : ""}
      </summary>
      {scope.problems.map((problem) => (
        <div key={problem.id} className="sp-tcard">
          <input
            aria-label={translate(locale, "sp-problem")}
            placeholder={translate(locale, "sp-problems-title")}
            dir="auto"
            value={problem.text}
            onChange={(event) =>
              onUpdateProblem(
                problem.id,
                { text: event.target.value },
                targetSubPartId
              )
            }
          />
          <input
            aria-label={translate(locale, "sp-solution")}
            placeholder={translate(locale, "sp-solution")}
            dir="auto"
            value={problem.answer}
            onChange={(event) =>
              onUpdateProblem(
                problem.id,
                { answer: event.target.value },
                targetSubPartId
              )
            }
          />
          <div className="sp-row">
            <button
              type="button"
              className="sp-btn sp-sm"
              aria-pressed={problem.done}
              onClick={() =>
                void onToggleProblem(
                  problem.id,
                  !problem.done,
                  targetSubPartId
                )
              }
            >
              {problem.done
                ? translate(locale, "sp-closed")
                : translate(locale, "sp-open")}
            </button>
            {renderDeleteButton(
              `problem:${problem.id}`,
              translate(locale, "sp-delete"),
              () => onDeleteProblem(problem.id, targetSubPartId)
            )}
          </div>
        </div>
      ))}
      <div className="sp-item">
        <input
          aria-label={translate(locale, "sp-new-problem")}
          placeholder={translate(locale, "sp-new-problem")}
          dir="auto"
          value={newProblem}
          onChange={(event) => setNewProblem(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault();
              void submitProblem();
            }
          }}
        />
        <button
          type="button"
          className="sp-btn sp-sm"
          onClick={() => void submitProblem()}
        >
          {translate(locale, "sp-add")}
        </button>
      </div>
    </details>
  );

  const linksGroup = (
    <details
      className="sp-fold"
      open={openGroups.link}
      onToggle={(event) => toggleGroup("link", event.currentTarget.open)}
    >
      <summary>
        {translate(locale, "sp-links-title")}
        {scope.links.length ? ` (${scope.links.length})` : ""}
      </summary>
      {LINK_ROLES.map((role) => linkRoleRows(role))}
      <div className="sp-tcard">
        <select
          aria-label={translate(locale, "sp-link-role")}
          value={linkRole}
          onChange={(event) => setLinkRole(event.target.value as LinkRole)}
        >
          {LINK_ROLES.map((role) => (
            <option key={role} value={role}>
              {linkRoleLabel(role, locale)}
            </option>
          ))}
        </select>
        <input
          aria-label={translate(locale, "sp-link-name")}
          placeholder={translate(locale, "sp-link-name")}
          dir="auto"
          value={linkName}
          onChange={(event) => setLinkName(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault();
              void submitLink();
            }
          }}
        />
        <input
          aria-label={translate(locale, "sp-link-target")}
          placeholder={translate(locale, "sp-link-target")}
          dir="auto"
          value={linkTarget}
          onChange={(event) => setLinkTarget(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault();
              void submitLink();
            }
          }}
        />
        <div className="sp-row">
          <button
            type="button"
            className="sp-btn sp-sm"
            onClick={() => void submitLink()}
          >
            {translate(locale, "sp-add-link")}
          </button>
        </div>
      </div>
    </details>
  );

  return (
    <section
      className="section-page"
      dir={textDirection(locale)}
      lang={localeTag(locale)}
    >
      <style>{SECTION_PAGE_CSS}</style>
      <div className="sp-app">
        <button
          type="button"
          className="sp-proj"
          title={translate(locale, "sp-project-home")}
          onClick={onHome}
        >
          <bdi dir="ltr">{projectName || "—"}</bdi>
        </button>

        <div className="sp-top" ref={topRef} id="top">
          {vinePaths.length > 0 ? (
            <svg
              className="sp-vines"
              width={svgSize.width}
              height={svgSize.height}
              viewBox={`0 0 ${svgSize.width} ${svgSize.height}`}
              aria-hidden="true"
              fill="none"
              stroke="#2f5d3a"
              strokeLinecap="round"
            >
              {vinePaths.map((path, index) => (
                <path
                  key={index}
                  d={path.d}
                  strokeWidth={path.width}
                />
              ))}
            </svg>
          ) : null}
          <button
            type="button"
            className="sp-core"
            ref={coreRef}
            title={translate(locale, "sp-back-to-plan")}
            onClick={onOpenIdeation}
          >
            <span>{designName}</span>
          </button>
          <nav
            className={`sp-vine${parts.length > 7 ? " sp-vine-list" : ""}`}
            aria-label={translate(locale, "sp-plan-parts")}
          >
            {parts.map((entry) => {
              const status = partEffectiveStatus(entry);
              const entryShared = entry.usedByDesignIds.length > 1;
              return (
                <button
                  key={entry.id}
                  type="button"
                  className="sp-leafbtn"
                  aria-label={translate(locale, "sp-part-aria", {
                    name: entry.name,
                    status: partStatusLabel(status, locale),
                  })}
                  aria-current={entry.id === part.id ? "true" : undefined}
                  ref={(element) => {
                    if (element) buttonRefs.current.set(entry.id, element);
                    else buttonRefs.current.delete(entry.id);
                  }}
                  onClick={() => onSelectPart(entry.id)}
                >
                  <Leaf status={status} shared={entryShared} width={26} />
                  <span>{entry.name}</span>
                  <small>{partStatusLabel(status, locale)}</small>
                </button>
              );
            })}
          </nav>
        </div>

        <div className="sp-panel">
          {error ? (
            <div role="alert" className="sp-error" data-error="save">
              <span>{error}</span>
              {onDismissError ? (
                <button
                  type="button"
                  className="sp-btn sp-sm"
                  onClick={onDismissError}
                >
                  {translate(locale, "sp-close")}
                </button>
              ) : null}
            </div>
          ) : null}

          <div className="sp-row sp-ptitle">
            <h1>{part.name}</h1>
            <span className="sp-badge">
              {partStatusLabel(partStatus, locale)}
            </span>
            {shared ? (
              <span className="sp-badge sp-shared">
                {translate(locale, "sp-shared-badge")}
              </span>
            ) : (
              <span className="sp-badge">
                {translate(locale, "sp-own-badge")}
              </span>
            )}
          </div>

          <div className="sp-src">
            {shared ? (
              <div className="sp-row">
                <span>{translate(locale, "sp-shared-with")}</span>
                {sharedWith.map((name) => (
                  <span key={name} className="sp-badge sp-shared">
                    {name}
                  </span>
                ))}
              </div>
            ) : null}
            <span style={{ fontSize: 13, color: "var(--sp-mut)" }}>
              {translate(locale, "sp-source-note")}
            </span>
            <div>
              <button
                type="button"
                className="sp-btn sp-sm"
                onClick={onOpenIdeation}
              >
                {translate(locale, "sp-view-ideation")}
              </button>
            </div>
          </div>

          {shared ? (
            <div className="sp-warn">
              {translate(locale, "sp-shared-warning")}
            </div>
          ) : null}

          <div>
            <h2>{translate(locale, "sp-subparts-title")}</h2>
            {part.subParts.length > 0 ? (
              <div className="sp-row">
                <button
                  type="button"
                  className="sp-btn sp-sm"
                  aria-pressed={selectedSubPartId === null}
                  onClick={() => setSelectedSubPartId(null)}
                >
                  {translate(locale, "sp-whole-part")}
                </button>
                {part.subParts.map((sub) => (
                  <button
                    key={sub.id}
                    type="button"
                    className="sp-btn sp-sm"
                    aria-pressed={selectedSubPartId === sub.id}
                    onClick={() => setSelectedSubPartId(sub.id)}
                  >
                    {sub.name}
                  </button>
                ))}
              </div>
            ) : null}
            <div className="sp-item">
              <input
                aria-label={translate(locale, "sp-new-subpart")}
                placeholder={translate(locale, "sp-new-subpart")}
                dir="auto"
                value={newSubPart}
                onChange={(event) => setNewSubPart(event.target.value)}
                onKeyDown={(event) => {
                  if (event.key === "Enter") {
                    event.preventDefault();
                    void submitSubPart();
                  }
                }}
              />
              <button
                type="button"
                className="sp-btn sp-sm"
                onClick={() => void submitSubPart()}
              >
                {translate(locale, "sp-add")}
              </button>
            </div>
            {selectedSubPart ? (
              <div className="sp-item">
                <input
                  aria-label={translate(locale, "sp-subpart-name")}
                  placeholder={translate(locale, "sp-subpart-name")}
                  dir="auto"
                  value={selectedSubPart.name}
                  onChange={(event) =>
                    onUpdateSubPart(selectedSubPart.id, {
                      name: event.target.value,
                    })
                  }
                />
                <input
                  aria-label={translate(locale, "sp-subpart-task")}
                  placeholder={translate(locale, "sp-subpart-task")}
                  dir="auto"
                  value={selectedSubPart.description}
                  onChange={(event) =>
                    onUpdateSubPart(selectedSubPart.id, {
                      description: event.target.value,
                    })
                  }
                />
                {renderDeleteButton(
                  `subpart:${selectedSubPart.id}`,
                  translate(locale, "sp-delete"),
                  async () => {
                    const ok = await onDeleteSubPart(selectedSubPart.id);
                    if (ok) setSelectedSubPartId(null);
                    return ok;
                  }
                )}
                {shared ? (
                  <span className="sp-badge sp-shared sp-subpart-badge">
                    {translate(locale, "sp-shared-subpart")}
                  </span>
                ) : null}
              </div>
            ) : null}
          </div>

          {itemsGroup}
          {tasksGroup}
          {decisionsGroup}
          {problemsGroup}
          {linksGroup}

          <div>
            <h2>
              {selectedSubPart
                ? translate(locale, "sp-subpart-status")
                : translate(locale, "sp-part-status")}
            </h2>
            {autoStatus ? (
              <p>
                {translate(locale, "sp-status-auto", {
                  status: partStatusLabel(statusForText, locale),
                })}
              </p>
            ) : (
              <div
                className="sp-seg"
                role="group"
                aria-label={translate(locale, "sp-part-status")}
              >
                {MANUAL_STATUSES.map((status) => (
                  <button
                    key={status}
                    type="button"
                    aria-pressed={manualStatus === status}
                    onClick={() => void onSetStatus(targetSubPartId, status)}
                  >
                    {partStatusLabel(status, locale)}
                  </button>
                ))}
              </div>
            )}
          </div>
        </div>
      </div>
    </section>
  );
}
