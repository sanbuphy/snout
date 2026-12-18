---
description: What snout can do to a Mac and what it never does, which permissions it asks macOS for, how to make sure a download is the project's own, and where to report a weakness.
---

# Security

This page is for whoever has to decide whether snout is safe to run on a Mac:
what the app can do, what it never does, what it asks macOS for, how to check
a download, and where to report a weakness. The short form of the policy is in
[`SECURITY.md`](https://github.com/sanbuphy/snout/blob/main/SECURITY.md);
[Privacy](./privacy) says the same from the side of what is left behind.

## What snout can do

| It can | When |
|---|---|
| read the names, types and sizes of files and folders | in the folders you choose to scan — and in the system's own font files, to set its interface in the system font |
| put an item in the Trash | after you confirm *Move this file to the Trash?*. By the system's own API, never for good: the item can be taken back until the Trash is emptied |
| open a file with its default app | after you confirm *Open this file?* — and then it is that app which runs, with that file |
| put a file, or its path, on the clipboard | when you press `⌘C`, or `⌥⌘C` |
| show a file with Quick Look | when you press `Space`: it is macOS that reads it and shows it |
| open a web page | from three items of the **Help** menu, in the default browser |

Everything else it does is drawing. *Open* is offered for files only: a folder
is gone into, not launched — an application is a folder, so snout does not
start one.

## What snout never does

- It makes no network connection. Not to check for updates, not to send
  telemetry, not for anything.
- It writes no file: no log, no history, no recent-files list, no settings,
  no cache. The two exceptions are for the project's own build and checks —
  `--write-icon`, which writes one image, and `--selftest`, which moves two
  files of a throwaway folder to the Trash and back — and neither runs unless
  it is asked to.
- It deletes nothing for good.
- It reads nothing of what is in a file. What kind a file is comes from its
  name alone: [File types](./file-types).
- It follows no symbolic link. A link counts as nothing.
- It runs no script, sends no Apple Event, and asks the Finder for nothing:
  moving to the Trash does not go through the Finder.
- It keeps nothing from one run to the next.

## What it asks macOS for

| Permission | Asked for by | Without it |
|---|---|---|
| **Files and Folders** — Documents, the Desktop, Downloads | macOS itself, the first time a scan reaches one of them | that folder counts as unreadable, and the map says so rather than that it is empty |
| **Full Disk Access** | nobody: snout never asks for it | the folders macOS keeps to itself stay unreadable — `~/Library/Mail`, Time Machine backups, other users' homes, the Trash. It can be granted in *System Settings → Privacy & Security*, and then they are counted |
| **Screen Recording** | never | —. Only the project's script that records the pictures of the README needs it |
| **Accessibility** | never | — |
| **Automation** | never | — |

[Scanning](../guide/scanning) says more about the first two.

## A disk that is made to trip it up

snout reads whatever a disk holds — names of any shape, links in every
direction, metadata that makes no sense — and has to come out of it neither
crashed, nor hung, nor showing wrong numbers, nor having moved anything
beyond the one item that was confirmed. Anything that lets a disk do one of
those to snout is a security problem here, and is reported as one.

## Checking a download

The app is not notarized, so macOS gives no word on it. What there is instead:
a release is built by the repository's own workflow from its tag, on GitHub's
machines, and each file can be checked against the checksums of the release
and against GitHub's signed note of which commit made it.
[Releases and updates](./releases#checking-a-download) has the two commands.

## The code it is built from

The crates snout links are checked on every change: `cargo deny` fails a
change in which one has an open advisory in the RustSec database, or carries
a license that is not on the list in `deny.toml`; only crates.io is taken,
and Dependabot's alerts are on as well. Nothing is excepted. A version that
its author has yanked is a warning there, printed with the rest.
[Conventions](../contributing/conventions#dependencies) says the rules.

## Reporting

Not in a public issue: through the repository's private report form
(**Security → Report a vulnerability**). An answer comes within a few days.
Fixes go into the next release, and the newest release is the one that is
supported — there is no branch kept alive for older versions.
