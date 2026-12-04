import { boardCardLabel, boardCount, boardDiagnostics, boardStateKey } from "./board";
import type { BoardView } from "./generated/BoardView";
import { translate, type Locale } from "./i18n";
import { columnLabel } from "./folderBoard";

export function BoardPanel({
  view,
  error,
  loading,
  locale,
}: {
  view: BoardView | null;
  error: string | null;
  loading: boolean;
  locale: Locale;
}) {
  return (
    <>
      {loading ? <p role="status">{translate(locale, "board-loading")}</p> : null}
      {error ? <p role="alert">{translate(locale, "error-board")}</p> : null}
      {view && !error ? (
        view.state === "valid" ? (
          <div>
            <p>{translate(locale, "board-card-count", { count: boardCount(view) })}</p>
            <div className="board-columns">
              {view.columns.map((column) => (
                <section className="board-column" key={column.status} aria-label={column.status}>
                  <h4>{columnLabel(locale, column)}</h4>
                  <ul>
                    {column.cards.map((card) => (
                      <li key={card.id}>
                        <article tabIndex={0} aria-label={boardCardLabel(card.title, card.status)}>
                          <b>{card.title}</b> · {card.status}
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
