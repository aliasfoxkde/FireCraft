#!/usr/bin/env python3
"""Automated browser screenshot & video capture pipeline for FireCraft documentation.

Captures systematic workspace, tool-category, panel, view-mode, and modal screenshots
plus an encoded MP4 walkthrough video (via ffmpeg) and writes a traceable JSON manifest.
"""

import argparse
import json
import os
import shutil
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

from playwright.sync_api import sync_playwright

DEFAULT_URL = "https://aliasfoxkde.github.io/FireCraft/app/"


def git_head_sha() -> str:
    try:
        return (
            subprocess.check_output(["git", "rev-parse", "--short", "HEAD"], text=True)
            .strip()
        )
    except Exception:
        return "unknown"


def main() -> int:
    parser = argparse.ArgumentParser(description="Capture FireCraft docs screenshots and video")
    parser.add_argument("--url", default=DEFAULT_URL, help="Target FireCraft web URL")
    parser.add_argument("--out", default="docs/media", help="Output directory for screenshots/video")
    parser.add_argument(
        "--manifest",
        default="docs/reports/docs-media-manifest.json",
        help="Path to write JSON capture manifest",
    )
    parser.add_argument("--width", type=int, default=1440)
    parser.add_argument("--height", type=int, default=900)
    args = parser.parse_args()

    out_dir = Path(args.out)
    shots_dir = out_dir / "screenshots"
    video_dir = out_dir / "video_raw"
    shots_dir.mkdir(parents=True, exist_ok=True)
    video_dir.mkdir(parents=True, exist_ok=True)

    captured = []
    console_errors = []

    with sync_playwright() as p:
        browser = p.chromium.launch(headless=True)
        context = browser.new_context(
            viewport={"width": args.width, "height": args.height},
            record_video_dir=str(video_dir),
            record_video_size={"width": args.width, "height": args.height},
        )
        page = context.new_page()
        page.on(
            "console",
            lambda msg: console_errors.append(msg.text) if msg.type == "error" else None,
        )
        page.on("pageerror", lambda err: console_errors.append(str(err)))

        page.goto(args.url, wait_until="networkidle", timeout=60000)
        # Allow WASM eframe canvas to complete initial render frames.
        page.wait_for_timeout(4500)

        def snap(name: str, notes: str) -> None:
            path = shots_dir / f"{name}.png"
            page.screenshot(path=str(path))
            captured.append({"name": name, "file": str(path).replace("\\", "/"), "notes": notes})

        snap("01-workspace-home", "Initial FireCraft workspace at 1440x900")

        # Exercise core keyboard tool selections and canvas modes cleanly.
        steps = [
            ("02-tool-select", "v", "Pointer selection tool active"),
            ("03-tool-subselect", "a", "Subselection anchor-editing tool active"),
            ("04-tool-rectangle", "u", "Vector Rectangle tool active"),
            ("05-tool-pen", "p", "Vector Pen cubic Bezier tool active"),
            ("06-tool-text", "t", "Vector Text tool active"),
            ("07-tool-brush", "b", "Bitmap Brush tool active"),
            ("08-tool-slice", "k", "Web Slice tool active"),
            ("09-tool-gradient", "g", "Colors Paint Bucket / Gradient tool active"),
        ]
        for name, key, notes in steps:
            page.keyboard.press(key)
            page.wait_for_timeout(350)
            snap(name, notes)

        # Open Find & Replace, Intelligence, and Command Palette via shortcuts.
        page.keyboard.press("Control+k")
        page.wait_for_timeout(450)
        snap("10-command-palette", "Command Palette (Ctrl+K)")
        page.keyboard.press("Escape")
        page.wait_for_timeout(250)

        page.keyboard.press("Control+f")
        page.wait_for_timeout(450)
        snap("11-find-replace-modal", "Centered Find & Replace modal (Ctrl+F)")
        page.keyboard.press("Escape")
        page.wait_for_timeout(250)

        raw_video = page.video.path() if page.video else None
        context.close()
        browser.close()

    mp4_path = out_dir / "firecraft-walkthrough.mp4"
    video_recorded = None
    if raw_video and Path(raw_video).exists():
        ffmpeg = shutil.which("ffmpeg")
        if ffmpeg:
            subprocess.run(
                [
                    ffmpeg,
                    "-y",
                    "-i",
                    raw_video,
                    "-c:v",
                    "libx264",
                    "-pix_fmt",
                    "yuv420p",
                    "-movflags",
                    "+faststart",
                    str(mp4_path),
                ],
                check=False,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            if mp4_path.exists():
                video_recorded = str(mp4_path).replace("\\", "/")
        shutil.rmtree(video_dir, ignore_errors=True)

    manifest_path = Path(args.manifest)
    manifest_path.parent.mkdir(parents=True, exist_ok=True)
    manifest = {
        "generated_at_utc": datetime.now(timezone.utc).isoformat(),
        "git_sha": git_head_sha(),
        "target_url": args.url,
        "viewport": f"{args.width}x{args.height}",
        "screenshots": captured,
        "video": video_recorded,
        "console_errors": console_errors,
    }
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(f"Captured {len(captured)} screenshots, video={video_recorded}, errors={len(console_errors)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
