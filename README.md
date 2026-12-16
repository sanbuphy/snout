<div align="center">

<img src="docs/icon.png" width="128" height="128" alt="">

# snout

**Sniff out what's eating your disk.**

A treemap disk-usage analyzer for macOS — fast, GPU-rendered, private by default.

[![CI](https://github.com/sanbuphy/snout/actions/workflows/ci.yml/badge.svg)](https://github.com/sanbuphy/snout/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-22a41a.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-macOS-111111.svg)](#install)
[![Release](https://img.shields.io/github/v/release/sanbuphy/snout?label=download)](https://github.com/sanbuphy/snout/releases)

[English](README.md) · [中文说明](README.zh-CN.md)

</div>

![snout showing a whole disk as a treemap](docs/screenshots/dark-overview.png)

Every file becomes a rectangle, sized by the space it really occupies on
disk. Big things look big. Click one to zoom in, and the culprit is usually
two clicks away.

## Why snout

There are good disk analyzers. SpaceSniffer and WinDirStat are for Windows,
DaisyDisk is lovely but closed. snout is the one that is **native on Apple
Silicon, open source, and leaves no trace**: no log files, no history, no
settings, no network.

| | |
|---|---|
| **Fast** | about 500,000 files and folders per second; a whole disk in seconds |
| **Accurate** | same byte total as `du -l`, checked on every release |
| **GPU-rendered** | the map is drawn with Metal (through wgpu); zooming is an animation, not a redraw |
| **Private** | nothing is written anywhere unless you ask for it |
| **Safe** | deleting goes through the Trash and asks first; opening a file asks first |
| **Free** | MIT. No account, no nag screen |

## Install

**Download:** grab `snout-macos-arm64.zip` from the
[latest release](https://github.com/sanbuphy/snout/releases), unzip it, and put
`snout.app` in `/Applications`. It is not notarized, so macOS holds it back
the first time: right-click the app and choose **Open** once (or run
`xattr -cr /Applications/snout.app`).

**Build it yourself** — needs Xcode or the Command Line Tools, and
[Rust](https://rustup.rs):

```sh
git clone https://github.com/sanbuphy/snout
cd snout
cargo build --release
open target/release/snout            # a single file, no dependencies
scripts/make-app.sh                  # or wrap it as target/dist/snout.app
```

Tested on macOS 26 and 27 with Apple Silicon. Intel Macs should build with
`cargo build --release --target x86_64-apple-darwin` — not tested; reports
are welcome.

## Features

- **A treemap that reads well** — squarified layout, folder headers, names
  only where they fit, and tiny siblings merged into one dotted block instead
  of noise. Hover such a block for a roster of what is inside.
- **Zoom, don't navigate** — click a folder to zoom into it, `Esc` or `⌘↑`
  to zoom out, `⌘[` / `⌘]` to go back and forward. The old map animates into
  the new one, so you never lose your bearings.
- **Search as you type** — `⌘F`, case-insensitive, ranked by size. Every
  match on screen gets an amber outline; `Enter` jumps to the largest one.
- **Several places at once** — scan your home folder, `/Applications` and a
  USB disk side by side. Each shows how full its volume is.
- **Free space is part of the picture** — on a whole-disk scan the unused
  space sits next to the files, hatched, to scale.
- **Largest files** — the 50 biggest files of everything scanned, one click
  to locate them on the map.
- **File types** — a legend under the map; click *Video* to highlight every
  video file, click again to clear.
- **Contents browser** — a sortable list of any folder, for when a tree of
  ten thousand cache files is easier to read as rows.
- **Dark and light themes**, following the system.
- **Names in any script** — Chinese, Japanese and Korean file names load
  their system fonts on demand.
- **Headless mode** for scripts and SSH: `snout --headless ~/Library`.

<p>
<img src="docs/screenshots/dark-trash.png" alt="Asking before moving a file to the Trash" width="49%">
<img src="docs/screenshots/dark-list.png" alt="The contents browser" width="49%">
</p>

## Keyboard and mouse

| Do this | With |
|---|---|
| Zoom into a folder | click it, or hover it and press `Enter` |
| Zoom out | `Esc`, `Backspace`, `⌘↑` |
| Back / forward | `⌘[`, `⌘]`, `Alt+←`, `Alt+→`, or the toolbar buttons. `⌘[` and `⌘]` also work while you type in the search field |
| Search | `⌘F`, then type; `Enter` opens the largest match |
| Open a file | double-click — it asks first |
| Actions | right-click: Open, Reveal in Finder, Copy path, Move to Trash… |
| Rescan | `⌘R` |
| Scan something | drop a folder anywhere on the window, or pick it in the sidebar |
| See what a dotted block holds | hover it |

## How accurate is it

Sizes are **allocated blocks** (`blocks × 512`), not logical sizes — the
number `du` prints, and the number that matters when a disk is full. Before
a release the totals are compared with `du -l`:

| Tree | Files + folders | `du -l` | snout | snout with `SNOUT_WALKER=jwalk` |
|---|---:|---:|---:|---:|
| `/Applications` (with Xcode) | 960,806 | 16.95 s | **1.90 s** | 6.42 s |
| demo disk, 370 GiB of APFS clones | 482,301 | 9.82 s | **1.14 s** | 3.47 s |
| `/System/Library` | 479,415 | 7.70 s | **1.38 s** | 3.44 s |

Each total matched `du -l` to the byte. Measured once on an Apple Silicon
Mac; cold caches and hard disks will be slower.

A few things work the way `du` works, on purpose:

- **Hard links** are counted once per path, like `du -l`: a file linked from
  three places shows up in all three, each at full size.
- **APFS clones and snapshots** each report their full size, because that is
  what the file system reports for them. Two clones of a 1 GB file show as
  2 GB; deleting one frees nothing.
- **Firmlinks** are followed once: on a whole-disk scan, `/Users` and
  `/System/Volumes/Data/Users` are the same files and are counted once.
- **Symlinks** are never followed and count as their few bytes.
- Folders macOS keeps to itself (`~/Library/Mail`, Time Machine backups,
  other users' homes) are only readable with **Full Disk Access**. Grant it to
  your terminal (or to snout.app) in *System Settings → Privacy & Security*.
  Unreadable folders are counted and shown in the status line.

## Privacy

snout **never** writes a log, a history, a recent-files list or a settings
file, and never opens a network connection. Close the window and it is gone.
The only traces are the ones you ask for: a file you moved to the Trash, a
file you chose to open.

Moving a file to the Trash calls the system's own API. snout does not script
the Finder, so macOS never asks you to let it control Finder, and the file's
path is not handed to another process.

`SNOUT_DEBUG=1` turns on a diagnostic trace on stderr while it runs. It is
off by default; when on, it prints the paths you scan, so read it before you
paste it anywhere.

## Headless

```console
$ snout --headless DemoDisk
Scanning DemoDisk ...
  410,834 files, 71,467 folders, 369.7 GiB (396,960,108,544 bytes) on disk
  0 unreadable, 0 duplicate mounts skipped, 0 dropped
  finished in 1.13s  (425,684 entries/s)
  breakdown:
  ████████████████████████  288.3 GiB   78.0%  Users/
  ███   31.9 GiB    8.6%  Applications/
  ██   16.0 GiB    4.3%  System/
  ██   13.1 GiB    3.6%  opt/
  ██   13.1 GiB    3.5%  Library/
  █    4.1 GiB    1.1%  private/
```

## Try it on a demo disk

Don't want to point it at your own files yet? Build a disposable disk that
looks like a well-used Mac — Xcode, caches, a photo library, virtual machines,
a few Chinese and Japanese folder names — with every name made up:

```sh
python3 scripts/demo_tree.py ~/Desktop/DemoDisk
./target/release/snout ~/Desktop/DemoDisk
```

It takes two or three minutes and builds about 410,000 files that *claim*
370 GiB. They are APFS clones of a few small blobs, so it really uses about
530 MiB. Delete the folder to get that back.

## Develop

```sh
cargo test --release             # unit tests
python3 scripts/selftest.py      # drives the real interface: 100+ checks + screenshots
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
```

`scripts/selftest.py` builds a small demo disk in your temp folder and runs
the app in dark and light mode, each twice: **off screen**, where the
interface is driven by real clicks, right-clicks, double-clicks and
keystrokes through the GUI library's own input pipeline — no window, no
screen-recording permission, and the pass CI runs on every change; and **in a
window**, for a screenshot of every step in `target/selftest/`. Both go
through scanning, zooming, searching, the context menu, both confirmation
dialogs, a real move-to-Trash and the contents browser. Every pass moves one
file of the demo disk to your Trash and puts it back right after, so nothing
is left behind. The off-screen pass alone: `snout --selftest --headless
DemoDisk`.

### How the scan works

On macOS, snout reads whole directories at a time with `getattrlistbulk`:
one system call returns the name, type and allocated size of every entry,
where `stat` would need one call per file. A small pool of worker threads
walks the tree, results are applied in whatever order they arrive, and the
map fills in as they do. The jwalk engine (`SNOUT_WALKER=jwalk`) is the
portable fallback. [CONTRIBUTING.md](CONTRIBUTING.md) explains the project's
rules.

### Environment variables

| Variable | Effect |
|---|---|
| `SNOUT_DEBUG=1` | diagnostic trace on stderr (off by default) |
| `SNOUT_WALKER=jwalk` | use the portable scanner instead of `getattrlistbulk` |
| `SNOUT_WORKERS=N` | scanner threads (default: 1.5 × cores, between 4 and 24) |
| `SNOUT_BULKBUF=N` | bytes per directory read (default 64 KiB) |

## Project layout

```
src/
  main.rs       command line: GUI or headless report
  scan.rs       the scanner: worker pool, out-of-order batches, the tree
  bulk/         vendored getattrlistbulk bindings (see THIRD_PARTY_NOTICES.md)
  treemap.rs    squarified treemap
  app/
    canvas.rs   the map: drawing, hover, zoom animation
    layout.rs   cells for one frame, tiny-item merging
    toolbar.rs  toolbar, breadcrumb, search, view options
    sidebar.rs  scan controls, locations, largest files, type legend
    dialogs.rs  context menu, confirmation dialogs, contents browser
    selftest.rs drives the interface for --selftest (real input, off screen)
  kind.rs       file-type table
  theme.rs      colours, fonts, text styles
  gfx.rs        icons, buttons, text fitting
scripts/
  demo_tree.py  build a disposable demo disk from APFS clones
  selftest.py   run the GUI self-test and keep the screenshots
  make-app.sh   build and wrap snout.app
```

## Contributing

Bug reports and pull requests are welcome — read
[CONTRIBUTING.md](CONTRIBUTING.md). When you attach a screenshot, check that
it shows none of your own paths. Please follow the
[code of conduct](CODE_OF_CONDUCT.md).

## License

[MIT](LICENSE). Third-party components and their licenses are listed in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

The idea goes back to [SpaceSniffer](https://www.uderzo.it/main_products/space_sniffer/)
and [WinDirStat](https://windirstat.net/); snout shares no code with either.
Built with [egui](https://github.com/emilk/egui),
[wgpu](https://github.com/gfx-rs/wgpu),
[getattrlistbulk](https://github.com/quivent/getattrlistbulk-rs) and the
[Inter](https://rsms.me/inter/) typeface.
