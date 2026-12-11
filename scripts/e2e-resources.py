#!/usr/bin/env python3
"""Real-GUI acceptance run for the ideation resources (ADR-0033, proposed).

Uses the helpers of scripts/e2e-projects.py (same environment variables):

  CORESMART_E2E_APP=target/debug/coresmart-desktop \
  CORESMART_E2E_FIRST=/path/to/a-real-project \
  dbus-run-session -- python3 scripts/e2e-resources.py

CORESMART_E2E_FIRST (a real project) is not written to and must stay
byte-identical. All other
data is synthetic: a new project is created in a temporary folder, sample
files (image, PDF, text, Markdown, Word, HTML) are generated, added, viewed,
linked to cards, detached and deleted, then the app is restarted and the
project folder is moved.
"""

import importlib.util
import json
import os
import subprocess
import sys
import time
import zipfile
from pathlib import Path

from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys

_spec = importlib.util.spec_from_file_location("e2e", Path(__file__).with_name("e2e-projects.py"))
e2e = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(e2e)

CANVAS = "ایده‌پردازی/بوم ایده‌ها.canvas"
RES = "ایده‌پردازی/الهامات و منابع"
RAW = "ایده‌پردازی/ایده‌های خام"
CARD_A = "آبیاری خودکار"
CARD_B = "نور طبیعی"
NOTE = "منبع اصلی برای طراحی سیستم آب"
PERSIAN_FILE = "یادداشت الهام.md"
record, shot, text, wait_text, click_button = e2e.record, e2e.shot, e2e.text, e2e.wait_text, e2e.click_button


def board(root: Path):
    path = root / CANVAS
    return json.loads(path.read_text(encoding="utf-8")) if path.exists() else None


def wait_saved(d, timeout=10):
    deadline = time.time() + timeout
    time.sleep(0.8)
    while time.time() < deadline:
        if d.find_element(By.CSS_SELECTOR, ".ideation-save").text == "ذخیره شد":
            return True
        time.sleep(0.3)
    return False


def until(check, timeout=10):
    deadline = time.time() + timeout
    while time.time() < deadline:
        try:
            if check():
                return True
        except Exception:  # noqa: BLE001 - element may be re-rendering
            pass
        time.sleep(0.3)
    return False


def blur(d):
    d.find_element(By.CSS_SELECTOR, ".ideation-head h2").click()
    time.sleep(0.3)


def card(d, needle):
    for node in d.find_elements(By.CSS_SELECTOR, "[data-node-id]"):
        if needle in node.text:
            d.execute_script("arguments[0].scrollIntoView({block: 'center', inline: 'center'})", node)
            time.sleep(0.2)
            return node
    raise AssertionError(f"card not found: {needle}")


def select_card(d, needle):
    node = card(d, needle)
    node.find_element(By.CSS_SELECTOR, ".idea-body").click()
    time.sleep(0.3)
    return card(d, needle)


def tab(d, label):
    click_button(d, label, d.find_element(By.CSS_SELECTOR, ".ideation-tabs"))
    time.sleep(0.3)


def all_text(d):
    """Text of the whole page, including parts scrolled out of view."""
    return d.execute_script("return document.body.textContent")


def library_row(d, name):
    for row in d.find_elements(By.CSS_SELECTOR, "li.resource-row"):
        if name in row.get_attribute("textContent"):
            d.execute_script("arguments[0].scrollIntoView({block: 'center'})", row)
            time.sleep(0.2)
            return row
    raise AssertionError(f"resource row not found: {name}")


def viewer(d):
    return d.find_element(By.CSS_SELECTOR, ".resource-viewer")


def close_viewer(d):
    click_button(d, "بستن", viewer(d))
    time.sleep(0.4)


def add_file(d, path: Path):
    """Add a file from the Resources tab (not attached to a card)."""
    tab(d, "منابع")
    shot(d, "before-add-" + path.stem)
    click_button(d, "افزودن فایل")
    ok, _ = e2e.answer_dialog(path)
    if not ok:
        shot(d, "add-failed-" + path.stem)
    return ok


def open_from_library(d, name):
    tab(d, "منابع")
    library_row(d, name).find_element(By.TAG_NAME, "button").click()
    until(lambda: viewer(d).is_displayed())
    time.sleep(1)


def fit_window(d, width, height):
    d.set_window_size(width, height)
    time.sleep(1)
    return d.execute_script(
        "return document.documentElement.scrollWidth <= window.innerWidth + 1")


def make_samples(folder: Path) -> dict:
    folder.mkdir(parents=True, exist_ok=True)
    image = folder / "garden.png"
    subprocess.run(["convert", "-size", "1600x1000", "gradient:#d8efdc-#2f7d62",
                    "-fill", "#1d4d3c", "-pointsize", "90", "-annotate", "+120+520", "GARDEN 1600x1000",
                    str(image)], check=True)
    pdf = folder / "design.pdf"
    subprocess.run(["convert",
                    "(", "-size", "600x400", "xc:white", "-pointsize", "48", "-annotate", "+60+200", "Page one", ")",
                    "(", "-size", "600x400", "xc:white", "-pointsize", "48", "-annotate", "+60+200", "Page two", ")",
                    str(pdf)], check=True)
    txt = folder / "notes.txt"
    txt.write_text("فهرست گیاهان کم‌نیاز\nپوتوس\nسانسوریا\n", encoding="utf-8")
    md = folder / "plan.md"
    md.write_text("# طرح آبیاری\n\n- مخزن ۲۰ لیتری\n- پمپ کوچک\n\nآب باید **هر روز** بررسی شود.\n",
                  encoding="utf-8")
    docx = folder / "report.docx"
    body = ("<w:p><w:r><w:t>گزارش بازدید از گلخانه</w:t></w:r></w:p>"
            "<w:p><w:r><w:t>دمای مناسب: ۲۴ درجه</w:t></w:r></w:p>")
    with zipfile.ZipFile(docx, "w", zipfile.ZIP_DEFLATED) as archive:
        archive.writestr("[Content_Types].xml", "<Types/>")
        archive.writestr("word/document.xml",
                         '<?xml version="1.0" encoding="UTF-8"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>'
                         + body + "</w:body></w:document>")
    html = folder / "page.html"
    html.write_text('<html><body><h1 id="t">صفحهٔ الهام</h1><img src="https://example.com/x.png">'
                    '<script>document.getElementById("t").textContent="SCRIPT RAN";</script></body></html>',
                    encoding="utf-8")
    return {"image": image, "pdf": pdf, "txt": txt, "md": md, "docx": docx, "html": html}


def main():
    first_before = e2e.snapshot(e2e.FIRST)
    e2e.NEW_PARENT.mkdir(parents=True)
    samples = make_samples(e2e.WORK / "samples")
    samples_before = {name: path.read_bytes() for name, path in samples.items()}

    xvfb = subprocess.Popen(["Xvfb", e2e.DISPLAY, "-screen", "0", "1400x1000x24"],
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(1.5)
    env = {**os.environ, "DISPLAY": e2e.DISPLAY, "CORESMART_DATA_DIR": str(e2e.DATA),
           "WEBKIT_DISABLE_COMPOSITING_MODE": "1", "GTK_USE_PORTAL": "0"}
    driver_proc = subprocess.Popen([str(Path.home() / ".cargo/bin/tauri-driver")], env=env,
                                   stdout=open(e2e.OUT / "tauri-driver.log", "w"),
                                   stderr=subprocess.STDOUT)
    time.sleep(2)
    project = e2e.NEW_PARENT / e2e.UNNAMED
    d = None
    earlier = None
    try:
        d = e2e.start_driver()
        d.set_window_size(1400, 1000)
        wait_text(d, e2e.QUESTION)

        # A new project opens on the ideation space; two cards to link to.
        click_button(d, e2e.PATH_NONE)
        wait_text(d, "نام پوشه")
        click_button(d, "انتخاب محل")
        e2e.answer_dialog(e2e.NEW_PARENT)
        wait_text(d, str(e2e.NEW_PARENT))
        click_button(d, "ساخت پروژه")
        wait_text(d, "فضای ایده‌پردازی")
        time.sleep(1)
        # Earlier files in the project that must stay untouched, including a
        # resource whose name the next import would take.
        (project / RAW / "فکر قدیمی.md").write_text("قبلاً نوشته شده", encoding="utf-8")
        (project / RES / "garden.png").write_bytes(b"\x89PNG\r\n\x1a\n earlier file")
        (project / RES / PERSIAN_FILE).write_text("# نام فارسی\nاین فایل بیرون از برنامه کپی شده است.",
                                                  encoding="utf-8")
        earlier = e2e.snapshot(project)

        quick = d.find_element(By.CSS_SELECTOR, ".ideation-quick input")
        quick.send_keys(CARD_A + Keys.ENTER)
        wait_saved(d)
        d.find_element(By.CSS_SELECTOR, "li.suggestion-idea button").click()
        d.find_element(By.CSS_SELECTOR, ".idea-text-input").send_keys(CARD_B)
        blur(d)
        wait_saved(d)

        # 1. Add an image and show it on the board.
        d.find_element(By.CSS_SELECTOR, "li.suggestion-image button").click()
        ok, _ = e2e.answer_dialog(samples["image"])
        wait_saved(d)
        time.sleep(1)
        files = [n for n in board(project)["nodes"] if n["type"] == "file"]
        record("1. image added: copied under a free name, earlier file kept",
               ok and len(files) == 1 and files[0]["file"] == f"{RES}/garden (2).png"
               and (project / RES / "garden (2).png").read_bytes() == samples_before["image"]
               and (project / RES / "garden.png").read_bytes().endswith(b"earlier file"),
               files[0]["file"] if files else "no file card")
        imgs = d.find_elements(By.CSS_SELECTOR, ".idea-image img")
        record("1. image shown on the board", bool(imgs) and imgs[0].get_attribute("src").startswith("data:image/png"))

        # 2. Open the image large, zoom in.
        d.execute_script("arguments[0].scrollIntoView({block:'center'})", imgs[0])
        d.execute_script("arguments[0].dispatchEvent(new MouseEvent('dblclick', {bubbles: true}))", imgs[0])
        until(lambda: viewer(d).find_element(By.CSS_SELECTOR, ".resource-image-scroll img").get_attribute("src").startswith("blob:"))
        big = viewer(d).find_element(By.CSS_SELECTOR, ".resource-image-scroll img")
        fit_width = big.size["width"]
        shot(d, "image-viewer-fit")
        click_button(d, "100%", viewer(d))
        time.sleep(0.6)
        full_width = viewer(d).find_element(By.CSS_SELECTOR, ".resource-image-scroll img").size["width"]
        d.find_element(By.CSS_SELECTOR, ".resource-zoom button[aria-label='بزرگ‌نمایی']").click()
        time.sleep(0.6)
        zoomed = viewer(d).find_element(By.CSS_SELECTOR, ".resource-image-scroll img").size["width"]
        shot(d, "image-viewer-zoomed")
        record("2. image opens large with zoom", full_width == 1600 and zoomed > full_width > fit_width,
               f"fit {fit_width}px, 100% {full_width}px, zoomed {zoomed}px")
        close_viewer(d)

        # 3. PDF: added, paged and zoomable in the built-in viewer.
        record("3. PDF added from the resources tab", add_file(d, samples["pdf"])
               and until(lambda: "design.pdf" in all_text(d)))
        open_from_library(d, "design.pdf")
        frame = viewer(d).find_element(By.CSS_SELECTOR, "iframe.resource-frame")
        record("3. PDF shown inside the app", frame.get_attribute("src").startswith("blob:"))
        time.sleep(3)
        # The webview's own PDF viewer is not reachable through WebDriver;
        # its page count ("1 of 2") and zoom controls are checked on the
        # screenshot.
        shot(d, "pdf-viewer")
        close_viewer(d)

        # 4. Text and Markdown (Persian content and a Persian file name).
        add_file(d, samples["txt"])
        until(lambda: "notes.txt" in all_text(d))
        open_from_library(d, "notes.txt")
        until(lambda: "سانسوریا" in viewer(d).text)
        record("4. text file readable", "فهرست گیاهان کم‌نیاز" in viewer(d).text)
        close_viewer(d)
        add_file(d, samples["md"])
        until(lambda: "plan.md" in all_text(d))
        open_from_library(d, "plan.md")
        until(lambda: "طرح آبیاری" in viewer(d).text)
        headings = viewer(d).find_elements(By.CSS_SELECTOR, ".resource-markdown h3")
        shot(d, "markdown-viewer")
        record("4. Markdown readable with headings and list",
               bool(headings) and "• مخزن ۲۰ لیتری" in viewer(d).text)
        close_viewer(d)
        open_from_library(d, PERSIAN_FILE)
        until(lambda: "نام فارسی" in viewer(d).text)
        record("4. Persian file name kept and readable",
               PERSIAN_FILE in viewer(d).text and "بیرون از برنامه" in viewer(d).text)
        close_viewer(d)

        # 5. Word.
        add_file(d, samples["docx"])
        until(lambda: "report.docx" in all_text(d))
        open_from_library(d, "report.docx")
        until(lambda: "گزارش بازدید" in viewer(d).text)
        shot(d, "word-viewer")
        record("5. Word document readable", "دمای مناسب: ۲۴ درجه" in viewer(d).text)
        close_viewer(d)

        # HTML in a sandbox: no script, no network.
        add_file(d, samples["html"])
        until(lambda: "page.html" in all_text(d))
        open_from_library(d, "page.html")
        frame = viewer(d).find_element(By.CSS_SELECTOR, "iframe.resource-html")
        sandbox = frame.get_attribute("sandbox")
        d.switch_to.frame(frame)
        html_text = d.find_element(By.TAG_NAME, "body").text
        d.switch_to.default_content()
        record("HTML shown sandboxed, scripts blocked",
               sandbox == "" and "صفحهٔ الهام" in html_text and "SCRIPT RAN" not in html_text, html_text[:60])
        close_viewer(d)

        # 6. One resource linked to two cards.
        for needle in [CARD_A, CARD_B]:
            node = select_card(d, needle)
            click_button(d, "منبع", node.find_element(By.CSS_SELECTOR, ".idea-actions"))
            until(lambda: "منبعی را برای کارت" in all_text(d))
            library_row(d, "design.pdf").find_element(By.TAG_NAME, "button").click()
            wait_saved(d)
        saved = board(project)
        attached = {n.get("text"): n.get("coresmartResources", []) for n in saved["nodes"] if n["type"] == "text"}
        pdf_path = f"{RES}/design.pdf"
        record("6. one resource attached to two cards",
               attached.get(CARD_A) == [pdf_path] and attached.get(CARD_B) == [pdf_path])
        chip = card(d, CARD_A).find_element(By.CSS_SELECTOR, ".idea-chip")
        record("6. cards show their resource", "design.pdf" in chip.text)
        chip.click()
        until(lambda: viewer(d).is_displayed())
        linked = viewer(d).find_element(By.CSS_SELECTOR, ".resource-links").text
        record("6. resource opens from its card and lists both cards", CARD_A in linked and CARD_B in linked)
        note = viewer(d).find_element(By.CSS_SELECTOR, ".resource-note textarea")
        note.send_keys(NOTE)
        viewer(d).find_element(By.CSS_SELECTOR, ".resource-title h3").click()
        wait_saved(d)
        record("note about a resource saved on the board",
               board(project).get("coresmartResourceNotes", {}).get(pdf_path) == NOTE)
        shot(d, "pdf-linked-viewer")
        close_viewer(d)
        tab(d, "منابع")
        used = library_row(d, "design.pdf").text
        # Two cards plus the resource card made when it was added.
        record("library shows where a resource is used", "در 3 جای بوم" in used or "در ۳ جای بوم" in used, used)
        search = d.find_element(By.CSS_SELECTOR, ".resource-library-tools input")
        search.send_keys("طراحی سیستم")
        time.sleep(0.4)
        rows = d.find_elements(By.CSS_SELECTOR, "li.resource-row")
        record("resources can be found by name or note",
               len(rows) == 1 and "design.pdf" in rows[0].get_attribute("textContent"))
        search.send_keys(Keys.CONTROL, "a")
        search.send_keys(Keys.BACKSPACE)
        shot(d, "library")

        # 7. Detach from one card: the file stays.
        node = select_card(d, CARD_A)
        node.find_element(By.CSS_SELECTOR, ".idea-chip-remove").click()
        wait_saved(d)
        saved = board(project)
        attached = {n.get("text"): n.get("coresmartResources", []) for n in saved["nodes"] if n["type"] == "text"}
        record("7. detached from one card without deleting the file",
               attached.get(CARD_A, []) == [] and attached.get(CARD_B) == [pdf_path]
               and (project / pdf_path).read_bytes() == samples_before["pdf"])

        # Resource card on the board, linked to a card.
        before_md = {n["id"] for n in board(project)["nodes"] if n["type"] == "file"}
        select_card(d, CARD_B)
        open_from_library(d, "plan.md")
        click_button(d, "روی بوم بگذار", viewer(d))
        wait_saved(d)
        saved = board(project)
        md_cards = [n for n in saved["nodes"] if n["type"] == "file" and n["file"] == f"{RES}/plan.md"
                    and n["id"] not in before_md]
        b_id = next(n["id"] for n in saved["nodes"] if n.get("text") == CARD_B)
        record("a resource card can stand on the board, connected to the chosen card",
               len(md_cards) == 1 and any({e["fromNode"], e["toNode"]} == {b_id, md_cards[0]["id"]} for e in saved["edges"]))

        # 8. Delete a used resource: guarded, references removed, file gone.
        open_from_library(d, "design.pdf")
        click_button(d, "حذف فایل…", viewer(d))
        warning = viewer(d).find_element(By.CSS_SELECTOR, ".resource-confirm").text
        shot(d, "delete-confirm")
        # One card and the resource card still use it.
        record("8. deleting a used file asks first and says where it is used", "2 جای بوم" in warning or "۲ جای بوم" in warning, warning[:80])
        click_button(d, "فایل را حذف کن", viewer(d))
        until(lambda: not d.find_elements(By.CSS_SELECTOR, ".resource-viewer"))
        time.sleep(1)
        saved = board(project)
        refs = json.dumps(saved, ensure_ascii=False).count("design.pdf")
        record("8. file deleted and its references and note removed",
               not (project / pdf_path).exists() and refs == 0 and samples["pdf"].read_bytes() == samples_before["pdf"])
        record("8. other resources untouched", all((project / RES / n).is_file() for n in
                                                    ["garden.png", "garden (2).png", "notes.txt", "plan.md", "report.docx", "page.html", PERSIAN_FILE]))

        # 12. Different window sizes.
        sizes_ok = []
        for width, height in [(1400, 1000), (1024, 768), (760, 900)]:
            sizes_ok.append(fit_window(d, width, height))
            shot(d, f"board-{width}")
            open_from_library(d, "garden (2).png")
            sizes_ok.append(fit_window(d, width, height) and viewer(d).size["width"] <= width)
            shot(d, f"viewer-{width}")
            close_viewer(d)
        record("12. no horizontal overflow at 1400, 1024 and 760 px", all(sizes_ok), str(sizes_ok))
        d.set_window_size(1400, 1000)
        d.quit()
        d = None

        # 9. Restart: everything comes back from disk.
        d = e2e.start_driver()
        d.set_window_size(1400, 1000)
        time.sleep(3)
        shot(d, "restart-first-screen")
        wait_text(d, e2e.UNNAMED)
        click_button(d, "باز کردن", e2e.row(d, e2e.UNNAMED))
        # The path was not saved (opt-in, ADR-0028), so the folder is chosen again.
        e2e.answer_dialog(project)
        wait_text(d, CARD_B)
        time.sleep(1.5)
        tab(d, "منابع")
        names = [r.get_attribute("textContent") for r in d.find_elements(By.CSS_SELECTOR, "li.resource-row")]
        record("9. after restart the board, chips and resource list come back",
               "plan.md" in all_text(d) and any("report.docx" in n for n in names)
               and bool(d.find_elements(By.CSS_SELECTOR, ".idea-image img[src^='data:image']")))
        shot(d, "after-restart")
        click_button(d, "تغییر پروژه")
        wait_text(d, "پروژه‌ها")

        # 10. Move the whole project: references stay valid.
        moved = e2e.NEW_PARENT / "moved-project"
        project.rename(moved)
        project = moved
        click_button(d, "باز کردن", e2e.row(d, e2e.UNNAMED))
        e2e.answer_dialog(moved)
        wait_text(d, CARD_B)
        time.sleep(1.5)
        tab(d, "منابع")
        missing = d.find_elements(By.CSS_SELECTOR, "li.resource-row.is-missing")
        record("10. after moving the project every resource is found",
               not missing and bool(d.find_elements(By.CSS_SELECTOR, ".idea-image img[src^='data:image']")))
        open_from_library(d, "report.docx")
        until(lambda: "گزارش بازدید" in viewer(d).text)
        record("10. documents open from the moved project", "گزارش بازدید" in viewer(d).text)
        shot(d, "after-move")
        close_viewer(d)
    finally:
        if d is not None:
            try:
                d.quit()
            except Exception:  # noqa: BLE001
                pass
        after = e2e.snapshot(project) if project.exists() else {}
        record("11. earlier project files unchanged",
               earlier is not None and all(after.get(k) == v for k, v in earlier.items()))
        record("11. sample source files never changed",
               all(samples[n].read_bytes() == b for n, b in samples_before.items()))
        record("viewed real project byte-identical", e2e.snapshot(e2e.FIRST) == first_before)
        driver_proc.terminate()
        xvfb.terminate()
        (e2e.OUT / "report-resources.json").write_text(json.dumps(e2e.results, ensure_ascii=False, indent=2))
    failed = [r for r in e2e.results if not r["ok"]]
    print(f"\n{len(e2e.results) - len(failed)}/{len(e2e.results)} checks passed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
