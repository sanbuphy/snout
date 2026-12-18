---
description: Download snout, open it the first time, make a scan — or build it from the source.
---

# Getting started

Snout shows a disk as a map: every file is a rectangle, as large as the space
it really occupies on disk. Big things look big. Click one to zoom in, and the
culprit is usually two clicks away.

## What you need

- A Mac with **macOS 12 or later**. There is one build for Apple Silicon and
  one for Intel.
- Tested on macOS 26 and 27 with Apple Silicon. The Intel build is built and
  tested on an Intel macOS runner by the release workflow; it has not been
  confirmed on an Intel Mac itself yet — reports are welcome.
  [Compatibility](../reference/compatibility) says what has been checked where.
- Nothing else: no installer, no account, no dependencies.

## Download

Grab `snout-macos-arm64.zip` (Apple Silicon) or `snout-macos-x86_64.zip`
(Intel) from the [latest release](https://github.com/sanbuphy/snout/releases),
unzip it, and put `snout.app` in `/Applications`.

Every release is built by the
[Release workflow](https://github.com/sanbuphy/snout/actions/workflows/release.yml)
from its own tag, on GitHub's machines, and comes with `SHA256SUMS` and a
signed note of which commit made the files. To check a download against them,
in the folder the archive was unpacked into:

```sh
shasum -a 256 -c SHA256SUMS
```

### The first time

snout is not notarized, so macOS holds it back once. Right-click `snout.app`
and choose **Open**. From then on it opens like any other app. Or, in a
terminal:

```sh
xattr -cr /Applications/snout.app
```

## Update

Take the archive of the new release, and put the `snout.app` in it in
`/Applications` in place of the old one. Nothing else: snout has no settings
and keeps no file of its own, so there is nothing to carry over from one
version to the next. It does not check for updates by itself — it makes no
network connection — so watch the repository for releases.
[Releases and updates](../reference/releases) says it with the commands.

## Build it yourself

Needs Xcode or the Command Line Tools, and [Rust](https://rustup.rs) 1.95 or
later:

```sh
git clone https://github.com/sanbuphy/snout
cd snout
cargo build --release
open target/release/snout            # a single file, no dependencies
scripts/make-app.sh                  # or wrap it as target/dist/snout.app
```

## The first scan

The welcome screen has three buttons:

- **Scan Home Folder** — where most of a disk usually is.
- **Scan Entire Disk** — everything, with the unused space next to the files.
- **Choose Folder…** — any folder.

Or drop a folder anywhere on the window.

The map fills in while the disk is read; there is no progress bar to wait for.
One thing to know: macOS keeps a few folders to itself — `~/Library/Mail`,
Time Machine backups, other users' homes — and they are readable only with
**Full Disk Access**. Without it, snout counts them and says how many it could
not read. [Scanning](./scanning) says how to get at them.

## Not ready for your own disk?

Open a disk that is made up in memory instead:

```sh
./target/release/snout --demo
```

Every name in it is invented, and nothing is read from disk.
[The demo disk](./demo-disk) says what it is for.

## Where to go from here

- [The window](./window) — what is where
- [Reading the map](./map) — how to see what takes the space
- [Freeing space, safely](./clean-up)
- [Keyboard and mouse](../reference/shortcuts) — every shortcut on one page
- [The command line](../reference/cli) — the same app, on a terminal
- [When something goes wrong](../reference/troubleshooting) — and how to tell what it was
