# Command line

The app is one executable. Run it with no arguments and it opens a window;
some of the options below change that window, and `--headless` makes it work
on a terminal instead. `snout --help` prints all of it.

```text
snout [PATH...]                 Launch the GUI (paths are scanned on startup)
snout --demo                    Launch the GUI on a demo disk, made up in memory
snout --headless [OPT] PATH...  Print a disk usage report, no GUI
```

## Options

| Option | Effect |
|---|---|
| `PATH…` | folders to scan when the window opens |
| `--theme THEME` | the appearance: `dark`, `light` or `system` (the default) |
| `--style NAME` | the theme — the colours of the map and of the accent: `system` (the default), `pastel`, `vivid`, `ocean`, `autumn`, `berry` or `graphite`. [Themes](../guide/options#themes) |
| `--demo` | open on [the demo disk](../guide/demo-disk). Takes no folder |
| `--headless` | print a disk-usage report instead of opening the window |
| `--depth N` | how deep the report goes, 1 to 8 (the default is 1) |
| `--no-progress` | leave the progress line out of the report |
| `--bench` | measure what a frame costs — [How fast](./performance) |
| `--showcase NAME` | play a scene in a window, for the README's pictures — [The demo disk and the pictures](../contributing/pictures) |
| `--selftest` | drive the interface by itself and report, for the project's own checks — [Tests and checks](../contributing/testing). It moves two files of the folder it is given to the Trash, and puts them back |
| `--help`, `--version` | the help; the version. `-h` and `-V` for short |

`--demo` is not for `--headless`, `--bench` or `--selftest`: it is a window on
a disk that does not exist.

## A report on the terminal

`--headless` is for scripts and SSH. It reads a folder, prints the breakdown,
and writes nothing:

```console
$ snout --headless DemoDisk
Scanning DemoDisk ...
  410,277 files, 71,194 folders, 365.6 GiB (392,522,465,280 bytes) on disk
  0 unreadable, 0 duplicate mounts skipped, 0 dropped
  finished in 1.22s  (396,272 entries/s)
  breakdown:
  ████████████████████████  288.7 GiB   79.0%  Users/
  ███   31.9 GiB    8.7%  Applications/
  ██   15.4 GiB    4.2%  System/
  █   11.7 GiB    3.2%  Library/
  █   10.0 GiB    2.7%  opt/
  █    3.9 GiB    1.1%  private/
```

`DemoDisk` here is a *test tree*: real files, made by `scripts/demo_tree.py`
out of APFS clones for the self-test and the bench. Any folder goes.

More than one folder can be given, and `--depth 2` breaks each of them down one
level further. A path that is not a folder is skipped, with a note.

The exit status is `0` when a folder was scanned, `2` when none could be or an
option is wrong.

## Where the binary is

- Installed from a release: `/Applications/snout.app/Contents/MacOS/snout`. The
  same file opens the window and runs the command line.
- Built from source: `./target/release/snout`.

## Environment variables

| Variable | Effect |
|---|---|
| `SNOUT_DEBUG=1` | a diagnostic trace on stderr. Off by default — snout never writes logs, history or settings files. It prints the paths you scan: read it before you paste it anywhere |
| `SNOUT_WALKER=jwalk` | the portable scanner instead of `getattrlistbulk`. The same byte totals, at a slower pace |
| `SNOUT_WORKERS=N` | scanner threads. Default: one per core, from 4 to 16 |
| `SNOUT_BULKBUF=N` | bytes read from a directory at a time. Default: 64 KiB |
