"""Generate a truthful inventory of tracked Markdown documentation."""

from __future__ import annotations

import csv
import re
import subprocess
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parent.parent
REGISTER = ROOT / "docs/inventory/DOCUMENT-REGISTER.csv"
REPORT = ROOT / "docs/audits/DOCUMENTATION-INVENTORY.md"
LINK = re.compile(r"!?\[[^\]]*\]\((?:<([^>]+)>|([^\s)]+))")
SHA = re.compile(r"^[0-9a-f]{40}$")


def git(*args: str) -> str:
    result = subprocess.run(
        ["git", "-C", str(ROOT), *args],
        check=True,
        capture_output=True,
        text=True,
    )
    return result.stdout


def tracked_markdown() -> list[Path]:
    paths = git(
        "ls-files", "--cached", "--others", "--exclude-standard", "-z", "--", "*.md"
    ).split("\0")
    files = {ROOT / path for path in paths if path}
    if REPORT.is_file():
        files.add(REPORT)
    return sorted(files)


def source_changes() -> dict[str, str]:
    latest: dict[str, str] = {}
    current = ""
    for line in git("log", "--format=%H", "--name-only", "--", "*.md").splitlines():
        if SHA.fullmatch(line):
            current = line[:12]
        elif line.endswith(".md") and line not in latest:
            latest[line] = current
    return latest


def document_target(source: Path, raw: str) -> Path | None:
    target = urlsplit(raw)
    if target.scheme or target.netloc or not target.path:
        return None
    candidate = (source.parent / unquote(target.path)).resolve()
    if not candidate.exists() and candidate.suffix == "":
        candidate = candidate.with_suffix(".md")
    if candidate.suffix != ".md" or not candidate.is_file():
        return None
    try:
        candidate.relative_to(ROOT)
    except ValueError:
        return None
    return candidate


def classification(path: Path) -> tuple[str, str, str]:
    name = path.relative_to(ROOT).as_posix()
    parts = Path(name).parts
    if name == "AGENTS.md" or name in {"docs/README.md", "docs/TASKS.md"}:
        return "active", "canonical", "Repository maintainer / task owner"
    if name.startswith("docs/archive/"):
        return "archived", "historical", "No active owner; archive steward"
    if name.startswith(("docs/audits/", "docs/history/")):
        return "historical", "evidence snapshot", "Audit author / domain owner"
    if name.startswith("docs/tasks/"):
        return "active", "task authority", "Task owner / repository maintainer"
    if name.startswith(("docs/decisions/", "docs/standards/")):
        return "active", "normative reference", "Architecture / domain owner"
    if name.startswith("docs/planning/"):
        return (
            "active",
            "plan; subordinate to decisions and task ledger",
            "Plan owner / domain owner",
        )
    if name.startswith(".github/"):
        return "active", "workflow guidance", "CI maintainer"
    if name.startswith(".agents/"):
        return "active", "agent guidance", "Skill maintainer"
    if (
        len(parts) > 1
        and parts[0] == "docs"
        and parts[1]
        in {
            "changelog.md",
            "releases",
            "release",
            "reports",
        }
    ):
        return "historical", "release or report record", "Release / report owner"
    return "active", "supporting reference", "Domain owner (person not recorded)"


def main() -> None:
    paths = tracked_markdown()
    path_set = {path.resolve() for path in paths}
    inbound: Counter[Path] = Counter()
    for source in paths:
        contents = source.read_text(encoding="utf-8")
        for match in LINK.finditer(contents):
            target = document_target(source, match.group(1) or match.group(2))
            if target in path_set:
                inbound[target] += 1

    changes = source_changes()
    REGISTER.parent.mkdir(parents=True, exist_ok=True)
    with REGISTER.open("w", newline="", encoding="utf-8") as output:
        writer = csv.writer(output, lineterminator="\n")
        writer.writerow(
            [
                "path",
                "classification",
                "authority",
                "owner_role",
                "named_owner",
                "last_committed_source_change_at_baseline",
                "last_reviewed_source_revision",
                "inbound_markdown_links",
            ]
        )
        for path in paths:
            relative = path.relative_to(ROOT).as_posix()
            state, authority, owner = classification(path)
            writer.writerow(
                [
                    relative,
                    state,
                    authority,
                    owner,
                    "not recorded",
                    changes.get(relative, "uncommitted (not present at baseline)"),
                    "not recorded",
                    inbound[path.resolve()],
                ]
            )

    revision = git("rev-parse", "--short=12", "HEAD").strip()
    date = datetime.now(timezone.utc).date().isoformat()
    states = Counter(classification(path)[0] for path in paths)
    authorities = Counter(classification(path)[1] for path in paths)
    unlinked_active = sum(
        classification(path)[0] == "active" and inbound[path.resolve()] == 0
        for path in paths
    )
    report = [
        f"# Documentation Inventory — {date}",
        "",
        f"Generated from tracked and non-ignored Markdown in the working tree, based on source-history baseline `{revision}`. Per-file last-committed-source values describe that baseline history; uncommitted files are labeled explicitly, and this report does not claim the working-tree edits in this inventory pass were separately reviewed.",
        "",
        "| Classification | Files |",
        "|---|---:|",
    ]
    report.extend(f"| {state} | {count} |" for state, count in sorted(states.items()))
    report.extend(
        [
            "",
            "| Authority tier | Files |",
            "|---|---:|",
        ]
    )
    report.extend(
        f"| {tier} | {count} |" for tier, count in sorted(authorities.items())
    )
    report.extend(
        [
            "",
            f"The [document register](../inventory/DOCUMENT-REGISTER.csv) contains all {len(paths)} tracked Markdown files, their path-based role assignment, last committed source revision at the baseline, and inbound Markdown-link count.",
            "",
            f"Active documents with zero inbound local Markdown links: {unlinked_active}. Treat this as a triage signal only; generated navigation, external references and domain-specific entry points can be valid without local inbound links.",
            "",
            "## Review status and limits",
            "",
            "The repository does not consistently record named owners or source revisions reviewed. The register therefore marks named owners and last-reviewed revisions as `not recorded`; it does not convert the latest edit into a review claim. Owner roles are proposed from repository area and need confirmation by maintainers. Inbound counts cover local Markdown links and do not measure whether the linked content is substantively current.",
            "",
            "Authority is path-based triage for review, not an override of `AGENTS.md`, accepted ADRs, or the task ledger. Historical audits, reports, and archives remain evidence; current status belongs in the live task ledger. Review and reconciliation of each active document remains open under QP-2.1/QP-2.3.",
            "",
            "Regenerate with `python3 scripts/docs_inventory.py` after documentation changes.",
            "",
        ]
    )
    REPORT.write_text("\n".join(report), encoding="utf-8")
    print(f"Generated register for {len(paths)} tracked Markdown files at {revision}")


if __name__ == "__main__":
    main()
