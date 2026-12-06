#!/usr/bin/env python3
"""Unit tests for deterministic fail-closed behavior of tools/v1_audit.py."""

from __future__ import annotations

import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import v1_audit


class V1AuditTests(unittest.TestCase):
    def _make_valid_fixture(self, root: Path, sha: str = "abc123") -> tuple[dict, Path]:
        art = root / "artifacts" / "shot.png"
        art.parent.mkdir(parents=True, exist_ok=True)
        art.write_bytes(b"fake-png-bytes")
        art_hash = hashlib.sha256(b"fake-png-bytes").hexdigest()

        receipt_path = root / "receipts" / "TOOL-01.json"
        receipt_path.parent.mkdir(parents=True, exist_ok=True)
        receipt = {
            "feature_id": "TOOL-01",
            "source_sha": sha,
            "reviewer": "human-reviewer",
            "artifacts": [{"path": "artifacts/shot.png", "sha256": art_hash}],
            "scores": {d: 9.0 for d in v1_audit.DIMENSIONS},
        }
        receipt_path.write_text(json.dumps(receipt), encoding="utf-8")

        feat = {
            "id": "TOOL-01",
            "family": "tools",
            "priority": "P0",
            "status": "PASS",
            "source_ref": "app/src/app.rs::Tool::Select",
            "receipt": "receipts/TOOL-01.json",
            "defects": [],
        }
        return feat, receipt_path

    def test_valid_feature_passes(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            feat, _ = self._make_valid_fixture(root, sha="deadbeef")
            errs = v1_audit.validate_feature(feat, root, expected_sha="deadbeef")
            self.assertEqual(errs, [])

    def test_rejects_score_below_nine_even_with_high_average(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            feat, receipt_path = self._make_valid_fixture(root)
            rec = json.loads(receipt_path.read_text(encoding="utf-8"))
            rec["scores"] = {
                "functionality": 10.0,
                "interaction": 10.0,
                "visual": 10.0,
                "consistency": 10.0,
                "robustness": 10.0,
                "evidence": 8.9,
            }
            receipt_path.write_text(json.dumps(rec), encoding="utf-8")
            errs = v1_audit.validate_feature(feat, root)
            self.assertTrue(any("evidence" in e for e in errs))

    def test_rejects_bad_artifact_hash(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            feat, receipt_path = self._make_valid_fixture(root)
            rec = json.loads(receipt_path.read_text(encoding="utf-8"))
            rec["artifacts"][0]["sha256"] = "0" * 64
            receipt_path.write_text(json.dumps(rec), encoding="utf-8")
            errs = v1_audit.validate_feature(feat, root)
            self.assertTrue(any("hash mismatch" in e for e in errs))

    def test_rejects_missing_artifact(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            feat, _ = self._make_valid_fixture(root)
            (root / "artifacts" / "shot.png").unlink()
            errs = v1_audit.validate_feature(feat, root)
            self.assertTrue(any("missing on disk" in e for e in errs))

    def test_rejects_stale_sha(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            feat, _ = self._make_valid_fixture(root, sha="oldsha")
            errs = v1_audit.validate_feature(feat, root, expected_sha="newsha")
            self.assertTrue(any("stale receipt" in e for e in errs))

    def test_rejects_open_p0_defect(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            feat, _ = self._make_valid_fixture(root)
            feat["defects"] = [{"id": "BUG-1", "severity": "P0", "status": "open"}]
            errs = v1_audit.validate_feature(feat, root)
            self.assertTrue(any("open P0/P1" in e for e in errs))

    def test_rejects_duplicate_feature_ids(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            fp = Path(tmp) / "features.json"
            fp.write_text(
                json.dumps(
                    {
                        "features": [
                            {"id": "A", "family": "tools", "priority": "P0", "status": "UNAUDITED", "source_ref": "x"},
                            {"id": "A", "family": "tools", "priority": "P0", "status": "UNAUDITED", "source_ref": "y"},
                        ]
                    }
                ),
                encoding="utf-8",
            )
            with self.assertRaises(ValueError):
                v1_audit.load_features(fp)


if __name__ == "__main__":
    unittest.main()
