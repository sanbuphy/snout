#!/usr/bin/env bash
# The promise about sizes, measured: the byte total of a scan is `du -l`'s,
# hard links counted by path, with either walker. The release workflow runs
# this on the binary it is about to publish, before it publishes it.
#
#   scripts/accuracy.sh target/release/snout /Applications /System/Library DEMO_TREE
#
# `du -l` is taken before and after each scan. A tree that changes while it
# is being measured — a program writing its logs inside it — cannot be
# judged, and is reported as changing rather than as a mismatch.
set -uo pipefail

BIN="${1:?the snout binary}"
shift
[ -x "$BIN" ] || { echo "no binary at $BIN"; exit 1; }

total() { grep -o '([0-9,]* bytes) on disk' "$1" | tr -d '(),' | awk '{print $1}'; }
seconds() { grep -o 'finished in [0-9.]*s' "$1" | awk '{print substr($3, 1, length($3) - 1)}'; }

printf '%-18s | %14s | %14s | %6s | %13s | %6s | %s\n' tree du-l snout sec jwalk sec verdict
failed=0
for tree in "$@"; do
	du_bytes() { du -l -s "$tree" 2>/dev/null | awk '{print $1 * 512}'; }
	before="$(du_bytes)"
	out="$(mktemp)"
	"$BIN" --headless --no-progress "$tree" >"$out" 2>&1
	ours="$(total "$out")"
	ours_t="$(seconds "$out")"
	SNOUT_WALKER=jwalk "$BIN" --headless --no-progress "$tree" >"$out" 2>&1
	jwalk="$(total "$out")"
	jwalk_t="$(seconds "$out")"
	after="$(du_bytes)"
	rm -f "$out"

	if [ -z "$ours" ] || [ -z "$jwalk" ]; then
		verdict="NO TOTAL — snout did not finish the scan"; failed=1
	elif [ "$before" != "$after" ]; then
		verdict="CHANGED while it was measured (du -l: $before, then $after)"; failed=1
	elif [ "$before" = "$ours" ] && [ "$ours" = "$jwalk" ]; then
		verdict=IDENTICAL
	else
		verdict=MISMATCH; failed=1
	fi
	printf '%-18s | %14s | %14s | %6s | %13s | %6s | %s\n' "$(basename "$tree")" "$before" "$ours" "$ours_t" "$jwalk" "$jwalk_t" "$verdict"
done

[ "$failed" = 0 ] || { echo "::error::a byte total is not du -l's — see the table"; exit 1; }
