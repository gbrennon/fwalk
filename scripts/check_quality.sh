#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
"$root/scripts/check_format.sh"
"$root/scripts/check_rust_file_conventions.sh"
"$root/scripts/check_markdown_conventions.sh"
"$root/scripts/check_workflows.sh"
"$root/scripts/check_tests.sh"
"$root/scripts/check_clippy.sh"
