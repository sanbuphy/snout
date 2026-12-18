---
description: 'Freeing space without losing anything: the Trash, the confirmation, and what can be taken back.'
---

# Freeing space, safely

![Asking before moving a file to the Trash](../screenshots/dark-trash.png)

The map shows what takes the space. Getting rid of it goes through macOS, and
through a question first: snout does nothing to a file unless you say so.

## Move to the Trash

Right-click a file or folder — on the map, or on its row in the
[contents browser](./contents) — and choose **Move to Trash…**; or, with the
pointer or the keyboard on it, press `⌘⌫`. A dialog says what will go;
only **Move to Trash** does it. It can be answered
[from the keyboard](../reference/shortcuts#dialogs): the keyboard starts on
**Cancel**, and `Tab` moves it to **Move to Trash**.

- It goes to the **Trash**, by the system's own API. You can put it back from
  there. The space is freed once the Trash is emptied.
- The map updates in place. There is no rescan.
- snout never deletes a file for good, and it does not script the Finder:
  macOS never asks you to let it control the Finder, and the file's path is not
  handed to another process.

## Open a file

Double-click a file, right-click and choose **Open**, or press `Enter` with
the pointer or the keyboard on it. All ask first; only after **Open** in
the dialog does the file open, with its default app.

## Reveal in Finder

Right-click and choose **Reveal in Finder** — or press `⇧⌘R` with the pointer or
the keyboard on it — to see the file or the folder,
selected, in a Finder window.

## Look without opening

Hover a file or folder and press `Space`, or right-click and choose **Quick
Look**: macOS's own panel shows it, as the Finder does, and nothing is opened.
`Esc` closes the panel.

## Copy

Hover a file or folder and press `⌘C`, or right-click and choose **Copy**. It
goes on the clipboard the way the Finder's *Copy* puts it there, to be pasted
into a Finder folder with *Paste*; nothing moves until you do.

## Copy path

Hover it and press `⌥⌘C`, or right-click and choose **Copy path**. The full
path goes on the clipboard as text, and the status line says so. A path is
personal data — think before you paste it anywhere public.

## Before you throw anything away

- **A clone frees nothing.** On APFS, a copy made by the system — *Duplicate*
  in the Finder, or a build tool's copy — can share its blocks with the
  original and still report its full size. Two clones of a 1 GB file show as
  2 GB; deleting one frees nothing. [How sizes are counted](../reference/sizes)
  says which is which.
- **snout has no list of files it protects.** It asks once, then does what you
  confirmed. macOS itself refuses to let some things go — but treat `/System`,
  `/Library` and what is in `/Applications` with care, and leave the Trash as
  it is until you are sure.
- **When in doubt, leave it.** The map will still be there.
