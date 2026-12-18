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

# A pass takes under two minutes on a runner. One that hangs — it has
# happened, on a runner that was well the next moment — would hold the job
# until its limit of 45 minutes, and leave no log to say where it stood. A
# pass still running after this many seconds is stopped, and what it had
# said is printed with the failure.
LIMIT="${SNOUT_SELFTEST_LIMIT:-480}"

for theme in dark light; do
	log="$scratch/$theme.log"
	"$BIN" --selftest --headless --theme "$theme" "$demo" >"$log" 2>&1 &
	pid=$!
	waited=0
	while kill -0 "$pid" 2>/dev/null && [ "$waited" -lt "$LIMIT" ]; do
		sleep 2
		waited=$((waited + 2))
	done
	if kill -0 "$pid" 2>/dev/null; then
		kill -9 "$pid"
		wait "$pid" 2>/dev/null || true
		cat "$log"
		echo "::error::the self-test with the $theme theme was still running after ${LIMIT}s, and was stopped"
		exit 1
	fi
	if ! wait "$pid"; then
		cat "$log"
		echo "::error::the self-test failed with the $theme theme"
		exit 1
	fi
	grep -v 'CHECK .* OK' "$log" || true
done
