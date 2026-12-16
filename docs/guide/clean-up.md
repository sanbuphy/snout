# Freeing space, safely

![Asking before moving a file to the Trash](../screenshots/dark-trash.png)

The map shows what takes the space. Getting rid of it goes through macOS, and
through a question first: snout does nothing to a file unless you say so.

## Move to the Trash

Right-click a file or folder — on the map, or on its row in the
[contents browser](./contents) — and choose **Move to Trash…**. A dialog says
what will go; only **Move to Trash** does it.

- It goes to the **Trash**, by the system's own API. You can put it back from
  there. The space is freed once the Trash is emptied.
- The map updates in place. There is no rescan.
- snout never deletes a file for good, and it does not script the Finder:
  macOS never asks you to let it control the Finder, and the file's path is not
  handed to another process.

## Open a file

Double-click a file, or right-click and choose **Open**. Both ask first; only
after **Open** in the dialog does the file open, with its default app.

## Reveal in Finder

Right-click and choose **Reveal in Finder** to see the file or the folder,
selected, in a Finder window.

## Copy path

Puts the full path on the clipboard, and says so in the status line. A path is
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
