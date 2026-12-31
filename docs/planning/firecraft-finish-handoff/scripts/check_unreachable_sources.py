#!/usr/bin/env python3
"""List .rs files under app/src that no `mod` or `include!` reaches.

Run from the repository root. Exit code 1 means unreachable files exist.
This traces declarations textually; confirm with the compiler before deleting.
"""
import os
import re
import sys

ROOT = os.path.join("app", "src")
MOD = re.compile(
    r'(?:#\[path\s*=\s*"([^"]+)"\]\s*(?:#\[[^\]]*\]\s*)*)?'
    r'^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;',
    re.M,
)
INCLUDE = re.compile(r'include!\("([^"]+)"\)')


def main():
    if not os.path.isdir(ROOT):
        sys.exit("run from the repository root (app/src not found)")
    files = {
        os.path.normpath(os.path.join(d, f))
        for d, _, names in os.walk(ROOT)
        for f in names
        if f.endswith(".rs")
    }
    seen = set()

    def walk(path, is_root=False):
        if path in seen or path not in files:
            return
        seen.add(path)
        with open(path, encoding="utf-8", errors="replace") as handle:
            text = handle.read()
        here = os.path.dirname(path)
        stem = os.path.basename(path)[:-3]
        base = here if is_root or stem == "mod" else os.path.join(here, stem)
        for explicit, name in MOD.findall(text):
            if explicit:
                for parent in (here, base):
                    walk(os.path.normpath(os.path.join(parent, explicit)))
            else:
                walk(os.path.normpath(os.path.join(base, name + ".rs")))
                walk(os.path.normpath(os.path.join(base, name, "mod.rs")))
        for included in INCLUDE.findall(text):
            walk(os.path.normpath(os.path.join(here, included)))

    walk(os.path.join(ROOT, "lib.rs"), True)
    walk(os.path.join(ROOT, "main.rs"), True)
    bin_dir = os.path.join(ROOT, "bin")
    if os.path.isdir(bin_dir):
        for name in os.listdir(bin_dir):
            walk(os.path.join(bin_dir, name), True)

    orphans = sorted(files - seen)
    total = 0
    for path in orphans:
        with open(path, encoding="utf-8", errors="replace") as handle:
            lines = sum(1 for _ in handle)
        total += lines
        print(f"{lines:6d}  {path.replace(os.sep, '/')}")
    print(f"{len(orphans)} unreachable file(s), {total} lines")
    return 1 if orphans else 0


if __name__ == "__main__":
    sys.exit(main())
