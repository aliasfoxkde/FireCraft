#!/usr/bin/env python3
"""Check relative Markdown links without requiring network access."""

from __future__ import annotations

import os
import re
import subprocess
import sys
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parent.parent
SKIP_DIRS = {
    ".git",
    ".worktrees",
    "target",
    "node_modules",
    "dist",
    "archive",
    "log",
    ".claude",
    ".scratch",
    "plan",
}
LINK = re.compile(r"!?\[[^\]]*\]\((?:<([^>]+)>|([^\s)]+))")


def markdown_files() -> list[Path]:
    result = subprocess.run(
        [
            "git",
            "-C",
            str(ROOT),
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
            "--",
            "*.md",
        ],
        check=False,
        capture_output=True,
    )
    if result.returncode != 0:
        raise RuntimeError(
            f"could not enumerate repository Markdown files: {result.stderr.decode(errors='replace')}"
        )
    paths = (Path(os.fsdecode(item)) for item in result.stdout.split(b"\0") if item)
    return sorted(
        ROOT / path
        for path in paths
        if not any(part in SKIP_DIRS for part in path.parts)
    )


def main() -> int:
    problems: list[str] = []
    sources = markdown_files()
    for source in sources:
        text = source.read_text(encoding="utf-8")
        for match in LINK.finditer(text):
            raw = match.group(1) or match.group(2)
            target = urlsplit(raw)
            if target.scheme or target.netloc or not target.path:
                continue
            local = (source.parent / unquote(target.path)).resolve()
            if not local.exists() and local.suffix == "":
                # GitHub wiki pages link by bare page name: Foo -> Foo.md.
                local = local.with_suffix(".md")
            if not local.exists():
                line = text.count("\n", 0, match.start()) + 1
                problems.append(
                    f"{source.relative_to(ROOT)}:{line}: missing link target {raw}"
                )

    if problems:
        print("Markdown link check failed:", file=sys.stderr)
        print("\n".join(problems), file=sys.stderr)
        return 1
    print(f"Markdown link check passed ({len(sources)} files)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
