#!/usr/bin/env python3
"""Capture browser viewport and interaction receipts for the responsive editor.

Run against a locally served, freshly built app/dist/wasm directory:
  python3 app/tests/e2e/responsive_capture.py --url http://127.0.0.1:8000/
"""

from __future__ import annotations

import argparse
import json
import time
from pathlib import Path

from playwright.sync_api import sync_playwright


VIEWPORTS = {
    "phone-portrait": (390, 844),
    "phone-landscape": (844, 390),
    "small-phone": (360, 740),
    "tablet-portrait": (820, 1180),
    "tablet-landscape": (1180, 820),
    "desktop": (1280, 800),
}


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", required=True)
    parser.add_argument("--out", type=Path, default=Path("docs/audits/responsive-mobile-tablet-2026-12-27/evidence"))
    parser.add_argument("--sha", default="unknown-dirty-worktree")
    parser.add_argument("--harness-sha", default="unknown-dirty-worktree")
    parser.add_argument("--seconds", type=float, default=4.0)
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    receipt = {
        "source_sha": args.sha,
        "harness_sha": args.harness_sha,
        "browser_capture": "Playwright Chromium headless; emulation only, not a physical device",
        "run_seconds": args.seconds,
        "viewports": {},
    }
    failures: list[str] = []

    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(
            headless=True,
            args=["--enable-webgl", "--ignore-gpu-blocklist", "--use-gl=angle", "--use-angle=swiftshader"],
        )
        for name, (width, height) in VIEWPORTS.items():
            context = browser.new_context(
                viewport={"width": width, "height": height},
                device_scale_factor=1,
                is_mobile=name.startswith("phone") or name.startswith("small-phone") or name.startswith("tablet"),
                has_touch=name.startswith("phone") or name.startswith("small-phone") or name.startswith("tablet"),
            )
            page = context.new_page()
            errors: list[str] = []
            page.on("pageerror", lambda error: errors.append(str(error)))
            start = time.perf_counter()
            page.goto(args.url, wait_until="domcontentloaded", timeout=120_000)
            page.wait_for_function(
                "document.documentElement.dataset.firecraftState === 'ready' || "
                "document.documentElement.dataset.firecraftState === 'error'",
                timeout=120_000,
            )
            ready_ms = (time.perf_counter() - start) * 1000.0
            state = page.locator("html").get_attribute("data-firecraft-state")
            if state != "ready":
                failures.append(f"{name}: app state is {state!r}")
            baseline = args.out / f"{name}-baseline.png"
            page.screenshot(path=str(baseline), full_page=True)
            page.evaluate(
                """() => {
                    window.__rmtFrames = [];
                    window.__rmtLastFrame = performance.now();
                    const sample = (now) => {
                        window.__rmtFrames.push(now - window.__rmtLastFrame);
                        window.__rmtLastFrame = now;
                        if (now - window.__rmtFrameStart < window.__rmtFrameBudget) requestAnimationFrame(sample);
                    };
                    window.__rmtFrameStart = performance.now();
                    window.__rmtFrameBudget = 10000;
                    requestAnimationFrame(sample);
                    window.__rmtInput = [];
                    window.__rmtScroll = [];
                    window.__rmtTouch = { start: 0, move: 0, end: 0 };
                    document.addEventListener('touchstart', () => window.__rmtTouch.start++, {capture: true});
                    document.addEventListener('touchmove', () => window.__rmtTouch.move++, {capture: true});
                    document.addEventListener('touchend', () => window.__rmtTouch.end++, {capture: true});
                    document.addEventListener('pointerdown', () => {
                        const mark = performance.now();
                        requestAnimationFrame(() => window.__rmtInput.push(performance.now() - mark));
                    }, {capture: true});
                    document.addEventListener('wheel', () => {
                        const mark = performance.now();
                        requestAnimationFrame(() => window.__rmtScroll.push(performance.now() - mark));
                    }, {capture: true, passive: true});
                }"""
            )
            touch_context = name != "desktop"
            if touch_context:
                page.touchscreen.tap(width * 0.52, height * 0.48)
            else:
                page.mouse.click(width * 0.52, height * 0.48)
            interactions = {"touch_context": touch_context, "touchscreen_tap": touch_context}
            if width < 900:
                if touch_context:
                    page.touchscreen.tap(22, 24)
                    page.wait_for_timeout(100)
                    menu_capture = args.out / f"{name}-menu.png"
                    page.screenshot(path=str(menu_capture), full_page=True)
                    notifications_capture = None
                    if name == "phone-portrait":
                        page.touchscreen.tap(width * 0.3, 420)
                        page.wait_for_timeout(100)
                        notifications_capture = args.out / f"{name}-notifications.png"
                        page.screenshot(path=str(notifications_capture), full_page=True)
                        page.touchscreen.tap(width - 40, 74)
                        page.wait_for_timeout(100)
                        page.touchscreen.tap(22, 24)
                        page.wait_for_timeout(100)
                    cdp = context.new_cdp_session(page)
                    menu_x = min(160.0, width - 24.0)
                    cdp.send("Input.dispatchTouchEvent", {
                        "type": "touchStart",
                        "touchPoints": [{"x": menu_x, "y": height * 0.48, "id": 2, "radiusX": 1, "radiusY": 1, "force": 1}],
                    })
                    cdp.send("Input.dispatchTouchEvent", {
                        "type": "touchMove",
                        "touchPoints": [{"x": menu_x, "y": height * 0.18, "id": 2, "radiusX": 1, "radiusY": 1, "force": 1}],
                    })
                    cdp.send("Input.dispatchTouchEvent", {"type": "touchEnd", "touchPoints": []})
                    cdp.detach()
                    page.wait_for_timeout(100)
                    menu_scroll_capture = args.out / f"{name}-menu-scroll.png"
                    page.screenshot(path=str(menu_scroll_capture), full_page=True)
                    cdp = context.new_cdp_session(page)
                    cdp.send("Input.dispatchTouchEvent", {
                        "type": "touchStart",
                        "touchPoints": [{"x": menu_x, "y": height * 0.42, "id": 3, "radiusX": 1, "radiusY": 1, "force": 1}],
                    })
                    cdp.send("Input.dispatchTouchEvent", {
                        "type": "touchMove",
                        "touchPoints": [{"x": menu_x, "y": height * 0.08, "id": 3, "radiusX": 1, "radiusY": 1, "force": 1}],
                    })
                    cdp.send("Input.dispatchTouchEvent", {"type": "touchEnd", "touchPoints": []})
                    cdp.detach()
                    page.wait_for_timeout(100)
                    menu_bottom_capture = args.out / f"{name}-menu-bottom.png"
                    page.screenshot(path=str(menu_bottom_capture), full_page=True)
                    new_document_capture = None
                    if name == "phone-portrait":
                        page.touchscreen.tap(82, 207)
                        page.wait_for_timeout(100)
                        new_document_capture = args.out / f"{name}-new-document.png"
                        page.screenshot(path=str(new_document_capture), full_page=True)
                        page.keyboard.press("Escape")
                    else:
                        page.touchscreen.tap(22, 24)
                    page.wait_for_timeout(100)
                    interactions["hamburger_menu_tapped"] = True
                    interactions["menu_scroll_touch_dispatched"] = True
                    page.touchscreen.tap(width * 0.7, height - 27)
                    page.touchscreen.tap(width * 0.1, height - 27)
                    cdp = context.new_cdp_session(page)
                    x = width * 0.1
                    cdp.send("Input.dispatchTouchEvent", {
                        "type": "touchStart",
                        "touchPoints": [{"x": x, "y": height - 27, "id": 1, "radiusX": 1, "radiusY": 1, "force": 1}],
                    })
                    cdp.send("Input.dispatchTouchEvent", {
                        "type": "touchMove",
                        "touchPoints": [{"x": x, "y": height - 105, "id": 1, "radiusX": 1, "radiusY": 1, "force": 1}],
                    })
                    cdp.send("Input.dispatchTouchEvent", {"type": "touchEnd", "touchPoints": []})
                    cdp.detach()
                    interactions["tools_properties_swipe_dispatched"] = True
                else:
                    page.mouse.click(width * 0.7, height - 27)
                page.mouse.move(width * 0.55, height - 82)
                page.mouse.wheel(100, 0)
                interactions["panel_destination_tap"] = True
                interactions["tool_shelf_scroll"] = True
            time.sleep(args.seconds)
            metrics = page.evaluate(
                """() => {
                    const sorted = [...window.__rmtFrames].sort((a,b) => a-b);
                    const pct = (p) => sorted.length ? sorted[Math.min(sorted.length - 1, Math.floor((sorted.length - 1) * p))] : null;
                    const canvas = document.querySelector('#firecraft-canvas');
                    return {
                        frame_count: sorted.length,
                        frame_ms_p50: pct(0.50), frame_ms_p95: pct(0.95), frame_ms_p99: pct(0.99),
                        input_to_next_raf_ms: window.__rmtInput,
                        scroll_to_next_raf_ms: window.__rmtScroll,
                        touch_events: window.__rmtTouch,
                        viewport: { width: innerWidth, height: innerHeight, dpr: devicePixelRatio },
                        canvas_css: canvas ? { width: canvas.clientWidth, height: canvas.clientHeight } : null,
                        memory: performance.memory ? { used_js_bytes: performance.memory.usedJSHeapSize } : null,
                        ua: navigator.userAgent,
                        safe_area_top: getComputedStyle(document.body).paddingTop,
                        safe_area_right: getComputedStyle(document.body).paddingRight,
                        safe_area_bottom: getComputedStyle(document.body).paddingBottom,
                        safe_area_left: getComputedStyle(document.body).paddingLeft,
                    };
                }"""
            )
            screenshot = args.out / f"{name}.png"
            page.screenshot(path=str(screenshot), full_page=True)
            receipt["viewports"][name] = {
                "ready_ms": round(ready_ms, 2),
                "metrics": metrics,
                "page_errors": errors,
                "interactions": interactions,
                "screenshot": str(screenshot),
                "baseline_screenshot": str(baseline),
                "menu_screenshot": str(args.out / f"{name}-menu.png") if width < 900 else None,
                "notifications_screenshot": str(args.out / f"{name}-notifications.png") if name == "phone-portrait" else None,
                "menu_scroll_screenshot": str(args.out / f"{name}-menu-scroll.png") if width < 900 else None,
                "menu_bottom_screenshot": str(args.out / f"{name}-menu-bottom.png") if width < 900 else None,
                "new_document_screenshot": str(args.out / f"{name}-new-document.png") if name == "phone-portrait" else None,
            }
            if errors:
                failures.extend(f"{name}: {error}" for error in errors)
            if metrics["canvas_css"] is None:
                failures.append(f"{name}: editor canvas was missing")
            context.close()
        browser.close()
    receipt["failures"] = failures
    output = args.out / "responsive-browser-receipt.json"
    output.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(output)
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
