---
description: 'The legend of file kinds: what each colour is, and how to highlight every file of one kind on the map.'
---

# File types

![Clicking Video in the legend highlights every video file](../gif/types.gif)

The legend in the sidebar names each kind of file by its colour and its total
— *Images 81.1 GiB*, *Video 64.2 GiB* — largest first.

Click one, *Video*, and every video file on the map is highlighted, wherever on
the disk it is: so you see whether that space sits in one folder or is spread
all over. Click it again, and the highlight is gone.

## What decides a file's kind

Its extension. A folder has a kind only when it is a macOS package — an `.app`
is an app, a `.photoslibrary` is a document; every other folder counts as
*Other*, and its files are what they are. The ten kinds, how a kind is
decided, and every extension on the lists:
[File types](../reference/file-types).

A kind of file that snout does not know yet is welcome: it goes into the table
in `src/kind.rs`, with a test. [Ways to contribute](../contributing/) lists
this and the other small ones.
