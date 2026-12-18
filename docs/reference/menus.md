---
description: Every menu of snout's menu bar — what each item does, which key it carries, and when it can be chosen.
---

# Menus

The menu bar is macOS's own: **snout**, **File**, **Edit**, **View**, **Window**
and **Help**. Nothing in it is a second copy of what the window shows. The
ticks, the greyed-out items and the one title that changes are put right from
the app's state each time that state changes — so an item does what the window
does, through the same code.

## snout

| Item | Key | What it does |
|---|---|---|
| About snout | | the About panel, with the name, the version and the licence |
| Services | | the Services of other apps, as in every app |
| Hide snout | `⌘H` | hides the window. The app keeps running, and a scan goes on |
| Hide Others | `⌥⌘H` | hides every other app |
| Show All | | brings the other apps back |
| Quit snout | `⌘Q` | quits. A scan that is running stops with it, and nothing is left half-done: nothing is ever written |

Hide, Hide Others, Show All and Quit are macOS's own items.

## File

| Item | Key | What it does | When it can be chosen |
|---|---|---|---|
| Rescan | `⌘R` | reads the location on screen again — the one the map shows, or the first one in the sidebar when the map is empty | once a location is open, even while it is still being scanned — and while no text field has the keyboard |
| Stop Scan | | stops every scan that is running: the same as **Stop** in the status bar. What has been read stays on the map, and **Rescan** reads the rest | only while a scan runs, and while no text field has the keyboard |
| Close Window | `⌘W` | closes the window. Nothing stays behind | always |

## Edit

| Item | Key |
|---|---|
| Undo | `⌘Z` |
| Redo | `⇧⌘Z` |
| Cut | `⌘X` |
| Copy | `⌘C` |
| Paste | `⌘V` |
| Select All | `⌘A` |

They are alive only while a text field has the keyboard — the path field, the
search field, or the filter of the Contents window — and they work on that
field. At every other time they are greyed out and carry no key at all: macOS
gives the menu bar a key before the window sees it, even for an item that is
greyed out, and a greyed-out *Copy* would have taken `⌘C` from the map for
good. As it is, `⌘C` on the map copies the file under the pointer.

## View

The [view options](../guide/options) — the same ones as the toolbar's `…`
menu, in the same order. One of each group is ticked.

| Item | Key | What it does |
|---|---|---|
| Show Files | | ticked while files are drawn on the map, as they are to start with |
| Show Free Space | | ticked while the unused space of the volume is drawn, as it is to start with |
| Show Sidebar | `⌃⌘S` | hides the sidebar, or shows it again |
| Appearance ▸ | | **System**, **Light** or **Dark** |
| Theme ▸ | | **System**, **Pastel**, **Vivid**, **Ocean**, **Autumn**, **Berry** or **Graphite** |
| Merge Items Smaller Than ▸ | | **Off**, **4 px**, **8 px** (to start with), **16 px** or **32 px** |
| Enter Full Screen | `⌃⌘F` | in full screen the item reads **Exit Full Screen** |

None of it is saved. A new snout starts with the defaults.

## Window

| Item | Key | What it does |
|---|---|---|
| Minimize | `⌘M` | puts the window in the Dock, as in every app |
| Zoom | | the window grows to its largest, or back to the size it had |

## Help

| Item | What it does |
|---|---|
| snout Documentation | opens these pages |
| Ask a Question | opens the project's Discussions |
| Report a Problem… | opens the issue chooser, with a form for a bug and one for an idea |

These three are the only items that open a web page, and it is the default
browser that opens it: snout makes no connection of its own.
