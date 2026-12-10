#!/usr/bin/env python3
"""Real-GUI acceptance run for the start screen and project management
(ADR-0028, ADR-0030).

Drives the built desktop binary through tauri-driver/WebKitWebDriver under a
virtual X display, and answers the native GTK folder dialog with xdotool.

Usage (a D-Bus session is needed for the GTK dialog):
  CORESMART_E2E_APP=target/debug/coresmart-desktop \
  CORESMART_E2E_FIRST=/path/to/existing-project \
  dbus-run-session -- python3 scripts/e2e-projects.py

The first project is opened read-only and must stay byte-identical. A second
synthetic project and the parent of the new project are created in a
temporary directory. Screenshots and a JSON report go to $CORESMART_E2E_OUT.
"""

import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from selenium import webdriver
from selenium.webdriver.common.by import By
from selenium.webdriver.common.options import ArgOptions
from selenium.webdriver.support.ui import WebDriverWait

# WebKitWebDriver refuses to connect through an HTTP proxy; this run is local.
for _key in ["http_proxy", "https_proxy", "HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "all_proxy"]:
    os.environ.pop(_key, None)
os.environ["no_proxy"] = os.environ["NO_PROXY"] = "*"

APP = Path(os.environ["CORESMART_E2E_APP"]).resolve()
FIRST = Path(os.environ["CORESMART_E2E_FIRST"]).resolve()
OUT = Path(os.environ.get("CORESMART_E2E_OUT", tempfile.mkdtemp(prefix="e2e-out-")))
OUT.mkdir(parents=True, exist_ok=True)
WORK = Path(tempfile.mkdtemp(prefix="coresmart-e2e-"))
DATA = WORK / "data"
SECOND = WORK / "existing" / "Synthetic Beta"
NEW_PARENT = WORK / "new-projects"
NEW_NAME = "Synthetic Gamma"
QUESTION = "می‌خواهی چه چیزی را به وجود بیاوری؟"
PATH_DEFINED = "ایدهٔ مشخصی دارم"
PATH_PARTIAL = "ایده‌ای دارم، اما هنوز کامل نشده"
PATH_NONE = "هنوز ایدهٔ مشخصی ندارم و می‌خواهم با کمک برنامه شکلش بدهم"
PATH_EXISTING = "پروژه یا طرحی دارم و می‌خواهم ادامه‌اش بدهم"
UNNAMED = "پروژه جدید"
UNNAMED_2 = "پروژه جدید ۲"
TEMP_NAME = "نهال موقت"
RENAMED = "نهال"
IDEATION = ["ایده‌پردازی"] + ["ایده‌پردازی/" + n for n in [
    "ایده‌های خام", "الهامات و منابع", "توسعه و بررسی ایده‌ها",
    "ایده‌های منتخب", "گفت‌وگوها"]]


def only_ideation(folder: Path) -> bool:
    """The folder holds exactly the empty ideation tree (ADR-0031)."""
    found = sorted(str(p.relative_to(folder)) for p in folder.rglob("*"))
    return found == sorted(IDEATION) and all((folder / rel).is_dir() for rel in IDEATION)
DISPLAY = ":97"

results = []


def record(step, ok, detail=""):
    results.append({"step": step, "ok": bool(ok), "detail": detail})
    print(("PASS " if ok else "FAIL ") + step + (f" — {detail}" if detail else ""), flush=True)


def snapshot(root: Path):
    out = {}
    for path in sorted(root.rglob("*")):
        if ".git" in path.relative_to(root).parts:
            continue
        rel = str(path.relative_to(root))
        out[rel] = "dir" if path.is_dir() else hashlib.sha256(path.read_bytes()).hexdigest()
    return out


def make_second():
    (SECOND / "control").mkdir(parents=True)
    (SECOND / "coresmart.toml").write_text(
        'schema = "coresmart/workspace@1"\n\n[project]\nname = "Synthetic Beta"\nlang = "en"\n\n'
        '[bindings.tasks]\nkind = "table"\nfile = "control/tasks.md"\n\n'
        '[bindings.tasks.columns]\nid = "ID"\ntitle = "Title"\nstatus = "Status"\n',
        encoding="utf-8",
    )
    (SECOND / "control/tasks.md").write_text(
        "# Tasks\n\n| ID | Title | Status |\n| --- | --- | --- |\n"
        "| B1 | Beta only task | open |\n| B2 | Second beta task | done |\n",
        encoding="utf-8",
    )


def xdo(*args):
    return subprocess.run(["xdotool", *args], env={**os.environ, "DISPLAY": DISPLAY},
                          capture_output=True, text=True)


def dialog_windows():
    found = xdo("search", "--onlyvisible", "--name", ".")
    ids = [w for w in found.stdout.split() if w]
    names = {}
    for wid in ids:
        name = xdo("getwindowname", wid).stdout.strip()
        if name and name != "CORE-SMART":
            names[wid] = name
    return names


def answer_dialog(path: Path, timeout=15):
    """Choose a folder in the GTK chooser the app opened, as a user would:
    leave the Recent view, type the folder into the location bar, and press
    the dialog's Open button."""
    deadline = time.time() + timeout
    while time.time() < deadline:
        wins = dialog_windows()
        if wins:
            wid = next(iter(wins))
            xdo("windowactivate", "--sync", wid)
            time.sleep(0.6)
            geometry = xdo("getwindowgeometry", wid).stdout
            width, height = (int(v) for v in geometry.split("Geometry:")[1].split()[0].split("x"))
            xdo("mousemove", "--window", wid, "57", "60")  # sidebar: Home
            xdo("click", "1")
            time.sleep(1)
            xdo("windowfocus", "--sync", wid)
            xdo("key", "--clearmodifiers", "ctrl+l")
            time.sleep(0.5)
            xdo("key", "ctrl+a")
            xdo("type", "--delay", "20", str(path))
            time.sleep(1)
            xdo("key", "Delete")  # drop any inline completion
            time.sleep(0.4)
            subprocess.run(["import", "-display", DISPLAY, "-window", "root",
                            str(OUT / f"dialog-{len(results):02d}.png")])
            xdo("mousemove", "--window", wid, str(width - 49), str(height - 24))  # Open
            xdo("click", "1")
            time.sleep(1.5)
            return True, wins[wid]
        time.sleep(0.3)
    return False, ""


def cancel_dialog(timeout=10):
    deadline = time.time() + timeout
    while time.time() < deadline:
        wins = dialog_windows()
        if wins:
            wid = next(iter(wins))
            xdo("windowactivate", "--sync", wid)
            xdo("key", "Escape")
            time.sleep(0.5)
            return True
        time.sleep(0.3)
    return False


def start_driver():
    options = ArgOptions()
    options.set_capability("browserName", "wry")
    options.set_capability("tauri:options", {"application": str(APP)})
    return webdriver.Remote("http://127.0.0.1:4444", options=options)


def text(driver):
    return driver.find_element(By.TAG_NAME, "body").text


def wait_text(driver, needle, timeout=20):
    WebDriverWait(driver, timeout).until(lambda d: needle in text(d))


def click_button(driver, label, scope=None):
    root = scope or driver
    buttons = [b for b in root.find_elements(By.TAG_NAME, "button") if b.text.strip() == label]
    if not buttons:
        raise AssertionError(f"button not found: {label}")
    buttons[0].click()


def row(driver, name):
    for item in driver.find_elements(By.CSS_SELECTOR, "li[data-project]"):
        if name in item.text:
            return item
    raise AssertionError(f"project row not found: {name}")


def tick_remember(driver, form_selector):
    box = driver.find_element(By.CSS_SELECTOR, f"{form_selector} input[type=checkbox]")
    if not box.is_selected():
        box.click()


def shot(driver, name):
    driver.save_screenshot(str(OUT / f"{len(results):02d}-{name}.png"))


def registry():
    path = DATA / "projects.json"
    return json.loads(path.read_text()) if path.exists() else None


def main():
    make_second()
    NEW_PARENT.mkdir(parents=True)
    first_before = snapshot(FIRST)
    second_before = snapshot(SECOND)

    xvfb = subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "1400x1000x24"],
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(1.5)
    env = {**os.environ, "DISPLAY": DISPLAY, "CORESMART_DATA_DIR": str(DATA),
           "WEBKIT_DISABLE_COMPOSITING_MODE": "1", "GTK_USE_PORTAL": "0"}
    driver_proc = subprocess.Popen(
        [str(Path.home() / ".cargo/bin/tauri-driver")], env=env,
        stdout=open(OUT / "tauri-driver.log", "w"), stderr=subprocess.STDOUT)
    time.sleep(2)

    try:
        # ---- Session 1 ---------------------------------------------------
        d = start_driver()
        wait_text(d, QUESTION)
        shot(d, "start-screen")
        record("first screen asks the start question", QUESTION in text(d))
        record("first screen offers the four ways in",
               len(d.find_elements(By.CSS_SELECTOR, "button[data-start]")) == 4
               and all(label in text(d) for label in [PATH_DEFINED, PATH_PARTIAL, PATH_NONE, PATH_EXISTING]))
        record("first screen has no form to fill", not d.find_elements(By.CSS_SELECTOR, "input"))

        # 1. Open the first project and save its path.
        click_button(d, PATH_EXISTING)
        wait_text(d, "افزودن پروژهٔ موجود")
        tick_remember(d, ".projects-add")
        click_button(d, "افزودن پروژهٔ موجود")
        ok, title = answer_dialog(FIRST)
        record("native folder dialog opened for Add existing", ok, title)
        wait_text(d, "پروژهٔ فعال")
        first_name = d.find_element(By.CSS_SELECTOR, ".active-project").text
        shot(d, "first-dashboard")
        record("first project opens with its name as active project", "پروژهٔ فعال" in first_name, first_name)
        click_button(d, "بورد کارها")
        time.sleep(2)
        first_board = text(d)
        shot(d, "first-board")
        record("first project board shows its own data", "Beta only task" not in first_board)
        record("existing project is offered the ideation folders, nothing created",
               "ساخت پوشه‌های ایده‌پردازی" in text(d) and not (FIRST / IDEATION[0]).exists())

        # 2. Back to the list, add a second existing project.
        click_button(d, "تغییر پروژه")
        wait_text(d, QUESTION)
        record("Change project returns to the start screen and the list", "پروژه‌ها" in text(d))
        record("first project listed with saved path", "مسیر ذخیره شده است" in row(d, first_name.split(":", 1)[-1].strip()).text)
        click_button(d, PATH_EXISTING)
        wait_text(d, "افزودن پروژهٔ موجود")
        tick_remember(d, ".projects-add")
        click_button(d, "افزودن پروژهٔ موجود")
        answer_dialog(SECOND)
        wait_text(d, "Synthetic Beta")

        # 3. Second project dashboard has only its own data.
        click_button(d, "بورد کارها")
        wait_text(d, "Beta only task")
        board = text(d)
        shot(d, "second-board")
        record("second project's board shows its own tasks", "Beta only task" in board)

        # 3b. Create the ideation space in the (synthetic) existing project.
        click_button(d, "ساخت پوشه‌های ایده‌پردازی")
        wait_text(d, "پوشه‌های ایده‌پردازی آماده است")
        shot(d, "ideation-created-existing")
        record("ideation folders created in the existing project with exact names",
               all((SECOND / rel).is_dir() for rel in IDEATION))
        after_ideation = snapshot(SECOND)
        record("existing project's previous files unchanged",
               all(after_ideation.get(k) == v for k, v in second_before.items()))
        second_before = after_ideation
        first_value = first_name.split(":", 1)[-1].strip()
        marker = os.environ.get("CORESMART_E2E_FIRST_MARKER", "")
        record("no first-project data in second dashboard",
               first_value not in board and (not marker or marker not in board),
               f"marker in first board: {bool(marker) and marker in first_board}")

        # 4. Create a new project with a definite name.
        click_button(d, "تغییر پروژه")
        wait_text(d, QUESTION)
        click_button(d, PATH_DEFINED)
        wait_text(d, "نام پوشه")
        d.find_element(By.CSS_SELECTOR, "input[name=project-name]").send_keys(NEW_NAME)
        click_button(d, "انتخاب محل")
        answer_dialog(NEW_PARENT)
        wait_text(d, str(NEW_PARENT))
        tick_remember(d, ".projects-new")
        shot(d, "new-project-form")
        click_button(d, "ساخت پروژه")
        wait_text(d, NEW_NAME)
        shot(d, "new-project-dashboard")
        new_folder = NEW_PARENT / NEW_NAME
        record("new folder created", new_folder.is_dir())
        record("new folder holds only the ideation tree", new_folder.is_dir() and only_ideation(new_folder))
        record("new project is not offered the folders again", "ساخت پوشه‌های ایده‌پردازی" not in text(d))
        profiles = list((DATA / "manifests").glob("*.toml"))
        record("profile saved in CORE-SMART data", any(NEW_NAME in p.read_text() for p in profiles))
        record("dashboard of the new project opened",
               NEW_NAME in d.find_element(By.CSS_SELECTOR, ".active-project").text)

        # Creating over an existing folder is refused.
        click_button(d, "تغییر پروژه")
        wait_text(d, QUESTION)
        click_button(d, PATH_DEFINED)
        wait_text(d, "نام پوشه")
        d.find_element(By.CSS_SELECTOR, "input[name=project-name]").send_keys(NEW_NAME)
        click_button(d, "انتخاب محل")
        answer_dialog(NEW_PARENT)
        wait_text(d, str(NEW_PARENT))
        click_button(d, "ساخت پروژه")
        wait_text(d, "پوشه‌ای با این نام")
        shot(d, "create-existing-refused")
        record("creating over an existing folder shows a clear error", True)
        record("existing folder untouched", only_ideation(new_folder))

        # 4b. No idea and no name: a real default folder, then the project.
        click_button(d, "بازگشت")
        wait_text(d, QUESTION)
        click_button(d, PATH_NONE)
        wait_text(d, "نام پوشه")
        record("no-idea path does not ask about documents", "چه چیزهایی از قبل داری؟" not in text(d))
        click_button(d, "انتخاب محل")
        answer_dialog(NEW_PARENT)
        wait_text(d, str(NEW_PARENT))
        tick_remember(d, ".projects-new")
        shot(d, "no-idea-form")
        click_button(d, "ساخت پروژه")
        wait_text(d, "پروژهٔ فعال")
        shot(d, "no-idea-dashboard")
        unnamed = NEW_PARENT / UNNAMED
        record("unnamed project gets a real default folder", unnamed.is_dir() and only_ideation(unnamed))
        record("unnamed project opens under its default name",
               UNNAMED in d.find_element(By.CSS_SELECTOR, ".active-project").text)
        record("start details card is offered inside the project",
               bool(d.find_elements(By.CSS_SELECTOR, "details.project-start")))

        # 4c. A temporary name: shown in the app, the folder keeps a default name.
        click_button(d, "تغییر پروژه")
        wait_text(d, QUESTION)
        click_button(d, PATH_PARTIAL)
        wait_text(d, "چه چیزهایی از قبل داری؟")
        d.find_element(By.CSS_SELECTOR, "input[name=project-name]").send_keys(TEMP_NAME)
        d.find_element(By.CSS_SELECTOR, "input[name=documents][value=outline]").click()
        click_button(d, "انتخاب محل")
        answer_dialog(NEW_PARENT)
        wait_text(d, str(NEW_PARENT))
        tick_remember(d, ".projects-new")
        shot(d, "temporary-name-form")
        click_button(d, "ساخت پروژه")
        wait_text(d, "پروژهٔ فعال")
        record("temporary name is the active project",
               TEMP_NAME in d.find_element(By.CSS_SELECTOR, ".active-project").text)
        record("temporary name does not name the folder",
               (NEW_PARENT / UNNAMED_2).is_dir() and not (NEW_PARENT / TEMP_NAME).exists())
        reg = registry()
        temp_entry = next((p for p in reg["projects"] if p.get("display_name") == TEMP_NAME), None)
        record("start answers kept in the registry",
               temp_entry is not None and temp_entry.get("start", {}).get("documents") == "outline"
               and temp_entry["start"]["name_status"] == "temporary")
        record("registry has five projects", reg and len(reg["projects"]) == 5)
        d.quit()  # closes the app

        # 5. Restart and open saved projects without a dialog.
        d = start_driver()
        wait_text(d, NEW_NAME)
        shot(d, "after-restart")
        listed = d.find_elements(By.CSS_SELECTOR, "li[data-project]")
        record("after restart all five projects are listed", len(listed) == 5)
        record("after restart saved-path state is kept",
               all("مسیر ذخیره شده است" in item.text for item in listed))
        for name in [first_value, "Synthetic Beta", NEW_NAME, UNNAMED, TEMP_NAME]:
            click_button(d, "باز کردن", row(d, name))
            wait_text(d, "پروژهٔ فعال")
            record(f"reopened {name} without choosing a folder",
                   not dialog_windows() and name in d.find_element(By.CSS_SELECTOR, ".active-project").text)
            click_button(d, "تغییر پروژه")
            wait_text(d, "پروژه‌ها")

        # 5b. Rename the unnamed project: the folder and its path stay.
        click_button(d, "تغییر نام", row(d, UNNAMED))
        field = d.find_element(By.CSS_SELECTOR, "input[name=project-display-name]")
        field.clear()
        field.send_keys(RENAMED)
        click_button(d, "ذخیره", d.find_element(By.CSS_SELECTOR, "form.project-rename"))
        wait_text(d, RENAMED)
        shot(d, "after-rename")
        record("rename keeps the folder name", (NEW_PARENT / UNNAMED).is_dir() and not (NEW_PARENT / RENAMED).exists())
        click_button(d, "باز کردن", row(d, RENAMED))
        wait_text(d, "پروژهٔ فعال")
        record("renamed project reopens from its saved path",
               not dialog_windows() and RENAMED in d.find_element(By.CSS_SELECTOR, ".active-project").text)
        click_button(d, "تغییر پروژه")
        wait_text(d, "پروژه‌ها")

        # 6. Forget one project's path.
        beta = row(d, "Synthetic Beta")
        click_button(d, "فراموش کردن مسیر", beta)
        wait_text(d, "فراموش شد")
        shot(d, "after-forget")
        beta = row(d, "Synthetic Beta")
        record("forget clears only the path; project stays listed", "مسیر ذخیره نشده است" in beta.text)
        reg = registry()
        beta_entry = next(p for p in reg["projects"] if p["name"] == "Synthetic Beta")
        others = [p for p in reg["projects"] if p["name"] != "Synthetic Beta"]
        record("registry: path removed only for the forgotten project",
               "saved_path" not in beta_entry and all("saved_path" in p for p in others))
        record("no project path stored after forget", str(SECOND) not in (DATA / "projects.json").read_text())
        record("forgotten project's files unchanged", snapshot(SECOND) == second_before)

        # Unsaved path: opening asks for the folder again.
        click_button(d, "باز کردن", row(d, "Synthetic Beta"))
        record("unsaved project asks for the folder again", cancel_dialog())
        time.sleep(1)

        # Moved folder: clear error, choose again.
        click_button(d, "باز کردن", row(d, NEW_NAME))
        wait_text(d, "پروژهٔ فعال")
        click_button(d, "تغییر پروژه")
        wait_text(d, "پروژه‌ها")
        moved = NEW_PARENT / "moved-gamma"
        (NEW_PARENT / NEW_NAME).rename(moved)
        click_button(d, "باز کردن", row(d, NEW_NAME))
        wait_text(d, "پوشهٔ پروژه پیدا نشد")
        shot(d, "moved-folder-error")
        record("moved folder shows a clear error", "انتخاب دوبارهٔ پوشه" in text(d))
        click_button(d, "انتخاب دوبارهٔ پوشه", row(d, NEW_NAME))
        answer_dialog(moved)
        wait_text(d, "پروژهٔ فعال")
        record("re-chosen folder opens the same project",
               NEW_NAME in d.find_element(By.CSS_SELECTOR, ".active-project").text)
        click_button(d, "تغییر پروژه")
        wait_text(d, "پروژه‌ها")
        record("still exactly five projects", len(d.find_elements(By.CSS_SELECTOR, "li[data-project]")) == 5)
        d.quit()
    except Exception as error:  # noqa: BLE001
        record("run completed without exception", False, repr(error))
        try:
            shot(d, "exception")
            d.quit()
        except Exception:  # noqa: BLE001
            pass
    finally:
        record("first project byte-identical", snapshot(FIRST) == first_before)
        record("no registry or profile written inside any project",
               not any((root / "projects.json").exists() for root in [FIRST, SECOND]))
        driver_proc.terminate()
        xvfb.terminate()
        (OUT / "report.json").write_text(json.dumps(results, ensure_ascii=False, indent=2))
        shutil.rmtree(WORK, ignore_errors=True)
    failed = [r for r in results if not r["ok"]]
    print(f"\n{len(results) - len(failed)}/{len(results)} checks passed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
