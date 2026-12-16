#!/usr/bin/env bash
# A release says its version in three places, and they have to agree before
# anything is built from a tag: the tag, the version in Cargo.toml — which
# Cargo.lock repeats — and the section of the changelog. The release
# workflow runs this before its first build.
#
#   scripts/release-gate.sh v0.2.3     # what a tag has to match
#   scripts/release-gate.sh            # a run started by hand: no tag to match
set -euo pipefail
cd "$(dirname "$0")/.."

TAG="${1:-}"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
LOCK="$(awk '/^name = "snout"$/ { getline; print; exit }' Cargo.lock | sed -n 's/^version = "\(.*\)"/\1/p')"
no() { echo "::error::$*"; exit 1; }

version='[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?'
[[ "$VERSION" =~ ^$version$ ]] || no "Cargo.toml names no version to release: '$VERSION'"
[ "$VERSION" = "$LOCK" ] || no "Cargo.lock says $LOCK where Cargo.toml says $VERSION"
if [ -n "$TAG" ]; then
	[[ "$TAG" =~ ^v$version$ ]] || no "a release is tagged v1.2.3, not '$TAG'"
	[ "${TAG#v}" = "$VERSION" ] || no "the tag says ${TAG#v} where Cargo.toml says $VERSION"
fi
grep -q -F -- "## [$VERSION]" CHANGELOG.md || no "CHANGELOG.md has no section for $VERSION"

echo "version $VERSION: Cargo.toml, Cargo.lock and the changelog agree${TAG:+ with the tag $TAG}"
