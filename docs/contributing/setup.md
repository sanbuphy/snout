---
description: What to install to work on snout, how to run it, how the repository is laid out, and the rules of the project.
---

# Development setup

## What you need

macOS with Xcode or the Command Line Tools, and a stable Rust toolchain
1.95 or later ([rustup](https://rustup.rs)). Python 3 for the scripts.
Pillow for the pictures. Node for the documentation site, and for nothing
else.

snout is a macOS application: it does not build anywhere else.
[Windows and Linux](./windows-and-linux) says why, and what a port takes.

## Up and running

```sh
git clone https://github.com/sanbuphy/snout
cd snout
cargo run --release --                      # the app
cargo run --release -- ~/Downloads          # …already scanning a folder
cargo run --release -- --demo               # …on the demo disk, made up in memory
```

The first build takes a few minutes. The ones after take seconds.

## Project layout

```text
src/
  main.rs       the command line: the window, the report on the terminal, the measurement, the help
  scan.rs       the scanner: worker pool, out-of-order batches, the tree
  bulk/         vendored getattrlistbulk bindings (see THIRD_PARTY_NOTICES.md)
  treemap.rs    squarified treemap
  platform.rs   what the system knows: accent colour, appearance, SF Symbols, the window's toolbar strip
  fonts.rs      the system font, drawn at the weights the interface uses, its digits made one width
  app/
    mod.rs      App: the state, the frame loop, every action of the window
    canvas.rs   the map: drawing, hover, zoom animation
    layout.rs   cells for one frame, tiny-item merging
    toolbar.rs  toolbar, breadcrumb, search, view options
    sidebar.rs  scan controls, locations, largest files, type legend
    dialogs.rs  context menu, confirmation dialogs, contents browser
    selftest.rs drives the interface for --selftest (real input, off screen)
    showcase.rs plays a feature in a window, for the README's pictures (--showcase)
    bench.rs    measures what a frame costs (--bench)
  demo.rs       the demo disk: a Mac's worth of files and folders made up in memory (--demo)
  kind.rs       file-type table
  theme.rs      colours, the themes, fonts, text styles
  gfx.rs        icons, buttons, text fitting
  a11y.rs       what macOS is given of the interface for VoiceOver: a role and a name for every control drawn by hand
  menu.rs       the menu bar: what each menu holds, and the state of its items
  icon.rs       the app mark, rendered in software
  fmtutil.rs    byte sizes and counts, as the window and the terminal both print them
  util.rs       the diagnostic switch, and the scanner's two knobs from the environment
scripts/
  demo_tree.py       build a demo disk out of real files, for the tests and the bench
  selftest.py        run the GUI self-test and keep the screenshots
  ci-selftest.sh     the self-test off screen, as CI and a release run it
  make-app.sh        build and wrap snout.app
  make-zip.sh        fold it into the release archive, and check what unzip gets out of it
  make-pictures.py   the README's animations and stills, on the demo disk
  make-social-preview.py   the picture GitHub shows beside a link to the repository
  release-gate.sh    the tag, Cargo.toml and the changelog have to say one version
  release-notes.py   a release's notes, from the changelog
  accuracy.sh        the byte total of a scan is du -l's, with either walker
assets/
  social-preview.png  that picture, made on the demo disk
docs/
  .vitepress/        the documentation site's configuration and theme
  zh-CN/             the same pages in Chinese
  gif/, screenshots/ the pictures, all made on the demo disk
```

What each part does, and how a scan becomes a map:
[Architecture](./architecture).

## Dependencies

Few, and each for something the system does not give — the comments in
`Cargo.toml` say what.
[Dependabot](https://github.com/sanbuphy/snout/network/updates) checks once
a week that the crates, the actions the workflows run and what the
documentation site is built from are current, and opens one pull request
for each; CI tests it like any other change.

egui — which the interface is made with, through `eframe`, with the font
provider beside it — is the one exception: every minor step of it changes
its API, and the interface is built on details of that API, so
`.github/dependabot.yml` leaves those steps to be made by hand, and
[#2](https://github.com/sanbuphy/snout/issues/2) was the last one, 0.29 to
0.38; its plan is worth reading before the one after it. A patch inside
the version in use still comes, as a pull request of its own outside the
weekly group: what it may break, it breaks alone. `read-fonts`, which
finds the widths in the system font, is held the same way to the version
the text engine reads fonts with, so that the lock file carries one copy
of it.

The documentation site stands on VitePress 1.6, with Vite 6 put under it
for a reason [these pages](./docs) give.

`Cargo.toml` names the oldest Rust that builds the crate (`rust-version`:
1.95). CI builds the crate with exactly that version on every run, so a
dependency that needs a newer one fails there, with the update that brought
it — as `parlance` 0.1.2 would, which is why the lock file holds its 0.1.1. The number moves by hand, and a release notes it.

`cargo deny check` reads the lock file on every change, on CI
(`cargo install cargo-deny` runs it here): every crate the binary links
carries a licence from the list in `deny.toml` — permissive ones, and
nothing copyleft — and comes from crates.io; none has an open advisory in
[RustSec](https://rustsec.org)'s database or is a version its author has
yanked. There is no exception: snout reads fonts with `read-fonts`, and
the text engine of egui 0.38 comes with crates of its own, so the one
unmaintained parser the lock file used to carry is gone
([#6](https://github.com/sanbuphy/snout/issues/6)).

## Rules of the project

- **Privacy is the product.** No logs, no history, no settings files, no
  network, no telemetry. Not even "anonymised". If a feature seems to need
  one of these, it needs to ask first and default to off.
- **Never lose data.** Deleting goes through the Trash — the system's own
  API, never by scripting the Finder — and asks first. Opening a file asks
  first.
- **A path is personal data.** Thread names, window titles you print in
  tests, screenshots in pull requests: check twice that none of them carries
  a real path, user name or file name of yours.
- **Sizes must match `du -l`.** If a change alters the byte total of a scan,
  it is wrong, or it is a bug fix — prove which with a before/after against
  `du -l`. `scripts/accuracy.sh BINARY TREE…` makes that comparison, and the
  Release workflow runs it on each build before publishing.
- **A frame is a budget.** The interface thread has about 8 ms a frame on a
  120 Hz display, and less on a slower Mac. Run `snout --bench DemoDisk`
  before and after a change that touches the interface or the scanner:
  with `--headless` it measures off screen, which compares like with like;
  without it, it opens a window and reports what a frame really costs on
  screen. If the average frame during a scan moves by more than the
  run-to-run noise, find out why before you push.
- **Ask macOS first.** For anything the system has a convention for — a
  font weight, the height of a control, a symbol, a colour — use the
  system's (`theme.rs` and `platform.rs`); draw your own only where macOS
  has no equivalent.
- **A control drawn by hand is named.** Nothing in the window is a macOS
  control, so macOS is told of each one — its role and its name — through
  `a11y.rs` (`a11y::named`, `a11y::described`); and what is drawn only under
  the pointer has a node all the while, for a screen reader cannot hover.
  The self-test reads the tree off screen on every frame: a control in it
  without a role and a name fails the run.
- Keep the UI calm: fewer colours, fewer controls, readable labels.

## A pull request

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test --release
python3 scripts/selftest.py
```

All four must pass; CI runs them on every pull request. The
[pull request template](https://github.com/sanbuphy/snout/blob/main/.github/pull_request_template.md)
has the short list. A change that fixes a bug comes with a check in the
self-test that would have caught it; one that touches the interface or the
scanner comes with what `snout --bench` said before and after.
[Tests and checks](./testing) says how.

A commit's first line says what the change does, as a plain sentence —
`git log` shows the way of it. The rest of how a change is written — the
tests, the commits, the dependencies, what is not accepted — is under
[Conventions](./conventions).
