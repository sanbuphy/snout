---
description: The unit tests, the self-test that drives the real interface, what CI runs, and how to add a check.
---

# Tests and checks

Four commands stand between a change and a pull request, and CI runs them on
every one:

| Command | What it checks |
|---|---|
| `cargo fmt --all --check` | the format |
| `cargo clippy --all-targets -- -D warnings` | the lints |
| `cargo test --release` | the unit tests |
| `python3 scripts/selftest.py` | the real interface, through its paces |

## Unit tests

`cargo test --release` runs the 128 tests that live next to the code they
test, in the same file, under `#[cfg(test)]`: the treemap, the scanner's tree
and its batching, the layout, the file types, the demo disk, the themes, the
app icon, the controls drawn by hand and what macOS is given of them, and the
keyboard's way through the window — on the demo disk, off screen. Most of them
need no disk at all — the tree is built in memory — and all but ten (the
`getattrlistbulk` parser's six and the fast scanner's four, which are macOS
only) run on any system. One reads the system font, and skips itself where
there is none to read.

A new rule in the code deserves a test beside it that would fail without the
rule.

## The self-test

`scripts/selftest.py` builds a small demo tree in your temp folder and runs the
app in dark and light mode, each twice:

- **Off screen**, where the interface is driven by real clicks, right-clicks,
  double-clicks and keystrokes through the GUI library's own input pipeline —
  no window, no screen-recording permission. This is the pass CI runs on every
  change, and the one a release goes through before it is published.
- **In a window**, for a screenshot of every step in `target/selftest/` —
  and, at the end, with the keys pressed as the keyboard would press them:
  the events go through the system's own dispatch, the menu bar and the
  toolkit included, and so through everything a real key goes through. It
  hands its keys to its own window, whoever is in front: the window need
  not be the one with the keyboard. The menu bar is checked there: what it
  holds, an item chosen as a click would choose it, and the keys its items
  carry — each of which must change things once, not twice. The pass
  stands on its own while it runs: its window asks for its frames even
  when another window is in front of it, and what whoever is at the Mac
  does — a click, a typed key, a held modifier, a file dropped on the
  window — is kept out of its frames, before each frame begins: of the
  key the pass itself pressed a moment before, one press and one release
  are let through, and nothing that repeats it. A cell the pass puts
  under the pointer for a key to act on stays there until the key has
  come, as a resting pointer's would: the map forgets a pointer it sees
  nothing of, every frame. The
  menu bar shows nothing for as long as the pass lasts, for the system
  gives its own items — dictation, the emoji picker — their keys back as
  soon as they are taken. The pass checks both on itself: a key that is
  not its own, handed to the window between two of its own, must reach no
  frame and move nothing; and no item of the bar may answer a key. A key
  it pressed that is not seen ends the run with that one failure — not
  with one for every check behind it — and says what became of it: how
  many frames passed, whether the gate let it through, what else those
  frames held — by kind, never what was typed — where the keyboard
  rested, and whether the map moved under it.

Both begin by measuring, as the interface lays them out, that the digits
of the font the sizes are set in are all one width. Both go through
scanning, zooming, searching, the context menu, both
confirmation dialogs, a real move-to-Trash, the contents browser, a rescan, the
removal of a location and the themes of the options menu, and the keyboard over
the map — `Tab`, the arrow keys, and `⌘⌫` with its dialog answered by keys:
`Enter` for Cancel, `Tab` onto *Move to Trash*, `Enter` or `Space` to confirm;
and the right-click menu — `⌃⏎`, `↓`, `Enter` — with `⌘2` and `⇧⌘R`; and
the Contents window — `↓`, `↑`, `Tab`, `Enter` on a row, a header and
*Back*, `⌘F` with a filter typed and `Esc` clearing it. Off screen also
the keys that act on what the pointer is over — `⌘↓`, `⌥⌘C`, `Space` —
and then `Esc` clearing the search, `Space` and `⌘⌫` on the list's lit
row, the list scrolling after the keyboard, and a sort or a filter keeping
the keyboard on its entry. Both end with a scan that waits — one the check
starts, which reads nothing and never ends: left alone while somebody is at
the window, its clock put half a minute back and still scanning; the status
bar saying what it waits for; Stop, off screen a click on the button; the
line that stays, with Rescan; the place's row in the sidebar; a search in
what was read, finding nothing and saying so; and, with nobody at the window,
the stop after 30 s. Off screen it goes on as a screen reader would: the tree
macOS is given for VoiceOver is built and read on every frame of the pass — a
control in it without a role or a name fails the run — and the last steps
press controls the way VoiceOver does, with the event macOS sends: the way in
to the list, a cell of the map, *Up One Level*, a largest file's row, an item
of a menu, a theme, a search result, *Cancel*. Then comes the keyboard's walk
through the window: `Tab` from nowhere onto the map, and on through every
control of the sidebar — its field, its buttons, the favourites, each
location's row and its buttons, the largest files — then the edge of the
sidebar, the toolbar, the legend, and round to the map; `⇧Tab` back the same
way; each control ringed, and pressed with `Enter` or `Space` — the sidebar
hidden and shown by its toggle, the options menu opened and closed, a kind of
file highlighted in the legend; the arrows along the largest files and along
the history; the edge of the sidebar moved with `←` `→`; and the legend
clicked, which highlights a kind of file.
In a window that walk is made with the keys pressed on the keyboard — `Tab`,
`⇧Tab`, `Enter`, `Esc`, `←`, `→` — with a screenshot of the ring on **Scan**
and on the legend, and the pass ends by closing the window as its
red button does, and the run fails if the program is still going five seconds
later: closing the window is what makes snout leave nothing behind.

One thing to know: every pass moves **two files of the throwaway tree** to your
Trash — one by the menu, one by `⌘⌫` — that is the feature it is testing — and
puts each back right after, by the file's identity. It does so only when the folder it scans lives under the
system temp folder.

Nothing a check does reaches past it: the step that presses `Space` sees the
status *Quick Look* and opens no panel, `⌘C` puts nothing on the pasteboard,
and a copied path is kept by the check instead of going to the clipboard. An
*Open* or *Reveal in Finder* answered from the keyboard only says so in the
status bar: no app is started, no Finder window opens.

The off-screen pass alone:

```sh
./target/release/snout --selftest --headless DemoDisk
```

### Adding a check

The self-test is a numbered run of steps in `src/app/selftest.rs` (`drive()`).
Each step puts the interface somewhere, then calls:

```rust
self.check("what should be so", ok, "what it saw instead");
```

which prints one `[selftest] CHECK …` line — and fails the run when `ok` is
false. To show that a bug is fixed: add the step that would have caught it,
and see it fail before the fix and pass after.

A check writes what the window's toolkit would have reported, not what the
keyboard sends: ⌘C arrives as a request to copy, never as a key, so it is
`copy_later()` and not `key_later()` that tries it.

## What else CI runs

After the four commands, on every change:

- `cargo doc --no-deps --document-private-items`, with a warning as an
  error: the API reference builds clean, private items included.
- The crate with the oldest Rust it says it builds with (`rust-version`, in
  `Cargo.toml`), so that a dependency which needs a newer one fails there,
  with the update that brought it.
- `cargo deny check` over the lock file: the licences, the advisories and
  the sources. [Development setup](./setup) says what it allows, and how
  the oldest Rust moves.
- The self-test off screen, on the bundled app, in both themes
  (`scripts/ci-selftest.sh`). A pass takes under two minutes on a runner; one
  still running after `SNOUT_SELFTEST_LIMIT` seconds — 480 by default — is
  stopped, and what it had said is printed with the failure.

## The byte totals

```sh
./scripts/accuracy.sh ./target/release/snout DemoDisk ~/Downloads
```

`du -l` before and after each scan, with both scanners, and a verdict per tree.
Run it after any change to the scanner (`src/scan.rs`, `src/bulk/`). CI on a
pull request does not; the Release workflow runs it on each build before
anything is published. [How sizes are counted](../reference/sizes) says what
it is for.

## The frame budget

```sh
./target/release/snout --bench --headless DemoDisk
```

[Making snout faster](./performance) says how to read it — and when to run it.

## A tree to test on

```sh
python3 scripts/demo_tree.py DemoDisk --scale 0.1
```

a tree of real files made of APFS clones, which takes next to no disk space;
it needs an APFS disk to run on. It is not the in-memory demo disk: that one
is for the interface and for the pictures, and has no files at all.
[The demo disk and the pictures](./pictures) says which is for what.
