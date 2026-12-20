"""Focused checks for documentation inventory classification and link parsing."""

import unittest

from docs_inventory import ROOT, classification, document_target, tracked_markdown


class DocumentationInventoryTests(unittest.TestCase):
    def test_core_task_ledger_is_canonical(self) -> None:
        self.assertEqual(
            classification(ROOT / "docs/TASKS.md"),
            ("active", "canonical", "Repository maintainer / task owner"),
        )

    def test_archive_is_historical_and_unowned(self) -> None:
        state, authority, owner = classification(
            ROOT / "docs/archive/legacy-plans/OLD.md"
        )
        self.assertEqual((state, authority), ("archived", "historical"))
        self.assertIn("No active owner", owner)

    def test_relative_markdown_link_resolves(self) -> None:
        source = ROOT / "docs/README.md"
        self.assertEqual(
            document_target(source, "TASKS.md"), (ROOT / "docs/TASKS.md").resolve()
        )

    def test_external_link_is_not_counted_as_local(self) -> None:
        self.assertIsNone(document_target(ROOT / "README.md", "https://example.com"))

    def test_link_outside_repository_is_not_counted(self) -> None:
        self.assertIsNone(document_target(ROOT / "README.md", "../outside.md"))

    def test_generated_report_is_in_the_register(self) -> None:
        self.assertIn(
            ROOT / "docs/audits/DOCUMENTATION-INVENTORY.md", tracked_markdown()
        )


if __name__ == "__main__":
    unittest.main()
