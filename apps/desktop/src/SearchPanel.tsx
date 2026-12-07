import type { RefObject } from "react";
import type { SearchHitView } from "./generated/SearchHitView";
import type { SearchView } from "./generated/SearchView";
import { textDirection, translate, type Locale } from "./i18n";
import { AutoValue, BidiText, PathValue } from "./bidi";
import { formatCount } from "./status";
import {
  SEARCH_OPERATORS,
  escapeSnippet,
  displayCount,
  kindKey,
  noResultsKey,
  phaseFor,
  relativeLabel,
  stateKey,
} from "./search";

type Props = {
  locale: Locale;
  root: string;
  query: string;
  onQuery: (value: string) => void;
  view: SearchView | null;
  loading: boolean;
  error: boolean;
  message: string;
  active: number;
  onActive: (value: number) => void;
  onSearch: () => void;
  onRebuild: () => void;
  onOpen: (hit: SearchHitView) => void;
  onBack: () => void;
  inputRef: RefObject<HTMLInputElement>;
};

export function SearchPanel({
  locale,
  root,
  query,
  onQuery,
  view,
  loading,
  error,
  message,
  active,
  onActive,
  onSearch,
  onRebuild,
  onOpen,
  onBack,
  inputRef,
}: Props) {
  const phase = phaseFor(view, loading, error, query);
  const direction = textDirection(locale);

  function onKeyDown(event: React.KeyboardEvent<HTMLInputElement>): void {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      onActive(
        (function () {
          const count = view?.hits.length ?? 0;
          if (count === 0) return -1;
          if (event.key === "ArrowDown") return (active + 1) % count;
          return active <= 0 ? count - 1 : active - 1;
        })()
      );
      return;
    }
    if (event.key === "Enter") {
      event.preventDefault();
      const hit = view?.hits[active];
      if (hit) onOpen(hit);
      return;
    }
    if (event.key === "Escape") {
      event.preventDefault();
      onBack();
    }
  }

  return (
    <section className="search-view">
      <h3>{translate(locale, "search-title")}</h3>
      <button type="button" onClick={onBack}>
        {translate(locale, "hub-back")}
      </button>
      <div className="search-controls">
        <input
          ref={inputRef}
          type="search"
          role="searchbox"
          dir={direction}
          aria-label={translate(locale, "search-input-label")}
          placeholder={translate(locale, "search-placeholder")}
          value={query}
          onChange={(event) => onQuery(event.target.value)}
          onKeyDown={onKeyDown}
        />
        <button type="button" disabled={!query.trim() || loading} onClick={onSearch}>
          {translate(locale, "search-action")}
        </button>
        <button type="button" disabled={loading} onClick={onRebuild}>
          {translate(locale, "search-rebuild")}
        </button>
      </div>
      {view ? (
        <p className="search-status">
          {translate(locale, stateKey(view.state))}
          {" · "}
          <BidiText
            locale={locale}
            id="search-counts"
            args={{
              indexed: formatCount(locale, view.indexed),
              skipped: formatCount(locale, view.skipped),
              errors: formatCount(locale, view.errors),
            }}
          />
          {view.fuzzy_count > 0 ? (
            <>
              {" · "}
              <span data-fuzzy="true">{translate(locale, "search-fuzzy-note")}</span>
            </>
          ) : null}
        </p>
      ) : null}
      {message ? <p role="status">{message}</p> : null}
      {phase === "loading" ? <p>{translate(locale, "search-loading")}</p> : null}
      {phase === "error" ? <p role="alert">{translate(locale, "search-error")}</p> : null}
      {phase === "empty" ? (
        <p className="search-hint">
          <BidiText
            locale={locale}
            id="search-hint"
            args={{ operators: SEARCH_OPERATORS }}
            dirs={{ operators: "ltr" }}
          />
        </p>
      ) : null}
      {phase === "no-results" && view ? (
        <p>
          <BidiText
            locale={locale}
            id={noResultsKey(view.state)}
            args={{ count: displayCount(view.indexed, locale) }}
          />
        </p>
      ) : null}
      {phase === "results" && view ? (
        <ol className="search-results">
          {view.hits.map((hit, index) => (
            <li key={hit.location.relative_path + ":" + hit.location.line}>
              <button
                type="button"
                className={index === active ? "search-hit active" : "search-hit"}
                aria-current={index === active ? "true" : undefined}
                onFocus={() => onActive(index)}
                onClick={() => onOpen(hit)}
              >
                <span className="search-hit-title">
                  <AutoValue>{hit.title || hit.file_name}</AutoValue>
                </span>
                <span className="search-hit-path">
                  <PathValue>{relativeLabel(hit.location.relative_path, root)}</PathValue>
                </span>
                <span className="search-hit-meta">
                  <AutoValue>{hit.location.section}</AutoValue>
                  {" · "}
                  {formatCount(locale, hit.location.line)}
                  {" · "}
                  {translate(locale, kindKey(hit.kind))}
                  {hit.fuzzy ? " · " + translate(locale, "search-fuzzy-label") : ""}
                </span>
                <span className="search-hit-snippet">
                  <bdi dir="auto">{escapeSnippet(hit.snippet)}</bdi>
                </span>
              </button>
            </li>
          ))}
        </ol>
      ) : null}
    </section>
  );
}
