import { describe, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(() => new Promise(() => undefined)) }));

import { addText, connect, parseCanvas, serializeCanvas, type Canvas } from "./ideationCanvas";
import {
  NOTES_FIELD,
  RESOURCES_FIELD,
  addResourceCard,
  attach,
  attachedTo,
  detach,
  errorCode,
  kindOf,
  linkedCards,
  noteOf,
  referenceCount,
  references,
  removeReferences,
  replacePath,
  resourceRows,
  sandboxedHtml,
  setNote,
} from "./ideationResources";
import { MarkdownText, ResourceLibrary, ResourceViewer } from "./ResourcePanel";

const PDF = "ایده‌پردازی/الهامات و منابع/طرح.pdf";
const PNG = "ایده‌پردازی/الهامات و منابع/دیوار سبز.png";

function board(): Canvas {
  let canvas: Canvas = { nodes: [], edges: [] };
  canvas = addText(canvas, "آبیاری خودکار", { id: "a" }).canvas;
  canvas = addText(canvas, "نور طبیعی", { id: "b" }).canvas;
  return canvas;
}

describe("resource kinds", () => {
  it("follow the extension like the backend", () => {
    expect(kindOf("a.JPG")).toBe("image");
    expect(kindOf(PDF)).toBe("pdf");
    expect(kindOf("x/یادداشت.md")).toBe("markdown");
    expect(kindOf("a.csv")).toBe("text");
    expect(kindOf("a.docx")).toBe("word");
    expect(kindOf("a.htm")).toBe("html");
    expect(kindOf("a.doc")).toBe("other");
    expect(kindOf("README")).toBe("other");
  });
});

describe("linking resources to cards", () => {
  it("attaches one resource to several cards, once each, and detaches without touching others", () => {
    let canvas = attach(board(), "a", PDF);
    canvas = attach(canvas, "a", PDF);
    canvas = attach(canvas, "b", PDF);
    canvas = attach(canvas, "b", PNG);
    expect(attachedTo(canvas.nodes[0])).toEqual([PDF]);
    expect(attachedTo(canvas.nodes[1])).toEqual([PDF, PNG]);
    expect(references(canvas, PDF).cards).toEqual(["a", "b"]);
    canvas = detach(canvas, "a", PDF);
    expect(RESOURCES_FIELD in canvas.nodes[0]).toBe(false);
    expect(attachedTo(canvas.nodes[1])).toEqual([PDF, PNG]);
  });

  it("puts a resource card on the board and finds cards linked to it by an edge", () => {
    const placed = addResourceCard(board(), PNG, { id: "f" });
    let canvas = connect(placed.canvas, "a", "f", "e1");
    canvas = attach(canvas, "b", PNG);
    const card = canvas.nodes.find((node) => node.id === "f");
    expect(card).toMatchObject({ type: "file", file: PNG, height: 200 });
    expect(referenceCount(canvas, PNG)).toBe(2);
    expect(linkedCards(canvas, PNG).sort()).toEqual(["a", "b"]);
  });

  it("keeps notes per resource and survives a save round trip", () => {
    let canvas = setNote(attach(board(), "a", PDF), PDF, "منبع اصلی طراحی");
    canvas = parseCanvas(serializeCanvas(canvas));
    expect(noteOf(canvas, PDF)).toBe("منبع اصلی طراحی");
    canvas = setNote(canvas, PDF, "  ");
    expect(NOTES_FIELD in canvas).toBe(false);
  });

  it("replaces a file everywhere and removes every reference on delete", () => {
    let canvas = attach(attach(board(), "a", PDF), "b", PDF);
    canvas = addResourceCard(canvas, PDF, { id: "f" }).canvas;
    canvas = connect(canvas, "a", "f", "e1");
    canvas = setNote(canvas, PDF, "یادداشت");
    const NEW = "ایده‌پردازی/الهامات و منابع/طرح (2).pdf";
    const replaced = replacePath(canvas, PDF, NEW);
    expect(referenceCount(replaced, PDF)).toBe(0);
    expect(referenceCount(replaced, NEW)).toBe(3);
    expect(noteOf(replaced, NEW)).toBe("یادداشت");
    const removed = removeReferences(canvas, PDF);
    expect(referenceCount(removed, PDF)).toBe(0);
    expect(removed.nodes.map((node) => node.id)).toEqual(["a", "b"]);
    expect(removed.edges).toEqual([]);
    expect(noteOf(removed, PDF)).toBe("");
  });

  it("lists files and missing references, searchable by name and note", () => {
    const canvas = setNote(attach(board(), "a", PNG), PDF, "طراحی داخلی");
    const files = [{ path: PDF, name: "طرح.pdf", kind: "pdf", size: 2048, modified: 0 }];
    const rows = resourceRows(canvas, files);
    expect(rows.map((row) => [row.name, row.present, row.references])).toEqual([
      ["دیوار سبز.png", false, 1],
      ["طرح.pdf", true, 0],
    ]);
    expect(resourceRows(canvas, files, "داخلی").map((row) => row.name)).toEqual(["طرح.pdf"]);
  });
});

describe("safety helpers", () => {
  it("blocks every network load in HTML resources", () => {
    const html = sandboxedHtml('<img src="https://example.com/x.png"><script>alert(1)</script>');
    expect(html.startsWith('<meta http-equiv="Content-Security-Policy" content="default-src \'none\'')).toBe(true);
  });

  it("reads stable codes from backend errors", () => {
    expect(errorCode("resource-in-use:3")).toBe("resource-in-use");
    expect(errorCode("resource-missing")).toBe("resource-missing");
  });
});

describe("resource interface", () => {
  it("renders Markdown as plain text, never as HTML", () => {
    const html = renderToStaticMarkup(<MarkdownText text={"# عنوان\n- بند <b>یک</b>\n\nمتن"} />);
    expect(html).toContain("<h3 dir=\"auto\">عنوان</h3>");
    expect(html).toContain("&lt;b&gt;");
    expect(html).not.toContain("<b>");
  });

  it("shows the library in Persian, with missing files marked", () => {
    const canvas = attach(board(), "a", PNG);
    const html = renderToStaticMarkup(
      <ResourceLibrary
        locale="fa"
        canvas={canvas}
        files={[{ path: PDF, name: "طرح.pdf", kind: "pdf", size: 2048, modified: 0 }]}
        editable
        attachLabel={null}
        busy={false}
        onAdd={() => undefined}
        onOpen={() => undefined}
        onPick={() => undefined}
        onCancelAttach={() => undefined}
      />
    );
    expect(html).toContain("افزودن فایل");
    expect(html).toContain("طرح.pdf");
    expect(html).toContain("فایل پیدا نشد");
    expect(html).toContain("روی بوم نیست");
  });

  it("opens the viewer with note, linked cards and a guarded delete", () => {
    const canvas = attach(attach(board(), "a", PDF), "b", PDF);
    const html = renderToStaticMarkup(
      <ResourceViewer
        locale="fa"
        root="/tmp/x"
        path={PDF}
        canvas={canvas}
        present
        editable
        selectedCard={null}
        cardLabel={(id) => (id === "a" ? "آبیاری خودکار" : "نور طبیعی")}
        onClose={() => undefined}
        onNote={() => undefined}
        onAddCard={() => undefined}
        onAttach={() => undefined}
        onReveal={() => undefined}
        onOpenExternal={async () => undefined}
        onShowFolder={async () => undefined}
        onReplace={async () => undefined}
        onDelete={async () => undefined}
      />
    );
    expect(html).toContain('role="dialog"');
    expect(html).toContain("یادداشت دربارهٔ این منبع");
    expect(html).toContain("آبیاری خودکار");
    expect(html).toContain("نور طبیعی");
    expect(html).toContain("باز کردن با برنامهٔ سیستم");
    expect(html).toContain("حذف فایل…");
    // The delete needs a second, explicit confirmation.
    expect(html).not.toContain("فایل را حذف کن");
  });
});
