---
description: 'The view options and the appearance: files, free space, the sidebar, dark and light, and the seven themes.'
---

# View options and appearance

![The view options menu](../screenshots/dark-options.png)

Open the toolbar's `…` menu — or the **View** menu of the menu bar, which
holds the same:

- **Show Files** — lay out files as tiles. Off, only folders are laid out: the
  structure of a disk without its noise.
- **Show Free Space** — the volume's unused space as a hatched block next to a
  whole-disk scan.
- **Appearance** — **System**, **Light** or **Dark**. System follows what is set
  in System Settings.
- **Theme** — seven sets of colours for the map and the accent. A swatch shows
  each one as the map in miniature; the menu stays open, so the map can be seen
  changing behind it. [Themes](#themes) says what each one is.
- **Merge Items Smaller Than** — **Off**, **4 px**, **8 px**, **16 px** or
  **32 px**. An item that would get less than that on a side is drawn in a
  dotted block with its siblings. Raise it and the names stand out; lower it
  and more of the map is drawn one item at a time.

They apply at once, and they are never saved: snout leaves nothing behind. A
new window starts the way every window does — files shown, free space shown,
the system's appearance, the *System* theme.

## Themes

A theme is the colour of every kind of file on the map, a tint of the map's
own ground — and, for four of them, the accent colour. Seven come with snout:

| Theme | The map | The accent |
|---|---|---|
| **System** | a colour per kind of file, as it has always been | the one picked in *System Settings* |
| **Pastel** | the System hues, softened | the system's |
| **Vivid** | the System hues, at full strength | the system's |
| **Ocean** | blues and teals, on a ground that leans to navy | blue |
| **Autumn** | amber, red and olive, on a warm ground | orange |
| **Berry** | violets and magentas, on a plum ground | purple |
| **Graphite** | greys only, ten steps of them | grey |

Every theme comes in both appearances. The sidebar, the toolbar and the dialogs
stay as macOS draws them: a theme colours the map, and what is drawn in the
accent colour — buttons, a selection, the focus ring.

<div class="themes">

![The demo disk in the Ocean theme](../screenshots/dark-ocean.png)

![The demo disk in the Autumn theme](../screenshots/dark-autumn.png)

![The demo disk in the Berry theme](../screenshots/dark-berry.png)

![The demo disk in the Graphite theme](../screenshots/dark-graphite.png)

</div>

*Ocean, Autumn, Berry and Graphite, in the dark appearance.*

On the command line, `--style NAME` picks the theme for one run, and `--theme
light` or `--theme dark` the appearance — that flag was named before there were
themes, and keeps its name.

## The rest of the look

The system font and SF Symbols come from macOS; there is nothing to set. So
does the accent colour, in the themes that wear the system's.

So is *Reduce Motion*, from System Settings → Accessibility → Display: with it
on, the map goes from one view to the next without the zoom, and the ring
around a located file is steady instead of pulsing. A double-click, in the
same way, is two clicks within the time macOS itself gives them.
