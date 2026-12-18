---
description: 'How to read the treemap: what a rectangle is, what the colours say, the dotted blocks of merged items, and the free space.'
---

# Reading the map

![A whole disk as a treemap, dark mode](../screenshots/dark-overview.png)

Every file is a rectangle, and its area is the space the file occupies on
disk. A folder is the rectangle that its files and subfolders divide up
between them. So the largest thing on screen is the largest thing on disk —
and the rest of this page is about the few conventions that make it readable.

## Area is space on disk

The space is what the file system has allocated for the file — the blocks it
takes up, the number `du` prints — not its logical size. A sparse 100 GB disk
image with 3 GB in it is a small rectangle.
[How sizes are counted](../reference/sizes) has the cases that work the way
`du` works, on purpose.

## Colour is the kind of file

Each kind of file has a colour: images, video, archives and disk images,
audio, code and text, apps and binaries, fonts, documents, data and databases;
everything else is *Other*. The **legend** in the sidebar names them, largest
first, with each one's total. Click one to highlight its files on the map —
[File types](./file-types).

## Folders have a bar; files have a name where it fits

A folder's name sits in a bar along its top edge. A file's name is drawn only
where there is room for it: a rectangle too small for that is still the right
size, only nameless. Hover for the name.

## The dotted blocks

Siblings too small to read are not drawn one by one. They are merged into one
**dotted block**, so the readable names stand out instead of drowning in
noise. Hover one for what it holds: how many items, how much in all, and the
largest few. [View options](./options) sets how small is too small.

## Free space, to scale

On a whole-disk scan, the volume's unused space sits next to the files as a
hatched block, to scale. The map then adds up to the whole disk, and you see at
a glance how much of it is simply empty. Hover it for the amount.

## Hover, for the details

Anything on the map shows, on hover: its size, its share of the view, how many
files and folders are inside, and the largest of them. An empty folder says so.
