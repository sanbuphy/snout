# Contributing

Thanks for helping. Here is what you need to know to change snout and get
the change merged. The documentation site has the longer guides —
[Development setup](https://sanbuphy.github.io/snout/contributing/setup),
[Tests and checks](https://sanbuphy.github.io/snout/contributing/testing),
[Architecture](https://sanbuphy.github.io/snout/contributing/architecture), [Conventions](https://sanbuphy.github.io/snout/contributing/conventions),
[Making snout faster](https://sanbuphy.github.io/snout/contributing/performance),
[Windows and Linux](https://sanbuphy.github.io/snout/contributing/windows-and-linux),
[The demo disk and the pictures](https://sanbuphy.github.io/snout/contributing/pictures),
[Cutting a release](https://sanbuphy.github.io/snout/contributing/releases), [Governance](https://sanbuphy.github.io/snout/contributing/governance)
and [Improving these docs](https://sanbuphy.github.io/snout/contributing/docs).

## Set-up

```sh
git clone https://github.com/sanbuphy/snout
cd snout
cargo run --release            # the app
cargo run --release -- ~/Downloads   # …already scanning a folder
```

You need macOS with Xcode or the Command Line Tools, and a stable Rust
toolchain 1.95 or later (`rustup`). snout is a macOS application: it does
not build anywhere else — [Windows and Linux](https://sanbuphy.github.io/snout/contributing/windows-and-linux)
says what a port takes. The documentation site in `docs/` needs Node and
nothing else: `cd docs && npm install && npm run docs:dev`.

## Before you open a pull request

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test --release
python3 scripts/selftest.py      # drives the real interface through 100+ checks
```

All four must pass. The self-test builds a throwaway demo tree in your temp
folder and runs the app in dark and light mode, each twice: off screen,
driven by real clicks and keystrokes (the pass CI runs on every change), and
in a window, for screenshots into `target/selftest/`. Every pass moves **two
files of that throwaway tree** to your Trash — that is the feature it is
testing — and puts them back right after. Adding a check there is the best way
to show that a bug is fixed.

A commit's first line says what the change does, as a plain sentence, and its
body says why. [Conventions](https://sanbuphy.github.io/snout/contributing/conventions) has the rest of how a change is
written — the tests, the commits, the dependencies, what is not accepted —
and [Architecture](https://sanbuphy.github.io/snout/contributing/architecture) says how snout is put together.

## What a contribution is

By sending a pull request you agree that your contribution is made under the
project's [MIT license](LICENSE), and that you have the right to make it.
There is no other paperwork: the license of the project is the license of
everything in it.

## The animations in the README

The animations and the stills in the README are recordings of the real
interface, and all of them are made on the demo disk (`snout --demo`): a disk
snout makes up in memory, so no file of yours — or of anyone's — can be in a
picture. `snout --showcase SCENE --demo` replays one feature in a window of
snout's own — it moves a pointer it draws itself, clicks and types — and
`python3 scripts/make-pictures.py` plays every scene and every still and
records that window, and nothing else on screen, into `docs/gif/` and
`docs/screenshots/` (needs Pillow and screen-recording permission). Run it
when a change makes the interface look different, and look at every picture
before you commit it.

Never make a picture on a real folder. The picture shows whatever the window
shows: a real folder would put your paths in the repository.

The demo disk itself is `src/demo.rs`. A file type or a folder that is
missing from it is welcome — with a test in the same file.

## Cutting a release

A release is a tag; the
[Release workflow](https://github.com/sanbuphy/snout/actions/workflows/release.yml)
does the rest, on GitHub's machines — nothing that is published is built on
a maintainer's Mac.

1. Set the version in `Cargo.toml`, and let `Cargo.lock` follow
   (`cargo update -p snout`).
2. Write that version's section of `CHANGELOG.md`: the workflow copies it
   into the release's notes.
3. Run `./scripts/release-gate.sh v0.2.3`. It fails unless the tag,
   `Cargo.toml` and the changelog say the same version.
4. Push, wait for CI, then `git tag v0.2.3 && git push origin v0.2.3`.

The workflow builds Apple Silicon and Intel on runners of each kind, runs
the tests and the self-test on each, and publishes the release with both
archives, `SHA256SUMS`, and a signed note of which commit made them. To
rehearse without publishing, pick **Run workflow** on the Actions tab: the
files end up as artifacts of the run.

## Good first issues

- File-type table in `src/kind.rs`: add extensions you meet in the wild,
  with a test.
- The demo disk in `src/demo.rs`: make it look more like a real Mac.
- Translations of the README and of the documentation site (`docs/`, with
  its Chinese pages in `docs/zh-CN/`).
- A better number in the README's *How fast*, with a profile to show why:
  [Making snout faster](https://sanbuphy.github.io/snout/contributing/performance)
  says how to measure one.
- A port to Windows or Linux — the contribution most wanted.

Bigger ideas — a Linux engine above all — are welcome: open an issue first,
so the approach is agreed on there before code is written. Who decides, what
is supported and what is wanted next is under [Governance](https://sanbuphy.github.io/snout/contributing/governance).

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
- Keep the UI calm: fewer colours, fewer controls, readable labels.

## Reporting bugs

Say what you did, what you expected, and what happened. `snout --version`,
the macOS version and the chip (Apple Silicon / Intel) help. Set
`SNOUT_DEBUG=1` to get a diagnostic trace on stderr — read it before posting,
it contains the paths you scanned. What else to gather:
[Diagnostics](https://sanbuphy.github.io/snout/reference/diagnostics).
