"""Security regressions for the generated documentation HTML allowlist."""

import unittest

from build import sanitize_html


class DocumentationSanitizerTests(unittest.TestCase):
    def test_disallowed_uri_schemes_and_formaction_are_removed(self):
        markup = (
            '<a href="javascript\u200b:alert(1)">bad link</a>'
            '<input type="submit" formaction="javascript:alert(1)">'
        )

        sanitized = sanitize_html(markup)

        self.assertNotIn("javascript", sanitized.lower())
        self.assertNotIn("formaction", sanitized.lower())
        self.assertIn("bad link", sanitized)
        self.assertIn('<input type="submit">', sanitized)

    def test_copy_screenshot_assets_preserves_offline_image_paths(self):
        import tempfile
        from pathlib import Path

        from build import copy_screenshot_assets

        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            source = root / "source"
            source.mkdir()
            (source / "example.png").write_bytes(b"png-fixture")
            output = root / "output"

            copied = copy_screenshot_assets(output, source)

            self.assertEqual(copied, 1)
            self.assertEqual(
                (output / "assets" / "screenshots" / "example.png").read_bytes(),
                b"png-fixture",
            )

    def test_only_allowlisted_markup_and_attributes_are_preserved(self):
        markup = '<p class="guide"><script>alert(1)</script><a href="https://example.com" onclick="run()">guide</a></p>'

        sanitized = sanitize_html(markup)

        self.assertEqual(
            sanitized,
            '<p class="guide">alert(1)<a href="https://example.com">guide</a></p>',
        )


if __name__ == "__main__":
    unittest.main()
