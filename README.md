<div align="center">

<img src="docs/public/icon.png" width="128" height="128" alt="">

# snout

**Sniff out what's eating your disk.**

A lightweight, high-performance treemap disk-usage analyzer for macOS —
fast, GPU-rendered, private by default.

One executable, about 13 MB · up to half a million files and folders a second · 2 ms a frame while it scans · leaves no trace

[![CI](https://github.com/sanbuphy/snout/actions/workflows/ci.yml/badge.svg)](https://github.com/sanbuphy/snout/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-22a41a.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-macOS-111111.svg)](#install)
[![Release](https://img.shields.io/github/v/release/sanbuphy/snout?label=download)](https://github.com/sanbuphy/snout/releases)
[![Documentation](https://img.shields.io/badge/documentation-online-0071e3.svg)](https://sanbuphy.github.io/snout/)

[English](README.md) · [中文说明](README.zh-CN.md)

</div>

![A whole disk filling in while snout reads it](docs/gif/scan.gif)

Every file becomes a rectangle, sized by the space it really occupies on
disk. Big things look big. Click one to zoom in, and the culprit is usually
two clicks away.

The animation is the real interface at its own speed, on snout's demo disk:
368,033 files and 67,688 folders that it makes up in memory (`snout --demo`)
— none of them on anyone's Mac.

The window is built the way macOS builds its own: a unified toolbar with the
folder path in the middle, a source-list sidebar, the system font, SF
Symbols, and the accent colour you picked in System Settings. Dark or light,
it follows the system.

[Why snout](#why-snout) · [Install](#install) · [Features](#features) · [Keyboard and mouse](#keyboard-and-mouse) · [How accurate is it](#how-accurate-is-it) · [How fast](#how-fast) · [Privacy](#privacy) · [Questions](#questions) · [Documentation](#documentation) · [Develop](#develop) · [Contributing](#contributing)

## Why snout

There are good disk analyzers. SpaceSniffer and WinDirStat are for Windows,
DaisyDisk is lovely but closed. snout is the one that is **native on Apple
Silicon, open source, and leaves no trace**: no log files, no history, no
settings, no network.

The name says what it does: a snout sniffs out what is hidden — here, what is
taking the space.

| | |
|---|---|
| **Lightweight** | one executable of about 13 MB and nothing else: no dependencies, no installer, no background service |
| **Fast** | about 500,000 files and folders per second; a whole disk in seconds, and the map keeps up while it fills in |
| **Accurate** | same byte total as `du -l`, checked on every release |
| **GPU-rendered** | the map is drawn with Metal (through wgpu); zooming is an animation, not a redraw |
| **Native** | the system font, SF Symbols, your accent colour; follows the system's appearance — and seven themes for the map |
| **Private** | nothing is written anywhere unless you ask for it |
| **Safe** | deleting goes through the Trash and asks first; opening a file asks first |
| **Free** | MIT. No account, no nag screen |

### snout and the others

As each one was when this was written; each one's own site says more.

| | Runs on | Price | Source | What you see |
|---|---|---|---|---|
| **snout** | macOS | free | open, MIT | a treemap |
| [DaisyDisk](https://daisydiskapp.com/) | macOS | paid | closed | a sunburst map |
| [GrandPerspective](https://sourceforge.net/projects/grandperspectiv/) | macOS | free | open | a treemap |
| [OmniDiskSweeper](https://www.omnigroup.com/omnidisksweeper/) | macOS | free | closed | a list, biggest first |
| [ncdu](https://dev.yorhel.nl/ncdu) | macOS, Linux and others, in a terminal | free | open | a list, in text |
| [SpaceSniffer](https://www.uderzo.it/main_products/space_sniffer/), [WinDirStat](https://windirstat.net/), [WizTree](https://antibody-software.com/wiztree/) | Windows | free | some of it open | a treemap |
| *About This Mac → Storage* | macOS | built in | — | categories, with little detail |

## Install

Needs macOS 12 or later.

**Download:** grab `snout-macos-arm64.zip` (Apple Silicon) or
`snout-macos-x86_64.zip` (Intel) from the
[latest release](https://github.com/sanbuphy/snout/releases), unzip it, and put
`snout.app` in `/Applications`. It is not notarized, so macOS holds it back
the first time: right-click the app and choose **Open** once (or run
`xattr -cr /Applications/snout.app`). Every release is built by the
[Release workflow](https://github.com/sanbuphy/snout/actions/workflows/release.yml)
from its own tag, and comes with `SHA256SUMS`.

**Check it, update it:** two commands say that a download is the project's
own — [Releases and updates](https://sanbuphy.github.io/snout/reference/releases) has them. To update,
put the new `snout.app` in place of the old one: there is nothing to carry
over.

**Build it yourself** — needs Xcode or the Command Line Tools, and
[Rust](https://rustup.rs) 1.95 or later:

```sh
git clone https://github.com/sanbuphy/snout
cd snout
cargo build --release
open target/release/snout            # a single file, no dependencies
scripts/make-app.sh                  # or wrap it as target/dist/snout.app
```

Tested on macOS 26 and 27 with Apple Silicon. The Intel build is built and
tested on an Intel macOS runner by the release workflow; it has not been
confirmed on an Intel Mac itself yet — reports are welcome.
[Compatibility](https://sanbuphy.github.io/snout/reference/compatibility) says what has been checked
where.

## Features

The animations and the stills below are recordings of the real interface on
the demo disk — a whole Mac's worth of files and folders that snout makes up
in memory (`snout --demo`). Every name in it is invented, so a picture can
show none of yours.

### Zoom, don't navigate

![Clicking into a folder twice, then pressing ⌘↑ twice to come back out](docs/gif/zoom.gif)

Click a folder to zoom into it — or hover it and press `⌘↓`; `Esc` or `⌘↑`
to zoom out; `⌘[` / `⌘]` to go back and forward. The old map animates into the
new one, so you never lose your bearings.

### Search as you type

![Searching for vmdk: the matches listed largest first, outlined on the map, Enter jumping to the top one](docs/gif/search.gif)

`⌘F`, case-insensitive, ranked by size. Every match on screen gets an amber
outline; `Enter` jumps to the largest one, and `Esc` clears the search.

### Move to the Trash, safely

![The right-click menu, the confirmation, and the map updating in place](docs/gif/trash.gif)

Right-click anything: Quick Look, Open, Reveal in Finder, Copy, Copy path,
Move to Trash….
Deleting goes through the Trash and asks first — `⌘⌫` asks the same — and the
map updates in place without a rescan. Opening a file asks first too.

### A contents browser

![A cache folder of 2,294 items as a sortable list](docs/gif/list.gif)

A sortable list of any folder, for when a tree of ten thousand cache files
is easier to read as rows.

### File types

![Clicking Video in the legend highlights every video file](docs/gif/types.gif)

A legend under the map; click *Video* to highlight every video file, click
again to clear.

### Themes

Seven sets of colours for the map and the accent, under **Theme** in the `…`
menu. A click picks one — the map changes behind the menu, which stays open
to try another — and none of them is ever saved. **System** is what snout has
always worn: your accent colour, and a colour for every kind of file.
**Pastel** and **Vivid** keep those hues, softer or at full strength. **Ocean**,
**Autumn**, **Berry** and **Graphite** each bring colours — and an accent — of
their own.

<p>
<img src="docs/screenshots/dark-ocean.png" alt="The demo disk in the Ocean theme" width="49%">
<img src="docs/screenshots/dark-autumn.png" alt="The demo disk in the Autumn theme" width="49%">
<img src="docs/screenshots/dark-berry.png" alt="The demo disk in the Berry theme" width="49%">
<img src="docs/screenshots/dark-graphite.png" alt="The demo disk in the Graphite theme" width="49%">
</p>

<p align="center"><sub>Ocean · Autumn · Berry · Graphite — and each comes in the light appearance too.</sub></p>

### …and more

- **A treemap that reads well** — squarified layout, folder headers, names
  only where they fit, and tiny siblings merged into one dotted block instead
  of noise. Hover such a block for a roster of what is inside.
- **Several places at once** — scan your home folder, `/Applications` and a
  USB disk side by side. Each shows how full its volume is.
- **Free space is part of the picture** — on a whole-disk scan the unused
  space sits next to the files, hatched, to scale.
- **Largest files** — the 50 biggest files of everything scanned, one click
  to locate them on the map.
- **View options** in the toolbar's `…` menu — files, free space, the
  appearance, the theme, and how small an item must be to be merged into a
  dotted block. They apply at once and are never saved.
- **At home on macOS** — the system font, SF Symbols, the accent colour from
  System Settings; dark and light, following the system.
- **Names in any script** — Chinese, Japanese and Korean file names load
  their system fonts on demand.
- **Headless mode** for scripts and SSH: `snout --headless ~/Library`.

<p>
<img src="docs/screenshots/light-overview.png" alt="A whole disk as a treemap, light mode" width="49%">
<img src="docs/screenshots/dark-options.png" alt="The view options menu" width="49%">
</p>

<p>
<img src="docs/screenshots/light-menu.png" alt="The right-click menu, light mode" width="49%">
<img src="docs/screenshots/dark-trash.png" alt="Asking before moving a file to the Trash" width="49%">
</p>

On the demo disk, *Quick Look*, *Open*, *Reveal in Finder* and *Copy* are
greyed out: there is no such file to look at, to open, to show or to copy.

## Keyboard and mouse

| Do this | With |
|---|---|
| Zoom into a folder | click it, or press `Enter` or `⌘↓` with the pointer or the keyboard on it |
| Without a mouse | `Tab` brings the keyboard to the map; `←` `→` `↑` `↓` walk it from cell to cell, and every key acts on the ringed cell. `Tab` again reaches every button and row of the sidebar, the toolbar and the legend, ringed, and `Enter` presses it. The status bar names the keyboard's cell; the right-click menu opens with `⌃⏎` |
| Answer a dialog | `Enter` or `Space` chooses the button the keyboard is on; `Tab`, `←`, `→` move; `Esc` cancels. In the Trash dialog the keyboard starts on **Cancel** |
| Zoom out | `Esc`, `Backspace`, `⌘↑` |
| Back / forward | `⌘[`, `⌘]`, `⌥←`, `⌥→`, or the toolbar buttons. `⌘[` and `⌘]` also work while you type in the search field |
| Search | `⌘F`, then type; `Enter` goes to the largest match; `Esc` clears it |
| Quick Look | press `Space` with the pointer or the keyboard on a file or folder |
| Copy | press `⌘C` with the pointer or the keyboard on it; `⌥⌘C` copies its path |
| Show / hide the sidebar | `⌃⌘S`, the Finder's shortcut for it |
| Menu bar | **snout** · **File** · **Edit** · **View** · **Window** · **Help** — the view options are in View too |
| Open a file | double-click, or `Enter` with the pointer or the keyboard on it — it asks first |
| Actions | right-click, or `⌃⏎` with the pointer or the keyboard on it: Quick Look, Open, Reveal in Finder, Copy, Copy path, Move to Trash… |
| List what a folder holds | `⌘2` with the pointer or the keyboard on it; then `↓` `↑` walk its rows, `Enter` goes in, `Tab` reaches sorting and *Back* |
| Show it in the Finder | `⇧⌘R` with the pointer or the keyboard on it |
| Move to the Trash | right-click → Move to Trash…, or `⌘⌫` with the pointer or the keyboard on it — it asks first |
| Rescan | `⌘R` |
| Stop the scan | **Stop** in the status bar, or File → Stop Scan |
| Rescan or remove one location | hover its row in the sidebar and click ↻ or ✕ |
| Scan something | drop a folder anywhere on the window, or pick it in the sidebar |
| See what a dotted block holds | hover it |

## How accurate is it

Sizes are **allocated blocks** (`blocks × 512`), not logical sizes — the
number `du` prints, and the number that matters when a disk is full. The
Release workflow compares the totals with `du -l` before it publishes
anything (`scripts/accuracy.sh`). The time each one took, in one such
comparison:

| Tree | Files + folders | `du -l` | snout | snout with `SNOUT_WALKER=jwalk` |
|---|---:|---:|---:|---:|
| `/Applications` (with Xcode) | 960,810 | 17.75 s | **1.89 s** | 6.99 s |
| a test tree, 366 GiB of APFS clones | 481,471 | 11.34 s | **1.16 s** | 3.66 s |
| `/System/Library` | 475,429 | 8.20 s | **1.40 s** | 3.59 s |

Each total matched `du -l` to the byte, with both scanners. Measured with
0.2.0 on an Apple M4 with macOS 27, warm caches; a cold cache or a hard disk
will be slower.

A few things work the way `du` works, on purpose:

- **Hard links** are counted once per path, like `du -l`: a file linked from
  three places shows up in all three, each at full size.
- **APFS clones and snapshots** each report their full size, because that is
  what the file system reports for them. Two clones of a 1 GB file show as
  2 GB; deleting one frees nothing.
- **Firmlinks** are followed once: on a whole-disk scan, `/Users` and
  `/System/Volumes/Data/Users` are the same files and are counted once.
- **Symlinks** are never followed and count as nothing, as in `du`.
- Folders macOS keeps to itself (`~/Library/Mail`, Time Machine backups,
  other users' homes) are only readable with **Full Disk Access**. Grant it to
  your terminal (or to snout.app) in *System Settings → Privacy & Security*.
  Unreadable folders are counted and shown in the status line.

## How fast

The tree is read by a small pool of threads while the interface thread draws
whatever has arrived so far, a few milliseconds' worth per frame; nothing
waits for the scan to finish. `snout --bench PATH` measures it — off screen
with `--headless`, otherwise in a real window that opens, scans, zooms and
closes by itself. Apple M4 with ten cores, dark appearance, in a window on
screen, three scans of each tree:

| A frame, while the scan fills the map | Test tree, 481,471 entries | `/System/Library`, 475,187 entries |
|---|---:|---:|
| Average | **2.2 ms** | **2.3 ms** |
| 95th percentile | **3.8 ms** | **4.1 ms** |
| The worst frame | **7.2 ms** | **8.4 ms** |
| Frames over one refresh of a 120 Hz display | 0 of 562 | 1 of 642 |

A frame here is the app's own work in it — applying the batches the scan
sent, and drawing — out of the 8.3 ms a 120 Hz display allows.

The six frames in which the map first appears are the exception: up to
17 ms on the test tree and 25 on `/System/Library`, as the cells are laid
out from nothing, with one or two frames over a refresh in each of the six
scans. The window itself is on screen 0.11–0.14 s after launch, complete.
Once the tree is in, a frame costs about half a millisecond at rest, 0.6
with the pointer moving over the map and 0.7 ms in a zoom animation, and
nothing is repainted while nothing changes.

Off screen — where a process gets none of the priority macOS gives a window
on screen, and where versions can be compared like with like — a frame during
the scan went from 9.0 ms on average (22.9 at the 95th percentile, 93 at
worst) on 0.1.1 to 4.9 (13, 24–49), and reads 6.3 (18, 25–49) since the
interface moved to egui 0.38: its text is shaped and drawn by a newer
engine, and fewer frames fit in the scan, each applying more of the tree. In
a window it is the 2.2 ms above. Reading the tree is as fast as ever:
1.2–1.6 s for the test tree, 3.3 s for the 961,000 entries of
`/Applications`. And the tree takes less memory
than it did: the 165,000 folders among `/System/Library`'s 475,000 entries
are held in 84 MiB, where they took 103.

## Privacy

snout **never** writes a log, a history, a recent-files list or a settings
file, and never opens a network connection. Close the window and it is gone.
The only traces are the ones you ask for: a file you moved to the Trash, a
file you chose to open.

To look the part it reads the system's own font files and asks macOS for its
colours and symbols; besides the folders you scan, it opens nothing else by
itself.

The demo disk (`--demo`) is made up in memory: nothing is read from disk for
it, and nothing done to it — *Move to Trash* included — touches a file.

Moving a file to the Trash calls the system's own API. snout does not script
the Finder, so macOS never asks you to let it control Finder, and the file's
path is not handed to another process.

`SNOUT_DEBUG=1` turns on a diagnostic trace on stderr while it runs. It is
off by default; when on, it prints the paths you scan, so read it before you
paste it anywhere.

What snout can and cannot do to a Mac, what it asks macOS for, and where to
report a weakness: [Security](https://sanbuphy.github.io/snout/reference/security). The policy is in
[SECURITY.md](SECURITY.md).

## Headless

```console
$ snout --headless DemoDisk
Scanning DemoDisk ...
  410,277 files, 71,194 folders, 365.6 GiB (392,522,465,280 bytes) on disk
  0 unreadable, 0 duplicate mounts skipped, 0 dropped
  finished in 1.22s  (396,272 entries/s)
  breakdown:
  ████████████████████████  288.7 GiB   79.0%  Users/
  ███   31.9 GiB    8.7%  Applications/
  ██   15.4 GiB    4.2%  System/
  █   11.7 GiB    3.2%  Library/
  █   10.0 GiB    2.7%  opt/
  █    3.9 GiB    1.1%  private/
```

`DemoDisk` here is a *test tree*: real files, made by `scripts/demo_tree.py`
out of APFS clones for the self-test and the bench. It is not the disk that
`--demo` makes up in memory. Any folder goes.

Every option, the exit status and the environment variables:
[The command line](https://sanbuphy.github.io/snout/reference/cli).

## Try it on a demo disk

Don't want to point it at your own files yet? Open snout on a disk that is
made up in memory: a well-used Mac's worth of files and folders — Xcode,
caches, a photo library, virtual machines, a few Chinese and Japanese folder
names — with every name invented and nothing read from disk.

```sh
./target/release/snout --demo
```

Everything works on it as on a real disk, with one difference: nothing
leaves it. *Move to Trash* takes the file out of the map and moves nothing on
your Mac; *Quick Look*, *Open*, *Reveal in Finder* and *Copy* are greyed out,
for there is no such file. The window shows that disk and nothing else —
drop a folder on it and it says so.

## Questions

- **macOS says it cannot open snout, or that it is damaged.** The app is not
  notarized, so macOS holds it back once: right-click, **Open**. A "damaged"
  one was unpacked by something other than Archive Utility.
  [When something goes wrong](https://sanbuphy.github.io/snout/reference/troubleshooting)
  says what to do.
- **A folder is empty, or the total is short.** macOS keeps a few folders to
  itself; they need **Full Disk Access** —
  [Scanning](https://sanbuphy.github.io/snout/guide/scanning).
- **Why is a number different from the Finder's?** The Finder shows logical
  sizes; snout shows the blocks a file occupies —
  [How sizes are counted](https://sanbuphy.github.io/snout/reference/sizes).
- **Where are the settings?** There are none, on purpose: nothing is left
  behind.
- **Intel Macs?** There is a build. It has not been confirmed on an Intel Mac
  itself yet — reports are welcome.
- **How do I remove it?** Put `snout.app` in the Trash. That is all of it.
- **Without a mouse, or with VoiceOver?** The map can be walked from the
  keyboard — `Tab`, the arrow keys — and `Tab` goes on through every button and
  row of the sidebar, the toolbar and the legend, each ringed, pressed with
  `Enter` or `Space`; the right-click menu opens with `⌃⏎`, and a file can be
  found, looked at, opened, listed, shown in the Finder and moved to the Trash
  without a pointer, and the Contents window is walked from the keyboard too.
  The window is an image snout draws, and every control in it is
  named for VoiceOver — the map as a list of the fifty largest cells, the
  status line read aloud — though nobody using VoiceOver has tried it yet.
  [Accessibility](https://sanbuphy.github.io/snout/reference/accessibility) says exactly
  what there is, and tracks the rest.

More in [Questions and answers](https://sanbuphy.github.io/snout/reference/faq);
for anything else, ask in [Discussions](https://github.com/sanbuphy/snout/discussions).

## Documentation

Everything about snout is written down at
[**sanbuphy.github.io/snout**](https://sanbuphy.github.io/snout/), in English
and in Chinese:

- **Guide** — every feature, with the animations: the map, zooming, search,
  the contents browser, file types, freeing space, the demo disk
- **Reference** — the command line, every shortcut, every menu, how sizes
  are counted, every file type, how fast it is, every number it is built
  with, what it touches for privacy and what it can and cannot do for
  security, what it runs on, releases and updates, questions and answers, and
  what to do when something goes wrong
- **Contributing** — the rules of the project, the architecture, the
  conventions, the tests, *Making snout faster*, how the project is
  governed, and what a port to **Windows or Linux** takes

## Develop

```sh
cargo test --release             # unit tests
python3 scripts/selftest.py      # drives the real interface: 100+ checks + screenshots
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
./target/release/snout --bench DemoDisk   # what a frame costs; --headless to measure off screen
python3 scripts/make-pictures.py    # this page's animations and stills, on the demo disk (Pillow)
cd docs && npm ci && npm run docs:dev    # the documentation site, at http://localhost:5173/snout/
```

`scripts/selftest.py` builds a small demo disk in your temp folder and runs
the app in dark and light mode, each twice: **off screen**, where the
interface is driven by real clicks, right-clicks, double-clicks and
keystrokes through the GUI library's own input pipeline — no window, no
screen-recording permission, and the pass CI runs on every change; and **in a
window**, for a screenshot of every step in `target/selftest/`. Both go
through scanning, zooming, searching, the context menu, both confirmation
dialogs, a real move-to-Trash, the contents browser, a rescan and the
removal of a location. In a window it ends by closing the window as its red
button does, and the run fails if the program is still going five seconds
later: closing the window is what makes snout leave nothing behind. Every pass
moves two files of the tree it built to your Trash and puts them back right
after, so nothing is left behind. The off-screen pass alone: `snout --selftest --headless
DemoDisk`.

`scripts/make-pictures.py` makes the animations and the stills of this page,
all on the demo disk. `snout --showcase zoom --demo` replays one feature in a
window of snout's own — with a pointer, click rings and key caps that it
draws itself; nothing is sent to the system — and the script records that
window, and nothing else on screen, into `docs/gif/` and `docs/screenshots/`.

### How the scan works

On macOS, snout reads whole directories at a time with `getattrlistbulk`:
one system call returns the name, type and allocated size of every entry,
where `stat` would need one call per file. A small pool of worker threads —
one per core — walks the tree, and the results are applied in whatever order
they arrive, a bounded amount per frame, so the map fills in as they do
without holding up the interface. The jwalk engine (`SNOUT_WALKER=jwalk`)
is the portable fallback. [CONTRIBUTING.md](CONTRIBUTING.md) explains the
project's rules.

### Environment variables

| Variable | Effect |
|---|---|
| `SNOUT_DEBUG=1` | diagnostic trace on stderr (off by default) |
| `SNOUT_WALKER=jwalk` | use the portable scanner instead of `getattrlistbulk` |
| `SNOUT_WORKERS=N` | scanner threads (default: one per core, between 4 and 16) |
| `SNOUT_BULKBUF=N` | bytes per directory read (default 64 KiB) |

## Project layout

```
src/
  main.rs       the command line: the window, the report on the terminal, the measurement, the help
  scan.rs       the scanner: worker pool, out-of-order batches, the tree
  bulk/         vendored getattrlistbulk bindings (see THIRD_PARTY_NOTICES.md)
  treemap.rs    squarified treemap
  platform.rs   what the system knows: accent colour, appearance, SF Symbols, the window's toolbar strip
  fonts.rs      the system font, drawn at the weights the interface uses, its digits made one width
  app/
    mod.rs      App: the state, the frame loop, every action of the window
    canvas.rs   the map: drawing, hover, zoom animation
    layout.rs   cells for one frame, tiny-item merging
    toolbar.rs  toolbar, breadcrumb, search, view options
    sidebar.rs  scan controls, locations, largest files, type legend
    dialogs.rs  context menu, confirmation dialogs, contents browser
    selftest.rs drives the interface for --selftest (real input, off screen)
    showcase.rs plays a feature in a window, for the README's pictures (--showcase)
    bench.rs    measures what a frame costs (--bench)
  demo.rs       the demo disk: a Mac's worth of files and folders made up in memory (--demo)
  kind.rs       file-type table
  theme.rs      colours, the themes, fonts, text styles
  gfx.rs        icons, buttons, text fitting
  a11y.rs       what macOS is given of the interface for VoiceOver
  menu.rs       the menu bar: what each menu holds, and the state of its items
  icon.rs       the app mark, rendered in software
  fmtutil.rs    byte sizes and counts, as the window and the terminal both print them
  util.rs       the diagnostic switch, and the scanner's two knobs from the environment
scripts/
  demo_tree.py       build a demo disk out of real files, for the tests and the bench
  selftest.py        run the GUI self-test and keep the screenshots
  ci-selftest.sh     the self-test off screen, as CI and a release run it
  make-app.sh        build and wrap snout.app
  make-zip.sh        fold it into the release archive, and check what unzip gets out of it
  make-pictures.py   the README's animations and stills, on the demo disk
  make-social-preview.py   the picture GitHub shows beside a link to the repository
  release-gate.sh    the tag, Cargo.toml and the changelog have to say one version
  release-notes.py   a release's notes, from the changelog
  accuracy.sh        the byte total of a scan is du -l's, with either walker
assets/
  social-preview.png  that picture, made on the demo disk
docs/
  .vitepress/        the documentation site, docs/: its menus, its look
  zh-CN/             the same pages in Chinese
  gif/ screenshots/  the animations and the stills, all made on the demo disk
```

What each part does, and how a scan becomes a map:
[Architecture](https://sanbuphy.github.io/snout/contributing/architecture).

## Contributing

Bug reports and pull requests are welcome — read
[CONTRIBUTING.md](CONTRIBUTING.md) and the
[contributing guides](https://sanbuphy.github.io/snout/contributing/). When you
attach a screenshot, check that it shows none of your own paths. Please follow
the [code of conduct](CODE_OF_CONDUCT.md).

A security problem is not a public issue: [SECURITY.md](SECURITY.md) says
where it goes. Where to ask for help: [SUPPORT.md](SUPPORT.md). How the
project is run: [GOVERNANCE.md](GOVERNANCE.md).

## License

[MIT](LICENSE). Third-party components and their licenses are listed in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Both are in `snout.app` as
well, under `Contents/Resources/Licences`.

The idea goes back to [SpaceSniffer](https://www.uderzo.it/main_products/space_sniffer/)
and [WinDirStat](https://windirstat.net/); snout shares no code with either.
Built with [egui](https://github.com/emilk/egui),
[wgpu](https://github.com/gfx-rs/wgpu),
[objc2](https://github.com/madsmtm/objc2),
[getattrlistbulk](https://github.com/quivent/getattrlistbulk-rs) and — where
the system font cannot be read — the
[Inter](https://rsms.me/inter/) typeface.
