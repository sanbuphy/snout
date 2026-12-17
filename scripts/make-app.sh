#!/usr/bin/env bash
# Build snout and wrap it in a double-clickable snout.app.
#
#   scripts/make-app.sh              # writes target/dist/snout.app
#   scripts/make-app.sh ~/Desktop    # writes ~/Desktop/snout.app
#
# The result is ad-hoc signed, which is enough to run it on the Mac that built
# it. Copies on other Macs are held back by Gatekeeper until their user picks
# "Open" in the right-click menu once. What the executable is made of — snout's
# licence and the third-party notices, with the texts they point at — is in it
# too, under Contents/Resources/Licences.
set -euo pipefail
cd "$(dirname "$0")/.."

OUT="${1:-target/dist}"
BIN="${SNOUT_BIN:-target/release/snout}"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
if [ -z "${SNOUT_BIN:-}" ]; then
	# Panic messages name the source file they come from — dependency sources
	# included, which live under the builder's home folder. Map those paths
	# away so the binary says nothing about the machine that built it. When
	# two rules match, rustc takes the later one, so these go from general to
	# specific.
	cargo_home="${CARGO_HOME:-$HOME/.cargo}"
	flags="--remap-path-prefix=$HOME=/home/ --remap-path-prefix=$cargo_home=/cargo/ --remap-path-prefix=$PWD=/snout/"
	for d in "$cargo_home"/registry/src/*/; do
		flags="$flags --remap-path-prefix=$d=/cargo/registry/"
	done
	export RUSTFLAGS="${RUSTFLAGS:-} $flags"
	cargo build --release
fi
[ -x "$BIN" ] || { echo "no binary at $BIN"; exit 1; }

APP="$OUT/snout.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$(dirname "$APP")"
cp "$BIN" "$APP/Contents/MacOS/snout"
# The copy that ships carries no local symbols: an eighth of its size, and
# nothing a user needs. What a panic says — the file and the line — is in the
# code, not in the symbols; `-x` keeps the rest, which names a function in a
# backtrace. The build itself keeps its symbols, for the one who made it.
strip -x "$APP/Contents/MacOS/snout" 2>/dev/null || echo "note: strip skipped"

# The app draws its own icon; iconutil packs the sizes into an .icns.
ICONSET="$(mktemp -d)/snout.iconset"
mkdir -p "$ICONSET"
for s in 16 32 128 256 512; do
	"$BIN" --write-icon "$ICONSET/icon_${s}x${s}.png" --icon-size "$s"
	"$BIN" --write-icon "$ICONSET/icon_${s}x${s}@2x.png" --icon-size "$((s * 2))"
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/snout.icns"
rm -rf "$(dirname "$ICONSET")"

# What the executable is made of travels with it: snout's licence, the
# third-party notices, and the texts they point at — in the layout of the
# repository, so that a link in the notices finds its file here as well.
LICENCES="$APP/Contents/Resources/Licences"
for f in LICENSE THIRD_PARTY_NOTICES.md deny.toml assets/fonts/OFL-Inter.txt \
	third_party/getattrlistbulk/LICENSE-MIT third_party/getattrlistbulk/LICENSE-APACHE \
	third_party/egui-fonts/UBUNTU-FONT-LICENCE.txt \
	third_party/egui-fonts/LICENSE-Hack.txt third_party/egui-fonts/LICENSE-egui-icons.txt; do
	mkdir -p "$LICENCES/$(dirname "$f")"
	cp "$f" "$LICENCES/$f"
done
# A link in the notices to a file of the repository names one more to carry
for link in $(grep -o '](\([^):#]*\))' THIRD_PARTY_NOTICES.md | sed 's/^](//; s/)$//'); do
	[ -f "$LICENCES/$link" ] || { echo "the notices point at $link, which the app does not carry — add it above"; exit 1; }
done

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleDevelopmentRegion</key><string>en</string>
	<key>CFBundleExecutable</key><string>snout</string>
	<key>CFBundleIconFile</key><string>snout</string>
	<key>CFBundleIdentifier</key><string>io.github.sanbuphy.snout</string>
	<key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
	<key>CFBundleName</key><string>snout</string>
	<key>CFBundleDisplayName</key><string>snout</string>
	<key>CFBundlePackageType</key><string>APPL</string>
	<key>CFBundleShortVersionString</key><string>$VERSION</string>
	<key>CFBundleVersion</key><string>$VERSION</string>
	<key>LSMinimumSystemVersion</key><string>12.0</string>
	<key>NSHighResolutionCapable</key><true/>
	<key>NSSupportsAutomaticGraphicsSwitching</key><true/>
	<key>CFBundleDocumentTypes</key>
	<array>
		<dict>
			<key>CFBundleTypeName</key><string>Folder</string>
			<key>CFBundleTypeRole</key><string>Viewer</string>
			<key>LSHandlerRank</key><string>Alternate</string>
			<key>LSItemContentTypes</key><array><string>public.directory</string></array>
		</dict>
	</array>
</dict>
</plist>
PLIST

codesign --force --sign - "$APP" >/dev/null 2>&1 || echo "note: ad-hoc codesign skipped"
echo "built $APP  (version $VERSION)"
