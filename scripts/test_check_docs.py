"""Regression tests for repository Markdown link checking."""

from __future__ import annotations

import contextlib
import io
import subprocess
import tempfile
import unittest
from pathlib import Path

import check_docs


class MarkdownLinkCheckTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory(prefix="firecraft-doc-links-")
        self.root = Path(self.temp.name)
        result = subprocess.run(
            ["git", "-C", str(self.root), "init", "-q"],
            check=False,
            capture_output=True,
            text=True,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.original_root = check_docs.ROOT
        check_docs.ROOT = self.root

    def tearDown(self) -> None:
        check_docs.ROOT = self.original_root
        self.temp.cleanup()

    def _write(self, relative: str, content: str) -> None:
        path = self.root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")

    def test_git_enumeration_excludes_ignored_private_markdown(self) -> None:
        self._write(".gitignore", "scratch/\n")
        self._write("docs/guide.md", "Tracked documentation.\n")
        self._write("build/generated.md", "Non-ignored untracked documentation.\n")
        self._write("scratch/private.md", "Ignored private notes.\n")
        subprocess.run(
            ["git", "-C", str(self.root), "add", ".gitignore", "docs/guide.md"],
            check=True,
            capture_output=True,
        )

        files = check_docs.markdown_files()
        relative = {path.relative_to(self.root).as_posix() for path in files}
        self.assertEqual(relative, {"docs/guide.md", "build/generated.md"})

    def test_valid_relative_link_passes(self) -> None:
        self._write("docs/index.md", "[guide](guide.md)\n")
        self._write("docs/guide.md", "Guide.\n")
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            result = check_docs.main()
        self.assertEqual(result, 0)
        self.assertIn("Markdown link check passed (2 files)", output.getvalue())

    def test_missing_relative_link_fails_with_source_line(self) -> None:
        self._write("docs/index.md", "First line.\n[missing](not-here.md)\n")
        errors = io.StringIO()
        with contextlib.redirect_stderr(errors):
            result = check_docs.main()
        self.assertEqual(result, 1)
        self.assertIn(
            "docs/index.md:2: missing link target not-here.md", errors.getvalue()
        )


if __name__ == "__main__":
    unittest.main()
