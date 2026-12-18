---
description: 'The demo disk: a whole Mac''s worth of files made up in memory, to try snout without touching your own.'
---

# The demo disk

`snout --demo` opens a disk that does not exist: a well-used Mac's worth of
files and folders that snout makes up in memory — 368,033 files in 67,688
folders, 324.8 GiB of them, the same ones every time. Xcode, caches, a photo
library, virtual machines, a few Chinese and Japanese folder names. Every name
is invented, and nothing is read from disk.

![The demo disk, filling in as snout reads it](../gif/scan.gif)

## What it is for

- **To try snout** without pointing it at your own files.
- **So that no picture shows anyone's files.** Every animation and every
  screenshot in this documentation and in the README is a recording of the real
  interface on the demo disk.
- **To reproduce a problem** for a bug report without a path of yours in it.

## What is different

| | A real disk | The demo disk |
|---|---|---|
| Where it comes from | read from disk | made up in memory |
| *Move to Trash* | moves the file to the Trash | takes the file out of the map; nothing on your Mac moves |
| *Open*, *Reveal in Finder* | ask, then do | greyed out: there is no such file |
| `⌘C`, `Space` | put the file on the clipboard; show it with Quick Look | no file to copy, none to look at: `⌘C` and `Space` say so, and the menu's *Copy* and *Quick Look* are greyed out |
| Scan another folder | drop it anywhere | refused — the window shows the demo disk and nothing else |
| Favorites | your Home, Downloads… | the same names, inside the demo disk |
| Capacity | the volume's | made up: 512 GiB, 400 of them used |

Everything else is the real thing: zooming, searching, the contents browser,
file types, the view options, a rescan.

## Running it

- Installed from a release:
  `/Applications/snout.app/Contents/MacOS/snout --demo`
- Built from source: `./target/release/snout --demo`

`--demo` takes no folder, and it is not for `--headless`, `--bench` or
`--selftest`.

## For developers

The demo disk is `src/demo.rs`, with tests. `scripts/demo_tree.py` builds a
different thing — a real tree of files out of APFS clones, for the self-test
and the bench: the *test tree* of these pages.
[The demo disk and the pictures](../contributing/pictures) says which is for
what.
