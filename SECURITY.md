# Security policy

## Reporting a vulnerability

Please do not open a public issue for a security problem. Use GitHub's
private report form on this repository (**Security → Report a vulnerability**).
You will get an answer within a few days.

What counts here: anything that lets a crafted file system — a directory with
strange names, symlinks, hard links or malformed metadata — make snout crash,
hang, show wrong data, or delete more than the one item you confirmed.

## Supported versions

| Version | Fixes |
|---|---|
| The latest release | yes |
| Anything older | update: the next release takes a minute to install, and there is nothing in it to carry over |

There is no branch kept alive for older versions. Each release is built from
its tag by the
[Release workflow](https://github.com/sanbuphy/snout/actions/workflows/release.yml),
and the next one supersedes it.

## Checking a download

Each release carries `SHA256SUMS`, and a note signed by GitHub of which
workflow, from which commit, made each file. In the folder that holds the
archive and `SHA256SUMS`:

```sh
shasum -a 256 -c SHA256SUMS --ignore-missing
gh attestation verify snout-macos-arm64.zip -R sanbuphy/snout
```

The second needs the GitHub CLI, signed in. Neither stands in for
notarization, which the project does not do — macOS holds the app back the
first time. [Security](https://sanbuphy.github.io/snout/reference/security), in the documentation, says
all of it for whoever has to decide whether snout is safe to run on a Mac:
what it can do, what it never does, and what it asks macOS for.

## Dependencies

The crates snout links are checked on every change: `cargo deny` fails a
change in which one has an open advisory in the [RustSec](https://rustsec.org)
database, or carries a license that is not on the list in
[`deny.toml`](deny.toml); a version its author has yanked is a warning.
Dependabot's alerts are on as well. Nothing is excepted: the one advisory that stood — `ttf-parser`,
which no one maintains — is behind snout
([#6](https://github.com/sanbuphy/snout/issues/6)): snout reads fonts
with `read-fonts`, the maintained successor, and egui 0.38 shapes and
draws text with crates of its own, so the crate is not in the lock file.

## What snout does on purpose

- It only reads file metadata. The only writes it makes are the ones you
  confirm: moving an item to the Trash, opening a file with its default app.
- Besides the folders you scan, what it opens by itself are the system's
  own fonts — to set its interface in them — and it asks macOS for its
  colours and symbols. Nothing of that is written down or sent on.
- Symlinks are never followed, and count as nothing.
- Deleting always goes through the Trash and always asks first.
- It writes no log, history or settings files, and makes no network
  connections. `SNOUT_DEBUG=1` turns diagnostic output on stderr on; that is
  the only tracing there is, and it is off by default.
