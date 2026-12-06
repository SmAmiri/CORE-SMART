import { useEffect, useState } from "react";
import { boardSetupSave, boardSetupScan, candidateSetupKey } from "./boardSetup";
import { getOnboardPreview, selectionFor } from "./onboard";
import type { BoardView } from "./generated/BoardView";
import type { OnboardReport } from "./generated/OnboardReport";
import type { ProfileSetupView } from "./generated/ProfileSetupView";
import type { TableCandidate } from "./generated/TableCandidate";
import { translate, type Locale } from "./i18n";
import { formatCount } from "./status";

export function BoardSetupView({
  locale,
  report,
  selected,
  titleHeader,
  statusHeader,
  idHeader,
  previewTotal,
  saved,
  error,
  onChoose,
  onTitle,
  onStatus,
  onId,
  onConfirm,
}: {
  locale: Locale;
  report: OnboardReport | null;
  selected: TableCandidate | null;
  titleHeader: string;
  statusHeader: string;
  idHeader: string;
  previewTotal: number;
  saved: ProfileSetupView | null;
  error: boolean;
  onChoose?: (candidate: TableCandidate) => void;
  onTitle?: (value: string) => void;
  onStatus?: (value: string) => void;
  onId?: (value: string) => void;
  onConfirm?: () => void;
}) {
  return (
    <section className="decision-form board-setup" dir={locale === "fa" ? "rtl" : "ltr"}>
      <h4>{translate(locale, "setup-title")}</h4>
      {report ? (
        <p>
          {translate(locale, "setup-count", {
            count: formatCount(locale, report.candidates.length),
          })}
        </p>
      ) : null}
      <ul>
        {(report?.candidates ?? []).map((candidate) => (
          <li key={candidateSetupKey(candidate.relative, candidate.ordinal)}>
            <button type="button" onClick={() => onChoose?.(candidate)}>
              {candidate.relative} · {translate(locale, "setup-table-number")}{" "}
              {formatCount(locale, candidate.ordinal + 1)} · {candidate.headers.join(" | ")}
              {candidate.hint_status ? (
                <span className="hint">
                  {" "}
                  · {translate(locale, "onboard-hint-status")}: {candidate.hint_status}
                </span>
              ) : null}
              {candidate.hint_title ? (
                <span className="hint">
                  {" "}
                  · {translate(locale, "onboard-hint-title")}: {candidate.hint_title}
                </span>
              ) : null}
              {candidate.hint_id ? (
                <span className="hint">
                  {" "}
                  · {translate(locale, "onboard-hint-id")}: {candidate.hint_id}
                </span>
              ) : null}
            </button>
          </li>
        ))}
      </ul>
      {report?.candidates.length === 0 ? (
        <p>{translate(locale, "setup-no-candidates")}</p>
      ) : null}
      {selected ? (
        <div>
          <label>
            {translate(locale, "setup-map-title")}
            <select value={titleHeader} onChange={(event) => onTitle?.(event.target.value)}>
              {selected.headers.map((header) => (
                <option key={header} value={header}>
                  {header}
                </option>
              ))}
            </select>
          </label>
          <label>
            {translate(locale, "setup-map-status")}
            <select value={statusHeader} onChange={(event) => onStatus?.(event.target.value)}>
              {selected.headers.map((header) => (
                <option key={header} value={header}>
                  {header}
                </option>
              ))}
            </select>
          </label>
          <label>
            {translate(locale, "setup-map-id")}
            <select value={idHeader} onChange={(event) => onId?.(event.target.value)}>
              <option value="">{translate(locale, "setup-id-none")}</option>
              {selected.headers.map((header) => (
                <option key={header} value={header}>
                  {header}
                </option>
              ))}
            </select>
          </label>
          <h4>{translate(locale, "setup-preview")}</h4>
          <p>
            {translate(locale, "board-card-count", {
              count: formatCount(locale, previewTotal),
            })}
          </p>
          <button
            type="button"
            disabled={!statusHeader || !titleHeader}
            onClick={() => onConfirm?.()}
          >
            {translate(locale, "setup-confirm")}
          </button>
        </div>
      ) : null}
      {saved ? <p>{translate(locale, "setup-saved")}</p> : null}
      {error ? <p role="alert">{translate(locale, "setup-error")}</p> : null}
    </section>
  );
}

export function BoardSetup({
  root,
  locale,
  onDone,
}: {
  root: string;
  locale: Locale;
  onDone: () => void;
}) {
  const [report, setReport] = useState<OnboardReport | null>(null);
  const [selected, setSelected] = useState<TableCandidate | null>(null);
  const [titleHeader, setTitleHeader] = useState("");
  const [statusHeader, setStatusHeader] = useState("");
  const [idHeader, setIdHeader] = useState("");
  const [preview, setPreview] = useState<BoardView | null>(null);
  const [saved, setSaved] = useState<ProfileSetupView | null>(null);
  const [error, setError] = useState(false);

  useEffect(() => {
    let active = true;
    void boardSetupScan(root)
      .then((value) => {
        if (active) setReport(value);
      })
      .catch(() => {
        if (active) setError(true);
      });
    return () => {
      active = false;
    };
  }, [root]);

  useEffect(() => {
    if (!selected || !statusHeader || !titleHeader) {
      setPreview(null);
      return;
    }
    let active = true;
    void getOnboardPreview(
      root,
      selectionFor(selected, statusHeader, titleHeader || null)
    )
      .then((value) => {
        if (active) setPreview(value);
      })
      .catch(() => {
        if (active) setPreview(null);
      });
    return () => {
      active = false;
    };
  }, [root, selected, statusHeader, titleHeader]);

  function choose(candidate: TableCandidate): void {
    setSelected(candidate);
    setTitleHeader(candidate.headers[0] ?? "");
    setStatusHeader(candidate.status_hint ?? candidate.headers[1] ?? "");
    setIdHeader("");
    setSaved(null);
  }

  async function confirm(): Promise<void> {
    if (!selected || !statusHeader || !titleHeader) return;
    try {
      const view = await boardSetupSave(root, {
        relative: selected.relative,
        line: selected.line,
        status_header: statusHeader,
        title_header: titleHeader,
        id_header: idHeader || null,
      });
      setSaved(view);
      setError(false);
      onDone();
    } catch {
      setError(true);
    }
  }

  return (
    <BoardSetupView
      locale={locale}
      report={report}
      selected={selected}
      titleHeader={titleHeader}
      statusHeader={statusHeader}
      idHeader={idHeader}
      previewTotal={preview?.total ?? 0}
      saved={saved}
      error={error}
      onChoose={choose}
      onTitle={setTitleHeader}
      onStatus={setStatusHeader}
      onId={setIdHeader}
      onConfirm={() => void confirm()}
    />
  );
}
