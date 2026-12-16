#!/usr/bin/env bash
# Run the self-test of the interface on one binary — the one CI has just
# built, or the one about to be published — off screen, in both themes, and
# fail when any of its checks does.
#
#   scripts/ci-selftest.sh                              # target/release/snout
#   scripts/ci-selftest.sh path/to/snout.app/Contents/MacOS/snout
#
# The demo tree it scans is built in a folder of its own, outside the build's,
# and is removed afterwards. What the self-test says is printed without its OK
# lines; a failing run is printed whole, and ends this script with 1.
set -euo pipefail
cd "$(dirname "$0")/.."

BIN="${1:-target/release/snout}"
[ -x "$BIN" ] || { echo "no binary at $BIN"; exit 1; }

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
demo="$scratch/snout-demo"
python3 scripts/demo_tree.py "$demo" --scale 0.02 --blob-mib 32

for theme in dark light; do
	log="$scratch/$theme.log"
	if ! "$BIN" --selftest --headless --theme "$theme" "$demo" >"$log" 2>&1; then
		cat "$log"
		echo "::error::the self-test failed with the $theme theme"
		exit 1
	fi
	grep -v 'CHECK .* OK' "$log" || true
done
