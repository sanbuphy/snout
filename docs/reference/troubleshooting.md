---
description: Each thing that can go wrong with snout, with its cause and the way out.
---

# When something goes wrong

Each of these has a cause and a way out. What is not here may be in
[Questions and answers](./faq); what is in neither is worth
[a report](https://github.com/sanbuphy/snout/issues/new/choose) — made on the
demo disk when it can be.

## macOS says it cannot open snout, or cannot verify its developer

The app is not notarized, and macOS holds such an app back once. Right-click
`snout.app` and choose **Open**; from then on it opens like any other app. Or
run `xattr -cr /Applications/snout.app`.

## macOS says snout is damaged and cannot be opened

Nothing is damaged: something else is inside the app. The archives of 0.1.0 to
0.2.1, as they were first published, carried a `._` twin beside each file of
the app. Archive Utility folds the twins back on the way out; any other
unzipper — `unzip` in a terminal included — leaves them inside, where macOS
takes them for a broken seal. Those archives were made again without the
twins, so:

1. Put `snout.app` in the Trash.
2. Take `snout-macos-arm64.zip` or `snout-macos-x86_64.zip` from the
   [latest release](https://github.com/sanbuphy/snout/releases/latest).
3. Unpack it in the Finder, and put `snout.app` in `/Applications`.

## A folder is empty, or the total is less than the disk holds

macOS keeps a few folders to itself — `~/Library/Mail`, Time Machine backups,
other users' homes. Let snout have **Full Disk Access** in *System Settings →
Privacy & Security*, then rescan with `⌘R`. Running the binary from a terminal?
It is the terminal that needs it. [Scanning](../guide/scanning) says more.

The first scan that reaches Documents, the Desktop or Downloads may begin with
macOS asking whether snout may access files there. **Allow** — the scan waits
for the answer. With **Don't Allow** the folder counts as unreadable — scanned
on its own, the map says so rather than that it is empty — and the choice can
be changed under *Privacy & Security → Files and Folders*.

## The map adds up to less than the disk's used space

Two things make up the difference.

**Folders snout could not read.** The status line counts them. Full Disk
Access is the way in, as above.

**Space that belongs to no file.** Local Time Machine snapshots keep the
versions of files that were changed or deleted since they were taken. macOS
calls space it can take back when it needs room *purgeable*, and gives it back
by itself when the disk runs short. There is nothing on the map to delete for
it, because there is no file to point at — and nothing to fix.

The Finder's *Get Info* on the disk says how much of what is free is
purgeable; `tmutil listlocalsnapshots /` lists the local snapshots. Most of
what *About This Mac* calls **System Data** is of one of these two kinds: space
that is no file's, or files in `~/Library`, `/private/var` and `/Library` that
a scan with Full Disk Access shows.

## The map adds up to more than the disk's used space

On APFS, a copy made by the system can share its blocks with the original and
still report its full size; a file linked from several places counts at each
of them. [How sizes are counted](./sizes) says which is which.

## A number is not what the Finder shows

The Finder's *Get Info* gives a folder's logical size. snout gives the blocks a
file occupies on disk — what `du` gives, and what a disk actually fills with.
[How sizes are counted](./sizes) says why, and when the two are far apart.

## The scan is not getting anywhere

The status bar says what it is waiting for — *Waiting for ~/Documents to
answer · 12 s* — and after a while suggests the reason that is most often the
case: macOS is asking whether snout may read the folder, and holds the scan
until you answer. Look for its dialog, and choose **Allow**: the scan goes on
by itself. Waiting costs nothing — snout never stops a scan on its own.

If the disk really is not answering — one that was unplugged, or a server that
went away — press **Stop** in the status bar.

## A scan stopped. How do I get the rest?

**Rescan** is in the status bar, beside the line that says the scan stopped;
it is on the place's row in the sidebar when the pointer is over it; and `⌘R`
reads the place on screen in again. Until then the map shows only what was
read, and a search looks only there — the list under the search field says so.

## A scan is slow

- A disk on the network is as quick as the server that answers, which is to
  say not very.
- The first scan of a disk is slower than the next: macOS keeps what was read.
- A folder of very many entries takes a while, and fills the map as it is read.

## The window forgot my options

It does, on purpose: a settings file is something left behind. The view
options and the theme apply at once and are never saved.
[View options and appearance](../guide/options) says what there is.

## The map changes view without the zoom

macOS's *Reduce Motion* is on — in System Settings → Accessibility → Display
— and snout does as it says: the view changes without the animation, and the
ring around a located file is steady instead of pulsing. Turn the setting off
to see the zoom again.

## `Space` shows nothing

Quick Look acts on what the pointer is over on the map, and only while the map
has the keyboard: `Esc` gets it out of the search field. A panel that is
already open takes the next key itself — close it first.

## How do I take snout off this Mac?

Put `snout.app` in the Trash. That is all of it: snout writes no preferences,
no caches and no support files, so there is nothing else to look for. macOS
keeps its own note of every app that has run — the entry under *System
Settings → Privacy & Security*, if you once granted snout Full Disk Access,
goes with the **−** button there.

## It crashed, or showed something wrong

[Tell the project](https://github.com/sanbuphy/snout/issues/new/choose).
Reproduce it on the demo disk (`snout --demo`) when you can, check a
screenshot before you attach it, and read the output of `SNOUT_DEBUG=1` before
you post it: it prints the paths you scanned. What to gather before you
write it: [Diagnostics](./diagnostics).
