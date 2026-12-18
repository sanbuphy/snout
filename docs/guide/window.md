---
description: 'A tour of the window: the toolbar, the sidebar, the map, the status line and the menu bar — what is where.'
---

# The window

![A whole disk as a treemap, light mode](../screenshots/light-overview.png)

*The whole window, on snout's demo disk — every name in it is invented.*

The window is built the way macOS builds its own: a unified toolbar with the
folder path in the middle, a source-list sidebar, a menu bar, the system font and
symbols,
and — in its *System* theme — the accent colour you picked in System Settings.
Dark or light, it follows the system.

## Toolbar

- **Back, forward, up** — where you have been, and the folder above the one on
  screen.
- **The path** — the folder on screen, as segments. Click one to go to it. With
  several locations scanned, the path starts with **Overview**, which shows them
  all side by side. When the middle of a long path does not fit, it folds into
  `…`.
- **Search** — type to find by name. [Search](./search) has the details.
- **More options** (`…`) — [view options, appearance and themes](./options).

The empty stretch of the toolbar drags the window. A double-click on it zooms
the window, as in other Mac apps.

## Sidebar

- **The path field** — type or paste a path and press `Enter`, or click
  **Scan**; the `…` button chooses a folder.
- **Favorites** — Home, Downloads, Documents, Applications, Entire Disk. Click
  one to scan it.
- **Locations** — every place scanned so far: its name, its size, how many
  files, and how the scan went (*Done in 1.0 s*). Click a row to show that
  place. Hover one for two more: **↻** rescan, **✕** take it out of the window.
  A strip under the row says how full the location's volume is.
- **Largest Files** — the 50 biggest files of everything scanned, each with its
  path. Click one to find it on the map.
- **File types** — the legend: every kind of file by its colour and its total.
  Click one to highlight its files on the map.

At the very bottom: *No logs · no history · nothing is written to disk.*

## The menu bar

As in every Mac app: **snout**, **File**, **Edit**, **View**, **Window** and
**Help**.

- **snout** — *About snout*, with the version and the licence; Hide; Quit.
- **File** — **Rescan** (`⌘R`), **Stop Scan** (while a scan runs) and
  **Close Window** (`⌘W`).
- **Edit** — Undo, Redo, Cut, Copy, Paste and Select All. They are alive only
  while the cursor is in a text field, and they work on that field.
- **View** — the [view options](./options), the same ones as the toolbar's
  `…` menu: files, free space, the sidebar (`⌃⌘S`), the appearance, the
  theme, and the width below which items are merged. And **Enter Full
  Screen** (`⌃⌘F`).
- **Window** — Minimize, Zoom.
- **Help** — these pages, where to ask a question, and where to report a
  problem.

What an item does is what the key beside it does. Every item, with its key
and when it can be chosen: [Menus](../reference/menus).

## The map

Most of the window. [Reading the map](./map) says what is in it.

## The status line

Along the bottom. While a scan runs: a spinner, what has been read so far and
how fast, **Stop** at the right — and, after two seconds without a new entry,
what the scan is waiting for. After a scan was stopped, the line says so, with
**Rescan** beside it, until the place is read again. Otherwise: how long the
scan took, how many files and folders are on screen, and — when there were
any — how many folders could not be read; while a whole disk is being read, an
estimate of how far along the scan is. On the right, the total on screen.

## Show or hide the sidebar

`⌃⌘S`, the Finder's shortcut for it, or the first button in the toolbar.
