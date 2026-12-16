# Changelog

All notable changes to snout are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versions follow
[SemVer](https://semver.org/).

## [0.1.1] — 2026-12-16

### Fixed

- **Back and forward work.** Going back pushed the view it was leaving onto
  the history once more and dropped the way forward, so Forward never had
  anything to go to and Back bounced between two folders.
- Search as you type never ran while a scan was filling the map: the short
  pause before each search was restarted on every frame that saw the new
  query, instead of once when the query changed.
- With the fast scanner, part of a folder's contents could be missing from
  the map: the list of what is inside had been cached while the scan was
  still reading that folder.
- `⌘[` and `⌘]` now go back and forward while the search field has the focus.
- Scanning a folder drew the whole disk's free space next to it, so a 13 GiB
  folder on a big disk was a thin strip beside the hatching. Free space is
  part of the picture only when the scan covers a whole disk or external
  volume; the folder's card still shows how full its volume is.

### Changed

- Moving a file to the Trash calls the system's own API instead of scripting
  the Finder: no "wants to control Finder" prompt the first time, no trash
  sound, no extra process — and it works where no one can answer a prompt.

### Added

- `snout --selftest --headless PATH` drives the interface off screen with
  real clicks, right-clicks, double-clicks and keystrokes. CI runs it on
  every change; `scripts/selftest.py` runs it before the windowed pass.
- The self-test puts back the file it moves to the Trash, so a run leaves
  nothing behind.

## [0.1.0] — 2026-12-16

First public release.

### Added
- Squarified treemap of any folder or whole disk, rendered on the GPU
  (Metal through wgpu, with an OpenGL fallback).
- Fast macOS scanner built on `getattrlistbulk`: about half a million
  entries per second, with results identical to `du -l` byte for byte.
  A portable `jwalk` engine is selectable with `SNOUT_WALKER=jwalk`.
- Progressive rendering: the map fills in while the scan runs.
- Several locations side by side, each with its volume's used/total bar.
- Search as you type (case-insensitive, ranked by size), largest-files list,
  file-type legend with click-to-highlight, contents browser.
- Click to zoom into a folder, back/forward/up history, breadcrumb, zoom
  animation.
- Right-click menu: Open, Reveal in Finder, Copy path, Move to Trash — with
  a confirmation, and the map updates in place without a rescan.
- Opening a file always asks first.
- Dark and light themes, follows the system by default. Chinese, Japanese and
  Korean file names render from the system fonts.
- Headless report mode: `snout --headless PATH`.
- Privacy by default: no logs, no history, no settings files, no network.
- `scripts/demo_tree.py` builds a disposable demo disk from APFS clones;
  `scripts/selftest.py` drives the real GUI through 21 checks and takes
  screenshots.
