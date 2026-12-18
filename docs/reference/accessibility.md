---
description: 'snout with VoiceOver, and with the keyboard alone: every control named, the map as a list, and every key.'
---

# Accessibility

What there is, what there is not, and where to say what is missing.

## Motion

**Reduce Motion** — in System Settings → Accessibility → Display — is
followed. With it on, the map goes from one view to the next without the zoom
animation, and the ring that marks a located file is steady instead of
pulsing. A double-click is two clicks within the interval macOS itself sets.

## Colour

The map gives every kind of file a colour of its own, and says the same thing
in text: a cell's label carries its name, its size and its share; the legend
under the map names each colour; a tooltip gives the details of whatever the
pointer is on. The **Graphite** theme drops the colours altogether, for anyone
who would rather not have them. Dark and light follow the system.

## The keyboard

The shortcuts are on [Keyboard and mouse](./shortcuts), and the menu bar
carries the same keys. The map can be walked without a mouse:
[*From the keyboard*](./shortcuts#from-the-keyboard) says how. In short,
`Tab` brings the keyboard to the map — onto the largest item, or onto the
cell the pointer is over — and the arrow keys go from cell to cell, the
nearest one in that direction, across the border of a folder as across
that of a file. The cell the keyboard is on is ringed; `Enter`, `⌘↓`,
`Space`, `⌘C` and `⌥⌘C` act on it; the status bar names it, with its size
and its share of the view. A folder is entered and left with the keyboard
still on the map, and a search ends with the keyboard on its largest
match. `⌘⌫` moves the ringed cell to the Trash after a question, and that
question is answered from the keyboard as well — `Enter` or `Space`
chooses, `Tab` and the arrows move, `Esc` cancels — with the keyboard
starting on **Cancel**, never on the button that cannot be undone
([dialogs](./shortcuts#dialogs)). The right-click menu opens with `⌃⏎`,
the key macOS gives the right-click, is walked with `↑` `↓` and answered
with `Enter` — and each of its items names the key that does the same:
`⌘2` for the list, `⇧⌘R` for the Finder
([the menu](./shortcuts#the-right-click-menu)). The Contents window is
walked from the keyboard as well: `↓` `↑` move a lit row, `Enter` goes into
the folder it names, `Tab` reaches its sort headers and *Back*, and `⌘F`
its filter ([the contents browser](./shortcuts#the-contents-browser)). All
of it is checked by the self-test, off screen and in a window with the keys
pressed.

Every other control can be reached from the keyboard as well. From nowhere,
`Tab` — or `⇧Tab` — brings the keyboard to the map, the first stop. `Tab`
again goes on through the window, in the order a screen reader reads it: the
sidebar from the top, the edge of the sidebar, the toolbar from the left, the
legend under the map — and round to the map; `⇧Tab` goes back the same way.
The control the keyboard is on has the focus ring, and `Enter` or `Space`
presses it. A list that is one stop — the largest files, the results of a
search, the legend, the history — is walked with the arrow along it; on the
edge of the sidebar `←` and `→` move it; `Esc` leaves a control without
moving the view. The keyboard stays on its control while the window changes
about it — the sidebar hidden or shown, a notice come up above it. The ring
is drawn by snout itself, as everything else in the window is: none of it is
a macOS control, so there is no ring of the system's to show.
[*From the keyboard*](./shortcuts#from-the-keyboard) has it in a table.

What is still missing: nothing that is known of, under the keyboard. A control
`Tab` cannot reach, or a place where the ring is not drawn, belongs in
[an issue](#say-what-is-missing).

## Text

Its size follows the display's scale — crisp on Retina — and cannot be made
larger in the app: there are no settings. It is the system font, at the sizes
macOS uses for its own interface.

## VoiceOver

The window is drawn by snout itself, every frame, as one image — so none of it
is a macOS control, and macOS would be given a picture and the text fields.
Every control snout draws by hand is now given a role and a name, through the
interface toolkit's accessibility tree, which is built only while a screen
reader is asking for it:

- **The toolbar**: *Back*, *Forward* and *Up One Level*, under *History*; *Show
  Sidebar* or *Hide Sidebar*, by which of them it does; the search field — a
  search field, told what `Enter` does — and its *Clear Search*; *More
  Options*; and where one is, a button for each folder, saying where it leads.
- **The sidebar**: *Folder to scan*, *Choose a Folder…* and *Scan*; the
  favourites; each place's row — its name, its size, how its scan stands, how
  many files and folders — with *Rescan …* and *Remove … from the window*,
  which are drawn under the pointer only and are there for VoiceOver all the
  while; the largest files, each with its path; and the legend, each kind with
  its size and whether it is highlighted.
- **The map**, which has no text of its own, is a list called by the folder —
  *Map of Downloads*. First in it is *Show this folder as a list*, the same as
  `⌘2`; then the fifty largest cells in view, largest first, each by name,
  size and share — *Movies, 42.5 GB, folder, 38% of this view* — with its path.
  To press a cell is to click it: a folder is opened, a file is selected.
- **The menus**: the right-click menu is a menu called by what it is the menu
  of, each item named and followed by the key that does the same; the `…` menu
  is *More Options*, with what is on or off, and the looks and the themes as
  groups of choices, the one in use selected. The menu bar is macOS's own.
- **The dialogs** are alerts, called by their question and said aloud as they
  open, with *Move to Trash*, *Open* and *Cancel* by name — *Cancel* the
  default where what the other one does cannot be undone.
- **The Contents window**: *Close*, the filter, the sort headers, and every row
  by name and size, with its path.
- **The status line** says aloud what it comes to, each new thing once — not a
  progress figure every frame; and the notice of a scan that failed is said as
  it appears.

What is verified, and by whom: **nobody who uses VoiceOver has tried it
yet.** What the self-test checks, on every change, is what macOS is *given*.
Off screen it has the tree built as a window's would be, and reads it on every
frame of the pass: a control in it without a role or a name fails the run — so
a button added without a name is caught before it ships. The last steps of
that pass press controls the way VoiceOver does, with the event macOS sends,
and look for what each does: the way in to the list, a cell of the map, *Up
One Level*, a largest file's row, an item of a menu, a theme, a search result,
*Cancel* in a dialog. What VoiceOver makes of all this — the order it reads
in, how it says a cell, whether the status line is spoken over a menu — cannot
be checked from here: that is [#5](https://github.com/sanbuphy/snout/issues/5),
and reports from people who use VoiceOver are what it needs most.

## Say what is missing

[Open an issue](https://github.com/sanbuphy/snout/issues/new?template=feature_request.yml)
with the `accessibility` label — what you need, what you tried, and what
happened. A screen reader other than VoiceOver, a larger text, a key that is
not there: all of it belongs there.
