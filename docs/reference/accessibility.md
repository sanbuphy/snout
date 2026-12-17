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

What is still missing:

- **No keyboard focus ring anywhere else.** The toolbar's buttons and the
  sidebar's rows are reached by the pointer; the text fields take the
  keyboard with a click or `⌘F`.

## Text

Its size follows the display's scale — crisp on Retina — and cannot be made
larger in the app: there are no settings. It is the system font, at the sizes
macOS uses for its own interface.

## VoiceOver

The window is drawn by snout itself, every frame, as one image. macOS is given
the standard controls it is built from — the text fields among them — but what
snout draws itself carries no name: the toolbar's buttons, the sidebar's rows,
the menus, the rows of the contents browser, the buttons of the dialogs —
ringed though the keyboard's one is. Nor has the map a text form of its
own: the status bar names the cell the keyboard is on, as a label, and
whether VoiceOver reads it there has not been verified. That is
[#5](https://github.com/sanbuphy/snout/issues/5), and reports from people who
use VoiceOver are what it needs most.

## Say what is missing

[Open an issue](https://github.com/sanbuphy/snout/issues/new?template=feature_request.yml)
with the `accessibility` label — what you need, what you tried, and what
happened. A screen reader other than VoiceOver, a larger text, a key that is
not there: all of it belongs there.
