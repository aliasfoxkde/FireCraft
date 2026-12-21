#!/usr/bin/env python3
"""Fail closed on malformed feature receipts and unsupported PASS claims."""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import re
import struct
import subprocess
import sys
import zlib
from pathlib import Path, PurePosixPath
from typing import Any

ROOT = Path(__file__).resolve().parent.parent
QUALITY = Path("docs/planning/v1-quality-program")
EVIDENCE_DIR = (QUALITY / "evidence").as_posix() + "/"
EXPECTED_FEATURE_COUNT = 99
MAX_ARTIFACT_BYTES = 50 * 1024 * 1024
FEATURE_FIELDS = {
    "id",
    "family",
    "priority",
    "status",
    "receipt",
    "source_ref",
    "defects",
}
RECEIPT_FIELDS = {
    "feature_id",
    "family",
    "priority",
    "source_ref",
    "source_sha",
    "reviewer",
    "artifacts",
    "scores",
    "status",
    "invalidation_reason",
}
SCORE_FIELDS = {
    "functionality",
    "interaction",
    "visual",
    "consistency",
    "robustness",
    "evidence",
}
ARTIFACT_FIELDS = {
    "kind",
    "path",
    "source_sha",
    "sha256",
    "command",
    "environment",
    "exit_code",
}
STATUSES = {"UNVERIFIED_NEEDS_AUDIT", "IN_PROGRESS", "PASS", "BLOCKED"}
FEATURE_ID = re.compile(r"[A-Z0-9]+(?:[-_][A-Z0-9]+)*\Z")
SHA256 = re.compile(r"[0-9a-f]{64}\Z")
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"


class ReceiptError(ValueError):
    """A receipt or inventory violated its declared evidence contract."""


def _unique_object(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        if key in result:
            raise ReceiptError(f"duplicate JSON key: {key}")
        result[key] = value
    return result


def _read_json(path: Path) -> Any:
    try:
        return json.loads(
            path.read_text(encoding="utf-8"), object_pairs_hook=_unique_object
        )
    except (OSError, UnicodeError, json.JSONDecodeError, ReceiptError) as error:
        raise ReceiptError(f"{path}: {error}") from error


def _git(root: Path, *args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["git", "-C", str(root), *args],
        check=False,
        capture_output=True,
        text=True,
    )


def _safe_file(root: Path, relative: str, label: str) -> Path:
    posix = PurePosixPath(relative)
    if posix.is_absolute() or not posix.parts or ".." in posix.parts:
        raise ReceiptError(
            f"{label}: path must be a safe repository-relative path: {relative!r}"
        )
    path = root.joinpath(*posix.parts)
    resolved_root = root.resolve()
    resolved = path.resolve()
    if (
        not resolved.is_relative_to(resolved_root)
        or not path.is_file()
        or path.is_symlink()
    ):
        raise ReceiptError(
            f"{label}: file is missing, a symlink, or escapes the repository: {relative}"
        )
    tracked = _git(root, "ls-files", "--error-unmatch", "--", relative)
    if tracked.returncode != 0:
        raise ReceiptError(f"{label}: evidence file is not tracked by Git: {relative}")
    return path


def _valid_png(data: bytes) -> bool:
    if not data.startswith(PNG_SIGNATURE):
        return False
    offset = len(PNG_SIGNATURE)
    saw_header = False
    saw_data = False
    while offset + 12 <= len(data):
        length = struct.unpack_from(">I", data, offset)[0]
        chunk_type = data[offset + 4 : offset + 8]
        chunk_end = offset + 12 + length
        if chunk_end > len(data):
            return False
        chunk_data = data[offset + 8 : offset + 8 + length]
        expected_crc = struct.unpack_from(">I", data, offset + 8 + length)[0]
        if zlib.crc32(chunk_type + chunk_data) & 0xFFFFFFFF != expected_crc:
            return False
        if not saw_header:
            if chunk_type != b"IHDR" or length != 13:
                return False
            width, height = struct.unpack_from(">II", chunk_data)
            if width == 0 or height == 0:
                return False
            saw_header = True
        elif chunk_type == b"IHDR":
            return False
        if chunk_type == b"IDAT":
            saw_data = True
        if chunk_type == b"IEND":
            return length == 0 and saw_header and saw_data and chunk_end == len(data)
        offset = chunk_end
    return False


def _require_exact_fields(
    value: dict[str, Any], expected: set[str], label: str
) -> None:
    missing = expected - value.keys()
    extra = value.keys() - expected
    if missing or extra:
        details = []
        if missing:
            details.append(f"missing fields: {', '.join(sorted(missing))}")
        if extra:
            details.append(f"unknown fields: {', '.join(sorted(extra))}")
        raise ReceiptError(f"{label}: {'; '.join(details)}")


def _validate_commit_id(revision: str, label: str) -> None:
    if (
        not isinstance(revision, str)
        or len(revision) != 40
        or any(character not in "0123456789abcdef" for character in revision)
    ):
        raise ReceiptError(
            f"{label}: expected a full lowercase 40-character Git commit"
        )


def _require_commit(root: Path, revision: str, label: str) -> None:
    _validate_commit_id(revision, label)
    check = _git(root, "cat-file", "-e", f"{revision}^{{commit}}")
    if check.returncode != 0:
        raise ReceiptError(f"{label}: Git commit does not exist: {revision}")


def _validate_pass_evidence(
    root: Path, receipt: dict[str, Any], head_sha: str, label: str
) -> None:
    source_sha = receipt["source_sha"]
    _require_commit(root, source_sha, f"{label}.source_sha")
    ancestor = _git(root, "merge-base", "--is-ancestor", source_sha, head_sha)
    if ancestor.returncode != 0:
        raise ReceiptError(
            f"{label}: evidence source is not an ancestor of checked-out HEAD"
        )
    app_diff = _git(root, "diff", "--quiet", source_sha, head_sha, "--", "app")
    if app_diff.returncode != 0:
        raise ReceiptError(
            f"{label}: app/ changed after the evidence build source commit"
        )

    artifacts = receipt["artifacts"]
    if not isinstance(artifacts, list):
        raise ReceiptError(f"{label}.artifacts: expected a list")
    kinds: set[str] = set()
    for index, artifact in enumerate(artifacts):
        artifact_label = f"{label}.artifacts[{index}]"
        if not isinstance(artifact, dict):
            raise ReceiptError(f"{artifact_label}: expected an object")
        _require_exact_fields(artifact, ARTIFACT_FIELDS, artifact_label)
        kind = artifact["kind"]
        if kind not in {"functional", "visual"}:
            raise ReceiptError(
                f"{artifact_label}.kind: expected 'functional' or 'visual'"
            )
        kinds.add(kind)
        if artifact["source_sha"] != source_sha:
            raise ReceiptError(f"{artifact_label}: source_sha must match its receipt")
        if not SHA256.fullmatch(str(artifact["sha256"])):
            raise ReceiptError(
                f"{artifact_label}.sha256: expected a lowercase SHA-256 digest"
            )
        if not isinstance(artifact["path"], str) or not artifact["path"].startswith(
            EVIDENCE_DIR
        ):
            raise ReceiptError(
                f"{artifact_label}.path: evidence must live under {EVIDENCE_DIR}"
            )
        if not isinstance(artifact["command"], str) or not artifact["command"].strip():
            raise ReceiptError(
                f"{artifact_label}.command: the capture or test command is required"
            )
        if (
            not isinstance(artifact["environment"], str)
            or not artifact["environment"].strip()
        ):
            raise ReceiptError(
                f"{artifact_label}.environment: build and runtime details are required"
            )
        if kind == "functional" and (
            isinstance(artifact["exit_code"], bool)
            or not isinstance(artifact["exit_code"], int)
            or artifact["exit_code"] != 0
        ):
            raise ReceiptError(
                f"{artifact_label}.exit_code: functional evidence must record exit code 0"
            )
        if kind == "visual" and artifact["exit_code"] is not None:
            raise ReceiptError(
                f"{artifact_label}.exit_code: visual evidence must use null"
            )

        artifact_path = _safe_file(root, artifact["path"], artifact_label)
        if artifact_path.stat().st_size > MAX_ARTIFACT_BYTES:
            raise ReceiptError(
                f"{artifact_label}: evidence exceeds the {MAX_ARTIFACT_BYTES}-byte limit"
            )
        data = artifact_path.read_bytes()
        if not data:
            raise ReceiptError(f"{artifact_label}: evidence file is empty")
        if len(data) > MAX_ARTIFACT_BYTES:
            raise ReceiptError(
                f"{artifact_label}: evidence exceeds the {MAX_ARTIFACT_BYTES}-byte limit"
            )
        digest = hashlib.sha256(data).hexdigest()
        if digest != artifact["sha256"]:
            raise ReceiptError(
                f"{artifact_label}: SHA-256 does not match {artifact['path']}"
            )
        if kind == "visual" and (
            artifact_path.suffix.lower() != ".png" or not _valid_png(data)
        ):
            raise ReceiptError(
                f"{artifact_label}: visual evidence must be a valid PNG screenshot"
            )
        if kind == "functional" and artifact_path.suffix.lower() not in {
            ".json",
            ".log",
            ".txt",
        }:
            raise ReceiptError(
                f"{artifact_label}: functional evidence must be a JSON, log, or text report"
            )

    if kinds != {"functional", "visual"}:
        raise ReceiptError(
            f"{label}: PASS requires both functional and visual screenshot evidence"
        )


def validate(
    root: Path = ROOT, *, expected_count: int = EXPECTED_FEATURE_COUNT
) -> list[str]:
    """Return all integrity/evidence errors; an empty list means the gate passed."""
    root = root.resolve()
    quality = root / QUALITY
    inventory_path = quality / "inventory" / "features.json"
    errors: list[str] = []
    try:
        inventory = _read_json(inventory_path)
        if not isinstance(inventory, dict):
            raise ReceiptError(f"{inventory_path}: expected an object")
        _require_exact_fields(
            inventory, {"schema_version", "features"}, str(inventory_path)
        )
        if inventory["schema_version"] != 1:
            raise ReceiptError(
                f"{inventory_path}: unsupported schema_version {inventory['schema_version']!r}"
            )
        features = inventory["features"]
        if not isinstance(features, list):
            raise ReceiptError(f"{inventory_path}.features: expected a list")
        if len(features) != expected_count:
            raise ReceiptError(
                f"inventory has {len(features)} features; expected {expected_count}"
            )
        head = _git(root, "rev-parse", "HEAD")
        head_sha = head.stdout.strip()
        if (
            head.returncode != 0
            or len(head_sha) != 40
            or any(character not in "0123456789abcdef" for character in head_sha)
        ):
            raise ReceiptError("cannot resolve checked-out Git HEAD")
        receipt_dir = quality / "receipts"
        listed_receipts: set[str] = set()
        feature_ids: set[str] = set()

        for index, feature in enumerate(features):
            label = f"features[{index}]"
            if not isinstance(feature, dict):
                raise ReceiptError(f"{label}: expected an object")
            _require_exact_fields(feature, FEATURE_FIELDS, label)
            feature_id = feature["id"]
            if not isinstance(feature_id, str) or not FEATURE_ID.fullmatch(feature_id):
                raise ReceiptError(f"{label}.id: invalid feature identifier")
            if feature_id in feature_ids:
                raise ReceiptError(
                    f"{label}.id: duplicate feature identifier {feature_id}"
                )
            feature_ids.add(feature_id)
            if feature["status"] not in STATUSES:
                raise ReceiptError(
                    f"{label}.status: unsupported status {feature['status']!r}"
                )
            if not all(
                isinstance(feature.get(key), str) and feature[key].strip()
                for key in ("family", "priority", "source_ref")
            ):
                raise ReceiptError(
                    f"{label}: family, priority, and source_ref must be non-empty strings"
                )
            if not isinstance(feature["defects"], list) or not all(
                isinstance(item, str) for item in feature["defects"]
            ):
                raise ReceiptError(f"{label}.defects: expected a list of strings")

            receipt_relative = feature["receipt"]
            expected_relative = (QUALITY / "receipts" / f"{feature_id}.json").as_posix()
            if receipt_relative != expected_relative:
                raise ReceiptError(f"{label}.receipt: expected {expected_relative}")
            receipt_path = _safe_file(root, receipt_relative, label)
            listed_receipts.add(receipt_path.name)
            receipt = _read_json(receipt_path)
            if not isinstance(receipt, dict):
                raise ReceiptError(f"{receipt_relative}: expected an object")
            _require_exact_fields(receipt, RECEIPT_FIELDS, receipt_relative)
            for field in ("feature_id", "family", "priority", "source_ref", "status"):
                if receipt[field] != feature["id" if field == "feature_id" else field]:
                    raise ReceiptError(
                        f"{receipt_relative}: {field} disagrees with inventory"
                    )
            if receipt["status"] not in STATUSES:
                raise ReceiptError(
                    f"{receipt_relative}: unsupported status {receipt['status']!r}"
                )
            if receipt["status"] == "PASS":
                _require_commit(
                    root, receipt["source_sha"], f"{receipt_relative}.source_sha"
                )
            else:
                # In-progress evidence may refer to an exact historical
                # checkout whose branch has since been removed. Keep the
                # full SHA syntax check, but reserve repository existence
                # and ancestry checks for evidence that claims PASS.
                _validate_commit_id(
                    receipt["source_sha"], f"{receipt_relative}.source_sha"
                )
            if (
                not isinstance(receipt["reviewer"], str)
                or not receipt["reviewer"].strip()
            ):
                raise ReceiptError(
                    f"{receipt_relative}.reviewer: reviewer attribution is required"
                )
            reason = receipt["invalidation_reason"]
            if receipt["status"] == "PASS":
                if reason not in (None, ""):
                    raise ReceiptError(
                        f"{receipt_relative}.invalidation_reason: PASS cannot retain an invalidation reason"
                    )
            elif not isinstance(reason, str) or not reason.strip():
                raise ReceiptError(
                    f"{receipt_relative}.invalidation_reason: rationale is required until PASS"
                )
            scores = receipt["scores"]
            if not isinstance(scores, dict):
                raise ReceiptError(f"{receipt_relative}.scores: expected an object")
            _require_exact_fields(scores, SCORE_FIELDS, f"{receipt_relative}.scores")
            for score, value in scores.items():
                if value is not None and (
                    isinstance(value, bool)
                    or not isinstance(value, (int, float))
                    or not math.isfinite(value)
                    or not 0 <= value <= 10
                ):
                    raise ReceiptError(
                        f"{receipt_relative}.scores.{score}: expected null or a finite score from 0 to 10"
                    )
            if receipt["status"] == "PASS":
                if any(value is None for value in scores.values()):
                    raise ReceiptError(
                        f"{receipt_relative}: PASS requires all six reviewed scores"
                    )
                _validate_pass_evidence(root, receipt, head_sha, receipt_relative)
            elif not isinstance(receipt["artifacts"], list):
                raise ReceiptError(f"{receipt_relative}.artifacts: expected a list")

        actual_receipts = {path.name for path in receipt_dir.glob("*.json")}
        if actual_receipts != listed_receipts:
            missing = sorted(listed_receipts - actual_receipts)
            orphaned = sorted(actual_receipts - listed_receipts)
            if missing:
                errors.append(f"listed receipt files are missing: {', '.join(missing)}")
            if orphaned:
                errors.append(f"unlisted receipt files exist: {', '.join(orphaned)}")
    except (OSError, ReceiptError, TypeError) as error:
        errors.append(str(error))
    return errors


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--root",
        type=Path,
        default=ROOT,
        help="repository root (defaults to this checkout)",
    )
    args = parser.parse_args()
    errors = validate(args.root)
    if errors:
        print("Feature receipt validation failed:", file=sys.stderr)
        for error in errors:
            print(f"- {error}", file=sys.stderr)
        return 1
    inventory = _read_json(args.root / QUALITY / "inventory" / "features.json")
    unverified = sum(feature["status"] != "PASS" for feature in inventory["features"])
    print(
        f"Feature receipt integrity passed: {len(inventory['features'])} features; {unverified} not yet verified."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
