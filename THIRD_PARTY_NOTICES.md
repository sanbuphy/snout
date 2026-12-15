# Third-party notices

snout is MIT-licensed (see `LICENSE`). It ships with, or links against, the
following third-party work.

## getattrlistbulk — `src/bulk/`

Safe bindings for macOS's `getattrlistbulk()` system call, by Josh Kornreich
([quivent/getattrlistbulk-rs](https://github.com/quivent/getattrlistbulk-rs)),
crate version 0.1.0, licensed under **MIT OR Apache-2.0**.

The source is vendored (copied into this repository) and patched:

- `iter.rs`: parsing stops after exactly the number of entries the kernel
  reported for the last buffer, so stale entries from the previous refill can
  never be served twice; a malformed entry is skipped instead of looping
  forever; a failed refill surfaces its error once; the iterator owns its
  directory handle and can only be closed by dropping it.

License texts: [`LICENSE-MIT`](third_party/getattrlistbulk/LICENSE-MIT) and
[`LICENSE-APACHE`](third_party/getattrlistbulk/LICENSE-APACHE).

## Inter — `assets/fonts/`

The Inter typeface by Rasmus Andersson, licensed under the **SIL Open Font
License 1.1**. The full text is in [`assets/fonts/OFL-Inter.txt`](assets/fonts/OFL-Inter.txt).

## Rust crates

The binary links a number of crates from [crates.io](https://crates.io) — among
them [egui](https://github.com/emilk/egui) (MIT OR Apache-2.0),
[wgpu](https://github.com/gfx-rs/wgpu) (MIT OR Apache-2.0),
[jwalk](https://github.com/Byron/jwalk) (MIT), [trash](https://github.com/Byron/trash-rs)
(MIT OR Apache-2.0), [aho-corasick](https://github.com/BurntSushi/aho-corasick)
(MIT OR Unlicense), [mimalloc](https://github.com/microsoft/mimalloc) (MIT) and
[rfd](https://github.com/PolyMeilex/rfd) (MIT). The exact versions are pinned
in `Cargo.lock`; each crate carries its own license text in its source
distribution.

## Inspiration

snout owes its idea to [SpaceSniffer](https://www.uderzo.it/main_products/space_sniffer/)
and [WinDirStat](https://windirstat.net/). It shares no code with either.
