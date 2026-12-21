"""Regression tests for the fail-closed feature receipt validator."""

from __future__ import annotations

import hashlib
import json
import struct
import subprocess
import tempfile
import unittest
import zlib
from pathlib import Path

import validate_feature_receipts as validator


def png_1x1() -> bytes:
    def chunk(kind: bytes, data: bytes) -> bytes:
        return (
            struct.pack(">I", len(data))
            + kind
            + data
            + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)
        )

    header = struct.pack(">IIBBBBB", 1, 1, 8, 6, 0, 0, 0)
    return (
        validator.PNG_SIGNATURE
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(b"\0\0\0\0\0"))
        + chunk(b"IEND", b"")
    )


class FeatureReceiptValidationTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory(prefix="firecraft-receipts-")
        self.root = Path(self.temp.name)
        self._git("init", "-q", "-b", "main")
        self._git("config", "user.name", "Receipt test")
        self._git("config", "user.email", "receipt-test")
        self._write("app/src/lib.rs", "pub fn feature() -> bool { true }\n")
        self._git("add", "app/src/lib.rs")
        self._git("commit", "-qm", "source build")
        self.source_sha = self._git("rev-parse", "HEAD").stdout.strip()
        self._write("docs/planning/v1-quality-program/inventory/features.json", "")
        self._write("docs/planning/v1-quality-program/receipts/TOOL-SELECT.json", "")
        self._set_receipt("UNVERIFIED_NEEDS_AUDIT", [])
        self._commit_evidence()

    def tearDown(self) -> None:
        self.temp.cleanup()

    def _git(self, *args: str) -> subprocess.CompletedProcess[str]:
        result = subprocess.run(
            ["git", "-C", str(self.root), *args],
            capture_output=True,
            text=True,
            check=False,
        )
        if result.returncode:
            self.fail(f"git {' '.join(args)} failed: {result.stderr}")
        return result

    def _write(self, relative: str, content: str | bytes) -> None:
        path = self.root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content if isinstance(content, bytes) else content.encode())

    def _set_receipt(self, status: str, artifacts: list[dict[str, object]]) -> None:
        receipt = {
            "feature_id": "TOOL-SELECT",
            "family": "tools",
            "priority": "P0",
            "source_ref": "app/src/lib.rs::feature",
            "source_sha": self.source_sha,
            "reviewer": "Receipt test",
            "artifacts": artifacts,
            "scores": {
                key: (8.0 if status == "PASS" else None)
                for key in validator.SCORE_FIELDS
            },
            "status": status,
            "invalidation_reason": (
                None
                if status == "PASS"
                else "This fixture only validates the receipt contract."
            ),
        }
        inventory = {
            "schema_version": 1,
            "features": [
                {
                    "id": "TOOL-SELECT",
                    "family": "tools",
                    "priority": "P0",
                    "status": status,
                    "receipt": "docs/planning/v1-quality-program/receipts/TOOL-SELECT.json",
                    "source_ref": "app/src/lib.rs::feature",
                    "defects": [],
                }
            ],
        }
        self._write(
            "docs/planning/v1-quality-program/receipts/TOOL-SELECT.json",
            json.dumps(receipt, indent=2) + "\n",
        )
        self._write(
            "docs/planning/v1-quality-program/inventory/features.json",
            json.dumps(inventory, indent=2) + "\n",
        )

    def _commit_evidence(self) -> None:
        self._git("add", "docs")
        self._git("commit", "-qm", "receipt metadata")

    def _artifact(
        self, kind: str, path: str, data: bytes, exit_code: int | None
    ) -> dict[str, object]:
        self._write(path, data)
        return {
            "kind": kind,
            "path": path,
            "source_sha": self.source_sha,
            "sha256": hashlib.sha256(data).hexdigest(),
            "command": "cargo test --lib feature_test",
            "environment": "Linux test fixture",
            "exit_code": exit_code,
        }

    def test_current_inventory_is_fail_closed_and_pending(self) -> None:
        self.assertEqual(validator.validate(self.root, expected_count=1), [])

    def test_pending_receipt_keeps_unavailable_historical_source_sha(self) -> None:
        receipt_path = (
            self.root / "docs/planning/v1-quality-program/receipts/TOOL-SELECT.json"
        )
        receipt = json.loads(receipt_path.read_text())
        receipt["source_sha"] = "4d05d524e6dd250fde1dba5fba6eca925e45249f"
        receipt_path.write_text(json.dumps(receipt, indent=2) + "\n")
        self._commit_evidence()
        self.assertEqual(validator.validate(self.root, expected_count=1), [])

    def test_pass_receipt_still_requires_an_available_source_commit(self) -> None:
        log = b"test feature_test ... ok\n"
        functional = self._artifact(
            "functional", "docs/planning/v1-quality-program/evidence/test.log", log, 0
        )
        visual = self._artifact(
            "visual",
            "docs/planning/v1-quality-program/evidence/test.png",
            png_1x1(),
            None,
        )
        self._set_receipt("PASS", [functional, visual])
        receipt_path = (
            self.root / "docs/planning/v1-quality-program/receipts/TOOL-SELECT.json"
        )
        receipt = json.loads(receipt_path.read_text())
        receipt["source_sha"] = "4d05d524e6dd250fde1dba5fba6eca925e45249f"
        for artifact in receipt["artifacts"]:
            artifact["source_sha"] = receipt["source_sha"]
        receipt_path.write_text(json.dumps(receipt, indent=2) + "\n")
        self._commit_evidence()
        errors = validator.validate(self.root, expected_count=1)
        self.assertTrue(any("Git commit does not exist" in error for error in errors), errors)

    def test_pass_without_both_evidence_kinds_is_rejected(self) -> None:
        log = b"test feature_test ... ok\n"
        functional = self._artifact(
            "functional", "docs/planning/v1-quality-program/evidence/test.log", log, 0
        )
        self._set_receipt("PASS", [functional])
        self._commit_evidence()
        errors = validator.validate(self.root, expected_count=1)
        self.assertTrue(
            any("both functional and visual" in error for error in errors), errors
        )

    def test_pass_with_unresolved_invalidation_reason_is_rejected(self) -> None:
        log = b"test feature_test ... ok\n"
        functional = self._artifact(
            "functional", "docs/planning/v1-quality-program/evidence/test.log", log, 0
        )
        visual = self._artifact(
            "visual",
            "docs/planning/v1-quality-program/evidence/test.png",
            png_1x1(),
            None,
        )
        self._set_receipt("PASS", [functional, visual])
        receipt_path = (
            self.root / "docs/planning/v1-quality-program/receipts/TOOL-SELECT.json"
        )
        receipt = json.loads(receipt_path.read_text())
        receipt["invalidation_reason"] = "Evidence has not yet been reviewed."
        receipt_path.write_text(json.dumps(receipt, indent=2) + "\n")
        self._commit_evidence()
        errors = validator.validate(self.root, expected_count=1)
        self.assertTrue(
            any("cannot retain an invalidation reason" in error for error in errors),
            errors,
        )

    def test_build_matched_pass_with_tracked_functional_and_png_evidence(self) -> None:
        log = b"test feature_test ... ok\n"
        functional = self._artifact(
            "functional", "docs/planning/v1-quality-program/evidence/test.log", log, 0
        )
        visual = self._artifact(
            "visual",
            "docs/planning/v1-quality-program/evidence/test.png",
            png_1x1(),
            None,
        )
        self._set_receipt("PASS", [functional, visual])
        self._commit_evidence()
        self.assertEqual(validator.validate(self.root, expected_count=1), [])

    def test_app_change_after_evidence_build_invalidates_pass(self) -> None:
        log = b"test feature_test ... ok\n"
        functional = self._artifact(
            "functional", "docs/planning/v1-quality-program/evidence/test.log", log, 0
        )
        visual = self._artifact(
            "visual",
            "docs/planning/v1-quality-program/evidence/test.png",
            png_1x1(),
            None,
        )
        self._set_receipt("PASS", [functional, visual])
        self._write("app/src/lib.rs", "pub fn feature() -> bool { false }\n")
        self._git("add", "app/src/lib.rs")
        self._commit_evidence()
        errors = validator.validate(self.root, expected_count=1)
        self.assertTrue(any("app/ changed after" in error for error in errors), errors)

    def test_changed_artifact_is_rejected(self) -> None:
        log = b"test feature_test ... ok\n"
        functional = self._artifact(
            "functional", "docs/planning/v1-quality-program/evidence/test.log", log, 0
        )
        visual = self._artifact(
            "visual",
            "docs/planning/v1-quality-program/evidence/test.png",
            png_1x1(),
            None,
        )
        self._set_receipt("PASS", [functional, visual])
        self._commit_evidence()
        image_path = self.root / "docs/planning/v1-quality-program/evidence/test.png"
        image_path.write_bytes(b"not a screenshot")
        errors = validator.validate(self.root, expected_count=1)
        self.assertTrue(any("SHA-256" in error for error in errors), errors)

    def test_png_with_matching_digest_but_invalid_structure_is_rejected(self) -> None:
        log = b"test feature_test ... ok\n"
        functional = self._artifact(
            "functional", "docs/planning/v1-quality-program/evidence/test.log", log, 0
        )
        invalid_png = b"\\x89PNG\\r\\n\\x1a\\nnot an image"
        visual = self._artifact(
            "visual",
            "docs/planning/v1-quality-program/evidence/test.png",
            invalid_png,
            None,
        )
        self._set_receipt("PASS", [functional, visual])
        self._commit_evidence()
        errors = validator.validate(self.root, expected_count=1)
        self.assertTrue(
            any("valid PNG screenshot" in error for error in errors), errors
        )


if __name__ == "__main__":
    unittest.main()
