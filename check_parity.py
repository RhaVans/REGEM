#!/usr/bin/env python3
"""Verify every source token in PARITY.md exists in the pinned upstream tree.

Usage: python3 check_parity.py [--root antigem-src]

Token rules for the Source column:
- `S:NAME`  must appear as a word in ui/settings/SettingsSection.kt
- `C:NAME`  must appear in app/src/main/AndroidManifest.xml
- path with `/` must exist relative to the upstream root, the app Java
  package root, the Go bridge root, or the desktop root
- `mod/NAME` also tries the bare module path and desktop/NAME
- token with `*` is globbed against the same bases
- bare word must appear as a path component somewhere in the tree
"""

import argparse
import glob as globmod
import os
import re
import sys

STATUSES = {"todo", "built", "ci-pass", "phone-pass", "waived"}
HEADLESS = {"yes", "part", "no"}


def build_index(root):
    rels = set()
    parts = set()
    bases = [
        root,
        os.path.join(root, "app/src/main/java/ai/antigem"),
        os.path.join(root, "agy_ide_bridge"),
        os.path.join(root, "desktop"),
    ]
    for base in bases:
        if not os.path.isdir(base):
            continue
        for dirpath, dirnames, filenames in os.walk(base):
            dirnames[:] = [d for d in dirnames if d not in (".git", "target", "build")]
            for name in dirnames + filenames:
                parts.add(name)
                full = os.path.join(dirpath, name)
                rels.add(os.path.relpath(full, base).replace(os.sep, "/"))
                rels.add(os.path.relpath(full, root).replace(os.sep, "/"))
    return rels, parts


def token_exists(tok, root, rels, parts, settings_text, manifest_text):
    if tok.startswith("S:"):
        return re.search(r"\b" + re.escape(tok[2:]) + r"\b", settings_text) is not None
    if tok.startswith("C:"):
        return tok[2:] in manifest_text
    candidates = [tok]
    if tok.startswith("mod/"):
        candidates.append(tok[4:])
        candidates.append("desktop/" + tok[4:])
    if "*" in tok:
        for base in [
            root,
            os.path.join(root, "app/src/main/java/ai/antigem"),
            os.path.join(root, "agy_ide_bridge"),
            os.path.join(root, "desktop"),
        ]:
            for cand in candidates:
                if globmod.glob(os.path.join(base, cand), recursive=True):
                    return True
        return False
    if "/" in tok:
        return any(c in rels for c in candidates)
    return tok in parts


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default="antigem-src")
    ap.add_argument("--parity", default="PARITY.md")
    args = ap.parse_args()

    if not os.path.isdir(args.root):
        print(f"error: upstream root not found: {args.root}", file=sys.stderr)
        return 2

    settings_path = os.path.join(
        args.root, "app/src/main/java/ai/antigem/ui/settings/SettingsSection.kt"
    )
    manifest_path = os.path.join(args.root, "app/src/main/AndroidManifest.xml")
    settings_text = open(settings_path, encoding="utf-8").read() if os.path.exists(settings_path) else ""
    manifest_text = open(manifest_path, encoding="utf-8").read() if os.path.exists(manifest_path) else ""

    rels, parts = build_index(args.root)

    problems = []
    seen_ids = set()
    rows = 0
    tokens_checked = 0
    for lineno, line in enumerate(open(args.parity, encoding="utf-8"), 1):
        if not re.match(r"\|\s*F\d+", line):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) != 7:
            problems.append(f"line {lineno}: expected 7 cells, got {len(cells)}")
            continue
        fid, _feature, headless, _cmd, _budget, status, source = cells
        rows += 1
        if fid in seen_ids:
            problems.append(f"line {lineno}: duplicate id {fid}")
        seen_ids.add(fid)
        if headless not in HEADLESS:
            problems.append(f"line {lineno}: {fid} bad headless value {headless!r}")
        if status not in STATUSES:
            problems.append(f"line {lineno}: {fid} bad status {status!r}")
        for tok in re.findall(r"`([^`]+)`", source):
            for piece in tok.split():
                tokens_checked += 1
                if not token_exists(piece, args.root, rels, parts, settings_text, manifest_text):
                    problems.append(f"line {lineno}: {fid} source token not found: {piece}")

    if problems:
        print(f"parity check FAILED with {len(problems)} problem(s):")
        for p in problems:
            print(f"  - {p}")
        return 1
    print(f"parity ok: {rows} rows, {tokens_checked} source tokens checked against {args.root}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
