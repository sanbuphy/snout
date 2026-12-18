---
description: How fast snout scans and draws, how that was measured, and what to expect from your own disk.
---

# How fast

About 500,000 files and folders a second: a whole disk in seconds, and the map
keeps up while it fills in.

## A frame, while the map fills in

The tree is read by a small pool of threads while the interface thread draws
whatever has arrived so far, a few milliseconds' worth per frame; nothing waits
for the scan to finish.

`snout --bench PATH` measures what a frame costs — off screen with `--headless`,
otherwise in a real window that opens, scans, zooms and closes by itself. Apple
M4 with ten cores, dark appearance, in a window on screen, three scans of each tree:

| A frame, while the scan fills the map | Test tree, 481,471 entries | `/System/Library`, 475,187 entries |
|---|---:|---:|
| Average | **2.2 ms** | **2.3 ms** |
| 95th percentile | **3.8 ms** | **4.1 ms** |
| The worst frame | **7.2 ms** | **8.4 ms** |
| Frames over one refresh of a 120 Hz display | 0 of 562 | 1 of 642 |

A frame here is the app's own work in it — applying the batches the scan
sent, and drawing — out of the 8.3 ms a 120 Hz display allows.

The six frames in which the map first appears are the exception: up to 17 ms
on the test tree and 25 on `/System/Library`, as the cells are laid out from
nothing, with one or two frames over a refresh in each of the six scans. The
window itself is on screen 0.11–0.14 s after launch, complete. Once the tree
is in, a frame costs about half a millisecond at rest, 0.6 with the pointer
moving over the map and 0.7 ms in a zoom animation, and nothing is repainted
while nothing changes.

Off screen — where a process gets none of the priority macOS gives a window on
screen, and where versions can be compared like with like — a frame during the
scan went from 9.0 ms on average (22.9 at the 95th percentile, 93 at worst) on
0.1.1 to 4.9 (13, 24–49), and reads 6.3 (18, 25–49) since the interface moved
to egui 0.38: its text is shaped and drawn by a newer engine, and fewer
frames fit in the scan, each applying more of the tree. In a window it is the
2.2 ms above. Reading the tree is as fast as ever: 1.2–1.6 s for the test
tree, 3.3 s for the 961,000 entries of `/Applications`.

## How the scan works

On macOS, snout reads whole directories at a time with `getattrlistbulk`: one
system call returns the name, type and allocated size of every entry, where
`stat` would need one call per file. A small pool of worker threads — one per
core — walks the tree, and the results are applied in whatever order they
arrive, a bounded amount per frame, so the map fills in as they do without
holding up the interface. The jwalk engine (`SNOUT_WALKER=jwalk`) is the
portable fallback, and gives the same byte totals at a slower pace.

The map is drawn with Metal, through wgpu; zooming is an animation, not a
redraw.

## Measure it yourself

`DemoDisk` is a *test tree* — real files, built out of APFS clones — and not
the disk that `--demo` makes up in memory:

```sh
python3 scripts/demo_tree.py DemoDisk --scale 0.1    # a tree to scan: APFS clones, next to no space
./target/release/snout --bench --headless DemoDisk   # off screen: like with like
./target/release/snout --bench DemoDisk              # in a real window: what a frame costs there
```

For each of its phases — start-up, the scan, the full tree at rest, the pointer
moving, a relayout, a zoom, one keystroke of a search, the contents browser —
the bench prints the average, the 95th percentile and the worst frame.

To change these numbers, go to [Making snout faster](../contributing/performance).
