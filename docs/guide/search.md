---
description: 'Search every name on the disk as you type: the matches come largest first, and are outlined on the map.'
---

# Search

![Searching for vmdk: the matches listed largest first, outlined on the map, Enter jumping to the top one](../gif/search.gif)

Press `⌘F` and type. Snout looks for the text in the name of every file and
folder that was scanned, wherever in the name it occurs and whatever the case:
`vmdk` finds `Virtual Disk-03.vmdk`.

The results drop down under the field, largest first, each with its size and
its path. Every match that is on the map gets an amber outline, so you see at
a glance whether the hits sit in one folder or are all over the disk.

- **`Enter`** goes to the largest match, and clears the search.
- **A click on a result** goes to it.
- **`✕`** in the field clears the search, and the outlines with it.
- **`Esc`** clears the search and keeps the cursor in the field, ready for the
  next one; pressed again, it leaves the field.

The list holds the 200 largest matches, largest first
([Limits](../reference/limits)).

While a scan is still reading, the list says its matches are *so far*; after
a scan was stopped, it says they are in what was read. A search that finds
nothing says that too, and why — and offers **Rescan** when there is more to
read.

Search looks at names, not at paths and not at what is in a file. A path of
yours is in the results all the same — think twice before you screenshot a
search.
