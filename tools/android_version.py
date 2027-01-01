#!/usr/bin/env python3
"""Prints the app's version for the Android build, as a piece of Tauri configuration.

Android also needs a whole number that grows with every version: 0.1.0-alpha.3 is 10003, 0.1.0-beta.1 is 10051
and 0.1.0 is 10099.
"""
import json
import pathlib
import re

text = (pathlib.Path(__file__).resolve().parent.parent / "Cargo.toml").read_text(encoding="utf-8")
version = re.search(r'(?m)^version = "(.+)"$', text)[1]
major, minor, patch, stage, n = re.fullmatch(r"(\d+)\.(\d+)\.(\d+)(?:-(alpha|beta)\.(\d+))?", version).groups()
last = {"alpha": 0, "beta": 50, None: 99}[stage] + int(n or 0)
code = ((int(major) * 100 + int(minor)) * 100 + int(patch)) * 100 + last
print(json.dumps({"version": version, "bundle": {"android": {"versionCode": code}}}))
