import { boardCardLabel, boardCount, boardDiagnostics, boardStateKey } from "./board";
import type { BoardCard } from "./generated/BoardCard";
import type { BoardView } from "./generated/BoardView";
import { translate, type Locale } from "./i18n";
import { columnLabel } from "./folderBoard";
import { formatCount } from "./status";

export function BoardPanel({
  view,
  error,
  loading,
  locale,
  onSelectCard,
  selectedId,
  onSetupBoard,
}: {
  view: BoardView | null;
  error: string | null;
  loading: boolean;
  locale: Locale;
  onSelectCard?: (card: BoardCard) => void;
  selectedId?: string | null;
  onSetupBoard?: () => void;
}) {
  return (
    <>
      {loading ? <p role="status">{translate(locale, "board-loading")}</p> : null}
      {error ? <p role="alert">{translate(locale, "error-board")}</p> : null}
      {onSetupBoard && (!view || view.state !== "valid") ? (
        <button type="button" onClick={onSetupBoard}>
          {translate(locale, "action-setup-board")}
        </button>
      ) : null}
      {view && !error ? (
        view.state === "valid" ? (
          <div>
            <p>
              {translate(locale, "board-card-count", {
                count: formatCount(locale, boardCount(view)),
              })}
            </p>
            <div className="board-columns">
              {view.columns.map((column) => (
                <section className="board-column" key={column.status} aria-label={column.status}>
                  <h4>{columnLabel(locale, column)}</h4>
                  <ul>
                    {column.cards.map((card) => (
                      <li key={card.id}>
                        <article
                          tabIndex={0}
                          role={onSelectCard ? "button" : undefined}
                          aria-pressed={onSelectCard ? selectedId === card.id : undefined}
                          aria-label={boardCardLabel(
                            view.kind === "frontmatter" ? card.relative : card.title,
                            card.status
                          )}
                          className={selectedId === card.id ? "board-card selected" : undefined}
                          onClick={onSelectCard ? () => onSelectCard(card) : undefined}
                          onKeyDown={
                            onSelectCard
                              ? (event) => {
                                  if (event.key === "Enter" || event.key === " ") {
                                    event.preventDefault();
                                    onSelectCard(card);
                                  }
                                }
                              : undefined
                          }
                        >
                          <b>{view.kind === "frontmatter" ? card.relative : card.title}</b> ·{" "}
                          {card.status}
                        </article>
                      </li>
                    ))}
                  </ul>
                </section>
              ))}
            </div>
          </div>
        ) : (
          <p role="status">{translate(locale, boardStateKey(view.state))}</p>
        )
      ) : null}
      {view && view.diagnostics.length > 0 ? (
        <div>
          <h4>{translate(locale, "hub-diagnostics")}</h4>
          <ul>
            {boardDiagnostics(view).map((item) => (
              <li key={item}>{item}</li>
            ))}
          </ul>
        </div>
      ) : null}
    </>
  );
}
