"""Regression checks for the opt-in browser capture wrapper."""

from __future__ import annotations

import os
import shlex
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
WRAPPER = ROOT / "scripts" / "firecraft-browser"


class FirecraftBrowserTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory(prefix="firecraft-browser-test-")
        self.root = Path(self.temp.name)
        self.bin_dir = self.root / "bin"
        self.bin_dir.mkdir()
        self.log = self.root / "calls.log"
        self.agent = self.bin_dir / "agent-browser"
        self.agent.write_text(
            "#!/usr/bin/env bash\n"
            "set -euo pipefail\n"
            'printf \'%q \' "$@" >> "$FIRECRAFT_BROWSER_TEST_LOG"\n'
            "printf '\\n' >> \"$FIRECRAFT_BROWSER_TEST_LOG\"\n"
            'if [[ "${*: -1}" == screenshot ]]; then exit 0; fi\n'
            'if [[ "${*: -2:1}" == screenshot ]]; then printf capture > "${*: -1}"; fi\n',
            encoding="utf-8",
        )
        self.agent.chmod(0o755)
        self.write_executable(
            self.bin_dir / "Xvfb", "#!/usr/bin/env bash\nexec sleep 30\n"
        )
        self.write_executable(
            self.bin_dir / "xdpyinfo", "#!/usr/bin/env bash\nexit 0\n"
        )

    def tearDown(self) -> None:
        self.temp.cleanup()

    def write_executable(self, path: Path, content: str) -> None:
        path.write_text(content, encoding="utf-8")
        path.chmod(0o755)

    def run_capture(
        self, *args: str, webgl: bool = False
    ) -> subprocess.CompletedProcess[str]:
        env = os.environ.copy()
        env.update(
            {
                "FIRECRAFT_AGENT_BROWSER_BIN": str(self.agent),
                "FIRECRAFT_BROWSER_ENGINE": "firefox",
                "FIRECRAFT_FIREFOX_BIN": "/bin/true",
                "FIRECRAFT_BROWSER_TEST_LOG": str(self.log),
                "XDG_CACHE_HOME": str(self.root / "cache"),
                "XDG_DATA_HOME": str(self.root / "data"),
            }
        )
        if webgl:
            env["PATH"] = f"{self.bin_dir}:{env['PATH']}"
        return subprocess.run(
            [
                str(WRAPPER),
                "capture",
                "http://127.0.0.1:8765/",
                str(self.root / "capture.png"),
                *args,
            ],
            check=False,
            capture_output=True,
            text=True,
            env=env,
            timeout=10,
        )

    def calls(self) -> list[list[str]]:
        if not self.log.exists():
            return []
        return [
            shlex.split(line)
            for line in self.log.read_text(encoding="utf-8").splitlines()
        ]

    def test_webgl_capture_requires_a_readiness_selector(self) -> None:
        result = self.run_capture("--webgl")
        self.assertEqual(result.returncode, 2)
        self.assertIn("requires --ready-selector", result.stderr)
        self.assertEqual(self.calls(), [])

    def test_standard_capture_runs_in_order_and_honors_viewport(self) -> None:
        result = self.run_capture("1360", "860")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue((self.root / "capture.png").is_file())
        calls = self.calls()
        commands = [call[call.index("--session") + 2] for call in calls]
        self.assertEqual(commands, ["open", "set", "wait", "screenshot", "close"])
        self.assertIn("1360", calls[1])
        self.assertIn("860", calls[1])

    def test_webgl_capture_uses_headed_firefox_and_waits_for_readiness(self) -> None:
        selector = "html[data-firecraft-state='ready']"
        result = self.run_capture(
            "1280",
            "800",
            "--webgl",
            "--ready-selector",
            selector,
            webgl=True,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue((self.root / "capture.png").is_file())
        calls = self.calls()
        ready_index = next(i for i, call in enumerate(calls) if selector in call)
        screenshot_index = next(
            i
            for i, call in enumerate(calls)
            if call[call.index("--session") + 2] == "screenshot"
        )
        self.assertLess(ready_index, screenshot_index)
        self.assertTrue(all("--headed" in call for call in calls))
        self.assertTrue(
            all(
                str(ROOT / "scripts" / "firecraft-firefox-webgl") in call
                for call in calls
            )
        )


if __name__ == "__main__":
    unittest.main()
