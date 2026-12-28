#!/usr/bin/env bash
# guard-issue-close.sh — refuse to close GitHub issues opened by other users.
#
# Policy (AGENTS.md "Issue closure policy"):
#   - Issues created by the repo owner or by this agent may be closed.
#   - Issues created by other users must NEVER be closed by automation;
#     they stay open for the reporter to verify and close themselves.
#
# Usage:
#   scripts/guard-issue-close.sh <issue-number>...
#
# Exit codes:
#   0 — all issues are closable (owner/agent-authored)
#   1 — at least one issue is user-authored; closing is blocked
#   2 — usage or API error
set -euo pipefail

if [ $# -eq 0 ]; then
  echo "usage: $0 <issue-number>..." >&2
  exit 2
fi

repo_owner=$(gh repo view --json owner --jq .owner.login)
# Identities allowed to close issues: the repo owner plus the authenticated
# agent account (when it differs from the owner).
agent_login=$(gh api user --jq .login 2>/dev/null || echo "")

blocked=0
for n in "$@"; do
  author=$(gh issue view "$n" --json author --jq .author.login 2>/dev/null) || {
    echo "ERROR: cannot read issue #$n" >&2
    exit 2
  }
  if [ "$author" = "$repo_owner" ] || { [ -n "$agent_login" ] && [ "$author" = "$agent_login" ]; }; then
    echo "issue #$n: author=$author (owner/agent) — closable"
  else
    echo "BLOCKED: issue #$n was opened by user '$author'." >&2
    echo "  Policy: never close user-reported issues. Comment with findings" >&2
    echo "  and leave closure to the reporter." >&2
    blocked=1
  fi
done

if [ "$blocked" -ne 0 ]; then
  echo "Refusing to close user-authored issues." >&2
  exit 1
fi
exit 0