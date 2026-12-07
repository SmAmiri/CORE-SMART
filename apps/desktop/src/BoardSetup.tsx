import { useEffect, useState } from "react";
import { boardSetupSave, boardSetupScan, candidateSetupKey } from "./boardSetup";
import { getOnboardPreview, selectionFor } from "./onboard";
import type { BoardView } from "./generated/BoardView";
import type { FrontMatterCandidate } from "./generated/FrontMatterCandidate";
import type { OnboardReport } from "./generated/OnboardReport";
import type { ProfileSetupView } from "./generated/ProfileSetupView";
import type { TableCandidate } from "./generated/TableCandidate";
import { textDirection, translate, type Locale } from "./i18n";
import { formatCount } from "./status";
import { AutoValue, BidiText, CodeValue, PathValue } from "./bidi";

export function BoardSetupView({
  locale,
  report,
  selected,
  selectedFrontmatter,
  titleHeader,
  statusHeader,
  idHeader,
  glob,
  titleKey,
  previewTotal,
  saved,
  error,
  onChoose,
  onChooseFrontmatter,
  onTitle,
  onStatus,
  onId,
  onGlob,
  onTitleKey,
  onConfirm,
}: {
  locale: Locale;
  report: OnboardReport | null;
  selected: TableCandidate | null;
  selectedFrontmatter: FrontMatterCandidate | null;
  titleHeader: string;
  statusHeader: string;
  idHeader: string;
  glob: string;
  titleKey: string;
  previewTotal: number;
  saved: ProfileSetupView | null;
  error: boolean;
  onChoose?: (candidate: TableCandidate) => void;
  onChooseFrontmatter?: (candidate: FrontMatterCandidate) => void;
  onTitle?: (value: string) => void;
  onStatus?: (value: string) => void;
  onId?: (value: string) => void;
  onGlob?: (value: string) => void;
  onTitleKey?: (value: string) => void;
  onConfirm?: () => void;
}) {
  return (
    <section className="decision-form board-setup" dir={textDirection(locale)}>
      <h4>{translate(locale, "setup-title")}</h4>
      <p className="help">{translate(locale, "setup-help-table")}</p>
      {report ? (
        <p>
          <BidiText
            locale={locale}
            id="setup-count"
            args={{ count: formatCount(locale, report.candidates.length) }}
          />{" "}
          ·{" "}
          <BidiText
            locale={locale}
            id="setup-frontmatter-count"
            args={{ count: formatCount(locale, report.frontmatter.length) }}
          />
        </p>
      ) : null}
      <ul>
        {(report?.candidates ?? []).map((candidate) => (
          <li key={candidateSetupKey(candidate.relative, candidate.ordinal)}>
            <button type="button" onClick={() => onChoose?.(candidate)}>
              <PathValue>{candidate.relative}</PathValue> ·{" "}
              {translate(locale, "setup-table-number")}{" "}
              <CodeValue>{formatCount(locale, candidate.ordinal + 1)}</CodeValue> ·{" "}
              <AutoValue>{candidate.headers.join(" | ")}</AutoValue>
              {candidate.hint_status ? (
                <span className="hint">
                  {" "}
                  · {translate(locale, "onboard-hint-status")}:{" "}
                  <AutoValue>{candidate.hint_status}</AutoValue>
                </span>
              ) : null}
              {candidate.hint_title ? (
                <span className="hint">
                  {" "}
                  · {translate(locale, "onboard-hint-title")}:{" "}
                  <AutoValue>{candidate.hint_title}</AutoValue>
                </span>
              ) : null}
              {candidate.hint_id ? (
                <span className="hint">
                  {" "}
                  · {translate(locale, "onboard-hint-id")}:{" "}
                  <AutoValue>{candidate.hint_id}</AutoValue>
                </span>
              ) : null}
            </button>
          </li>
        ))}
      </ul>
      <ul>
        {(report?.frontmatter ?? []).map((candidate) => (
          <li key={candidate.key}>
            <button type="button" onClick={() => onChooseFrontmatter?.(candidate)}>
              {translate(locale, "setup-frontmatter-key")}{" "}
              <b>
                <CodeValue>{candidate.key}</CodeValue>
              </b>{" "}
              ·{" "}
              <BidiText
                locale={locale}
                id="setup-frontmatter-files"
                args={{ count: formatCount(locale, candidate.files) }}
              />
              {candidate.hinted ? (
                <span className="hint">
                  {" "}
                  · {translate(locale, "onboard-hint-status")}:{" "}
                  <CodeValue>{candidate.key}</CodeValue>
                </span>
              ) : null}
            </button>
          </li>
        ))}
      </ul>
      {report?.candidates.length === 0 && report.frontmatter.length === 0 ? (
        <p>{translate(locale, "setup-no-candidates")}</p>
      ) : null}
      {selected ? (
        <div>
          <label>
            {translate(locale, "setup-map-title")}
            <select value={titleHeader} onChange={(event) => onTitle?.(event.target.value)}>
              {selected.headers.map((header) => (
                <option key={header} value={header}>
                  <AutoValue>{header}</AutoValue>
                </option>
              ))}
            </select>
          </label>
          <p className="help">{translate(locale, "setup-help-title")}</p>
          <label>
            {translate(locale, "setup-map-status")}
            <select value={statusHeader} onChange={(event) => onStatus?.(event.target.value)}>
              {selected.headers.map((header) => (
                <option key={header} value={header}>
                  <AutoValue>{header}</AutoValue>
                </option>
              ))}
            </select>
          </label>
          <p className="help">{translate(locale, "setup-help-status")}</p>
          <label>
            {translate(locale, "setup-map-id")}
            <select value={idHeader} onChange={(event) => onId?.(event.target.value)}>
              <option value="">{translate(locale, "setup-id-none")}</option>
              {selected.headers.map((header) => (
                <option key={header} value={header}>
                  <AutoValue>{header}</AutoValue>
                </option>
              ))}
            </select>
          </label>
          <p className="help">{translate(locale, "setup-help-id")}</p>
          <h4>{translate(locale, "setup-preview")}</h4>
          <p className="help">{translate(locale, "setup-help-preview")}</p>
          <p>
            <BidiText
              locale={locale}
              id="board-card-count"
              args={{ count: formatCount(locale, previewTotal) }}
            />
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
      {selectedFrontmatter ? (
        <div>
          <p className="help">{translate(locale, "setup-help-key")}</p>
          <p>
            {translate(locale, "setup-map-key")}:{" "}
            <b>
              <CodeValue>{selectedFrontmatter.key}</CodeValue>
            </b>
          </p>
          <label>
            {translate(locale, "setup-glob")}
            <input type="text" value={glob} onChange={(event) => onGlob?.(event.target.value)} />
          </label>
          <p className="help">
            <BidiText
              locale={locale}
              id="setup-help-glob"
              args={{ pattern: "notes/*.md" }}
              dirs={{ pattern: "ltr" }}
            />
          </p>
          <label>
            {translate(locale, "setup-title-key")}
            <select value={titleKey} onChange={(event) => onTitleKey?.(event.target.value)}>
              <option value="">{translate(locale, "setup-key-none")}</option>
              {(report?.frontmatter ?? []).map((candidate) => (
                <option key={candidate.key} value={candidate.key}>
                  <CodeValue>{candidate.key}</CodeValue>
                </option>
              ))}
            </select>
          </label>
          <p className="help">{translate(locale, "setup-help-title-key")}</p>
          <h4>{translate(locale, "setup-preview")}</h4>
          <p>
            <BidiText
              locale={locale}
              id="setup-preview-files"
              args={{ count: formatCount(locale, previewTotal) }}
            />
          </p>
          <button type="button" disabled={!glob.trim()} onClick={() => onConfirm?.()}>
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
  const [selectedFrontmatter, setSelectedFrontmatter] = useState<FrontMatterCandidate | null>(
    null
  );
  const [titleHeader, setTitleHeader] = useState("");
  const [statusHeader, setStatusHeader] = useState("");
  const [idHeader, setIdHeader] = useState("");
  const [glob, setGlob] = useState("**/*.md");
  const [titleKey, setTitleKey] = useState("");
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
    setSelectedFrontmatter(null);
    setTitleHeader(candidate.headers[0] ?? "");
    setStatusHeader(candidate.status_hint ?? candidate.headers[1] ?? "");
    setIdHeader("");
    setSaved(null);
  }

  function chooseFrontmatter(candidate: FrontMatterCandidate): void {
    setSelectedFrontmatter(candidate);
    setSelected(null);
    setGlob("**/*.md");
    setTitleKey("");
    setSaved(null);
  }

  async function confirm(): Promise<void> {
    if (selectedFrontmatter) {
      if (!glob.trim()) return;
      try {
        const view = await boardSetupSave(root, {
          relative: null,
          line: null,
          status_header: null,
          title_header: null,
          id_header: null,
          key: selectedFrontmatter.key,
          glob: glob.trim(),
          title_key: titleKey || null,
        });
        setSaved(view);
        setError(false);
        onDone();
      } catch {
        setError(true);
      }
      return;
    }
    if (!selected || !statusHeader || !titleHeader) return;
    try {
      const view = await boardSetupSave(root, {
        relative: selected.relative,
        line: selected.line,
        status_header: statusHeader,
        title_header: titleHeader,
        id_header: idHeader || null,
        key: null,
        glob: null,
        title_key: null,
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
      selectedFrontmatter={selectedFrontmatter}
      titleHeader={titleHeader}
      statusHeader={statusHeader}
      idHeader={idHeader}
      glob={glob}
      titleKey={titleKey}
      previewTotal={selectedFrontmatter?.files ?? preview?.total ?? 0}
      saved={saved}
      error={error}
      onChoose={choose}
      onChooseFrontmatter={chooseFrontmatter}
      onTitle={setTitleHeader}
      onStatus={setStatusHeader}
      onId={setIdHeader}
      onGlob={setGlob}
      onTitleKey={setTitleKey}
      onConfirm={() => void confirm()}
    />
  );
}
