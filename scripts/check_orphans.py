#!/usr/bin/env python3
"""Reject deleted app modules that previously survived as duplicate source files."""

from __future__ import annotations

import argparse
from pathlib import Path

RETIRED_DUPLICATES = (
    "app/src/app/object/boolean.rs",
    "app/src/app/object/layer_management.rs",
    "app/src/app/object/path_editing.rs",
    "app/src/app/object/path_operations.rs",
    "app/src/canvas/context_menu.rs",
    "app/src/canvas/draw_obj.rs",
    "app/src/dialogs/setup/drafts.rs",
    "app/src/panels/properties/body.rs",
    "app/src/panels/properties/document_inspector.rs",
    "app/src/panels/properties/gradient.rs",
    "app/src/panels/properties/stroke_shape_column.rs",
    "app/src/panels/properties/tool_controls.rs",
)


def existing_duplicates(root: Path) -> list[str]:
    return [relative for relative in RETIRED_DUPLICATES if (root / relative).exists()]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parent.parent,
        help="FireCraft repository root (defaults to the script's parent repository)",
    )
    root = parser.parse_args().root.resolve()
    if not root.is_dir():
        parser.error(f"repository root does not exist: {root}")

    present = existing_duplicates(root)
    if present:
        print("retired duplicate source files are present:")
        for relative in present:
            print(f"  {relative}")
        return 1

    print(f"no retired duplicate source files found ({len(RETIRED_DUPLICATES)} paths checked)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
