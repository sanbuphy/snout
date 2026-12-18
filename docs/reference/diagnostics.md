---
description: How to find out what snout is doing when something goes wrong — the version, the demo disk, the terminal, the diagnostic trace, the errors the window shows — and what goes into a report.
---

# Diagnostics

snout is silent by default: there is no log to open afterwards. What there is,
is there while it runs, and all of it is on this page.

## First, four things

1. **The version.** **snout → About snout**, or `snout --version`.
2. **The Mac.** The version of macOS, and whether the chip is Apple Silicon
   or Intel.
3. **Does it happen on the demo disk?** `snout --demo` is a whole disk made
   up in memory. If the problem shows there too, it can be reported without a
   path of yours in it — the best kind of report.
   [The demo disk](../guide/demo-disk)
4. **Does the terminal see the same thing?** `snout --headless FOLDER` prints
   what the scanner makes of a folder: the total, how many folders could not
   be read, how long it took.
   [The command line](./cli#a-report-on-the-terminal)

If a size looks wrong, compare it with `du -l -s` on the same folder: it
counts in 512-byte blocks, so multiply by 512 to get bytes. The two should be
the same to the byte — [How sizes are counted](./sizes) says when they are
not.

## The diagnostic trace

`SNOUT_DEBUG=1` makes snout say what it is doing, on stderr. It is off by
default.

A window has no terminal to print to, so send the trace to a file. In
Terminal, with the app in `/Applications`:

```sh
SNOUT_DEBUG=1 /Applications/snout.app/Contents/MacOS/snout 2> snout-debug.txt
```

The window opens as usual, and the trace goes into the file. Its lines begin
with `[ui]` or `[scan]` — or with `panic:`, when something inside has gone
wrong:

| Line | Says |
|---|---|
| `[ui] scan started (rid …)` | a scan began |
| `[ui] enter folder '…' (…)` | the map went into a folder: its name, and its size |
| `[ui] trashed '…' (…)` | an item was moved to the Trash, after the confirmation: its name, and its size |
| `[ui] opening file '…'` | a file was opened — after the confirmation |
| `[scan] bulk read fell back to stat walk for …` | a folder the fast scanner could not read in one go, and read another way |
| `[scan] suspicious bulk entry …` | an entry whose name or size did not make sense; it is counted as unreadable |
| `panic: …` | an internal error, whole |

**It has names in it** — the folders the map went into, the files that were
moved or opened. Read it before it goes into a report.

## Internal errors

When something inside snout goes wrong while it runs, the window says so and
goes on: an error notice in the sidebar — *An internal error occurred —
details are in the status bar* — and, at the right end of the status bar, a
red count of them. Rest the pointer on it for the messages, the first eight
of them, kept in memory only.

There should be none. One is worth a report, with the trace.

## The self-test

The project checks the interface with a run that drives it by itself,
`snout --selftest`. It is for that: it expects a tree of a certain shape, and
fails on any other folder. [Tests and checks](../contributing/testing) says
how it is run.

## What goes into a report

[The form](https://github.com/sanbuphy/snout/issues/new/choose) asks for:

- what happened, and what you expected instead;
- how to reproduce it;
- the output of `snout --version`;
- the chip and the version of macOS;
- what kind of place was scanned — a whole disk, the home folder, a folder in
  it, an external or a network disk. The kind, not the path;
- if a size looked wrong, what `du -l -s` printed for the same folder;
- the trace, if there is one.

A security problem goes in privately instead:
[Security](./security#reporting).
