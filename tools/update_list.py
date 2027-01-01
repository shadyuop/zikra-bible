#!/usr/bin/env python3
"""Makes the list that the app reads to find a newer version: python3 tools/update_list.py RELEASE.json SIGNATURES OUT.json

RELEASE.json has the release's `tag` and `files`. SIGNATURES is a folder with its `.sig` files.
"""
import json
import pathlib
import sys

SYSTEMS = {".app.tar.gz": ["darwin-aarch64", "darwin-x86_64"], "-setup.exe": ["windows-x86_64"]}


def main():
    release, signatures, out = map(pathlib.Path, sys.argv[1:])
    newest = json.loads(release.read_text(encoding="utf-8"))
    made = {"version": newest["tag"].removeprefix("v"), "platforms": {}}
    for file in newest["files"]:
        if file["name"].endswith(".apk"):
            made["android"] = file["url"]
        signature = signatures / f"{file['name']}.sig"
        for ending, systems in SYSTEMS.items():
            if file["name"].endswith(ending) and signature.exists():
                entry = {"url": file["url"], "signature": signature.read_text(encoding="utf-8").strip()}
                made["platforms"] |= dict.fromkeys(systems, entry)
    out.write_text(json.dumps(made, indent=2) + "\n", encoding="utf-8")
    print(made["version"], "for", ", ".join([*made["platforms"], *(["android"] if "android" in made else [])]) or "no system")


main()
