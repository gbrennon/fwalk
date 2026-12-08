#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
if [ "$#" -gt 0 ]; then
    files=$*
else
    files=$(find "$root/docs" -type f \( -name '*.md' -o -name '*.markdown' \) -print 2>/dev/null | sort)
    [ -f "$root/HOST_PROTOCOL.md" ] && files="$files $root/HOST_PROTOCOL.md"
    [ -f "$root/README.md" ] && files="$files $root/README.md"
fi

status=0
for file in $files; do
    [ -f "$file" ] || continue
    lines=$(wc -l < "$file" | tr -d ' ')
    if [ "$lines" -ge 200 ]; then
        printf '%s: must contain fewer than 200 lines (found %s)\n' "$file" "$lines" >&2
        status=1
    fi
    if ! awk -v file="$file" 'length($0) > 100 { printf "%s:%d: line exceeds 100 characters\n", file, NR; failed=1 } END { exit failed ? 1 : 0 }' "$file"; then
        status=1
    fi
done

exit "$status"
