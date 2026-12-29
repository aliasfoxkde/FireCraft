#!/usr/bin/env python3
"""Exercise workspace recovery and failed browser storage writes.

Run against a freshly built standalone app:
  python3 app/tests/e2e/pwa_lifecycle_capture.py --url http://127.0.0.1:8765/

This uses the Playwright runtime already used by responsive_capture.py. The
quota case simulates the browser's QuotaExceededError at the Storage boundary.
"""

from __future__ import annotations

import argparse
import json
import tempfile

from playwright.sync_api import sync_playwright


READY_SCRIPT = """
document.documentElement.dataset.firecraftState === 'ready' ||
document.documentElement.dataset.firecraftState === 'error'
"""


def open_ready(page, url: str) -> None:
    page.goto(url, wait_until="domcontentloaded", timeout=120_000)
    page.wait_for_function(READY_SCRIPT, timeout=120_000)
    if page.locator("html").get_attribute("data-firecraft-state") != "ready":
        raise AssertionError("FireCraft did not reach its ready state")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", required=True)
    parser.add_argument("--browser", default="/usr/bin/chromium")
    args = parser.parse_args()
    launch_options = {
        "headless": True,
        "executable_path": args.browser,
        "args": [
            "--no-sandbox",
            "--enable-webgl",
            "--ignore-gpu-blocklist",
            "--use-gl=angle",
            "--use-angle=swiftshader",
        ],
    }
    results: dict[str, object] = {}

    with sync_playwright() as playwright, tempfile.TemporaryDirectory(
        prefix="firecraft-pwa-lifecycle-"
    ) as profile:
        context = playwright.chromium.launch_persistent_context(profile, **launch_options)
        page = context.pages[0] if context.pages else context.new_page()
        page_errors: list[str] = []
        page.on("pageerror", lambda error: page_errors.append(str(error)))
        open_ready(page, args.url)
        page.wait_for_function(
            "localStorage.getItem('firecraft:workspace') !== null", timeout=20_000
        )
        page.wait_for_timeout(4000)
        saved_snapshot = page.evaluate("localStorage.getItem('firecraft:workspace')")
        if not saved_snapshot:
            raise AssertionError("workspace snapshot was not written")

        page.reload(wait_until="domcontentloaded", timeout=120_000)
        page.wait_for_function(READY_SCRIPT, timeout=120_000)
        if page.locator("html").get_attribute("data-firecraft-state") != "ready":
            raise AssertionError("FireCraft did not recover after reload")
        if page.evaluate("localStorage.getItem('firecraft:workspace')") != saved_snapshot:
            raise AssertionError("workspace snapshot changed during reload")
        results["reload_recovery"] = "passed"

        context.close()
        context = playwright.chromium.launch_persistent_context(profile, **launch_options)
        page = context.pages[0] if context.pages else context.new_page()
        page.on("pageerror", lambda error: page_errors.append(str(error)))
        open_ready(page, args.url)
        if page.evaluate("localStorage.getItem('firecraft:workspace')") != saved_snapshot:
            raise AssertionError("workspace snapshot did not survive browser profile reopen")
        results["profile_reopen_recovery"] = "passed"

        page.evaluate("localStorage.setItem('firecraft:dirty', '1')")
        dialogs: list[str] = []
        page.on("dialog", lambda dialog: (dialogs.append(dialog.type), dialog.accept()))
        page.reload(wait_until="domcontentloaded", timeout=120_000)
        page.wait_for_function(READY_SCRIPT, timeout=120_000)
        if "beforeunload" not in dialogs:
            raise AssertionError("dirty workspace did not trigger beforeunload protection")
        results["dirty_beforeunload_guard"] = "passed"
        context.close()

        quota_context = playwright.chromium.launch_persistent_context(
            profile + "/quota", **launch_options
        )
        quota_page = quota_context.pages[0] if quota_context.pages else quota_context.new_page()
        quota_page.on("pageerror", lambda error: page_errors.append(str(error)))
        open_ready(quota_page, args.url)
        quota_page.evaluate(
            "localStorage.setItem('firecraft:workspace', 'previous-good-snapshot'); "
            "localStorage.setItem('firecraft:dirty', '0')"
        )
        quota_context.add_init_script(
            """(() => {
              const original = Storage.prototype.setItem;
              Storage.prototype.setItem = function(key, value) {
                if (key === 'firecraft:workspace') {
                  throw new DOMException('Quota exceeded', 'QuotaExceededError');
                }
                return original.call(this, key, value);
              };
            })();"""
        )
        quota_page.reload(wait_until="domcontentloaded", timeout=120_000)
        quota_page.wait_for_function(READY_SCRIPT, timeout=120_000)
        quota_page.wait_for_function(
            "localStorage.getItem('firecraft:dirty') === '1'", timeout=20_000
        )
        if quota_page.evaluate("localStorage.getItem('firecraft:workspace')") != (
            "previous-good-snapshot"
        ):
            raise AssertionError("quota failure replaced the previous workspace snapshot")
        results["quota_failure_preserves_snapshot_and_dirty_guard"] = "passed"
        quota_context.close()

        if page_errors:
            raise AssertionError(f"browser page errors: {page_errors}")
        results["page_errors"] = page_errors
        print(json.dumps(results, indent=2, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
