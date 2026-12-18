---
description: What snout runs on — which versions of macOS, on which Macs, what has been checked where, and what to expect from other systems and other languages.
---

# Compatibility

## Macs and macOS

| | Apple Silicon | Intel |
|---|---|---|
| Runs on | macOS 12 or later | macOS 12 or later |
| Checked by the project's automation | macOS 15 — on every change, and on every release | macOS 15 — on every release |
| Checked by the maintainer | macOS 26 and macOS 27 | not yet on an Intel Mac |
| Archive | `snout-macos-arm64.zip` | `snout-macos-x86_64.zip` |

- Each archive holds a build for one kind of Mac: there is no universal binary.
  On Apple Silicon, take the arm64 archive — it is the native one.
- Nothing has to be installed besides the app. macOS 12 is the floor because
  of the system interfaces snout is built on.
- macOS 12 to 14 has not been tried by the project: neither its automation
  nor the maintainer's Mac runs it. A report from there is welcome:
  [Report a problem](https://github.com/sanbuphy/snout/issues/new/choose).
- The Intel build has run only on the project's automation — an Intel runner
  with macOS 15, on every release — and not yet on an Intel Mac itself.
- The window is drawn with the Mac's graphics processor. Over a connection
  that has no screen — plain SSH — there is no window: the command line works
  there, with `--headless`. [The command line](./cli)

## Disks

Any volume macOS can read: the startup disk, an external one, a mounted disk
image, a disk on a network. APFS is where snout is fastest and where its
numbers are checked against `du -l` on every release; on another file system
a file's size is what that file system reports for it.
[How sizes are counted](./sizes) says what the numbers are.

A disk on the network is as quick as the server that answers it. A disk that
is asleep takes a moment to wake; the status bar says snout is waiting, and
the scan goes on by itself.

## Languages

The interface is in English, and in English only: the menus, the buttons, the
messages. There is no setting for a language, and the system's language is
not followed.

File and folder names are shown as they are, whatever language they are in.
The system font draws them; the glyphs for Chinese, Japanese and Korean are
read from the system's own fonts when a name needs them.

These pages, and the README, are in English and in Chinese.

## Accessibility

Every control of the window has a name for VoiceOver, and the map can be read
as a list: [Accessibility](./accessibility) says how, and lists every key.
The dark and the light appearance follow the system, *Reduce Motion* is
followed, and the double-click interval is the system's.

## Other systems

Windows and Linux: not today. Much of snout is written to be portable, and a
port is the contribution the project would most like to have —
[Windows and Linux](../contributing/windows-and-linux) says what it takes.
There is no version for iPhone or iPad.
