#!/usr/bin/env python3
"""Deterministic, fail-closed v1 quality audit runner for FireCraft.

This script enumerates source registries, validates feature specs and review
receipts, verifies artifact SHA-256 hashes and source SHAs, enforces >= 9.0 on
every scoring dimension, and fails closed on missing evidence or open P0/P1s.
No LLM is ever invoked to determine PASS.
"""

from __future__ import annotations

import argparse
import csv
import hashlib
import io
import json
import re
import sys
from pathlib import Path
from typing import Any

DIMENSIONS = (
    "functionality",
    "interaction",
    "visual",
    "consistency",
    "robustness",
    "evidence",
)

WEIGHTS = {
    "functionality": 0.30,
    "interaction": 0.20,
    "visual": 0.20,
    "consistency": 0.10,
    "robustness": 0.10,
    "evidence": 0.10,
}

PRIORITY_ORDER = {"P0": 0, "P1": 1, "P2": 2, "P3": 3}

VALID_STATUSES = {
    "UNAUDITED",
    "IN_PROGRESS",
    "PASS",
    "FAIL",
    "BLOCKED",
    "DEFERRED_OUT_OF_V1",
}


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(64 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def extract_enum_variants(text: str, enum_name: str) -> list[str]:
    pattern = rf"pub\s+enum\s+{re.escape(enum_name)}\s*\{{(.*?)\}}"
    m = re.search(pattern, text, re.DOTALL)
    if not m:
        raise ValueError(f"Could not locate `pub enum {enum_name}`")
    body = m.group(1)
    variants: list[str] = []
    for raw_line in body.splitlines():
        line = raw_line.split("//", 1)[0].strip()
        if not line or line.startswith("#"):
            continue
        vm = re.match(r"^([A-Za-z_][A-Za-z0-9_]*)\s*(?:,|\(|\{|$)", line)
        if vm:
            variants.append(vm.group(1))
    return variants


def extract_menu_titles(text: str) -> list[str]:
    m = re.search(r"pub\s+const\s+MENU_TITLES\s*:\s*\[.*?\]\s*=\s*\[(.*?)\];", text, re.DOTALL)
    if not m:
        raise ValueError("Could not locate `MENU_TITLES`")
    return re.findall(r'\("([^"]+)"\s*,', m.group(1))


def extract_dialogs(dialogs_dir: Path) -> list[str]:
    mod_rs = (dialogs_dir / "mod.rs").read_text(encoding="utf-8")
    pub_uses = re.findall(r"pub\s+use\s+[a-z_]+::\{([^}]+)\};", mod_rs)
    items: list[str] = []
    for group in pub_uses:
        for item in group.split(","):
            name = item.strip()
            if name:
                items.append(name)
    return sorted(set(items))


def generate_source_inventory(repo_root: Path) -> dict[str, Any]:
    app_rs = (repo_root / "app" / "src" / "app.rs").read_text(encoding="utf-8")
    formats_rs = (repo_root / "app" / "src" / "formats.rs").read_text(encoding="utf-8")
    menus_rs = (repo_root / "app" / "src" / "menus.rs").read_text(encoding="utf-8")
    dialogs_dir = repo_root / "app" / "src" / "dialogs"

    tools = extract_enum_variants(app_rs, "Tool")
    panels = extract_enum_variants(app_rs, "PanelId")
    formats = extract_enum_variants(formats_rs, "Format")
    menus = extract_menu_titles(menus_rs)
    dialogs = extract_dialogs(dialogs_dir)

    return {
        "schema_version": 1,
        "sources": {
            "tools": "app/src/app.rs::Tool",
            "panels": "app/src/app.rs::PanelId",
            "formats": "app/src/formats.rs::Format",
            "menus": "app/src/menus.rs::MENU_TITLES",
            "dialogs": "app/src/dialogs/mod.rs",
        },
        "counts": {
            "tools": len(tools),
            "panels": len(panels),
            "formats": len(formats),
            "menus": len(menus),
            "dialogs": len(dialogs),
        },
        "tools": tools,
        "panels": panels,
        "formats": formats,
        "menus": menus,
        "dialogs": dialogs,
    }


def default_inventory_dir(repo_root: Path) -> Path:
    return repo_root / "docs" / "planning" / "v1-quality-program" / "inventory"


def load_features(features_path: Path) -> list[dict[str, Any]]:
    data = json.loads(features_path.read_text(encoding="utf-8"))
    if not isinstance(data, dict) or "features" not in data or not isinstance(data["features"], list):
        raise ValueError(f"Invalid features file schema: {features_path}")
    seen: set[str] = set()
    for feat in data["features"]:
        fid = feat.get("id")
        if not fid or not isinstance(fid, str):
            raise ValueError("Feature entry missing string `id`")
        if fid in seen:
            raise ValueError(f"Duplicate feature ID: {fid}")
        seen.add(fid)
        for req in ("family", "priority", "status", "source_ref"):
            if req not in feat or not isinstance(feat[req], str) or not feat[req].strip():
                raise ValueError(f"Feature {fid} missing required field `{req}`")
        if feat["priority"] not in PRIORITY_ORDER:
            raise ValueError(f"Feature {fid} has invalid priority: {feat['priority']}")
        if feat["status"] not in VALID_STATUSES:
            raise ValueError(f"Feature {fid} has invalid status: {feat['status']}")
    return sorted(
        data["features"],
        key=lambda f: (PRIORITY_ORDER[f["priority"]], f["family"], f["id"]),
    )


def validate_feature(
    feat: dict[str, Any],
    repo_root: Path,
    expected_sha: str | None = None,
) -> list[str]:
    errors: list[str] = []
    fid = feat["id"]
    status = feat["status"]

    if status == "DEFERRED_OUT_OF_V1":
        if not feat.get("defer_reason") or not feat.get("owner"):
            errors.append(f"{fid}: DEFERRED_OUT_OF_V1 requires `defer_reason` and `owner`")
        return errors

    if status != "PASS":
        errors.append(f"{fid}: status is `{status}` (expected `PASS`)")

    open_p0_p1 = [
        d for d in feat.get("defects", [])
        if d.get("severity") in ("P0", "P1") and d.get("status", "open") != "closed"
    ]
    if open_p0_p1:
        errors.append(f"{fid}: {len(open_p0_p1)} open P0/P1 defect(s)")

    receipt_rel = feat.get("receipt")
    if not receipt_rel:
        errors.append(f"{fid}: missing `receipt` path")
        return errors

    receipt_path = repo_root / receipt_rel
    if not receipt_path.is_file():
        errors.append(f"{fid}: receipt file not found: {receipt_rel}")
        return errors

    try:
        receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        errors.append(f"{fid}: invalid JSON in receipt {receipt_rel}: {exc}")
        return errors

    if receipt.get("feature_id") != fid:
        errors.append(f"{fid}: receipt feature_id mismatch ({receipt.get('feature_id')!r})")

    rec_sha = receipt.get("source_sha", "")
    if not rec_sha:
        errors.append(f"{fid}: receipt missing `source_sha`")
    elif expected_sha and rec_sha != expected_sha:
        errors.append(f"{fid}: stale receipt `source_sha` {rec_sha} != {expected_sha}")

    if not receipt.get("reviewer"):
        errors.append(f"{fid}: receipt missing `reviewer`")

    artifacts = receipt.get("artifacts", [])
    if not artifacts:
        errors.append(f"{fid}: receipt has no verified artifacts/screenshots")
    for art in artifacts:
        art_rel = art.get("path", "")
        art_hash = art.get("sha256", "")
        if not art_rel or not art_hash:
            errors.append(f"{fid}: artifact entry missing `path` or `sha256`")
            continue
        art_path = repo_root / art_rel
        if not art_path.is_file():
            errors.append(f"{fid}: artifact missing on disk: {art_rel}")
            continue
        actual = sha256_file(art_path)
        if actual.lower() != art_hash.lower():
            errors.append(f"{fid}: artifact hash mismatch for {art_rel}: {actual} != {art_hash}")

    scores = receipt.get("scores", {})
    for dim in DIMENSIONS:
        val = scores.get(dim)
        if not isinstance(val, (int, float)):
            errors.append(f"{fid}: missing numeric score for `{dim}`")
        elif val < 9.0 or val > 10.0:
            errors.append(f"{fid}: dimension `{dim}` score {val} < 9.0 (or > 10.0)")

    return errors


def weighted_score(scores: dict[str, Any]) -> float | None:
    if not all(isinstance(scores.get(d), (int, float)) for d in DIMENSIONS):
        return None
    return round(sum(float(scores[d]) * WEIGHTS[d] for d in DIMENSIONS), 2)


def build_report(
    features: list[dict[str, Any]],
    repo_root: Path,
    expected_sha: str | None = None,
) -> dict[str, Any]:
    rows = []
    blockers = []
    for feat in features:
        errs = validate_feature(feat, repo_root, expected_sha=expected_sha)
        w_score = None
        if feat.get("receipt"):
            rp = repo_root / feat["receipt"]
            if rp.is_file():
                try:
                    w_score = weighted_score(json.loads(rp.read_text(encoding="utf-8")).get("scores", {}))
                except Exception:
                    w_score = None
        row = {
            "id": feat["id"],
            "family": feat["family"],
            "priority": feat["priority"],
            "status": feat["status"],
            "weighted_score": w_score,
            "errors": errs,
        }
        rows.append(row)
        if errs:
            blockers.extend(errs)
    passed = sum(1 for r in rows if not r["errors"])
    return {
        "total": len(rows),
        "passed": passed,
        "blocked": len(rows) - passed,
        "features": rows,
        "blockers": blockers,
    }


def format_report(report: dict[str, Any], fmt: str) -> str:
    if fmt == "json":
        return json.dumps(report, indent=2)
    if fmt == "csv":
        buf = io.StringIO()
        writer = csv.writer(buf, lineterminator="\n")
        writer.writerow(["id", "family", "priority", "status", "weighted_score", "error_count"])
        for row in report["features"]:
            writer.writerow([
                row["id"],
                row["family"],
                row["priority"],
                row["status"],
                "" if row["weighted_score"] is None else row["weighted_score"],
                len(row["errors"]),
            ])
        return buf.getvalue()
    lines = [
        "# FireCraft v1 Audit Report",
        "",
        f"- Total features: {report['total']}",
        f"- Passed: {report['passed']}",
        f"- Blocked/Pending: {report['blocked']}",
        "",
        "| ID | Family | Priority | Status | Weighted | Blockers |",
        "|---|---|---|---|---|---|",
    ]
    for row in report["features"]:
        ws = "-" if row["weighted_score"] is None else f"{row['weighted_score']:.2f}"
        lines.append(
            f"| `{row['id']}` | {row['family']} | {row['priority']} | {row['status']} | {ws} | {len(row['errors'])} |"
        )
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(prog="v1-audit", description="FireCraft deterministic v1 audit tool")
    parser.add_argument("--repo-root", type=Path, default=Path(__file__).resolve().parent.parent)
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_inv = sub.add_parser("inventory", help="Generate or check source inventory")
    p_inv.add_argument("--check", action="store_true", help="Fail if committed inventory drifts from source")

    p_next = sub.add_parser("next", help="Show next non-passing feature")
    p_next.add_argument("--family", help="Filter by family")

    p_list = sub.add_parser("list", help="List features")
    p_list.add_argument("--status")
    p_list.add_argument("--priority")

    p_show = sub.add_parser("show", help="Show feature details")
    p_show.add_argument("feature_id")

    p_val = sub.add_parser("validate", help="Validate one feature")
    p_val.add_argument("feature_id")
    p_val.add_argument("--expected-sha")

    p_rep = sub.add_parser("report", help="Generate audit report")
    p_rep.add_argument("--format", choices=("markdown", "json", "csv"), default="markdown")

    p_rel = sub.add_parser("release-check", help="Fail closed unless all v1 features pass")
    p_rel.add_argument("--expected-sha")

    args = parser.parse_args(argv)
    root: Path = args.repo_root.resolve()
    inv_dir = default_inventory_dir(root)
    inv_path = inv_dir / "generated-source-inventory.json"
    features_path = inv_dir / "features.json"

    if args.cmd == "inventory":
        current = generate_source_inventory(root)
        if args.check:
            if not inv_path.is_file():
                print(f"FAIL: missing inventory snapshot {inv_path}", file=sys.stderr)
                return 1
            committed = json.loads(inv_path.read_text(encoding="utf-8"))
            if committed != current:
                print("FAIL: source inventory drift detected; run `python tools/v1_audit.py inventory`", file=sys.stderr)
                return 1
            print("OK: source inventory matches current registries")
            return 0
        inv_dir.mkdir(parents=True, exist_ok=True)
        inv_path.write_text(json.dumps(current, indent=2) + "\n", encoding="utf-8")
        print(f"Wrote {inv_path} ({current['counts']})")
        return 0

    features = load_features(features_path)

    if args.cmd == "list":
        for f in features:
            if args.status and f["status"] != args.status:
                continue
            if args.priority and f["priority"] != args.priority:
                continue
            print(f"{f['priority']}\t{f['family']}\t{f['id']}\t{f['status']}\t{f['source_ref']}")
        return 0

    if args.cmd == "next":
        for f in features:
            if args.family and f["family"] != args.family:
                continue
            if f["status"] not in ("PASS", "DEFERRED_OUT_OF_V1"):
                print(json.dumps(f, indent=2))
                return 0
        print("All matching features are PASS or DEFERRED_OUT_OF_V1")
        return 0

    if args.cmd in ("show", "validate"):
        matches = [f for f in features if f["id"] == args.feature_id]
        if not matches:
            print(f"FAIL: unknown feature ID `{args.feature_id}`", file=sys.stderr)
            return 1
        feat = matches[0]
        if args.cmd == "show":
            print(json.dumps(feat, indent=2))
            return 0
        errs = validate_feature(feat, root, expected_sha=args.expected_sha)
        if errs:
            for e in errs:
                print(f"FAIL: {e}", file=sys.stderr)
            return 1
        print(f"PASS: {feat['id']}")
        return 0

    if args.cmd == "report":
        rep = build_report(features, root)
        print(format_report(rep, args.format))
        return 0

    if args.cmd == "release-check":
        rep = build_report(features, root, expected_sha=args.expected_sha)
        if rep["blocked"] > 0:
            print(f"FAIL: {rep['blocked']} of {rep['total']} features blocked:", file=sys.stderr)
            for b in rep["blockers"][:25]:
                print(f"  - {b}", file=sys.stderr)
            return 1
        print(f"PASS: all {rep['total']} features passed release-check")
        return 0

    return 1


if __name__ == "__main__":
    raise SystemExit(main())
