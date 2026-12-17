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
It is the fallback: snout sets its interface in it only on a Mac whose
system font cannot be read.

## The fonts egui brings — `third_party/egui-fonts/`

The interface library, [egui](https://github.com/emilk/egui), carries three
faces of its own, and they are in the executable as well — the last resort
for a glyph, after the system's font, after Inter, and after what macOS
provides for anything else: **Ubuntu Light**, by Dalton Maag, under the
**Ubuntu Font Licence 1.0**; **Hack**, by the Source Foundry Authors, under
the **MIT** licence; and five marks of the emoji-icon-font of John Slegers,
under **MIT**. snout sets its text in none of them while San Francisco can
be read. The licence texts are
[`UBUNTU-FONT-LICENCE.txt`](third_party/egui-fonts/UBUNTU-FONT-LICENCE.txt),
[`LICENSE-Hack.txt`](third_party/egui-fonts/LICENSE-Hack.txt) and
[`LICENSE-egui-icons.txt`](third_party/egui-fonts/LICENSE-egui-icons.txt).

## The system's font and symbols

San Francisco and SF Symbols belong to Apple. snout asks macOS for them
while it runs — the weights it needs are drawn from the system's own font
file — and ships neither.

## Rust crates

The binary links a number of crates from [crates.io](https://crates.io) — among
them [egui](https://github.com/emilk/egui) (MIT OR Apache-2.0),
[wgpu](https://github.com/gfx-rs/wgpu) (MIT OR Apache-2.0),
[objc2](https://github.com/madsmtm/objc2) (MIT),
[jwalk](https://github.com/Byron/jwalk) (MIT),
[trash](https://github.com/Byron/trash-rs) (MIT),
[aho-corasick](https://github.com/BurntSushi/aho-corasick) (MIT OR Unlicense),
[mimalloc](https://github.com/microsoft/mimalloc) (MIT),
[read-fonts](https://github.com/googlefonts/fontations) (MIT OR Apache-2.0) and
[rfd](https://github.com/PolyMeilex/rfd) (MIT). The exact versions are pinned
in `Cargo.lock`; each crate carries its own license text in its source
distribution. Every one of them is under a license from the list in
[`deny.toml`](deny.toml) — permissive ones, and nothing else — which
`cargo deny check` enforces on every change.

## Inspiration

snout owes its idea to [SpaceSniffer](https://www.uderzo.it/main_products/space_sniffer/)
and [WinDirStat](https://windirstat.net/). It shares no code with either.
