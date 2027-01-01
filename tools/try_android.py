#!/usr/bin/env python3
"""Uses the app on an emulated Android phone as a learner would, and keeps pictures of its screens in `screens`."""
import pathlib
import re
import subprocess
import sys
import time

APP = "io.github.shadyuop.zikrabible"
SCREENS = pathlib.Path("screens")


def adb(*command, **options):
    return subprocess.run(["adb", *command], check=True, stdout=subprocess.PIPE, timeout=90, **options).stdout


def picture(name):
    (SCREENS / f"{name}.png").write_bytes(adb("exec-out", "screencap", "-p"))


def find(text):
    """The middle of the button or text on screen that reads `text`, or None."""
    subprocess.run(["adb", "shell", "uiautomator", "dump", "/sdcard/ui.xml"], stdout=subprocess.DEVNULL, timeout=90)
    xml = adb("shell", "cat", "/sdcard/ui.xml").decode(errors="replace")
    (SCREENS / "last.xml").write_text(xml, encoding="utf-8")
    for node in re.findall(r"<node [^>]*>", xml):
        label = " ".join(re.findall(r'(?:text|content-desc)="([^"]*)"', node))
        if re.search(text, label):
            x1, y1, x2, y2 = map(int, re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', node).groups())
            if x2 > x1 and y2 > y1:
                return (x1 + x2) // 2, (y1 + y2) // 2
    return None


def wait(text, seconds=60):
    end = time.time() + seconds
    while time.time() < end:
        if place := find(text):
            return place
        time.sleep(2)
    picture("missing")
    sys.exit(f"“{text}” never appeared.")


def tap(text):
    adb("shell", "input", "tap", *map(str, wait(text)))
    time.sleep(2)


def main():
    SCREENS.mkdir(exist_ok=True)
    adb("install", sys.argv[1])
    adb("logcat", "-c")
    adb("shell", "am", "start", "-W", "-n", f"{APP}/.MainActivity")
    wait("Learn this word", 120)
    time.sleep(15)  # The pictures download.
    picture("1-start")
    tap("Learn this word")
    picture("2-next-word")
    tap("^Cards")
    picture("3-cards")
    tap("^Memory")
    for _ in range(6):
        if find("^Export"):
            break
        adb("shell", "input", "swipe", "500", "1500", "500", "500", "300")
        time.sleep(1)
    picture("4-memory")
    tap("^Export")
    picture("5-export")
    tap("(?i)^save")
    wait("Your progress is saved")
    files = adb("shell", "find /sdcard -name 'zikra-bible-*.json' -size +0").decode().split()
    print("exported:", files)
    if not files:
        sys.exit("The exported file is missing or empty.")
    # Closing and opening again keeps what was learned.
    adb("shell", "am", "force-stop", APP)
    adb("shell", "am", "start", "-W", "-n", f"{APP}/.MainActivity")
    wait("5 new words|4 new words", 60)
    picture("6-opened-again")


try:
    main()
finally:
    (SCREENS / "log.txt").write_bytes(adb("logcat", "-d"))
