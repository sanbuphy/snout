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
carries the same keys. But the keys that act on a cell — `Enter`, `⌘↓`,
`Space`, `⌘C` — act on the cell *under the pointer*. Without a mouse there is
search (`⌘F`; `Enter` goes to the largest match, ringed on the map), `Esc` to
come back out, `⌘R`, `⌃⌘S`, full screen and the menu bar — and no way to choose
which folder to go into. Moving from cell to cell with the arrow keys is
[#4](https://github.com/sanbuphy/snout/issues/4), the first thing on this list.

## Text

Its size follows the display's scale — crisp on Retina — and cannot be made
larger in the app: there are no settings. It is the system font, at the sizes
macOS uses for its own interface.

## VoiceOver

The window is drawn by snout itself, every frame, as one image. macOS is given
the standard controls it is built from — the text fields among them — but what
snout draws itself carries no name: the toolbar's buttons, the sidebar's rows,
the menus, the rows of the contents browser, the buttons of the dialogs. And
the map has no text form for a screen reader to read. That is
[#5](https://github.com/sanbuphy/snout/issues/5), and reports from people who
use VoiceOver are what it needs most.

## Say what is missing

[Open an issue](https://github.com/sanbuphy/snout/issues/new?template=feature_request.yml)
with the `accessibility` label — what you need, what you tried, and what
happened. A screen reader other than VoiceOver, a larger text, a key that is
not there: all of it belongs there.
