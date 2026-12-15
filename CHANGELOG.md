# Changelog

All notable changes to snout are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versions follow
[SemVer](https://semver.org/).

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
