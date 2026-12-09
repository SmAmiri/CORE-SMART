import { useEffect, useState } from "react";
import type { CockpitView } from "./generated/CockpitView";
import type { DashboardField } from "./generated/DashboardField";
import type { DashboardList } from "./generated/DashboardList";
import type { DashboardView } from "./generated/DashboardView";
import { AutoValue, BidiText, PathValue } from "./bidi";
import { cockpitCounts, freshnessKey, slotKey } from "./cockpit";
import {
  currentRow,
  dashboardDiagnostic,
  dashboardStateKey,
  openable,
  selectedRow,
  tasksForSection,
} from "./dashboard";
import { translate, type Locale } from "./i18n";

type Tool = "board" | "review" | "thinking" | "search" | "edit" | "cockpit";

type Props = {
  locale: Locale;
  projectName: string;
  view: DashboardView;
  cockpit: CockpitView | null;
  onOpenFile: (relative: string) => void;
  onTool: (tool: Tool) => void;
  onRefresh: () => void;
};

function Source({ locale, relative, date }: { locale: Locale; relative: string; date: string | null }) {
  if (!relative) return null;
  return (
    <p className="dashboard-source">
      <BidiText locale={locale} id="dashboard-source" args={{ file: relative }} dirs={{ file: "auto" }} />
      {date ? (
        <>
          {" · "}
          <BidiText locale={locale} id="cockpit-date" args={{ date }} dirs={{ date: "ltr" }} />
        </>
      ) : null}
    </p>
  );
}

function FieldValue({ locale, field }: { locale: Locale; field: DashboardField }) {
  if (field.value) return <AutoValue>{field.value}</AutoValue>;
  return <span className="dashboard-state">{translate(locale, dashboardStateKey(field.state))}</span>;
}

function LevelState({ locale, list }: { locale: Locale; list: DashboardList }) {
  if (list.state === "valid") return null;
  return <p className="dashboard-state">{translate(locale, dashboardStateKey(list.state))}</p>;
}

export function DashboardPanel({ locale, projectName, view, cockpit, onOpenFile, onTool, onRefresh }: Props) {
  const [planKey, setPlanKey] = useState<string | null>(null);
  const [sectionKey, setSectionKey] = useState<string | null>(null);

  // A refreshed view keeps the user's choice only while that row still exists.
  useEffect(() => {
    setSectionKey((key) => selectedRow(view.sections, key)?.key ?? null);
    setPlanKey((key) => (key && view.plans.rows.some((row) => row.key === key) ? key : null));
  }, [view]);

  const section = selectedRow(view.sections, sectionKey);
  const currentSection = currentRow(view.sections);
  const plan = planKey ? view.plans.rows.find((row) => row.key === planKey) ?? null : null;
  const tasks = tasksForSection(view, section?.key ?? null);
  const counts = cockpit && cockpit.has_manifest ? cockpitCounts(cockpit) : null;

  return (
    <section className="dashboard" aria-labelledby="dashboard-title">
      <header className="dashboard-header">
        <h3 id="dashboard-title">
          {translate(locale, "dashboard-title")} · <AutoValue>{projectName}</AutoValue>
        </h3>
        <button type="button" onClick={onRefresh}>
          {translate(locale, "dashboard-refresh")}
        </button>
      </header>

      <nav className="dashboard-tools" aria-label={translate(locale, "dashboard-tools")}>
        <button type="button" onClick={() => onTool("board")}>{translate(locale, "action-board")}</button>
        <button type="button" onClick={() => onTool("review")}>{translate(locale, "action-review")}</button>
        <button type="button" onClick={() => onTool("edit")}>{translate(locale, "dashboard-edit")}</button>
        <button type="button" onClick={() => onTool("thinking")}>{translate(locale, "action-thinking")}</button>
        <button type="button" onClick={() => onTool("search")}>{translate(locale, "action-search")}</button>
        <button type="button" onClick={() => onTool("cockpit")}>{translate(locale, "action-cockpit")}</button>
      </nav>

      <div className="dashboard-grid">
        <section className="dashboard-card" aria-labelledby="dashboard-plan">
          <h4 id="dashboard-plan">{translate(locale, "dashboard-plan")}</h4>
          <p className="dashboard-value">
            <span className="dashboard-marker" aria-hidden="true">●</span>{" "}
            <FieldValue locale={locale} field={view.current_plan} />
          </p>
          <Source locale={locale} relative={view.current_plan.relative} date={view.current_plan.date} />
          {view.plans.state !== "missing-binding" ? (
            <>
              <h5>{translate(locale, "dashboard-plans")}</h5>
              <LevelState locale={locale} list={view.plans} />
              <ul className="dashboard-list">
                {view.plans.rows.map((row) => (
                  <li key={row.key}>
                    <button
                      type="button"
                      aria-pressed={planKey === row.key}
                      onClick={() => setPlanKey(planKey === row.key ? null : row.key)}
                    >
                      <AutoValue>{row.title}</AutoValue>
                      {row.status ? <> · <AutoValue>{row.status}</AutoValue></> : null}
                    </button>
                  </li>
                ))}
              </ul>
              {plan && !plan.current ? (
                <p className="dashboard-note">{translate(locale, "dashboard-plan-not-current")}</p>
              ) : null}
            </>
          ) : null}
        </section>

        <section className="dashboard-card" aria-labelledby="dashboard-sections">
          <h4 id="dashboard-sections">{translate(locale, "dashboard-sections")}</h4>
          <p>
            {translate(locale, "dashboard-current-section")}{" "}
            <FieldValue locale={locale} field={view.current_section} />
          </p>
          <LevelState locale={locale} list={view.sections} />
          <ol className="dashboard-list">
            {view.sections.rows.map((row) => (
              <li key={row.key} className={row.current ? "is-current" : undefined}>
                <button
                  type="button"
                  aria-pressed={section?.key === row.key}
                  aria-current={row.current ? "step" : undefined}
                  onClick={() => setSectionKey(row.key)}
                >
                  {row.current ? (
                    <span className="dashboard-badge">{translate(locale, "dashboard-current")}</span>
                  ) : null}{" "}
                  {row.label ? <><AutoValue>{row.label}</AutoValue> · </> : null}
                  <AutoValue>{row.title}</AutoValue>
                  {row.status ? <> · <AutoValue>{row.status}</AutoValue></> : null}
                </button>
              </li>
            ))}
          </ol>
          <Source locale={locale} relative={view.sections.relative} date={view.sections.date} />
        </section>

        <section className="dashboard-card dashboard-wide" aria-labelledby="dashboard-section-detail">
          <h4 id="dashboard-section-detail">
            {section ? <AutoValue>{section.title}</AutoValue> : translate(locale, "dashboard-no-section")}
          </h4>
          {section ? (
            <p>
              {translate(locale, "dashboard-status")} <AutoValue>{section.status || "—"}</AutoValue>
            </p>
          ) : null}
          {tasks.kind === "tasks" ? (
            <>
              <p>
                {translate(locale, "dashboard-current-task")}{" "}
                <FieldValue locale={locale} field={view.current_task} />
              </p>
              <table className="dashboard-tasks">
                <thead>
                  <tr>
                    <th scope="col">{translate(locale, "dashboard-task")}</th>
                    <th scope="col">{translate(locale, "dashboard-status")}</th>
                  </tr>
                </thead>
                <tbody>
                  {view.tasks.rows.map((row) => (
                    <tr key={row.key} className={row.current ? "is-current" : undefined}>
                      <td>
                        {row.current ? (
                          <span className="dashboard-badge">{translate(locale, "dashboard-current")}</span>
                        ) : null}{" "}
                        {row.label ? <><AutoValue>{row.label}</AutoValue> · </> : null}
                        <AutoValue>{row.title}</AutoValue>
                      </td>
                      <td><AutoValue>{row.status}</AutoValue></td>
                    </tr>
                  ))}
                </tbody>
              </table>
              <Source locale={locale} relative={view.tasks.relative} date={view.tasks.date} />
              <h5>{translate(locale, "cockpit-slot-current-point")}</h5>
              {view.current_point.state === "valid" ? (
                <p>
                  <button type="button" onClick={() => onOpenFile(view.current_point.relative)}>
                    <PathValue>{view.current_point.relative}</PathValue>
                  </button>
                  {view.current_point.date ? (
                    <>
                      {" · "}
                      <BidiText locale={locale} id="cockpit-date" args={{ date: view.current_point.date }} dirs={{ date: "ltr" }} />
                    </>
                  ) : null}
                </p>
              ) : (
                <p className="dashboard-state">{translate(locale, dashboardStateKey(view.current_point.state))}</p>
              )}
            </>
          ) : (
            <p className="dashboard-note">
              {tasks.kind === "not-current" && currentSection ? (
                <BidiText locale={locale} id="dashboard-tasks-not-current" args={{ section: currentSection.title }} />
              ) : (
                translate(locale, "dashboard-tasks-" + tasks.kind)
              )}
            </p>
          )}

          <h5>{translate(locale, "dashboard-files")}</h5>
          <ul className="dashboard-files">
            {view.related.map((file) => (
              <li key={file.relative}>
                {openable(file.relative, file.is_folder) ? (
                  <button type="button" onClick={() => onOpenFile(file.relative)}>
                    <PathValue>{file.relative}</PathValue>
                  </button>
                ) : (
                  <PathValue>{file.relative}</PathValue>
                )}{" "}
                <span className="dashboard-role">{translate(locale, "dashboard-role-" + file.role)}</span>
              </li>
            ))}
          </ul>
        </section>

        <section className="dashboard-card" aria-labelledby="dashboard-health">
          <h4 id="dashboard-health">{translate(locale, "cockpit-title")}</h4>
          {counts && cockpit ? (
            <>
              <p><BidiText locale={locale} id="cockpit-counts" args={counts} /></p>
              <ul className="dashboard-list">
                {cockpit.slots.map((slot) => (
                  <li key={slot.id} className={"freshness-" + slot.freshness}>
                    {translate(locale, slotKey(slot.id))} · {translate(locale, freshnessKey(slot.freshness))}
                    {slot.date ? (
                      <>
                        {" · "}
                        <BidiText locale={locale} id="cockpit-date" args={{ date: slot.date }} dirs={{ date: "ltr" }} />
                      </>
                    ) : null}
                  </li>
                ))}
              </ul>
            </>
          ) : (
            <p className="dashboard-state">{translate(locale, "dashboard-state-missing-binding")}</p>
          )}
          {view.diagnostics.length > 0 ? (
            <>
              <h5>{translate(locale, "hub-diagnostics")}</h5>
              <ul>
                {view.diagnostics.map((code) => {
                  const { key, detail } = dashboardDiagnostic(code);
                  return (
                    <li key={code}>
                      <BidiText locale={locale} id={key} args={{ detail }} dirs={{ detail: "auto" }} />
                    </li>
                  );
                })}
              </ul>
            </>
          ) : null}
        </section>
      </div>
    </section>
  );
}
