---
description: The conventions a change to snout is written by — Rust, tests, commits, pull requests, dependencies, documentation — and what is not accepted.
---

# Conventions

The rules of the project — privacy, never losing data, sizes that match `du` —
are on [Development setup](./setup#rules-of-the-project). This page is about
how a change is written.

## Rust

- Edition 2021. The oldest Rust that builds snout is 1.95, the `rust-version`
  of `Cargo.toml`; CI builds the crate with exactly that one on every change,
  so a dependency that needs a newer one fails there.
- `cargo fmt --all`, with rustfmt's defaults. There is no configuration file,
  and nothing is left out of the formatting.
- `cargo clippy --all-targets -- -D warnings`: a warning is an error, in CI as
  on a Mac. The API reference is held to the same —
  `cargo doc --no-deps --document-private-items`, with `-D warnings` — so a
  link in a comment that leads nowhere fails a change.
- `unsafe` is where macOS is spoken to: `platform.rs`, `menu.rs`, and the
  vendored bindings in `bulk/`. Nowhere else, apart from one line of the
  self-test.
- Nothing that comes off a disk is `unwrap`ed or `expect`ed. A folder that
  cannot be read is counted as unreadable, and the scan goes on: a disk made
  to crash snout is a security problem, not a crash.
- A number that matters is a named constant, with a comment saying what it is
  for, and a line in [Limits](../reference/limits).
- A comment says why, in plain sentences, the way the ones there do.
- `mimalloc` is the global allocator; the maps of the scanner and of the
  file-type table are `rustc-hash`'s.

## Tests

- A unit test lives beside the code it holds to, in the same file, under
  `#[cfg(test)]`. `cargo test --release` runs them all.
- A test is named after the rule it holds:
  `a_stop_lives_only_while_a_scan_runs`.
- A change comes with the test that would have failed without it. For a bug,
  that is a check in the self-test that would have caught it.
- The self-test drives the real interface: `python3 scripts/selftest.py`. A
  control added to the window is added to the tree the self-test reads, with
  a role and a name.
- A change to the interface or to the scanner says what `snout --bench`
  measured before and after.

[Tests and checks](./testing) says how each of these is run.

## Commits

- The first line says what the change does, as one plain sentence, with no
  prefix and no full stop: *A stopped scan has a Rescan, and the status bar
  says what a scan is waiting for.* `git log` shows the way of it.
- The body says why the change was made — and what was tried and left.
- One change to a commit.

## Pull requests

- Small enough to read in one sitting. A bigger change comes in steps, each
  of which leaves `main` working.
- The [template](https://github.com/sanbuphy/snout/blob/main/.github/pull_request_template.md)
  has the list: formatting, clippy and the tests; the self-test, with a check
  added when the change fixes a bug; the byte total against `du -l`, when the
  scanner or the tree was touched; what `--bench` said, when the interface or
  the scanner was; and nothing personal in the diff or in a screenshot.
- CI runs on every pull request, and on every push to `main`: the formatting,
  clippy, the API reference, a build with the oldest Rust, the unit tests, the
  self-test of the bundled app in both themes, the making of the archive — and
  `cargo deny` on the lock file. A change is merged when all of it is green.
- Nothing of yours goes in: no path, user name, computer name or file name —
  in a commit message, in the name of a test, in output pasted into a pull
  request, in a picture. The pictures are made on the demo disk, always.
- Every pull request is reviewed by the maintainer before it is merged.

## Dependencies

The long version is under [Dependencies](./setup#dependencies).

- Few, and each for something the system does not give. A new one is a
  decision, not a convenience: the pull request that brings it says what in
  the system it replaces.
- Permissive licences only — the list in `deny.toml` — and nothing copyleft.
- From crates.io only; no dependency on a Git repository; no wildcard
  versions. `cargo deny check` fails a change that breaks one of these, and
  one that brings an open advisory; a yanked version is a warning. Nothing is
  excepted.
- Dependabot opens one pull request a week for what is current; the minor and
  the major steps of egui are made by hand.
- The workflows use GitHub's own actions by their major version. The one
  third-party action among them is pinned to a commit, and `cargo-deny` to
  the SHA-256 that its release publishes.

## Documentation

- A change that a user sees goes into `CHANGELOG.md`, under *Unreleased*, in
  the voice of the entries there.
- A change in how something works goes into the page that says how it works —
  in English and in Chinese alike.
- A page says what is, never what is planned.
- The pictures are made again when a change shows in the window:
  [the demo disk and the pictures](./pictures).

[Improving these docs](./docs) says the rest.

## What is not accepted

- A log, a history, a settings file, a cache or a network connection that was
  not agreed on first. A feature that seems to need one asks first, and is
  off by default.
- A way to delete for good, or to delete without a confirmation.
- A dependency with a copyleft licence.
- A picture made on a real disk — or anything else with a path of someone's
  in it.
