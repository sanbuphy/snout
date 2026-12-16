# Scanning

## Four ways to start

- **Drop a folder anywhere on the window.** It highlights; let go, and the
  folder is scanned.
- **The path field in the sidebar.** Type or paste a path and press `Enter`, or
  click **Scan**. The `…` button opens a folder picker.
- **Favorites in the sidebar.** Home, Downloads, Documents, Applications,
  Entire Disk.
- **The welcome screen**, while nothing is scanned: **Scan Home Folder**,
  **Scan Entire Disk**, **Choose Folder…**.

Only folders: a file dropped on the window is refused.

## Several places at once

Scan your home folder, `/Applications` and a USB disk, one after the other.
Each becomes a **location** in the sidebar, each shows how full its volume is,
and the map shows the one you pick. **Overview**, at the start of the path,
shows them all side by side.

If one folder can be reached by two paths — `/Users` and
`/System/Volumes/Data/Users` are the same files — snout scans it once.

## While it reads

A small pool of threads reads the tree while the interface draws whatever has
arrived so far. The map fills in as the disk is read: the map *is* the progress
bar. On a whole-disk scan the status line also estimates how far along it is,
as a share of the used space.

## Rescan, or take a location out

Hover a location's row in the sidebar: **↻** reads it again, **✕** takes it out
of the window. `⌘R` rescans the location on screen. A rescan replaces the old
tree; a location taken out is forgotten. Nothing is written either way.

## Folders snout cannot read

macOS keeps a few folders to itself: `~/Library/Mail`, Time Machine backups,
other users' homes. They are readable only with **Full Disk Access**. Without
it, snout counts the folders it could not read and says how many in the status
line — and the map is smaller than the disk by their size.

To read them, let snout have Full Disk Access — *System Settings → Privacy &
Security → Full Disk Access* — then rescan (`⌘R`). If you run the binary from a
terminal, it is the terminal that needs it.

snout does not ask for that permission by itself, and works without it: only
those protected folders are left out.
