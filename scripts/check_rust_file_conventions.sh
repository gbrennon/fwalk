#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
if [ "$#" -gt 0 ]; then
    files=$*
else
    files=$(find "$root/src" "$root/crates" -type f -name '*.rs' 2>/dev/null | sort)
fi

status=0
for file in $files; do
    case "$file" in
        */src/*) ;;
        *) continue ;;
    esac
    base=$(basename -- "$file")
    case "$base" in
        lib.rs|main.rs|mod.rs|build.rs) continue ;;
    esac
    stem=${base%.rs}
    structs=$(grep -E '^[[:space:]]*(pub[[:space:]]+)?struct[[:space:]]+[A-Za-z_][A-Za-z0-9_]*' "$file" || true)
    count=$(printf '%s\n' "$structs" | sed '/^$/d' | wc -l | tr -d ' ')
    if [ "$count" -gt 1 ]; then
        printf '%s: expected at most one production struct, found %s\n' "$file" "$count" >&2
        status=1
    fi
    if [ "$count" -eq 1 ]; then
        type_name=$(printf '%s\n' "$structs" | sed -E 's/^[[:space:]]*(pub[[:space:]]+)?struct[[:space:]]+([A-Za-z_][A-Za-z0-9_]*).*/\2/')
        expected=$(printf '%s' "$type_name" | perl -pe 's/([a-z0-9])([A-Z])/$1_$2/g; $_=lc')
        if [ "$stem" != "$expected" ]; then
            printf '%s: struct %s must live in %s.rs\n' "$file" "$type_name" "$expected" >&2
            status=1
        fi
    fi
    awk -v file="$file" '
        BEGIN { impl_depth=0; previous="" }
        {
            line=$0
            opens=gsub(/{/, "{", line)
            closes=gsub(/}/, "}", line)
            starts_impl=(impl_depth == 0 && $0 ~ /^[[:space:]]*impl([[:space:]]|<)/)
            inside_impl=(impl_depth > 0 || starts_impl)
            if (inside_impl && $0 ~ /^[[:space:]]*(pub([[:space:]]*\([^)]*\))?[[:space:]]+)?(async[[:space:]]+)?fn[[:space:]]/) {
                if (previous != "" && previous !~ /^[[:space:]]*$/ && previous !~ /[{][[:space:]]*$/) {
                    printf "%s:%d: methods must have a blank line before the signature\n", file, NR
                    failed=1
                }
            }
            if (starts_impl) impl_depth=opens-closes
            else if (impl_depth > 0) {
                impl_depth += opens-closes
                if (impl_depth < 0) impl_depth=0
            }
            previous=$0
        }
        END { exit failed ? 1 : 0 }
    ' "$file" || status=1
done

exit "$status"
