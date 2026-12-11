#!/usr/bin/env python3
"""Real-GUI acceptance run for the ideation canvas (ADR-0032, proposed).

Uses the helpers of scripts/e2e-projects.py (same environment variables):

  CORESMART_E2E_APP=target/debug/coresmart-desktop \
  CORESMART_E2E_FIRST=/path/to/copy-of-a-real-project \
  CORESMART_E2E_SECOND_COPY=/path/to/another-copy-of-it \
  dbus-run-session -- python3 scripts/e2e-ideation.py

CORESMART_E2E_FIRST is opened and must stay byte-identical (the canvas is
only looked at). CORESMART_E2E_SECOND_COPY receives the ideation folders and
a sample board; every file it had before must stay unchanged. A new project
without an idea checks the empty board. Sample card texts are test data only.
"""

import importlib.util
import json
import subprocess
import sys
import time
from pathlib import Path

from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys

_spec = importlib.util.spec_from_file_location("e2e", Path(__file__).with_name("e2e-projects.py"))
e2e = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(e2e)

import os  # noqa: E402

COPY = Path(os.environ["CORESMART_E2E_SECOND_COPY"]).resolve()
CANVAS = "ایده‌پردازی/بوم ایده‌ها.canvas"
IMAGES = "ایده‌پردازی/الهامات و منابع"
THEMES = [
    "فضای سبز",
    "فناوری هوشمند",
    "مدیریت هوشمند محیط",
    "ارتباط انسان با طبیعت",
]
MAIN_IDEA = "زندگی مدرن در پیوند با طبیعت"
VISION = "آرامش و کاهش استرس در خانه"
QUESTION_CARD = "کدام گیاهان در فضای بسته کمترین نگهداری را می‌خواهند؟"
BRANCH = "دیوار سبز با آبیاری خودکار"
record, shot, text, wait_text, click_button = e2e.record, e2e.shot, e2e.text, e2e.wait_text, e2e.click_button


def board_file(root: Path):
    path = root / CANVAS
    return json.loads(path.read_text(encoding="utf-8")) if path.exists() else None


def wait_saved(d, timeout=10):
    deadline = time.time() + timeout
    time.sleep(0.8)
    while time.time() < deadline:
        status = d.find_element(By.CSS_SELECTOR, ".ideation-save").text
        if status == "ذخیره شد":
            return True
        time.sleep(0.3)
    return False


def suggestion(d, sid):
    return d.find_element(By.CSS_SELECTOR, f"li.suggestion-{sid} button")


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


def write_card(d, value):
    box = d.find_element(By.CSS_SELECTOR, ".idea-text-input")
    box.send_keys(value)
    blur(d)


def add_existing(d, folder):
    click_button(d, e2e.PATH_EXISTING)
    wait_text(d, "افزودن پروژهٔ موجود")
    click_button(d, "افزودن پروژهٔ موجود")
    e2e.answer_dialog(folder)
    wait_text(d, "پروژهٔ فعال")


def main():
    first_before = e2e.snapshot(e2e.FIRST)
    copy_before = e2e.snapshot(COPY)
    e2e.NEW_PARENT.mkdir(parents=True)
    # ASCII name: xdotool cannot type Persian reliably (Persian names are unit-tested).
    image = e2e.WORK / "vertical-garden.png"
    subprocess.run(["convert", "-size", "480x320", "gradient:#d8efdc-#2f7d62", str(image)], check=True)

    xvfb = subprocess.Popen(["Xvfb", e2e.DISPLAY, "-screen", "0", "1400x1000x24"],
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(1.5)
    env = {**os.environ, "DISPLAY": e2e.DISPLAY, "CORESMART_DATA_DIR": str(e2e.DATA),
           "WEBKIT_DISABLE_COMPOSITING_MODE": "1", "GTK_USE_PORTAL": "0"}
    driver_proc = subprocess.Popen([str(Path.home() / ".cargo/bin/tauri-driver")], env=env,
                                   stdout=open(e2e.OUT / "tauri-driver.log", "w"),
                                   stderr=subprocess.STDOUT)
    time.sleep(2)
    try:
        d = e2e.start_driver()
        d.set_window_size(1400, 1000)
        wait_text(d, e2e.QUESTION)

        # 1. A new project without an idea opens on an empty, explained board.
        click_button(d, e2e.PATH_NONE)
        wait_text(d, "نام پوشه")
        click_button(d, "انتخاب محل")
        e2e.answer_dialog(e2e.NEW_PARENT)
        wait_text(d, str(e2e.NEW_PARENT))
        click_button(d, "ساخت پروژه")
        wait_text(d, "فضای ایده‌پردازی")
        time.sleep(1)
        shot(d, "new-project-empty-board")
        page = text(d)
        record("new project opens on the ideation space", "فضای ایده‌پردازی" in page)
        record("the space explains itself", "هیچ ترتیب یا بخش اجباری‌ای وجود ندارد" in page)
        record("all nine suggestions are visible",
               len(d.find_elements(By.CSS_SELECTOR, "li.suggestion")) == 9)
        record("empty board invites a first thought", "بوم ایده‌های این پروژه هنوز خالی است" in page)
        record("no form is required to start", not d.find_elements(By.CSS_SELECTOR, ".ideation-space form"))
        unnamed = e2e.NEW_PARENT / e2e.UNNAMED
        record("opening the board writes nothing", e2e.only_ideation(unnamed))
        quick = d.find_element(By.CSS_SELECTOR, ".ideation-quick input")
        quick.send_keys("یک فکر ساده" + Keys.ENTER)
        record("a single simple thought becomes a card", wait_saved(d) and "یک فکر ساده" in text(d))
        saved = board_file(unnamed)
        record("first edit creates only the board file",
               saved is not None and len(saved["nodes"]) == 1
               and sorted(str(p.relative_to(unnamed)) for p in unnamed.rglob("*") if p.is_file()) == [CANVAS])

        # 2. A real project copy without the folders: the board only offers them.
        click_button(d, "تغییر پروژه")
        wait_text(d, e2e.QUESTION)
        add_existing(d, e2e.FIRST)
        click_button(d, "ایده‌پردازی")
        wait_text(d, "این پروژه هنوز آن را ندارد")
        shot(d, "existing-project-offer")
        record("existing project without folders: offer shown, suggestions inactive",
               not suggestion(d, "idea").is_enabled())
        record("existing project untouched after viewing the board", e2e.snapshot(e2e.FIRST) == first_before)

        # 3. Second copy of the real project: create folders, then a sample board.
        click_button(d, "تغییر پروژه")
        wait_text(d, e2e.QUESTION)
        add_existing(d, COPY)
        click_button(d, "ایده‌پردازی")
        wait_text(d, "این پروژه هنوز آن را ندارد")
        click_button(d, "ساخت پوشه‌های ایده‌پردازی")
        wait_text(d, "بوم ایده‌های این پروژه هنوز خالی است")
        record("folders created on request, board becomes usable", suggestion(d, "idea").is_enabled())

        suggestion(d, "main-idea").click()
        write_card(d, MAIN_IDEA)
        wait_saved(d)
        record("main idea suggestion now shows it is written",
               "ثبت شده" in d.find_element(By.CSS_SELECTOR, "li.suggestion-main-idea").text)
        suggestion(d, "vision").click()
        write_card(d, VISION)
        for theme in THEMES:
            suggestion(d, "idea").click()
            write_card(d, theme)
        suggestion(d, "question").click()
        write_card(d, QUESTION_CARD)
        wait_saved(d)
        saved = board_file(COPY)
        roles = sorted(n.get("coresmartRole", "") for n in saved["nodes"])
        record("cards saved with optional labels",
               len(saved["nodes"]) == 7 and roles.count("idea") == 4 and "question" in roles)

        # Branch from a card.
        card(d, THEMES[1]).click()
        click_button(d, "شاخهٔ تازه", d.find_element(By.CSS_SELECTOR, ".idea-actions"))
        write_card(d, BRANCH)
        wait_saved(d)
        saved = board_file(COPY)
        record("a branch card is linked to its source", len(saved["edges"]) == 1)

        # Connect two cards.
        card(d, MAIN_IDEA).click()
        click_button(d, "وصل کن", d.find_element(By.CSS_SELECTOR, ".idea-actions"))
        wait_text(d, "کارت دوم")
        card(d, THEMES[0]).click()
        wait_saved(d)
        card(d, MAIN_IDEA).click()
        click_button(d, "وصل کن", d.find_element(By.CSS_SELECTOR, ".idea-actions"))
        card(d, THEMES[3]).click()
        wait_saved(d)
        record("cards connected by the user", len(board_file(COPY)["edges"]) == 3)

        # Move a card.
        node = card(d, QUESTION_CARD)
        before = next(n for n in board_file(COPY)["nodes"] if n.get("text") == QUESTION_CARD)
        ActionChains(d).click_and_hold(node).move_by_offset(-180, 140).release().perform()
        wait_saved(d)
        after = next(n for n in board_file(COPY)["nodes"] if n.get("text") == QUESTION_CARD)
        record("a card can be moved", (after["x"], after["y"]) != (before["x"], before["y"]),
               f"{before['x']},{before['y']} -> {after['x']},{after['y']}")

        # A group frame.
        suggestion(d, "group").click()
        box = d.find_element(By.CSS_SELECTOR, ".idea-group-input")
        box.send_keys(Keys.CONTROL, "a")
        box.send_keys("طبیعت در خانه" + Keys.ENTER)
        wait_saved(d)
        record("a named group frame is saved",
               any(n["type"] == "group" and n.get("label") == "طبیعت در خانه" for n in board_file(COPY)["nodes"]))

        # An image.
        suggestion(d, "image").click()
        ok, _ = e2e.answer_dialog(image)
        wait_saved(d)
        time.sleep(1)
        files = [n for n in board_file(COPY)["nodes"] if n["type"] == "file"]
        record("an image is copied into the inspiration folder and placed on the board",
               ok and len(files) == 1 and (COPY / files[0]["file"]).is_file()
               and files[0]["file"].startswith(IMAGES))
        imgs = d.find_elements(By.CSS_SELECTOR, ".idea-image img")
        record("the image is shown", bool(imgs) and imgs[0].get_attribute("src").startswith("data:image/png"))

        # Double-click on empty board space makes a free card.
        plane = d.find_element(By.CSS_SELECTOR, ".ideation-plane")
        board = d.find_element(By.CSS_SELECTOR, ".ideation-board")
        count = len(board_file(COPY)["nodes"])
        d.execute_script("arguments[0].scrollLeft = 0; arguments[0].scrollTop = 0;", board)
        d.execute_script("arguments[0].scrollIntoView({block: 'center'})", board)
        time.sleep(0.3)
        ActionChains(d).move_to_element_with_offset(board, -300, -250).double_click().perform()
        time.sleep(0.5)
        if d.find_elements(By.CSS_SELECTOR, ".idea-text-input"):
            write_card(d, "کارت آزاد")
        wait_saved(d)
        free = [n for n in board_file(COPY)["nodes"] if n.get("text") == "کارت آزاد"]
        record("double-click on the board makes a free card",
               len(board_file(COPY)["nodes"]) == count + 1 and free and "coresmartRole" not in free[0])
        del plane

        shot(d, "sample-board")

        # Remove and undo.
        card(d, "کارت آزاد").click()
        click_button(d, "حذف", d.find_element(By.CSS_SELECTOR, ".idea-actions"))
        wait_saved(d)
        removed = len(board_file(COPY)["nodes"]) == count
        click_button(d, "بازگردانی حذف")
        wait_saved(d)
        record("remove can be undone", removed and len(board_file(COPY)["nodes"]) == count + 1)

        # Leaving and returning reads the board back from disk.
        click_button(d, "بورد کارها")
        time.sleep(1)
        click_button(d, "ایده‌پردازی")
        wait_text(d, MAIN_IDEA)
        record("board reloads from disk", all(t in text(d) for t in THEMES + [BRANCH, QUESTION_CARD]))
        shot(d, "sample-board-reloaded")

        # Show the whole board.
        click_button(d, "نمایش کل بوم")
        time.sleep(0.6)
        record("whole board fits after 'show whole board'",
               all(t in text(d) for t in [MAIN_IDEA, BRANCH, QUESTION_CARD]))
        shot(d, "sample-board-zoomed-out")

        # An edit made outside the app is never overwritten.
        external = board_file(COPY)
        external["nodes"].append({"id": "outside0000000001", "type": "text", "x": 0, "y": -400,
                                  "width": 200, "height": 100, "text": "ویرایش بیرونی"})
        external_text = json.dumps(external, ensure_ascii=False)
        (COPY / CANVAS).write_text(external_text, encoding="utf-8")
        suggestion(d, "idea").click()
        write_card(d, "این نباید روی فایل بنشیند")
        time.sleep(2)
        record("external change detected, nothing overwritten",
               "بیرون از برنامه تغییر کرده" in text(d)
               and (COPY / CANVAS).read_text(encoding="utf-8") == external_text)
        shot(d, "conflict")
        click_button(d, "بارگذاری نسخهٔ روی دیسک")
        wait_text(d, "ویرایش بیرونی")
        record("reload shows the version on disk", "این نباید روی فایل بنشیند" not in text(d))
    finally:
        record("viewed real project byte-identical", e2e.snapshot(e2e.FIRST) == first_before)
        copy_after = e2e.snapshot(COPY)
        record("every earlier file of the sample project unchanged",
               all(copy_after.get(k) == v for k, v in copy_before.items()))
        added = sorted(k for k in copy_after if k not in copy_before)
        allowed = set(e2e.IDEATION) | {CANVAS}
        record("only the ideation tree, the board and the chosen image were added",
               all(k in allowed or k.startswith(IMAGES + "/") for k in added), ", ".join(added))
        driver_proc.terminate()
        xvfb.terminate()
        (e2e.OUT / "report-ideation.json").write_text(json.dumps(e2e.results, ensure_ascii=False, indent=2))
    failed = [r for r in e2e.results if not r["ok"]]
    print(f"\n{len(e2e.results) - len(failed)}/{len(e2e.results)} checks passed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
