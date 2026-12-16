#!/usr/bin/env bash
# Fold a built snout.app into the release archive — the app, and nothing
# else — named after what its binary is:
#
#   scripts/make-zip.sh              # target/dist/snout.app → target/dist/snout-macos-arm64.zip
#   scripts/make-zip.sh ~/Desktop    # ~/Desktop/snout.app → ~/Desktop/snout-macos-x86_64.zip
#
# ditto is told to leave resource forks and extended attributes out. On a
# Mac every file that an app has written carries com.apple.provenance, which
# ditto would otherwise store as a "._" twin beside each file. Archive
# Utility folds the twins back on the way out; any other unzipper — unzip in
# a terminal included — leaves them inside the bundle, where they break its
# seal, and macOS calls the app damaged. So what comes out is compared here
# with what went in: the archive is unpacked again with the plain unzip, the
# strictest reader, before it is kept.
set -euo pipefail
cd "$(dirname "$0")/.."

DIR="${1:-target/dist}"
APP="$DIR/snout.app"
[ -d "$APP" ] || { echo "no app at $APP — run: scripts/make-app.sh ${1:-target/dist}"; exit 1; }
# the folder holds one app, so an archive of another build in it is out of date
arch="$(lipo -archs "$APP/Contents/MacOS/snout")"
case "$arch" in
	arm64|x86_64) ;;
	*arm64*x86_64*|*x86_64*arm64*) arch=universal ;;
	*) echo "no name for a $arch build of $APP"; exit 1 ;;
esac
ZIP="$DIR/snout-macos-$arch.zip"
rm -f "$DIR"/snout-macos-*.zip
# a look around the folder in Finder leaves .DS_Store behind; nothing of the
# kind belongs in the bundle, where it would go into the archive as a file
stray="$(cd "$APP" && find . -name '._*' -o -name '.DS_Store')"
[ -z "$stray" ] || { echo "$APP holds what is not the app's:"; echo "$stray"; exit 1; }

ditto -c -k --keepParent --norsrc "$APP" "$ZIP"

back="$(mktemp -d)"
trap 'rm -rf "$back"' EXIT
unzip -q "$ZIP" -d "$back"
out="$back/snout.app"
files="$(cd "$APP" && find . -type f | sort)"
[ -d "$out" ] && [ "$files" = "$(cd "$out" && find . -type f | sort)" ] || {
	echo "the archive does not give back the files of $APP:"
	diff <(echo "$files") <(cd "$out" 2>/dev/null && find . -type f | sort) || true
	exit 1
}
while IFS= read -r f; do
	cmp -s "$APP/$f" "$out/$f" || { echo "the archive changed $f"; exit 1; }
done <<< "$files"
codesign --verify --deep --strict "$out" || {
	echo "the app as unzip gives it back from the archive is not sealed"
	exit 1
}
echo "built $ZIP  (snout.app and nothing else, as unzip gives it back)"
