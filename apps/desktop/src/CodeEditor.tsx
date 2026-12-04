import { EditorState } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { markdown } from "@codemirror/lang-markdown";
import { basicSetup } from "codemirror";
import { useEffect, useRef } from "react";

type Props = {
  value: string;
  dir: "ltr" | "rtl";
  onChange: (value: string) => void;
  line?: number;
  readOnly?: boolean;
};

export function CodeEditor({ value, dir, onChange, line, readOnly }: Props) {
  const host = useRef<HTMLDivElement>(null);
  const change = useRef(onChange);
  change.current = onChange;
  const targetLine = useRef(line);
  targetLine.current = line;

  useEffect(() => {
    const parent = host.current;
    if (!parent) return;
    const view = new EditorView({
      parent,
      state: EditorState.create({
        doc: value,
        extensions: [
          basicSetup,
          markdown(),
          EditorView.lineWrapping,
          ...(readOnly ? [EditorState.readOnly.of(true)] : []),
          EditorView.theme({ "&": { direction: dir } }),
          EditorView.updateListener.of((update) => {
            if (update.docChanged) change.current(update.state.doc.toString());
          }),
        ],
      }),
    });
    if (targetLine.current && targetLine.current > 0) {
      const total = view.state.doc.lines;
      const lineNumber = Math.min(targetLine.current, total);
      const target = view.state.doc.line(lineNumber);
      view.dispatch({
        selection: { anchor: target.from, head: target.from },
        scrollIntoView: true,
      });
    }
    return () => view.destroy();
  }, [dir, readOnly, value]);

  return <div ref={host} className="decision-editor" />;
}
