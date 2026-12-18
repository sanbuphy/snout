# Changelog

All notable changes to snout are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versions follow
[SemVer](https://semver.org/).

## [Unreleased]

### Added

- **Ten pages of the documentation**, in English and in Chinese. For whoever
  uses snout: every menu of the menu bar, with its key; the ten kinds of
  file, with every extension on the lists; every number snout is built with,
  and what happens at each; what it runs on, and what has been checked where;
  releases and updates — what a release holds, how to check a download, how
  to update; security — what snout can and cannot do, what it asks macOS
  for, how to report a weakness; and diagnostics — what to gather before a
  report. For contributors: the architecture, the conventions, and the
  governance. Every page says what it is in one line now; the picture of a
  link to a page is served by the site itself; and a page that is nowhere
  has one of its own, in both languages.

### Fixed

- **The command line's page said `--help` printed everything**, and it did
  not: the program's help had left out `--selftest` and three of the
  environment variables. It says them now — see below — and the page has
  what it lacked: the exit status in full, the three options of the project's
  own scripts, and the range each environment variable takes.
- **The notice of an internal error says where the details are.** It sent to
  the footer of the sidebar; the count and the messages are in the status
  bar, at its right end.

- **The showcase takes no notice of the Mac's own pointer.** A scene of
  `snout --showcase` moves a pointer snout draws itself, and a still is a
  state put in by code; but the pointer of the Mac was read as well, so
  whatever it happened to rest on was hovered in the picture — a tooltip over
  the legend in the README's overview, for whoever's pointer rests there. It
  is kept out of what a frame is given now, and every still comes out the
  same wherever the pointer is. The stills are as they were; the six
  animations are made again, with all that 0.3.1 shows — the legend's
  highlight among it.

### Changed

- **A self-test that hangs in CI is stopped after eight minutes**, with what
  it had said printed — not held to the job's limit of 45 minutes, at the end
  of which there is no log to say where it stood. A pass takes under two
  minutes on a runner. One hung once, on a runner that was well the next
  moment; nothing in what ran had changed.
- **`snout --help` lists every variable it reads**, and `--selftest`, which
  the documentation had and the program did not say.

## [0.3.1] — 2026-12-18

VoiceOver is given every control by name, and the map as a list. `Tab`
reaches the whole window, the focus ring on every control it is on. A scan
is never stopped on its own while somebody is at the window — the status bar
says what it waits for, with Stop and Rescan beside it. And the app has a new
icon.

### Added

- **Every control is named for VoiceOver, and the map has a text form.** The
  window is one image snout draws, and of it macOS was given the text fields
  and little else. Each button, row and item drawn by hand is given to macOS
  now with a role and a name: the toolbar's buttons, the search field as a
  search field; the sidebar's rows — a place with its size and how its scan
  stands, a largest file with its path — and the two buttons of a place that
  until now existed only under the pointer; the menus, each item followed by
  the key that does the same; the rows of the Contents window; the buttons of
  the dialogs, which are alerts now, called by their question and said aloud
  as they open. **The map is a list** called by the folder — *Map of
  Downloads* — with first the way to the folder as a list, then the fifty
  largest cells in view, each by name, size and share of the view; to press
  one is to click it. **The status line is read aloud** as it changes, each
  new thing once. None of it is built while no screen reader asks. What macOS
  is *given* is checked by the self-test off screen, on every frame — a
  control without a role or a name fails the run — and its last steps press
  controls the way VoiceOver does. Nobody using VoiceOver has tried it yet:
  [#5](https://github.com/sanbuphy/snout/issues/5) stays open for that.
- **The rest of the window from the keyboard.** `Tab` brought the keyboard to
  the map, and to nothing else: the toolbar's buttons and the sidebar's rows
  were the pointer's. From nowhere `Tab` — or `⇧Tab` — still brings it to the
  map, the first stop; `Tab` again goes on through the window, in the order a
  screen reader reads it: the sidebar from the top, the edge of the sidebar,
  the toolbar from the left, the legend under the map — and round to the map;
  `⇧Tab` goes back the same way. **The control the keyboard is on has the
  focus ring**, and `Enter` or `Space` presses it: a favourite, *Scan*, the
  sidebar's toggle, a location's row and its *Rescan* and *Remove*, the
  history's *Back*, *Forward* and *Up One Level*, the path, the search field,
  *More Options*, a kind of file in the legend. A list that would be many
  stops is one — the largest files, the results of a search, the legend, the
  history — walked with the arrow along it: `↑` `↓` through a column, `←` `→`
  along a row; on the other controls the arrows do nothing, as on macOS. The
  **edge of the sidebar moves with `←` and `→`**, further with `⇧`, where
  before it could only be dragged. `Esc` leaves a control without moving the
  view. The keyboard stays on its control while the window changes about it —
  the sidebar hidden or shown by its own toggle, a notice come up in the
  sidebar, the legend's coming back — which it would not before: a control's
  id depended on its panel's place among the others. The self-test walks the
  window off screen and in a window with the keys pressed on the keyboard.

### Changed

- **A new app icon**: a squircle that turns from indigo to violet, holding six
  glazed tiles — a treemap in miniature, laid out by the treemap's own code,
  largest first. The one before was a white square with six flat tiles. It is
  drawn in software as that one was, from one function, for the window, the
  Dock, the About panel, the Finder and the README — and each size is drawn
  for itself: at 16 and 32 px the tiles lie on whole pixels, a pixel of the
  body between them, and none of the highlights is drawn; from 80 px each tile
  has its specular line, its side and its shadow. The icon of the README and
  of the documentation, the social preview and the `scan` animation — which
  opens on the first screen, where the icon stands — are made again from it.

### Fixed

- **A scan was cancelled after 30 seconds in which the map did not grow — and
  its notice, *Use Rescan to retry*, said nothing of where to find one.** Three
  things keep a scan reading with nothing new on the map, and only the third is
  a fault: macOS asking whether snout may read a folder — as the first scan of
  Documents, of the Desktop or of a disk on the network begins — holds the scan
  until it is answered; a folder of very many entries was sent only once all of
  it had been read; and a disk waking up takes a moment. With somebody at the
  window a scan is never stopped on its own now. After two seconds without a new
  entry the status bar says what the scan is waiting for — *Waiting for
  ~/Documents to answer · 5 s* — and after eight it names the reason that is
  most often the case; **Stop** is there to end it. What a stopped scan read
  stays, and the status bar says the scan was stopped, with **Rescan** beside
  it until the place is read again. The notice before went away after nine
  seconds, and was in the sidebar — out of sight with the sidebar hidden.
  **Stop Scan** is in the File menu while a scan runs. A check, a bench or a
  scene, where nobody can answer, still stops a scan after 30 seconds.
- **A folder of more than 8,192 entries is sent as it is read**, a message at
  a time, and the folders found in it go to the other walkers at once: the map
  fills while the folder is being read, instead of nothing of it showing
  until all of it was in.
- **A search that found nothing showed nothing at all** — after a scan was
  cancelled, that was most searches. The list under the search field says *No
  matches* now — and, while a scan reads or after one was stopped, that it
  looked only in what was read, with **Rescan** to read the rest. With
  matches it says the same: *so far*, or *in what was read*.
- **Parts of one folder wait together.** A second batch for a folder not in
  the tree yet took the place of the first, and a folder sent in parts lost
  all but its last.
- **A stopped scan's held-back entries are let go**, as a finished scan's are:
  counted with the orphaned, not kept for a folder that never came.
- **The map says what is true of a view that holds nothing.** It said *This
  folder is empty* — of a place whose scan had brought nothing yet, of one
  whose scan was stopped before anything came, and of one macOS would not
  let snout read at all. It says *Reading this folder…* now, then the line
  about the stopped scan, and of a place that could not be read, that it
  could not.
- **A click on a kind of file in the legend highlights it again.** It has done
  nothing since 0.2.0: the highlight was worked out and never applied, and no
  check clicked the legend. It is applied — from the pointer and from the
  keyboard — and a check clicks it.
- **A text field shows that it has the keyboard.** The accent glow round the
  search field, the path field and the Contents window's filter has never
  been drawn: the frame asked for the keyboard by an id of its own, which the
  field inside it did not have, so only the caret said where the keyboard
  was. The field has that id now, and glows while it has the keyboard — and
  when `Tab` brings the keyboard to it.

## [0.3.0] — 2026-12-17

The interface is on egui 0.38. The map has themes, the keyboard reaches the
map, its menus and its windows, and the documentation has a site at
<https://sanbuphy.github.io/snout/>. `snout --demo` shows a disk made up in
memory, to try snout on.

### Added

- **Themes: seven sets of colours for the map and the accent**, under
  *Theme* in the toolbar's `…` menu — *System*, what snout has always worn;
  *Pastel* and *Vivid*, its hues softer and at full strength; *Ocean*,
  *Autumn*, *Berry* and *Graphite*, each with colours and an accent of its
  own. A swatch shows each one as the map in miniature; a click applies it
  behind the menu, which stays open to try another. None is saved, like
  every view option. `--style NAME` picks one on the command line.
- **The documentation site**, at <https://sanbuphy.github.io/snout/>: a guide
  to every feature, a reference — the command line, every shortcut, how sizes
  are counted, how fast, privacy, questions and answers — and guides for
  contributors, among them *Making snout faster* and what a port to Windows
  or Linux takes. In English and in Chinese. It is built from `docs/` by
  VitePress, published to GitHub Pages by the Docs workflow from every push to
  `main`, and its changelog is this file.
- **`snout.app` carries the licences of what it is made of**
  ([#10](https://github.com/sanbuphy/snout/issues/10)): snout's own, the
  third-party notices and the texts they point at — Inter's, Hack's, the
  Ubuntu Font Licence, the emoji marks', and the two of the vendored
  `getattrlistbulk` bindings — under `Contents/Resources/Licences`, in the
  layout of the repository, so that a link in the notices finds its file.
  A notice that points at a file the app does not carry fails the build.
  No release before this one carried any of them.
- **The demo disk: `snout --demo`.** A whole Mac's worth of files and folders
  — 368,033 files in 67,688 folders: Xcode, caches, a photo library, virtual
  machines, the system's own folders — made up in memory. Nothing is read from disk for it,
  and nothing done to it touches a file: *Move to Trash* takes the file out
  of the map and nothing is moved on the Mac, and *Open* and *Reveal in
  Finder* are greyed out. The window shows that disk and nothing else, and
  its Favorites lead into it. For trying snout out, and for every picture in
  this repository: a recording or a screenshot of the demo disk cannot show
  anyone's files.
- **The README shows the features in motion.** Six animated pictures and
  eight stills, all recordings of the real interface on the demo disk.
  `snout --showcase SCENE --demo` replays one feature in a window, with a
  pointer, click rings and key caps of its own; `scripts/make-pictures.py`
  records that window, and nothing else on screen. None of it is in the way
  in normal use: the pointer a scene moves is one snout draws itself, and
  nothing is sent to the system.
- **The Finder's keys over the map.** `Space` is Quick Look: macOS's own
  panel shows the file or folder under the pointer, without opening it. `⌘C`
  puts it on the clipboard as the Finder's *Copy* does, to be pasted into a
  Finder folder; `⌥⌘C` copies its path, as *Copy as Pathname* does. `⌘↓`
  goes into the folder under the pointer, the counterpart of `⌘↑`. The
  menu has *Quick Look* and *Copy* as well, and writes beside each item
  the key that does the same. `Enter` works from the keypad as well as
  from the keyboard.
- **`Esc` clears the search first.** With the cursor in the search field, it
  clears the search and keeps the cursor there, as it does in the Finder,
  and leaves the field the next time.
- **The menu bar**, as every Mac app has one: snout, File, Edit, View, Window
  and Help. View holds the view options of the `…` menu — files, free
  space, the sidebar, the appearance, the theme, the width below which
  items are merged — and *Enter Full Screen* (`⌃⌘F`); File has *Rescan* and
  *Close Window*; the Edit items live while the cursor is in a text field
  and work on that field; Help opens these pages, the discussions and the
  issue tracker.
  *About snout* shows the version, and the app's own icon — which a binary
  outside a bundle now has in the Dock as well.
- **macOS's *Reduce Motion* is followed.** With it on, the map goes from one
  view to the next without the zoom, and the ring of a located item is
  steady instead of pulsing. A double-click is two clicks within the
  interval macOS itself sets.
- **A page for when something goes wrong**, in the documentation; the README
  compares snout with DaisyDisk, GrandPerspective, OmniDiskSweeper, ncdu,
  the Windows tools and About This Mac; and the Chinese README is the
  English one again, section for section.
- **An Accessibility page** in the documentation: what there is — *Reduce
  Motion* followed, every colour also said in text, a theme without
  colours, the map from the keyboard — and what there is not, with an
  issue for each: the menus and the dialogs by keyboard
  ([#7](https://github.com/sanbuphy/snout/issues/7)) and names for
  VoiceOver ([#5](https://github.com/sanbuphy/snout/issues/5)).
- **The map from the keyboard.** `Tab` brings the keyboard to it — onto
  the largest item, or onto the cell the pointer is over — and `←` `→` `↑`
  `↓` go from cell to cell: the nearest one in that direction, across the
  border of a folder as across that of a file. The cell the keyboard is on
  is ringed, the status bar names it with its size and its share, and
  `Enter`, `⌘↓`, `Space`, `⌘C` and `⌥⌘C` act on it — a folder can be found,
  entered, looked at, copied and left without a mouse. The pointer takes
  the keyboard back as soon as it moves onto a cell. The map is also the
  first widget `Tab` can come to: before, `Tab` put the keyboard on
  whichever button came first, and the map's keys stopped working until
  `Esc`. [#4](https://github.com/sanbuphy/snout/issues/4)
- **`⌘⌫` moves the ringed cell to the Trash — after asking.** The dialog
  that asks can be answered without a mouse: `Enter` or `Space` chooses
  the button the keyboard is on, `Tab` and the arrows move to the other,
  and `Esc` is Cancel. The keyboard starts on **Cancel** there — moving
  to the Trash cannot be undone, so it is never the button `Enter` finds
  first — and on **Open** in the dialog that opens a file. Opened with
  the pointer, a dialog's `Enter` chooses the button that stands out, as
  macOS's own alerts do: **Cancel** for the Trash, **Open** to open. When
  the cell the keyboard is on is the one that goes, the keyboard stays
  on the map, on the largest item left. This is the first half of
  [#7](https://github.com/sanbuphy/snout/issues/7); the menus themselves still take the mouse.
- **The right-click menu from the keyboard.** `⌃⏎` — the key macOS gives
  the right-click — opens it for the ringed cell, with its first item
  lit; `↑` and `↓` walk it to the next item that can be done, round the
  ends, `Enter` chooses and `Esc` closes. Opened with the pointer, it is
  walked the same way once an arrow key lights an item. Every item now
  names, at its right, the key that does the same — and the two that
  had none have one, after the Finder: *List contents…* is `⌘2`, the
  Finder's key for its list view, and *Reveal in Finder* is `⇧⌘R` (the
  Finder's own is `⌘R`, which reads the location in again here).
  Everything the `…` menu does is in the menu bar's **View** menu, which
  the keyboard reaches as it does any Mac menu. That closes
  [#7](https://github.com/sanbuphy/snout/issues/7); what it still left
  open, the Contents window, is
  [#8](https://github.com/sanbuphy/snout/issues/8).
- **The Contents window from the keyboard.** `↓` and `↑` walk its rows and
  light one at a time — the list scrolls after the keyboard — `Enter` goes
  into the lit folder or marks the lit file on the map, `Tab` walks round
  to the sort headers and *Back*, and `⌘F` gives the keyboard to the
  window's own filter, which `↓`, `Enter` or `Tab` leave again and `Esc`
  clears before it closes the window. `Space`, `⌘⌫`, `⌘C`, `⇧⌘R` and
  `⌃⏎` act on the lit row, as on a ringed cell. A new sort or filter keeps
  the keyboard on the entry it was on. That closes
  [#8](https://github.com/sanbuphy/snout/issues/8): the map, the dialogs,
  the right-click menu and the Contents window are all reached from the
  keyboard now; what is left is in
  [the accessibility page](https://sanbuphy.github.io/snout/reference/accessibility).
- **`rust-version` in `Cargo.toml`: 1.95**, the oldest Rust that builds
  snout — it is egui's own since its 0.36. CI builds the crate with exactly
  that version on every run, so a dependency that needs a newer one fails
  there, with the update that brought it. The lock file keeps `parlance`,
  under egui's system-font provider, at 0.1.1 for that reason: its 0.1.2
  asks for Rust 1.96.
- **`cargo deny` reads the lock file on every change** (`deny.toml`): every
  crate the binary links carries a permissive licence and comes from
  crates.io; none has an open advisory or is a yanked version. CI builds
  the API reference with warnings as errors as well.

### Changed

- **The interface is on egui 0.38**, from 0.29 — every call moved by hand,
  and what compiles but behaves otherwise looked for
  ([#2](https://github.com/sanbuphy/snout/issues/2)). What shows: text is
  shaped and drawn by a new engine, with real kerning and ligatures, and
  Chinese input works in the search field and the Contents window's filter
  as it does in other apps; emoji come from the system's own font, in
  colour, where a name has them. A window that is covered or hidden gets no
  frame — snout draws nothing until its font is in, asks for one whole
  frame then, and is shown right after it, as before. The OpenGL fallback
  is gone: Metal is eframe's default, and every Mac that runs snout has it.
  Every picture in the README was made again.
- **The system font is handed over as macOS ships it.** The engine draws a
  variable font at the weights the interface sets — 400 for text, 600 for
  titles, in the optical size macOS sets interface text in — so the
  instancing step is gone, and `oxifont-subset` with it. The copy with
  digits of one width is made of three edits to the file, each measured:
  the ten digits take the widest one's advance (`hmtx`) *and its entry in
  the advances' variation table* (`HVAR`), and the kerning (`GPOS`) has no
  script to shape for — without the last, twelve of the hundred pairs of
  digits are pulled together by up to a quarter of a digit. A unit test
  lays out every digit and every pair through the engine itself, at both
  weights; with any one of the three left out, it fails.
- **The Contents window is 780 × 580 pt, as it was drawn to be.** On egui
  0.29 its contents ran 24 × 14 pt past that.
- **The self-test in a window stands on its own.** It asks for its frames
  while its window is covered, so nothing in front of it holds it up. What
  whoever is at the Mac does — the pointer, the keys, the modifiers, a file
  dropped on the window — is kept out of its frames before each frame
  begins, so a hand on the mouse no longer walks its checks off their
  cells, and the same key as the one the pass just pressed, pressed again
  by someone else, is kept out as well: one press and one release of its
  own key are let through, and nothing that repeats it. The menu bar shows
  nothing for as long as the pass runs. The pass checks both on itself. A
  cell it puts under the pointer for a key to act on stays there until the
  key has come: the map forgets a pointer it sees nothing of, every frame,
  and a key that took a frame longer found nothing. It hands its keys to
  its own window whoever is in front; the window need not be the one with
  the keyboard. A key that is not seen ends the run with one failure, not
  one for every check behind it, and says what became of it: how many
  frames passed, whether the gate let it through, what else those frames
  held — by kind, never what was typed — where the keyboard rested, and
  whether the map moved under it. Off screen it runs in a debug build as
  well.

### Performance

- **Measured against egui 0.29, a frame while the map fills in costs about
  an eighth more**: 2.2 ms against 1.9 on the M4 of *How fast*, 3.8 against
  3.5 at the 95th percentile — of the 8.3 ms a 120 Hz display allows, and
  with 0 of 562 frames over one refresh, 1 of 642 on `/System/Library`.
  Over a whole scan the interface's work is within a tenth of what it was:
  fewer frames fit, each applying more of the tree, and the text is shaped
  and drawn by a newer engine. Once the tree is in, frames cost what they
  did to a tenth of a millisecond; the first six, as the map appears, are
  heavier — up to 17 ms on the test tree, 25 on `/System/Library`, where it
  was 12. *How fast* has the new numbers, and the bench's `interface` is
  again the app's whole work in a frame, the tree's batches included.
- **The executable is 15.3 MB, where it was 11.6** — egui's text engine
  brings harfrust, skrifa and their Unicode tables. The copy in `snout.app`
  is stripped of its local symbols as it is wrapped (13.3 MB); the build
  keeps its own, for whoever reads a backtrace in it.
- **The contents browser draws faster.** It sorted and filtered its folder
  on every frame the window was open; the rows are kept now, and made
  again only when the tree, the folder, the filter or the sort has
  changed. A frame with the browser open on 3,195 rows: 0.70 ms before,
  0.51 ms after. The search results are no longer copied on every frame,
  and a block of merged small items no longer holds every item it was
  made of.

### Fixed

- **`←` took the keyboard off the map when the window was not the key
  one.** The map keeps the arrow keys to itself with a filter it hands the
  interface library — but it handed it over only while the map reported
  having the focus, which the library defines as *the widget has the
  focus and the window has the keyboard*. In a window without the
  keyboard the filter never came, and `←` moved the focus on to the
  sidebar, which takes the keyboard off the map. Nobody types into a
  window that is not key, so no one met it but the self-test, which hands
  its keys to its own window whoever is in front: whenever another app was
  in front, its own `←` failed. The filter follows the library's focus
  alone now.
- **The sizes' digits did not line up on a Mac whose system font could
  not be read**, where the embedded Inter takes over: its digits are
  proportional in the file, whatever a comment there said. They are made
  one width now, as the system font's are.
- **A font that said it wrote out no width at all** — a malformed one —
  gave its digits a nonsense width. It is left alone now, as every font
  that cannot be read is.
- **The Size header of the Contents window did nothing while the list was
  sorted by name.** It sorts by size now — largest first — from whatever
  order the list was in.
- **`Esc` with a question over the Contents window closed both.** It cancels
  the question, and only the question; the next `Esc` closes the window.
- **`Space` with the keyboard on the map also clicked the cell under the
  pointer.** The interface library reports `Space` and `Enter` as a click
  on whatever widget has the focus — the map, once `Tab` brought the
  keyboard there — and the map took it for the pointer's: a folder under
  a resting pointer was entered by a key meant to look at another cell,
  and a second `Space` over a file asked to open it. The map acts on the
  pointer's own clicks only.
- **A pointer resting on the map took the keyboard back** whenever the
  map changed under it — as it does when the keyboard enters a folder,
  or a search jumps into one. The pointer takes the keyboard when it
  moves onto another cell or clicks, and at no other time.
- **A filled button's title was drawn in the ordinary text colour.** On a
  blue button that is near-black in light mode — the sidebar's *Scan*,
  a dialog's default — and a destructive button's title was never red,
  in either mode. Each takes the colour meant for it: white on the
  accent, red for what cannot be undone.
- **A key pressed in the frame after the view changed** no longer looks
  up a cell of the view before: `Enter` indexed a list that had just
  been emptied.
- **A scanner batch whose folder was taken out of the tree while it was on
  its way** went back on the queue for good, with nothing ever applied. It
  is let go now and counted with the other dropped entries — and so are
  the batches held back for a folder that never came, once no scan is
  running.
- **The bulk reader** retried an interrupted read by calling itself; a
  signal that keeps coming would have grown the stack without end. It is
  a loop.
- **The documentation's home page** linked to four guide pages with
  addresses that worked from a developer's machine and were 404 on the
  published site. Each page now states its one address, the Docs workflow
  checks every link, and the pages say where their twin in the other
  language is.
- **"Open" in the right-click menu asks first**, as a double-click and
  `Enter` do. It opened the file at once.
- **`Enter` in the search field never went to the largest match.** The
  field gives the keyboard up as soon as `Enter` is pressed — in the same
  frame — and the jump waited for it to still have it. It now leaves the
  field and goes to the match, with the keyboard on it, as the page of
  shortcuts has said all along.
- **The third-party notices said `trash` was under MIT or Apache-2.0**; the
  crate declares MIT alone. The notices say so now, and name the list every
  crate's license has to be on (`deny.toml`).

### Security

- **`ttf-parser` is out of the lock file, and `deny.toml` names no
  exception any more.** It is the parser no one maintains
  ([RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192)).
  snout's own font reading had gone to
  [`read-fonts`](https://github.com/googlefonts/fontations) — the parser
  the advisory names — and with egui 0.38 its text engine brings crates of
  its own, so `oxifont-subset` and `ab_glyph` are gone too. That closes
  [#6](https://github.com/sanbuphy/snout/issues/6). The self-test measures,
  as the interface lays them out, that the digits of the sizes' font are
  all one width.
- **The documentation site is built with Vite 6.4.6.** VitePress 1.6 asks for
  Vite 5, which carries ten advisories that its line will not see fixed — one
  of them a remote-code-execution hole in the development server. Vite 6 is
  put in its place, and the site it builds is the same.
- **`url` 2.5.9**, where a nested `blob:` URL overflowed the stack of
  `Url::origin()`
  ([RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592)).
  It comes with egui. `cargo deny` found it — and three yanked versions the
  lock file held: `yoke-derive` 0.8.3, `owned_ttf_parser` 0.25.1 (with
  `ab_glyph` 0.2.32, which is built for it) and `pin-project-lite` 0.2.17.
  They moved on to 0.8.4, 0.25.3 (with `ab_glyph` 0.2.33) and 0.2.19, none
  of them yanked. `owned_ttf_parser` and `ab_glyph` have since left with
  egui 0.38 — as has the one advisory that stayed open, `ttf-parser`, which
  no one maintains ([#6](https://github.com/sanbuphy/snout/issues/6));
  nothing is excepted in `deny.toml` now.

## [0.2.3] — 2026-12-16

Releases are made by the repository's own workflow now, for both kinds of
Mac.

### Added

- **An Intel build.** A release holds `snout-macos-arm64.zip` and
  `snout-macos-x86_64.zip`. Each is built on a runner of its own kind and
  taken through the unit tests and the self-test before it is published.
  The Intel one has not been confirmed on an Intel Mac itself yet —
  reports are welcome.
- **The Release workflow.** Pushing a tag builds, tests and publishes. The
  tag, the version in `Cargo.toml` and the section of this file have to
  agree first (`scripts/release-gate.sh`), and the notes of the release
  are that section (`scripts/release-notes.py`). "Run workflow" on the
  Actions tab rehearses it without publishing. The steps are in
  `CONTRIBUTING.md`.
- **Sizes are checked before anything is published.** The workflow measures
  each build's byte totals against `du -l`, with both walkers, on a demo
  disk and on the runner's `/Applications`, Xcode included
  (`scripts/accuracy.sh`). A tree that changes while it is measured is
  reported as such, not as a mismatch.
- `SHA256SUMS` with every release, and a signed note of which commit and
  run made the archives.
- Dependabot checks the crates and the actions once a week.

### Changed

- CI runs with a read-only token and a time limit, takes the same
  self-test a release does, and pins the one third-party action it runs to
  a commit.

## [0.2.2] — 2026-12-16

### Performance

- **The index that finds a folder's node from its path keeps a hash of the
  path's parts, not the path** — about 19 bytes a folder instead of 110 —
  and checks every hit against the tree, so two paths that hash alike can
  never stand in for each other. The tree of `/System/Library` (165,000
  folders among 475,000 entries) takes 84 MiB where it took 103. It is
  also what took the long frames out of a scan. In a window on screen,
  three scans of each tree, the worst frame after the map has appeared went
  from 7.7–11.9 ms to 4.3–4.6 ms on the demo disk and from 20.6–22.6 ms to
  3.8–5.9 ms on `/System/Library`; frames over one refresh of a 120 Hz
  display went from 10 to 0 in 1,263. What is left is the six frames in
  which the map first appears, up to 12 ms once, as before.

### Fixed

- **The release archive holds the app and nothing else.** On the Mac that
  built it every file carries `com.apple.provenance`, and `ditto` stored it
  as a `._` twin beside each of the bundle's nine entries. Archive Utility
  folds the twins back on the way out; any other unzipper — `unzip` in a
  terminal included — leaves them inside the bundle, where they break its
  seal, and macOS calls the app damaged. `scripts/make-zip.sh` makes the
  archive without them and, before keeping it, unpacks it again with the
  plain `unzip` and compares what came out with what went in. The archives
  of 0.1.0 to 0.2.1 were made again the same way, from the files that were
  published: each one's are the bytes they were.

### Changed

- The self-test in a window ends by closing the window as its red button
  does, and the run fails if the program is still running five seconds
  later. "Close the window and it is gone" is checked now, not just
  promised.
- `snout --bench` in a window no longer counts the frames that show the
  window, and those in which the map first appears, as part of the scan;
  each has a line of its own.

## [0.2.1] — 2026-12-16

### Fixed

- **A rescan or a removed location no longer keeps its tree in memory.**
  Rescanning a location built a new tree and left the old one — every node,
  every name — allocated until the app quit: for a disk with a million
  entries, close to 100 MB per rescan. A tree that is replaced is given
  back now, its names first and then every 4 MB block of nodes it filled
  alone.
- The two buttons that appear on a location's row in the sidebar, Rescan
  and ✕, were made only while the row was hovered — and the row stopped
  counting as hovered the moment the pointer was over one of them. They
  blinked with every other frame, and every other click fell through to
  the row. They are steady now, and every click lands.
- `Esc` closed the contents window and zoomed the map out one level in the
  same keystroke. It now closes the window and nothing else.

### Changed

- The self-test sends `⌘`-shortcuts the way a window on macOS does, with
  `mac_cmd` set. It did not: the shorthand it used was never resolved, so
  `⌘F`, `⌘↑` and `⌘R` had never been tested by it. New checks drive a
  rescan from `⌘R`, one from the location's own button, and the removal of
  a location, all with real clicks and keystrokes, and count that nothing
  of the replaced trees is left. 166 checks, up from 104.
- In CI, the self-test step fails when the self-test fails. It took the
  exit status of the `grep` its output was piped through, so a failed
  check did not fail the build. The demo tree it scans is built outside
  the cached folder, where an earlier run's tree had come back with the
  cache and stopped the next one.

### Added

- A bug report form, a feature request form and a checklist for pull
  requests. Private vulnerability reporting is on: the form `SECURITY.md`
  points to exists now.

## [0.2.0] — 2026-12-16

### Changed

- **The interface looks like a Mac app.** A unified toolbar with the folder
  path in the middle and the search field on the right; a source-list
  sidebar with Favorites, Locations and the largest files; the system font
  (San Francisco, at the weights the interface uses, with digits that line
  up in a column); SF Symbols for every icon; the accent colour picked in
  System Settings, read the way it looks in dark and in light; and the
  measures macOS uses for controls, rows and windows. Dialogs are alerts,
  the right-click menu is a menu, the contents browser has the title strip
  of a window.
- The window opens on its first finished frame — fonts, colours and symbols
  in — instead of appearing first and filling in afterwards.
- View options live in the toolbar's `…` menu: Show Files, Show Free Space,
  Appearance (System / Light / Dark) and Merge Items Smaller Than. They
  apply at once and are never saved.
- The scanner runs one walker per core (it ran one and a half, up to 24).
  More walkers than cores did not read any faster and cost the interface
  thread: at 15 walkers the average frame took two and a half times what it
  takes at four, and the slow ones six.

### Performance

Measured with `snout --bench` on an Apple M4 (ten cores), on a demo disk of
481,471 entries. A frame while the scan fills the map, off screen:

| | 0.1.1 | 0.2.0 |
|---|---:|---:|
| Average | 9.0 ms | **4.8 ms** |
| 95th percentile | 22.9 ms | **15.1 ms** |
| Worst frame | 93.2 ms | **24.9 ms** |

In a window on screen — where macOS gives a process the priority it does
not get off screen — the same frames take 2.2 ms on average, 4.7 at the
95th percentile and 14.7 at worst, and 3 of 215 miss one refresh of a
120 Hz display. Once the tree is in, a frame with the pointer moving over
the map went from 0.66 to 0.48 ms, a relayout from 1.61 to 1.46, and a
search keystroke from 4.8 to 3.4 ms.

- The sorted order of a folder's children is remembered from one frame to
  the next and checked against the tree, instead of being sorted again
  every frame.
- Scan results reach the tree under a budget of 3 ms per frame, in order:
  no frame is monopolised, and no folder is ever shown half filled.
- The largest-files list, the totals per file type and the search results
  are extended as entries arrive, instead of being recomputed from the
  whole tree every frame; only a removal recomputes.
- Each node of the tree is exactly one cache line, and the arena hands them
  out in chunks that never move.
- The first colour, the first symbol and the font instances are asked for on
  a second thread while the window is being created. Symbols are drawn
  straight into a bitmap instead of taking the detour through TIFF and
  PNG: about 1 ms each instead of 10.

### Added

- `snout --bench PATH` measures what a frame costs: off screen with
  `--headless`, otherwise in a real window that opens, scans, zooms and
  closes by itself.
- `⌃⌘S` shows or hides the sidebar, as it does in the Finder.

## [0.1.1] — 2026-12-16

### Fixed

- **Back and forward work.** Going back pushed the view it was leaving onto
  the history once more and dropped the way forward, so Forward never had
  anything to go to and Back bounced between two folders.
- Search as you type never ran while a scan was filling the map: the short
  pause before each search was restarted on every frame that saw the new
  query, instead of once when the query changed.
- With the fast scanner, part of a folder's contents could be missing from
  the map: the list of what is inside had been cached while the scan was
  still reading that folder.
- `⌘[` and `⌘]` now go back and forward while the search field has the focus.
- Scanning a folder drew the whole disk's free space next to it, so a 13 GiB
  folder on a big disk was a thin strip beside the hatching. Free space is
  part of the picture only when the scan covers a whole disk or external
  volume; the folder's card still shows how full its volume is.

### Changed

- Moving a file to the Trash calls the system's own API instead of scripting
  the Finder: no "wants to control Finder" prompt the first time, no trash
  sound, no extra process — and it works where no one can answer a prompt.

### Added

- `snout --selftest --headless PATH` drives the interface off screen with
  real clicks, right-clicks, double-clicks and keystrokes. CI runs it on
  every change; `scripts/selftest.py` runs it before the windowed pass.
- The self-test puts back the file it moves to the Trash, so a run leaves
  nothing behind.

## [0.1.0] — 2026-12-16

First public release.

### Added
- Squarified treemap of any folder or whole disk, rendered on the GPU
  (Metal through wgpu, with an OpenGL fallback).
- Fast macOS scanner built on `getattrlistbulk`: about half a million
  entries per second, with results identical to `du -l` byte for byte.
  A portable `jwalk` engine is selectable with `SNOUT_WALKER=jwalk`.
- Progressive rendering: the map fills in while the scan runs.
- Several locations side by side, each with its volume's used/total bar.
- Search as you type (case-insensitive, ranked by size), largest-files list,
  file-type legend with click-to-highlight, contents browser.
- Click to zoom into a folder, back/forward/up history, breadcrumb, zoom
  animation.
- Right-click menu: Open, Reveal in Finder, Copy path, Move to Trash — with
  a confirmation, and the map updates in place without a rescan.
- Opening a file always asks first.
- Dark and light themes, follows the system by default. Chinese, Japanese and
  Korean file names render from the system fonts.
- Headless report mode: `snout --headless PATH`.
- Privacy by default: no logs, no history, no settings files, no network.
- `scripts/demo_tree.py` builds a disposable demo disk from APFS clones;
  `scripts/selftest.py` drives the real GUI through 21 checks and takes
  screenshots.

[0.3.1]: https://github.com/sanbuphy/snout/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/sanbuphy/snout/compare/v0.2.3...v0.3.0
[0.2.3]: https://github.com/sanbuphy/snout/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/sanbuphy/snout/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/sanbuphy/snout/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/sanbuphy/snout/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/sanbuphy/snout/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/sanbuphy/snout/releases/tag/v0.1.0
