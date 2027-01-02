#!/usr/bin/env python3
"""Uses the app on an emulated Android phone as a learner would, and keeps pictures of its screens in `screens`."""
import json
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


def find(text, last=False):
    """The middle of the first or last button or text on screen that reads `text`, or None."""
    subprocess.run(["adb", "shell", "uiautomator", "dump", "/sdcard/ui.xml"], stdout=subprocess.DEVNULL, timeout=90)
    # While an app opens there may be no screen to read yet, and so no file. `wait` looks again.
    xml = adb("shell", "cat /sdcard/ui.xml || true").decode(errors="replace")
    (SCREENS / "last.xml").write_text(xml, encoding="utf-8")
    nodes = re.findall(r"<node [^>]*>", xml)
    for node in reversed(nodes) if last else nodes:
        label = " ".join(re.findall(r'(?:text|content-desc)="([^"]*)"', node)).strip()
        if re.search(text, label):
            x1, y1, x2, y2 = map(int, re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', node).groups())
            if x2 > x1 and y2 > y1:
                return (x1 + x2) // 2, (y1 + y2) // 2
    return None


def wait(text, seconds=60, last=False):
    end = time.time() + seconds
    while time.time() < end:
        if place := find(text, last):
            return place
        # The emulator's own home screen can freeze before its messages are turned off. Ours must not be excused.
        if find("^Pixel Launcher isn.t responding") and (button := find("^Wait$")):
            print("The emulator's home screen froze; told it to wait.")
            adb("shell", "input", "tap", *map(str, button))
        time.sleep(2)
    picture("missing")
    sys.exit(f"“{text}” never appeared.")


def tap(text, last=False):
    adb("shell", "input", "tap", *map(str, wait(text, last=last)))
    time.sleep(2)


def swipe(to):
    """One finger across the verse, clear of the edges that the phone keeps for going back."""
    left, right = "250", "850"
    start, end = (left, right) if to == "right" else (right, left)
    adb("shell", "input", "swipe", start, "1150", end, "1150", "200")
    time.sleep(2)


def main():
    SCREENS.mkdir(exist_ok=True)
    adb("install", sys.argv[1])
    # The emulator itself is slow, and would cover the app with “Pixel Launcher isn’t responding”.
    adb("shell", "settings", "put", "global", "hide_error_dialogs", "1")
    adb("logcat", "-c")
    adb("shell", "am", "start", "-W", "-n", f"{APP}/.MainActivity")
    wait("Learn this word", 120)
    time.sleep(15)  # The pictures download.
    picture("1-start")
    tap("^Hear it")
    print("players:", adb("shell", "dumpsys audio | grep -iE 'AudioPlaybackConfiguration|player piid' | tail -4 || true").decode()[:900])
    tap("Learn this word")
    picture("2-next-word")
    tap("^Cards")
    picture("3-cards")
    tap("^Memory")
    for _ in range(5):  # To the end, so that the tabs don't cover the button.
        adb("shell", "input", "swipe", "500", "1500", "500", "500", "300")
        time.sleep(1)
    picture("4-memory")
    tap("^Check for updates$")
    wait("You have the newest version")
    tap("^Export$")
    picture("5-export")
    tap("(?i)^save")
    wait("Your progress is saved")
    files = adb("shell", "find /sdcard/ -name 'sirag-bible-*.json' -size +0").decode().split()
    print("exported:", files)
    if not files:
        sys.exit("The exported file is missing or empty.")
    exported = json.loads(adb("shell", "cat", files[0]))
    print("sections:", {key: len(value) if hasattr(value, "__len__") else value for key, value in exported.items()})
    # Closing and opening again keeps what was learned.
    adb("shell", "am", "force-stop", APP)
    adb("shell", "am", "start", "-W", "-n", f"{APP}/.MainActivity")
    wait("5 new words|4 new words", 60)
    picture("6-opened-again")
    # Without new words, the verse itself is there at once. Hebrew pages turn to the right.
    tap("^New words$")
    wait("^Pictures$")
    swipe("right")
    wait("^Genesis 1:2")
    picture("9-verse")
    swipe("left")
    tap("^Genesis 1:1")
    tap("^New Testament")
    tap("^John")
    picture("7-places")
    tap("^Chapter 1,")
    tap("^Verse 1$")
    wait("^John 1:1")
    time.sleep(12)
    # Greek pages turn to the left.
    swipe("left")
    wait("^John 1:2")
    swipe("right")
    wait("^John 1:1")
    picture("10-greek-verse")
    tap("^New words$")
    wait("^Learn this word$")
    picture("8-greek")


try:
    main()
finally:
    (SCREENS / "log.txt").write_bytes(adb("logcat", "-d"))
