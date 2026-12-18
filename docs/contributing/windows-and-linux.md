---
description: 'What a port of snout to Windows or Linux would take: what is already portable, and what stands in the way.'
---

# Windows and Linux

snout is a macOS application today: it does not build anywhere else. **A port
is the contribution this project would most like to have** — and more of the
ground is prepared for it than the last sentence suggests. This page says what
is already portable, what is in the way, and how a port could go.

## What a port would be

The same app on another system: a treemap of the disk, drawn with the GPU
(wgpu speaks Vulkan, Direct3D 12 and Metal); the same privacy rules — nothing
written, nothing sent; the same safety rules — the Trash, and a question
first; and sizes that match what that system's own `du` reports.

## Already portable

Written to be, and compiling as is:

- **The treemap, the layout, the search, the demo disk, the scanner's tree and
  batching** — pure Rust. All but ten of the 128 unit tests run anywhere.
- **The scanner's other engine.** `SNOUT_WALKER=jwalk` reads the tree with the
  `jwalk` crate on any system, at about a third of the speed. On a system that
  is not macOS it is the only engine: `spawn()` in `src/scan.rs` chooses it
  there.
- **Opening a file, and showing it in the file manager.** `open_command` and
  `reveal_path` in `src/app/mod.rs` have an arm for each of the three systems:
  `open`, `xdg-open`, `cmd /C start`; and `open -R`, `xdg-open` on the parent
  folder, `explorer /select,`. Off macOS the menu even says *Show in file
  manager*.
- **The primary modifier.** Every shortcut is written once: ⌘ on macOS, Ctrl
  elsewhere (`src/app/mod.rs`). The toolbar's tooltips change with it.
- **The Trash** goes through the `trash` crate, which knows all three systems.
- **Volume space** comes from `fs2` and the folder picker from `rfd`; both are
  cross-platform.
- **Fonts.** The Inter faces are in the binary already — for a Mac that cannot
  give up its system font, and good enough for any other system — and the
  Chinese, Japanese, Korean and Hangul fallbacks list files on Linux
  (`/usr/share/fonts/…`, Noto, Nanum) and on Windows (`msyh.ttc`, `simhei.ttf`,
  `malgun.ttf`).
- **The window icon** draws itself off macOS (`src/icon.rs`).

## In the way

Ranked by the work each one is:

1. **`src/platform.rs`, and the objc2 crates** — what the window gets from
   macOS. The accent colour, SF Symbols (the twenty-five icons of `Icon` in
   `src/gfx.rs`), the unified title strip, and the close that ends the program
   are all AppKit, and the module is compiled on macOS only. Off it, every icon
   is a filled dot today. A port needs an icon set, a colour or two (the
   system's accent where there is one, a good default where there is none — four
   of the seven themes bring an accent of their own), and a title bar that does
   not assume macOS's traffic lights
   (`theme::metrics`).
2. **The Trash call.** `move_to_trash` in `src/app/mod.rs` sets macOS's delete
   method (`trash::macos::DeleteMethod::NsFileManager`) — the crate is
   cross-platform, this call is not behind a `cfg`. The function has to choose
   per system.
3. **The self-test's round trip.** It moves a file to the Trash and puts it
   back by the file's identity (`FileId`, `take_back` in
   `src/app/selftest.rs`) — with `~/.Trash`, `MetadataExt` and `localtime_r`,
   none of which exist on Windows. Each system needs its own *find it in the
   Trash and bring it back*, or the test that proves the Trash works cannot run
   there.
4. **A fast scanner.** `getattrlistbulk` is macOS. Linux would want
   `getdents64` with `statx`; Windows the NTFS master file table, or
   `FindFirstFileExW`. Each is a project of its own — and each is what makes
   the app *fast* rather than merely there. Off Unix, `disk_size` falls back to
   the logical size, which is not what a disk fills with.
5. **Small unix assumptions.** `use std::os::unix::ffi::OsStrExt` in
   `src/scan.rs` (path hashing), unconditional today; `is_volume_root`, which
   knows `/` and `/Volumes/X` and no drive letter; the sidebar's
   `/Applications` and `/`; a usage text that says ⌘; and the sidebar's own
   shortcut, `⌃⌘S` on a Mac, which other systems spell their own way.
6. **Packaging, scripts and CI.** `scripts/make-app.sh` and `make-zip.sh` make
   a `.app` (`iconutil`, `codesign`, `lipo`, `ditto`); `scripts/accuracy.sh`
   compares with `du -l`; `scripts/demo_tree.py` clones files with APFS
   `clonefile`; the workflows that build and test run on macOS runners only
   (the one that reads the lock file, on `ubuntu-latest`). A port brings its own:
   an archive or an installer, an accuracy check against that system's tool, a
   tree builder that works there, and CI on `ubuntu-latest` and
   `windows-latest`.

## How a port could go

In this order, each step a pull request that builds and runs:

1. **Make it compile elsewhere** — the `cfg`s for items 2, 3 and 5, with the
   jwalk engine and the bundled Inter. It will be slow and plain, and it will
   run.
2. **A platform layer** for item 1: a small module per system that gives the
   window its icons, its accent colour and its title strip.
3. **CI on the two other systems** — the unit tests first, then the self-test
   without its Trash round trip, then with it.
4. **Packaging, and an accuracy check** per system.
5. **The fast scanners.** Last: the most work, and the least needed to call it
   a port.

## Before the first line

Open an issue that says which step you want to take, and on which system. It is
the practical thing to do: the steps touch the same few files, and two people
in `platform.rs` at once is one too many.

## What is not promised

A date. What gets tested is what contributors with the system in front of them
bring — and keep using.
