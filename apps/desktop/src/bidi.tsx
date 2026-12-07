import type { ReactNode } from "react";
import { translateParts, type Locale } from "./i18n";

export type Isolation = "auto" | "ltr" | "rtl";

function classes(...values: Array<string | undefined>): string {
  return values.filter((value): value is string => Boolean(value)).join(" ");
}

/**
 * Wraps a mixed-direction value in an explicit bidi isolation element so it
 * cannot reorder the Persian sentence around it.
 */
export function Isolate({
  children,
  dir = "auto",
  className,
  kind,
}: {
  children: ReactNode;
  dir?: Isolation;
  className?: string;
  kind?: string;
}) {
  return (
    <bdi dir={dir} className={classes("bidi-value", className)} data-bidi={kind}>
      {children}
    </bdi>
  );
}

/** A file path, a folder or a colon-suffixed location: always LTR and mono. */
export function PathValue({ children }: { children: ReactNode }) {
  return (
    <bdi dir="ltr" className="bidi-value bidi-code bidi-path" data-bidi="path">
      {children}
    </bdi>
  );
}

/** An identifier, hash, CLI token or status value written in Latin script. */
export function CodeValue({ children }: { children: ReactNode }) {
  return (
    <bdi dir="ltr" className="bidi-value bidi-code" data-bidi="code">
      {children}
    </bdi>
  );
}

/** Free text that may be Persian, Latin or both: direction from its content. */
export function AutoValue({ children }: { children: ReactNode }) {
  return (
    <bdi dir="auto" className="bidi-value" data-bidi="text">
      {children}
    </bdi>
  );
}

/**
 * Renders a Fluent message as structured parts: literal text stays in the
 * sentence, every interpolated value gets its own isolation element. This is
 * how Persian punctuation keeps its place next to a Latin file name.
 */
export function BidiText({
  locale,
  id,
  args,
  dirs,
}: {
  locale: Locale;
  id: string;
  args?: Record<string, string | number>;
  dirs?: Record<string, Isolation>;
}) {
  const parts = translateParts(locale, id, args);
  return (
    <>
      {parts.map((part, index) =>
        part.kind === "text" ? (
          part.text
        ) : (
          <bdi
            key={index}
            dir={dirs?.[part.name] ?? "auto"}
            className={classes(
              "bidi-value",
              dirs?.[part.name] === "ltr" ? "bidi-code" : undefined
            )}
            data-bidi={part.name}
          >
            {part.text}
          </bdi>
        )
      )}
    </>
  );
}
