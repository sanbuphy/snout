---
description: Why snout shows the blocks a file occupies, as du does, and where that number can surprise you.
---

# How sizes are counted

Sizes are **allocated blocks** (`blocks × 512`), not logical sizes — the
number `du` prints, and the number that matters when a disk is full.

The Release workflow compares the totals with `du -l` before it publishes
anything (`scripts/accuracy.sh`). The time each one took, in one such
comparison:

| Tree | Files + folders | `du -l` | snout | snout with `SNOUT_WALKER=jwalk` |
|---|---:|---:|---:|---:|
| `/Applications` (with Xcode) | 960,810 | 17.75 s | **1.89 s** | 6.99 s |
| a test tree, 366 GiB of APFS clones | 481,471 | 11.34 s | **1.16 s** | 3.66 s |
| `/System/Library` | 475,429 | 8.20 s | **1.40 s** | 3.59 s |

Each total matched `du -l` to the byte, with both scanners. Measured with 0.2.0
on an Apple M4 with macOS 27, warm caches; a cold cache or a hard disk will be
slower.

## Where the numbers can surprise you

A few things work the way `du` works, on purpose:

- **Hard links** are counted once per path, like `du -l`: a file linked from
  three places shows up in all three, each at full size.
- **APFS clones and snapshots** each report their full size, because that is
  what the file system reports for them. Two clones of a 1 GB file show as
  2 GB; deleting one frees nothing.
- **Firmlinks** are followed once: on a whole-disk scan, `/Users` and
  `/System/Volumes/Data/Users` are the same files and are counted once.
- **Symlinks** are never followed, and count as nothing — as in `du`.
- **Sparse files** count as the blocks they occupy, not as the size they claim.
- **Files evicted to the cloud** count as nothing. A file of iCloud Drive, or
  of another cloud drive, that has been taken off the Mac occupies no blocks,
  and shows as 0 bytes — the Finder shows the size it has in the cloud. snout
  does not download a file to weigh it.
- **Folders macOS keeps to itself** (`~/Library/Mail`, Time Machine backups,
  other users' homes) are readable only with **Full Disk Access**. Without it
  they are counted as unreadable, and reported in the status line.

## Space that belongs to no file

Local Time Machine snapshots keep the versions of files that were changed or
deleted since they were taken, and macOS calls space it can take back when it
needs room *purgeable*. None of it is a file you can open, so none of it is on
the map: a whole-disk scan can add up to less than the disk's used space, and
that is not a miscount. macOS gives the space back by itself when the disk
runs short. [When something goes wrong](./troubleshooting) says where to see
it.

## Why not the logical size

A disk fills with blocks, not with the bytes a file says it has. `ls -l` and
the Finder's *Get Info* show a folder's logical size, which for a sparse disk
image or a compressed file can be far from what it occupies. snout shows what
a file occupies — which, clones aside, is what you get back by deleting it.

## Check it yourself

```sh
./scripts/accuracy.sh ./target/release/snout ~/Downloads
```

`du -l` before and after each scan, with both scanners, and a verdict per tree:
`IDENTICAL`, `MISMATCH`, or `CHANGED` — a tree that was written to while it was
being measured cannot be judged, and the script says so instead of calling it a
mismatch. A change that alters the byte total of a scan is wrong, or it is a
bug fix: this is how you prove which.
