#!/usr/bin/env python3
"""Self-test the retired duplicate source guard without touching the checkout."""

from __future__ import annotations

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("check_orphans.py")
RETIRED_PATH = "app/src/app/object/boolean.rs"


class CheckOrphansTests(unittest.TestCase):
    def test_clean_tree_passes(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            result = subprocess.run(
                [sys.executable, str(SCRIPT), "--root", temp_dir],
                check=False,
                capture_output=True,
                text=True,
            )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("12 paths checked", result.stdout)

    def test_reintroduced_duplicate_fails(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            duplicate = Path(temp_dir) / RETIRED_PATH
            duplicate.parent.mkdir(parents=True)
            duplicate.write_text("orphan regression fixture\n", encoding="utf-8")
            result = subprocess.run(
                [sys.executable, str(SCRIPT), "--root", temp_dir],
                check=False,
                capture_output=True,
                text=True,
            )
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn(RETIRED_PATH, result.stdout)


if __name__ == "__main__":
    unittest.main()
