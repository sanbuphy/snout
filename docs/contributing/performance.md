---
description: How to measure a frame and a scan, and how to make either faster without breaking the rules.
---

# Making snout faster

snout is fast on purpose, and the numbers are watched: a pull request that
touches the interface or the scanner says what `snout --bench` measured before
and after. If making a disk analyzer quicker sounds like your kind of problem,
this page is for you. Nothing here needs permission — only a before and an
after.

## Where the time goes

A scan is a pipeline, and each stage has a share of a frame:

1. **Reading the tree** (`src/scan.rs`). On macOS, one `getattrlistbulk` call
   per directory returns the name, type and allocated size of every entry. A
   pool of threads — one per core — walks the tree; the results arrive as
   batches of whole folders, in any order. About 500,000 entries a second, on a
   warm cache.
2. **Building the tree.** The batches are applied to an arena (`Arena`, `Node`
   in `src/scan.rs`) under a budget of 3 ms a frame (`DRAIN_BUDGET` in
   `src/app/mod.rs`); whatever is left waits for the next frame, so the
   interface thread is never handed the whole tree at once.
3. **Laying out the map.** `src/treemap.rs` squarifies the cells on screen;
   `src/app/layout.rs` merges the ones too small to read into dotted blocks.
4. **Drawing.** `src/app/canvas.rs` tessellates; wgpu renders it with Metal.
5. **Finding by name.** The search matcher (`Matcher` in `src/app/mod.rs`) is
   SIMD for the common cases.

The budget to keep in mind: about 8 ms a frame on a 120 Hz display, and less on
a slower Mac. [How fast](../reference/performance) has the numbers as they are.

## Measure first

```sh
python3 scripts/demo_tree.py DemoDisk --scale 0.1      # something to scan
./target/release/snout --bench --headless DemoDisk     # off screen — like with like
./target/release/snout --bench DemoDisk                # in a real window — what a frame costs
```

- **Off screen** is the one to compare with: no window priority, and much the
  same numbers on the same machine, run after run. Use it before and after a
  change.
- **On screen** is the truth of what someone sees. Use it before you say a
  change is felt.
- Run each three times. Look at the average and at the 95th percentile. A
  change inside the run-to-run noise is no change.

For each of its phases — start-up, the scan, the full tree at rest, the pointer
moving, a relayout, a zoom, one keystroke of a search, the contents browser —
the bench prints the average, the 95th percentile and the worst frame. To find
out *why*, profile the off-screen bench with whatever profiler you have; Xcode's
Instruments does.

## Rules of a performance change

- **The byte totals stay `du -l`'s.** A faster scan that counts differently is
  a slower bug. `scripts/accuracy.sh` proves it.
- **Nothing is traded for speed that snout promises not to do.** No cache file
  to make the next scan quicker, no index on disk: every scan starts from
  nothing, because nothing is ever written.
- **Nothing waits for the scan.** The map fills in as the tree arrives, and the
  interface thread's share of each frame stays bounded.
- **Say what you measured.** The pull request names the tree, the machine, the
  command, the before and the after.

## Where to look

Ideas, not promises — each a place where a careful profile might find
something:

- **A cold cache.** Every number published is a warm-cache one. The order in
  which directories are visited, and how many are in flight at once, decides
  what a slower disk makes of a scan.
- **A folder with very many entries.** A hundred thousand files in one folder
  is one layout problem; the squarified layout and the dotted-block merging are
  where its cost sits.
- **The first frames.** The six frames in which the map first appears are the
  heaviest — up to 17 ms on the test tree, 25 on `/System/Library` — as
  the cells are laid out from nothing.
- **Search over millions of names.** One keystroke is matched against every
  name; the matcher is SIMD for ASCII, and allocates for cased non-ASCII.
- **Memory of the tree.** `Node` is packed for the walk's sake — a disk's worth
  of them is hundreds of megabytes, and every byte saved is felt at every
  step.
- **Start-up.** The system font is read, and one copy of it made tabular
  for its digits, as the app starts (`src/fonts.rs`).
- **A fast directory read for another system** — part of
  [the port](./windows-and-linux), and a performance project on its own.

## Before you start

Open an issue that says what you intend to measure, so that two people do not
run the same experiment — and so that the result, whichever way it goes, ends
up on the page of numbers.
