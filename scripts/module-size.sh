#!/usr/bin/env bash
# Module size budget: warn above 1,200 lines and fail above 2,000.
# Existing oversized files carry a measured ceiling in module-size-allow.txt.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
allow="$root/module-size-allow.txt"
warn=1200
fail=2000

allowed_ceiling() {
    [ -f "$allow" ] || return 1
    awk -v path="$1" '$1 == path { print $2 $3; found = 1; exit } END { if (!found) exit 1 }' "$allow"
}

status=0
while IFS= read -r line; do
    lines=${line%% *}
    file=${line#* }
    rel=${file#"$root"/}
    ceiling=$(allowed_ceiling "$rel" || true)
    if [ -n "$ceiling" ]; then
        if [ "$lines" -gt "$ceiling" ]; then
            echo "REGRESSION   $rel ($lines > allowlisted baseline $ceiling)"
            status=1
        else
            echo "baseline     $rel ($lines / $ceiling lines)"
        fi
    elif [ "$lines" -gt "$fail" ]; then
        echo "OVER BUDGET  $rel ($lines > $fail)"
        status=1
    elif [ "$lines" -gt "$warn" ]; then
        echo "warn         $rel ($lines)"
    fi
done < <(find "$root/app/src" -name '*.rs' -print0 | xargs -0 wc -l | grep -v ' total$' | sed 's/^ *//')

if [ "$status" -eq 0 ]; then
    echo "module-size: no regressions; unlisted files are within budget"
fi
exit "$status"
