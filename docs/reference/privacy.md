---
description: 'What snout touches and what it never does: no logs, no history, no settings file, no network.'
---

# Privacy

snout **never** writes a log, a history, a recent-files list or a settings
file, and never opens a network connection. Close the window and it is gone.
The only traces are the ones you ask for: a file you moved to the Trash, a file
you chose to open, a file or a path you copied.

## What it touches

| | For |
|---|---|
| The folders you scan | their names, types and sizes — metadata, never what is in a file |
| The system's font files | to set its interface in the system font |
| macOS itself | its colours and its symbols, and two of its settings — *Reduce Motion* and the double-click interval |
| The Trash | only when you confirm *Move to Trash*, by the system's own API |
| A file's default app | only when you confirm *Open* |
| The clipboard | only when you copy: `⌘C` puts the file there, `⌥⌘C` or *Copy path* its path |
| Quick Look | only when you press `Space`: macOS shows the file |

Nothing else by itself, and nothing of it is written down or sent on.

## What it does not do

- No log file, no history, no recent-files list, no settings file. The view
  options and the theme apply at once and are never saved.
- No network connection, no telemetry, no update check.
- No scripting of the Finder: moving a file to the Trash calls the system's own
  API, so macOS never asks you to let it control the Finder, and the file's
  path is not handed to another process.
- No deleting for good, and nothing without a confirmation.
- No asking for a permission it can do without: a folder it may not read is
  counted as unreadable, not requested.

## The one diagnostic

`SNOUT_DEBUG=1` turns on a trace on stderr while snout runs. It is off by
default. When on, it prints the paths you scan — read it before you paste it
anywhere.

## The demo disk

`snout --demo` is made up in memory: nothing is read from disk for it, and
nothing done to it — *Move to Trash* included — touches a file.
[The demo disk](../guide/demo-disk) says more.

## When you report a problem

A screenshot of a disk analyzer shows a disk: check that it shows none of your
own paths, or reproduce the problem on the demo disk. A vulnerability is
reported privately, through the [security policy](https://github.com/sanbuphy/snout/security/policy).

For whoever has to decide whether snout is safe to run on a Mac — what it can
do, what it asks macOS for, how to check a download, where to report a
weakness — [Security](./security) says it in full.
