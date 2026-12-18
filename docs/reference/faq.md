---
description: Short answers to the questions asked most often about snout.
---

# Questions and answers

Something not working as it should, rather than a question?
[When something goes wrong](./troubleshooting) takes them one by one.

## macOS says it cannot open snout, or cannot verify its developer

The app is not notarized, and macOS holds such an app back once. Right-click
`snout.app` and choose **Open**; from then on it opens like any other app. Or
run `xattr -cr /Applications/snout.app`.

The project does not sign or notarize its builds. What there is instead:
every release is built by the repository's own workflow from its tag, and
comes with `SHA256SUMS` and a signed note of which commit made it.
[Getting started](../guide/getting-started) says how to check a download.

## macOS says snout is damaged and cannot be opened

Something else is inside the app — a `._` file left behind by the unzipper.
The archives on the Releases page were made again without them: take the app
from the latest release, and unpack it in the Finder.
[When something goes wrong](./troubleshooting) says more.

## A folder is unreadable, or the total is less than the disk holds

macOS keeps a few folders to itself — `~/Library/Mail`, Time Machine backups,
other users' homes. Let snout have **Full Disk Access** in *System Settings →
Privacy & Security*, then rescan with `⌘R`. Running the binary from a terminal?
It is the terminal that needs it. [Scanning](../guide/scanning) says more.
If macOS asks whether snout may access Documents, the Desktop or Downloads,
answer **Allow** — the scan waits for it.

## Where does "System Data" come from?

Mostly space that belongs to no file you can open — local Time Machine
snapshots above all — and files in places macOS keeps to itself, which a scan
with Full Disk Access shows. [When something goes wrong](./troubleshooting)
has it in detail.

## The map adds up to more than the disk's used space

On APFS, a copy made by the system — *Duplicate* in the Finder, or a build
tool's copy — can share its blocks with the original and still report its full
size. Two clones of a 1 GB file show as 2 GB; deleting one frees nothing. A
file linked from several places counts at each of them too.
[How sizes are counted](./sizes) says which is which.

## Why is a number different from what the Finder shows?

The Finder's *Get Info* gives a folder's logical size. snout gives the blocks a
file occupies on disk — what `du` gives, and what a disk actually fills with.
For a sparse disk image or a compressed file the two can be far apart.

## Does snout read my files?

Only their names, types and sizes. Never what is in them. Besides the folders
you scan, it opens the system's own font files, to set its interface in the
system font. [Privacy](./privacy) lists all of it.

## Where are the settings?

There are none, on purpose: a settings file would be something left behind.
The view options and the theme apply at once and are never saved, and the look
of the window — the font, the symbols, and in the *System* theme the accent
colour — comes from macOS.

## Can I change the colours of the map?

Yes: **Theme** in the toolbar's `…` menu has seven sets of colours, each shown
as the map in miniature. A click picks one, and the map changes behind the
menu. [Themes](../guide/options#themes) says what each one is.

## Does it work on an Intel Mac?

There is an Intel build. It is built and tested on an Intel macOS runner by the
release workflow, but it has not been confirmed on an Intel Mac itself yet —
reports are welcome.

## What about Windows and Linux?

Not today: snout is a macOS application, and it does not build anywhere else.
Much of it is written to be portable, and a port is the contribution the
project would most like to have.
[Windows and Linux](../contributing/windows-and-linux) says what it takes.

## Can it look at an external disk, or one on the network?

Any folder macOS lets it read: a USB disk, a mounted disk image. A disk on the
network is as quick as the server that answers, which is to say not very.

## Is it really free?

MIT. No account, no nag screen, no paid tier.

## How do I update it?

Take the archive of the new release, and replace `snout.app` with what is in
it. There is nothing to carry over. snout does not check for updates by
itself — it makes no network connection — so watch the repository for
releases. [Releases and updates](./releases) says it with the commands.

## Which macOS does it need?

12 or later, on Apple Silicon and on Intel. [Compatibility](./compatibility)
says what has been checked where, and by whom.

## Is there a version in my language?

Not of the interface: it is in English only. Names are shown in whatever
language they are in. These pages and the README are in English and in
Chinese.

## Is there a limit to what it can scan?

Not to the size of a disk. A few things are fixed: the list of the largest
files holds 50, a search lists its 200 largest matches, and a folder of more
than two million entries is left off there. [Limits](./limits) has every
number.

## How do I report a bug without showing my files?

Reproduce it on the demo disk (`snout --demo`) when you can. Check a screenshot
before you attach it. And `SNOUT_DEBUG=1` prints the paths you scan, so read
its output before you post it.

## Can I get a file back from the Trash?

Yes, as with anything else in the Trash. The space is freed once the Trash is
emptied — which is also when there is no going back.

## How do I remove snout?

Put `snout.app` in the Trash; there is nothing else of it. macOS's own note
that you once granted it Full Disk Access is under *System Settings → Privacy
& Security*, and goes with the **−** button.

## How is it different from DaisyDisk, GrandPerspective or ncdu?

In one table, in the README:
[snout and the others](https://github.com/sanbuphy/snout#snout-and-the-others).

## Why "snout"?

A snout sniffs out what is hidden. This one sniffs out what is taking the
space.
