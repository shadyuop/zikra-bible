#!/usr/bin/env python3
"""Publishes a version to try: python3 tools/release.py 0.1.0-alpha.2

Numbers go alpha.1, alpha.2, … while big parts are still missing, then beta.1, … while only mistakes are being fixed,
then 0.1.0 itself. Commit your changes first. This sets the number, tests, and pushes a tag. GitHub then builds the
Mac, Windows and Android files and makes a draft release, which nobody sees until you publish it.
"""
import os
import pathlib
import re
import subprocess
import sys

CARGO = pathlib.Path(__file__).resolve().parent.parent / "Cargo.toml"
# The tools are found even if the terminal’s PATH doesn’t have them.
os.environ["PATH"] += "".join(f"{os.pathsep}{pathlib.Path.home() / d}" for d in (".cargo/bin", ".local/bin"))
# Pushes with the GitHub command’s own sign-in.
PUSH = ("git", "-c", "credential.helper=", "-c", "credential.helper=!gh auth git-credential", "push", "--atomic")
NUMBER = re.compile(r"(\d+)\.(\d+)\.(\d+)(?:-(alpha|beta)\.(\d+))?")


def run(*command):
    return subprocess.run(command, cwd=CARGO.parent, check=True, text=True, stdout=subprocess.PIPE).stdout.strip()


def order(version):
    """Sorts alpha before beta, and both before the finished version."""
    found = NUMBER.fullmatch(version)
    if not found:
        sys.exit(f"“{version}” should look like 0.1.0-alpha.2, 0.1.0-beta.1 or 0.1.0.")
    major, minor, patch, stage, n = found.groups()
    return int(major), int(minor), int(patch), ["alpha", "beta", None].index(stage), int(n or 0)


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    version = sys.argv[1].lstrip("v")
    order(version)
    if run("git", "branch", "--show-current") != "main":
        sys.exit("Switch to the main branch first.")
    if run("git", "status", "--porcelain"):
        sys.exit("Commit your changes first.")
    earlier = [t[1:] for t in run("git", "tag", "--list", "v*").split() if NUMBER.fullmatch(t[1:])]
    newest = max(earlier, key=order, default=None)
    if newest and order(version) <= order(newest):
        sys.exit(f"{version} doesn’t come after {newest}, the newest version.")

    text = CARGO.read_text(encoding="utf-8")
    CARGO.write_text(re.sub(r'(?m)^version = ".*"$', f'version = "{version}"', text, count=1), encoding="utf-8")
    run("cargo", "update", "--workspace", "--quiet")
    run("cargo", "test", "--workspace", "--quiet")
    if run("git", "status", "--porcelain"):
        run("git", "commit", "-am", f"Version {version}")
    run("git", "tag", f"v{version}")
    run(*PUSH, "origin", "main", f"v{version}")
    print(f"Sent. In about 20 minutes the draft is at https://github.com/shadyuop/zikra-bible/releases\n"
          f"Read its notes, then publish it there, or with: gh release edit v{version} --draft=false")


main()
