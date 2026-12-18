---
description: The demo disk behind every picture, and how the animations and the stills of the README are made.
---

# The demo disk and the pictures

Two things in this repository answer to *demo disk*, for two different jobs.
These pages keep them apart by name: the **demo disk** is the one made up in
memory, the **test tree** the one of real files.

## The in-memory demo disk

`snout --demo` opens a disk that snout makes up in memory: 368,033 files in
67,688 folders — Xcode, caches, a photo library, virtual machines, a few
Chinese and Japanese folder names — the same ones every time. It is read the
way a tree on disk is read, folder after folder, so the interface behaves
exactly as it does on a real disk; but nothing is read, and nothing done to it
— *Move to Trash* included — touches a file.

It is `src/demo.rs`, with its tests. It is for trying snout out, for
reproducing a problem without a path of yours in it, and for every picture.

A file type or a folder that is missing from it is welcome — with a test in
the same file.

## The test tree

```sh
python3 scripts/demo_tree.py DemoDisk --scale 0.1
```

builds the test tree — real files out of APFS clones, which takes next to no
 disk space. The self-test and the bench need a disk to read; this is that disk.
[Tests and checks](./testing) says where it is used.

## The pictures in the README and in these pages

Every animation and every still is a recording of the real interface, and all
of them are made on the in-memory demo disk — so no file of yours, or of
anyone's, can be in a picture.

`snout --showcase SCENE --demo` replays one feature in a window of snout's own
— it moves a pointer it draws itself, clicks and types — and:

```sh
python3 scripts/make-pictures.py              # every animation, every still
python3 scripts/make-pictures.py gif zoom     # one of them
python3 scripts/make-pictures.py stills dark-menu
```

plays the scenes and records that window, and nothing else on screen, into
`docs/gif/` and `docs/screenshots/`. It needs Pillow, a release build, and
screen-recording permission. Run it when a change makes the interface look
different, and look at every picture before you commit it.

Where the pointer of the Mac happens to rest is in none of the pictures: a
scene moves a pointer snout draws itself, and while a still is taken the
pointer is taken to have gone. A still comes out the same wherever it is.

**Never make a picture on a real folder.** The picture shows whatever the
window shows: a real folder would put your paths in the repository.

The script refuses to try: it plays the Trash scene nowhere but on the demo
disk, or on a throwaway tree — one under the temp folder, or in `/tmp` — and it
keeps nothing in a file but the picture.

## The app icon

The icon is not a file of pictures. `src/icon.rs` draws it, in software, at
whatever size is asked for: a squircle that turns from indigo to violet,
holding six glazed tiles — a treemap in miniature, laid out by the treemap's
own code. Each size is drawn for itself: at 16 and 32 px the tiles lie on
whole pixels and none of the highlights is drawn, from 80 px each tile has its
specular line, its side and its shadow. One function gives the window its icon
off macOS, the Dock and the About panel theirs, the bundle its `.icns` — ten
sizes, by `scripts/make-app.sh` — and the documentation its own:

```sh
./target/release/snout --write-icon docs/public/icon.png --icon-size 256
```

is the icon of the README and of this site, the tab and the corner of the
page. The social preview and the `scan` animation show it as well — the
animation opens on the first screen, where the icon stands. When the icon
changes, make all of these again; its tests are in the file that draws it.

## The social preview

`assets/social-preview.png` is what GitHub shows beside a link to the
repository — on a card in a chat, in a search result. It is the app's icon,
its name, and a still of the demo disk:

```sh
python3 scripts/make-social-preview.py
```

makes it from `docs/screenshots/dark-overview.png`; make it again when that
still changes, or the icon. GitHub takes it by hand, under Settings → General →
Social preview: its API has no door to it.

## The picture of a link to these pages

`docs/public/share.png` is what a link to the documentation turns into on a
card — in a chat, in a post. It is a copy of `docs/screenshots/light-overview.png`,
and the picture script makes it again whenever it makes that still.

## A new scene, or a new still

Both are defined in `src/app/showcase.rs`: the scenes in `SCENES`, the stills
in `stills()`. Add one there, then add its name to `SCENES` in
`scripts/make-pictures.py` — and make the picture.
