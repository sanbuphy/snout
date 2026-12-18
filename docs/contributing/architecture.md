---
description: How snout is put together — what it stands on, what each module does, how a scan becomes a map, and what runs on which thread.
---

# Architecture

One crate of about 33,000 lines of Rust, with no server, no plug-in system
and no configuration file. This page says what snout stands on, what each
part does, and how a scan becomes a map. [Development setup](./setup) has the
commands.

## What it stands on

| Crate | For |
|---|---|
| `eframe` 0.38 | the window and the frame loop. `egui` draws the interface, `winit` brings it the events of the window, and `wgpu` puts the result on the graphics processor — Metal, on a Mac |
| AccessKit | through egui: what macOS is told of the interface, for VoiceOver |
| `egui_system_font_provider` | finds, among the system's fonts, a glyph for any character a name is written in |
| `objc2` with AppKit and Foundation | what only the system can do: the menu bar, the accent colour, SF Symbols, the pasteboard, opening a file, the Trash. Compiled on macOS only |
| `objc2-quick-look-ui` | the Quick Look panel |
| `jwalk` | the portable scanner — the only engine off macOS, and the cross-check for the fast one |
| `mimalloc` | the global allocator. The scanner allocates for every entry it reads, and a faster allocator shows in the speed of a scan |
| `rustc-hash`, `aho-corasick`, `rayon` | the fast hash maps of the scanner and of the file-type table; the matcher behind the search; the parallel iterators |
| `fs2`, `rfd`, `trash` | the space left on a volume; the folder picker; the Trash, on every system that crate knows |
| `read-fonts` | the widths in the system font, for the copy in which every digit is as wide as the widest |
| `png`, `bitflags`, `libc` | the PNG of the icon; flags in the vendored bindings; the calls of the system |

The crates that need a reason have it beside them in `Cargo.toml`. The
vendor notices are in `THIRD_PARTY_NOTICES.md`.

## The modules

```text
main.rs          the command line: the arguments, the help, the exit code
app/mod.rs       App: the state, the frame loop, and every action of the window
app/layout.rs    the children of the folder in view, as cells for one frame
app/canvas.rs    the map: painting, the pointer, the keyboard, the zoom
app/toolbar.rs   the title strip: the sidebar's switch, the history, the path, the search, the … menu
app/sidebar.rs   the source list: the scan controls, the favourites, the locations, the largest files, the legend
app/dialogs.rs   the overlays: the two confirmations, the right-click menu, the Contents window
app/selftest.rs  drives the interface by itself, with real input (--selftest)
app/showcase.rs  plays a scene in a window, for the README's pictures (--showcase)
app/bench.rs     measures what a frame costs (--bench)
scan.rs          the scanner: two engines, the worker pool, the batches — and the tree
bulk/            the bindings of getattrlistbulk, vendored
treemap.rs       the squarified treemap
demo.rs          the demo disk, made up in memory (--demo)
kind.rs          the file-type table
theme.rs         the colours, the two appearances, the seven themes, the measures, the text styles
platform.rs      what the system knows: the accent colour, its settings, SF Symbols, the pasteboard, Quick Look
fonts.rs         the system font, at the weights the interface uses
gfx.rs           the controls of macOS, drawn by hand on egui's painter — and the icons
icon.rs          the app mark, rendered in software
a11y.rs          what macOS is told of the interface, for VoiceOver
menu.rs          the menu bar
fmtutil.rs       byte sizes and counts, as the interface and the terminal both print them
util.rs          the diagnostic switch, the two tuning knobs of the scanner, text trimming
```

## From a scan to a map

1. **Scan.** `scan.rs` starts one scanner for each location. The fast engine
   reads a folder a page at a time with `getattrlistbulk` — the name, the type
   and the size on disk of every entry in one call — with a pool of walkers;
   firmlinks and bind mounts are recognised by their identity on the volume
   and counted once. What is read goes to the interface through a channel,
   in batches, in whatever order it finishes in.
2. **The tree.** The batches are worked into an arena of nodes: each file,
   folder and location is one node of 64 bytes, in chunks of 65,536. A frame
   spends at most 3 milliseconds on this; whatever is left waits for the next
   frame, so the window keeps its pace however fast the scanner runs.
3. **Layout.** `app/layout.rs` takes the children of the folder in view and
   lays them out: one squarified treemap to a nesting level, from the largest
   down, with the long tail of tiny items merged into one block.
4. **Drawing.** `app/canvas.rs` paints the folder frames first, the names
   second, and the hover and keyboard rings last. When the view changes, the
   previous layout is kept and moved into the new one: the zoom.
5. **Input.** The pointer and the keyboard act on a cell through the methods
   of `App` — the same ones the menu bar's items call, so an item does what
   its key does.

`scan::run_headless` is the same scanner without the window: it reads the
batches itself and prints the report.

## Threads

| Thread | Does |
|---|---|
| the main thread | everything of the interface: one frame after another, and the work of the scanner's batches |
| the scanner's workers | one pool for each location; 4 to 16 threads by default. They never touch the interface: they send |
| two more at start-up | load the system font and ask for the accent colour while the window is being created. The window waits 800 milliseconds for them, and opens without whichever has not come |
| a thread that dies | is not lost: its panic is kept, the status bar counts it, and the window goes on. [Diagnostics](../reference/diagnostics#internal-errors) |

## One interface, four drivers

Nothing in the interface knows whether a person or a check is at it. The
same frame loop runs under:

- **the window** — `snout`, `snout PATH`, `snout --demo`;
- **the self-test** — `app/selftest.rs`, which feeds real input events into
  the same pipeline off screen, and reads the state after each of them;
- **the showcase** — `app/showcase.rs`, which plays a scene for a recording,
  with a pointer snout draws itself;
- **the bench** — `app/bench.rs`, which scans a tree and measures frame
  times without a screen.

[Tests and checks](./testing) has the self-test and the measurement;
[the demo disk and the pictures](./pictures) the showcase.

## The rules, as code

Some of the [rules of the project](./setup#rules-of-the-project) are kept by
a line in the code rather than by good will:

- **Sizes match `du -l`.** The size of a node is its allocated blocks, set in
  one place when the node is made; hard links count per path; a symbolic
  link is not followed. `scripts/accuracy.sh` compares the total with
  `du -l`, with either engine, and the Release workflow runs it before
  publishing.
- **Nothing is written.** Outside its tests, the crate creates a file in one
  place only — `icon::write_png`, for `--write-icon` — moves one to the
  Trash only behind the confirmation of its dialog, and, in the self-test
  only, puts back what the self-test moved there. eframe is started without
  its persistence, and the state of the window is not saved.
- **No network.** Nothing in the dependency tree opens a connection; the
  only addresses in the crate, outside comments, are the three of the
  **Help** menu, handed to the default browser.
- **A control drawn by hand is named.** `a11y.rs` is called where each one
  is drawn, and the self-test reads the tree off screen on every frame.

## The numbers

Every limit and every timer is a named constant where it is used, with a
comment saying what it is for, and a line in [Limits](../reference/limits).
When one of them moves, the page moves with it.
