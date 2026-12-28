import { useEffect, useRef, useState, type ReactNode } from "react";
import type { IdeationView } from "./generated/IdeationView";
import type { Outline } from "./generated/Outline";
import type { OutlinePlan } from "./generated/OutlinePlan";
import type { OutlineSection } from "./generated/OutlineSection";
import type { HomePartDetail } from "./homeData";
import { translate, type Locale } from "./i18n";
import { ThemeSwitch } from "./ThemeSwitch";
import type { Theme } from "./theme";
import {
  CORE,
  CORE_RADIUS,
  GRAPH_HEIGHT,
  GRAPH_WIDTH,
  SLOTS,
  canvasScale,
  slotFor,
  tendril,
} from "./homeGraph";

/** What the home shows of one plan: its place in the outline. */
export type HomePlan = OutlinePlan;

/** One circle of the graph: the project core or one plan bud. */
export type HomeTarget = { kind: "project" } | { kind: "plan"; id: string };

/**
 * The home graph's own view state. `target` is the circle being shown: the
 * project core by default, else one plan, which grows from its bud into the
 * core's place. Going back is the project name in the breadcrumb.
 */
export function homeTarget(outline: Outline | null, target: HomeTarget): OutlinePlan | null {
  if (!outline || target.kind !== "plan") return null;
  return outline.plans.find((plan) => plan.id === target.id) ?? null;
}

/** The breadcrumb: project name, then the plan it is showing. */
export function homeCrumbs(project: string, plan: OutlinePlan | null, untitled: string): string[] {
  return plan ? [project, plan.title || untitled] : [project];
}

/** The circle that grows: origin is the bud's centre or the core's centre. */
export function growOrigin(target: HomeTarget, index: number): string {
  if (target.kind === "project") return `${CORE[0]}px ${CORE[1]}px`;
  const { left, top } = slotFor(index);
  return `${left + 44}px ${top + 36}px`;
}

const CIRCLE = 72;

/** One bud circle: the same structure as the core, smaller, with its name. */
function Bud({
  label,
  left,
  top,
  onOpen,
}: {
  label: string;
  left: number;
  top: number;
  onOpen: () => void;
}) {
  return (
    <button
      type="button"
      className="home-bud"
      style={{ left: left - 44, top: top - 36 }}
      onClick={onOpen}
    >
      <svg width={CIRCLE} height={CIRCLE} viewBox={`0 0 ${CIRCLE} ${CIRCLE}`} aria-hidden="true">
        <circle cx={CIRCLE / 2} cy={CIRCLE / 2} r={33} className="home-svg-card" />
        <path d="M5 47 C20 41 52 53 67 47 A33 33 0 0 1 5 47 Z" className="home-svg-ivy" />
        <circle
          cx={CIRCLE / 2}
          cy={CIRCLE / 2}
          r={33}
          className="home-svg-ivy-stroke"
          strokeWidth="2"
        />
      </svg>
      <span className="home-bud-label">{label}</span>
    </button>
  );
}

/**
 * The home of one open project (ADR-0034): a wide right-to-left page with a
 * small top bar, and a 1200×680 graph: the project core (overview above,
 * ideation below) and one bud per plan on a tendril. Each section is a link
 * pill in the side columns: every section in the project view, only the
 * plan's own sections in a plan view; clicking one opens its section page.
 * Nothing is fabricated: an empty outline shows only the core and the "+".
 */
export function ProjectHome({
  locale,
  projectName,
  outline,
  target,
  editing,
  draftTitle,
  draftSummary,
  busy,
  error,
  ideation,
  ideationBusy,
  onCreateIdeation,
  onOpenWorkshop,
  onOpenDesignIdeation,
  onOpenPart,
  partInfo,
  onEdit,
  onDraftTitle,
  onDraftSummary,
  onSave,
  onCancel,
  onOpenPlan,
  onBack,
  onAddPlan,
  onChangeProject,
  onLocaleChange,
  theme,
  onThemeChange,
  toolsOpen,
  onTools,
  tools,
}: {
  locale: Locale;
  /** The project's one name (registry display name), never a second copy. */
  projectName: string;
  outline: Outline | null;
  target: HomeTarget;
  editing: boolean;
  draftTitle: string;
  draftSummary: string;
  busy: boolean;
  error: string | null;
  ideation: IdeationView | null;
  ideationBusy: boolean;
  onCreateIdeation: () => void;
  /** Opens the project's ideation workshop screen. */
  onOpenWorkshop: () => void;
  /** Opens the viewed plan's own design ideation screen (I-2). */
  onOpenDesignIdeation?: (designId: string) => void;
  /** Opens one section's page, with the plan context when available (I-4). */
  onOpenPart?: (partId: string, designId?: string) => void;
  /** Open-item counters and status per section id (from the Parts store). */
  partInfo?: Record<string, HomePartDetail>;
  onEdit: () => void;
  onDraftTitle: (value: string) => void;
  onDraftSummary: (value: string) => void;
  onSave: () => void;
  onCancel: () => void;
  onOpenPlan: (id: string) => void;
  onBack: () => void;
  onAddPlan: () => void;
  onChangeProject: () => void;
  /** The shell's one language handler, now reachable from the home's tools. */
  onLocaleChange: (locale: Locale) => void;
  /** The shell's one theme, switchable from the home's tools. */
  theme: Theme;
  onThemeChange: (theme: Theme) => void;
  toolsOpen: boolean;
  onTools: () => void;
  tools: ReactNode;
}) {
  const t = (id: string, args?: Record<string, string | number>) => translate(locale, id, args);
  const plan = homeTarget(outline, target);
  const inProject = target.kind === "project";
  const plans = outline?.plans ?? [];
  const sections = outline?.sections ?? [];
  const planId = plan?.id;
  const visibleParts = planId
    ? sections.filter((section) => section.plan_ids.includes(planId))
    : sections;
  const rightParts = visibleParts.filter((_, index) => index % 2 === 0);
  const leftParts = visibleParts.filter((_, index) => index % 2 === 1);
  const viewedIndex = plan ? plans.findIndex((item) => item.id === plan.id) : -1;
  const crumbs = homeCrumbs(projectName, plan, t("home-plan-untitled"));
  const origin = growOrigin(target, viewedIndex);
  const shown = plan ? plan.title || t("home-plan-untitled") : projectName;
  const shownSummary = plan ? plan.summary : outline?.project_summary ?? "";
  const canAdd = inProject && plans.length < SLOTS.length;
  const [scale, setScale] = useState(1);
  const graph = useRef<HTMLDivElement>(null);
  // The grow runs on every change of the shown circle, but not on the first
  // paint (the mockup's tick 0: the core is simply there at load).
  const firstPaint = useRef(true);
  const [grow, setGrow] = useState(false);
  // A plan with no sections yet gets the brief line pointing at design
  // ideation, where its sections are defined.
  const planNote = plan && visibleParts.length === 0 ? t("home-plan-note") : null;

  function planTitle(id: string): string {
    return plans.find((item) => item.id === id)?.title || t("home-plan-untitled");
  }

  function partMeta(part: OutlineSection): string {
    if (part.plan_ids.length === 0) return t("home-part-unused");
    if (planId && part.plan_ids.includes(planId)) {
      if (part.plan_ids.length > 1) {
        const others = part.plan_ids.filter((id) => id !== planId).map(planTitle);
        return t("home-part-shared", { names: others.join(locale === "en" ? ", " : "، ") });
      }
      return t("home-part-exclusive");
    }
    if (part.plan_ids.length > 1) {
      return t("home-part-shared-count", { count: part.plan_ids.length });
    }
    return t("home-part-owner", { name: planTitle(part.plan_ids[0] ?? "") });
  }

  function renderPart(part: OutlineSection): ReactNode {
    const info = partInfo?.[part.id];
    const shared = part.plan_ids.length > 1;
    const unused = part.plan_ids.length === 0;
    const meta = [
      partMeta(part),
      info ? t("home-part-open-items", { count: info.openItems }) : null,
    ]
      .filter(Boolean)
      .join(" · ");
    return (
      <button
        type="button"
        key={part.id}
        className={`home-part${shared ? " shared" : ""}${unused ? " unused" : ""}`}
        aria-label={t("home-part-open-page", { name: part.name })}
        onClick={() => onOpenPart?.(part.id, planId)}
      >
        <span className="home-part-name">{part.name}</span>
        {meta ? <small className="home-part-meta">{meta}</small> : null}
      </button>
    );
  }

  // Fit the canvas to the window: 1200×800 keeps it full, narrower windows
  // shrink it proportionally instead of scrolling sideways. The measure is
  // the unscaled scroller, not the canvas wrapper (which is already scaled).
  useEffect(() => {
    function fit(): void {
      const scroller = graph.current?.closest(".home-scroller");
      setScale(canvasScale(scroller?.clientWidth ?? window.innerWidth));
    }
    fit();
    window.addEventListener("resize", fit);
    return () => window.removeEventListener("resize", fit);
  }, []);

  // Grow once per circle change; the first paint is skipped.
  useEffect(() => {
    if (firstPaint.current) {
      firstPaint.current = false;
      return;
    }
    setGrow(false);
    const raf = requestAnimationFrame(() => setGrow(true));
    return () => cancelAnimationFrame(raf);
  }, [target.kind, plan?.id]);

  return (
    <div className="home-page">
      <header className="home-topbar">
        <nav className="home-crumbs" aria-label={t("home-path")}>
          {crumbs.map((label, index) =>
            index === crumbs.length - 1 ? (
              <span key={label + index} className="home-crumb current" aria-current="page">
                {label}
              </span>
            ) : (
              <span key={label + index} className="home-crumb">
                <button type="button" onClick={onBack}>
                  {label}
                </button>
                <span aria-hidden="true">‹</span>
              </span>
            )
          )}
        </nav>
        <div className="home-topbar-actions">
          <button type="button" onClick={onChangeProject}>
            {t("action-change-project")}
          </button>
          <button type="button" aria-expanded={toolsOpen} onClick={onTools}>
            {t("home-tools-button")}
          </button>
        </div>
      </header>
      {toolsOpen ? (
        <div className="home-tools-panel" data-tools="open">
          {tools}
          {/* The shell header's language switch lives here on the home (the
              mockup's top bar has no title and no subtitle), with the same
              handler and the same catalogue keys as everywhere else. */}
          <div className="home-tools-language">
            <label className="language-switch">
              {t("language-label")}
              <select
                value={locale}
                onChange={(event) => onLocaleChange(event.target.value as Locale)}
              >
                <option value="fa">{t("language-fa")}</option>
                <option value="en">{t("language-en")}</option>
              </select>
            </label>
            <ThemeSwitch locale={locale} theme={theme} onChange={onThemeChange} />
          </div>
        </div>
      ) : null}
      {error ? (
        <p role="alert" className="home-error">
          {t(error)}
        </p>
      ) : null}
      <div className="home-scroller">
        <div
          className="home-canvas"
          style={{ width: GRAPH_WIDTH * scale, height: GRAPH_HEIGHT * scale }}
        >
          <div
            className="home-graph"
            ref={graph}
            style={{ width: GRAPH_WIDTH, height: GRAPH_HEIGHT, transform: `scale(${scale})` }}
          >
            <svg
              className="home-tendrils"
              width={GRAPH_WIDTH}
              height={GRAPH_HEIGHT}
              viewBox={`0 0 ${GRAPH_WIDTH} ${GRAPH_HEIGHT}`}
              aria-hidden="true"
            >
              <g fill="none" className="home-svg-line" strokeWidth="3" strokeLinecap="round">
                {plans.map((item, index) =>
                  // Bud tendrils belong to the project view only: a plan's
                  // view grows the core from its bud, so drawing the tendril
                  // there would leave it hanging in the air.
                  inProject ? <path key={item.id} d={tendril(index % SLOTS.length)} /> : null
                )}
              </g>
            </svg>
            {/* Buds: hidden while one plan fills the core. */}
            {inProject
              ? plans.map((item, index) => {
                  const { left, top } = slotFor(index);
                  return (
                    <Bud
                      key={item.id}
                      label={item.title || t("home-plan-untitled")}
                      left={left}
                      top={top}
                      onOpen={() => onOpenPlan(item.id)}
                    />
                  );
                })
              : null}
            {canAdd ? (
              <button
                type="button"
                className="home-add"
                aria-label={t("home-add-plan")}
                disabled={busy}
                style={{ left: slotFor(plans.length).left - 26, top: slotFor(plans.length).top - 26 }}
                onClick={onAddPlan}
              >
                +
              </button>
            ) : null}
            <div
              key={`${target.kind}-${plan?.id ?? ""}`}
              className={`home-core${grow ? " home-grow" : ""}`}
              style={{ transformOrigin: origin }}
            >
              <svg
                width={GRAPH_WIDTH}
                height={GRAPH_HEIGHT}
                viewBox={`0 0 ${GRAPH_WIDTH} ${GRAPH_HEIGHT}`}
                aria-hidden="true"
              >
                <circle cx={CORE[0]} cy={CORE[1]} r={CORE_RADIUS} className="home-svg-card" />
                <path
                  d={`M345.4 430 C470 380 730 480 854.6 430 A270 270 0 0 1 345.4 430 Z`}
                  className="home-svg-ivy"
                />
                <circle
                  cx={CORE[0]}
                  cy={CORE[1]}
                  r={CORE_RADIUS}
                  className="home-svg-ivy-stroke"
                  strokeWidth="4"
                />
              </svg>
            <div className="home-overview">
              <h2>{t("home-overview")}</h2>
              {editing ? (
                <>
                  <input
                    aria-label={t("home-title-label")}
                    value={draftTitle}
                    onChange={(event) => onDraftTitle(event.target.value)}
                  />
                  <textarea
                    aria-label={t("home-summary-label")}
                    value={draftSummary}
                    onChange={(event) => onDraftSummary(event.target.value)}
                  />
                  <div className="home-edit-actions">
                    <button type="button" className="primary" disabled={busy} onClick={onSave}>
                      {t("home-save")}
                    </button>
                    <button type="button" disabled={busy} onClick={onCancel}>
                      {t("home-cancel")}
                    </button>
                  </div>
                </>
              ) : (
                <>
                  <h1>{shown}</h1>
                  <p>{shownSummary || t("home-summary-empty")}</p>
                  {planNote ? <p className="home-plan-note">{planNote}</p> : null}
                  <button type="button" onClick={onEdit}>
                    {t("home-edit")}
                  </button>
                </>
              )}
            </div>
            <div className="home-ideation">
              <h2>{t("home-ideation")}</h2>
              {/* The project view opens the project's workshop (ADR-0036);
                  a plan's view opens that plan's own design ideation (I-2). */}
              {plan ? (
                <button type="button" onClick={() => onOpenDesignIdeation?.(plan.id)}>
                  {t("home-ideation-design")}
                </button>
              ) : (
                <button type="button" onClick={onOpenWorkshop}>
                  {t("home-ideation-enter")}
                </button>
              )}
              {inProject ? (
                <>
                  {ideation && (ideation.missing.length > 0 || ideation.blocked.length > 0) ? (
                    <>
                      <button
                        type="button"
                        className="ideation-create"
                        disabled={ideationBusy}
                        onClick={onCreateIdeation}
                      >
                        {t("ideation-create")}
                      </button>
                      <p className="home-ideation-help">{t("ideation-help")}</p>
                    </>
                  ) : null}
                  {ideation && ideation.blocked.length > 0 ? (
                    <p role="alert" className="home-ideation-help">
                      {t("ideation-blocked")} {ideation.blocked.join(locale === "en" ? ", " : "، ")}
                    </p>
                  ) : null}
                </>
              ) : null}
            </div>
          </div>
            {visibleParts.length > 0 ? (
              <div
                className={`home-parts${inProject ? " home-parts-project" : " home-parts-plan"}`}
                aria-label={t("home-parts-label")}
              >
                <div className="home-parts-col home-parts-right">
                  {rightParts.map((part) => renderPart(part))}
                </div>
                <div className="home-parts-col home-parts-left">
                  {leftParts.map((part) => renderPart(part))}
                </div>
              </div>
            ) : null}
        </div>
      </div>
    </div>
  </div>
  );
}
