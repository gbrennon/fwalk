#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"
command -v actionlint >/dev/null 2>&1 || {
    printf '%s\n' 'actionlint is required to validate Forgejo workflows' >&2
    exit 1
}
set -- .forgejo/workflows/*.yml
[ -e "$1" ] || {
    printf '%s\n' 'no Forgejo workflows found' >&2
    exit 1
}
exec actionlint -ignore 'label "codeberg-(small|medium)" is unknown' "$@"
