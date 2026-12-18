---
description: Where snout's releases are, what each one holds, how to check that a download is the project's own, how to update, and how versions are numbered.
---

# Releases and updates

## Where

On the repository: [github.com/sanbuphy/snout/releases](https://github.com/sanbuphy/snout/releases).
The newest is always one address,
`releases/latest`. What changed from one release to the next is in the
[changelog](../changelog).

## What a release holds

| File | What it is |
|---|---|
| `snout-macos-arm64.zip` | `snout.app`, for Apple Silicon |
| `snout-macos-x86_64.zip` | `snout.app`, for Intel |
| `SHA256SUMS` | the SHA-256 of both archives |

In the app there is one executable, of about 13 MB. The names of the archives
carry no version: each release has a page of its own, and the files on it are
that release's.

## How a release is made

A release is a tag. The
[Release workflow](https://github.com/sanbuphy/snout/actions/workflows/release.yml)
builds both archives from that tag, on GitHub's machines, and publishes
nothing until, for each kind of Mac, the code is formatted, clippy is silent,
the unit tests pass, the self-test of the interface passes in both themes, and
the totals match `du -l` to the byte. The notes on the release's page are that
version's section of the changelog.
[Cutting a release](../contributing/releases) says the whole of it.

## Checking a download

A release comes with two proofs that the files are the project's own.

**The checksums** say that an archive is the one that was published. In the
folder that holds the archive and `SHA256SUMS`:

```sh
shasum -a 256 -c SHA256SUMS --ignore-missing
```

`--ignore-missing` is for when only one of the two archives was downloaded.
The answer is a line for the archive, ending in `OK`.

**The attestation** says who built it. GitHub signs a note of which workflow,
in which repository, from which commit, made each file, and keeps it:

```sh
gh attestation verify snout-macos-arm64.zip -R sanbuphy/snout
```

It needs the [GitHub CLI](https://cli.github.com), signed in. The answer names
the repository's Release workflow and the commit of the tag.

What neither covers: the app is **not notarized**, and has no Developer ID
signature. Each build carries an ad-hoc signature instead, which shows that
nothing in the app changed after it was built and says nothing about who
built it — the *who* is what the attestation is for. macOS holds an app like
that back the first time:
[The first time](../guide/getting-started#the-first-time).

## Updating

snout does not check for updates. It makes no network connection, and that is
a rule it is not going to break for anything: [Security](./security).

1. Take the archive from the [latest release](https://github.com/sanbuphy/snout/releases/latest).
2. Quit snout.
3. Put the `snout.app` of the archive in `/Applications`, in place of the old one.

There is nothing else to do. Whatever version the old one was, snout has no
setting, no history and no file of its own to carry over — updating from any
version is the same three steps. Removing it is the same, with the Trash.

## Which version is on this Mac

**snout → About snout**, or, in a terminal:

```sh
/Applications/snout.app/Contents/MacOS/snout --version
```

It prints one line: `snout`, a space, and the version.

## How versions are numbered

`major.minor.patch`, as in [Semantic Versioning](https://semver.org/); the
changelog follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

There is no schedule. A release is cut when there is something to ship — a
fix, or a feature that is ready — and each one supersedes the last: the newest
release is the one that gets fixes, and for any older one the answer to any
problem is to update. To hear of a release, on the repository:
**Watch → Custom → Releases**.
