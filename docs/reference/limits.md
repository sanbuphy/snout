---
description: Every number snout is built with — what the scanner reads at a time, what the window keeps, how long it waits — and what happens at each one.
---

# Limits

None of these is a setting: they are what snout is built with. Each is here
with what happens when it is reached.

## The scanner

| | Limit | At the limit |
|---|---|---|
| Scanner threads | one per core, from 4 to 16; or `SNOUT_WORKERS`, from 1 to 256 | a number outside the range is brought to the end nearest to it |
| Bytes read from a folder at once | 64 KiB; or `SNOUT_BULKBUF`, from 4 KiB to 4 MiB | the same |
| Entries of one folder per message to the window | 8,192 | a folder of up to 8,192 entries arrives in one message, once it has been read whole. A bigger one is sent as it is read, and the map fills while it is being read |
| Progress to the window | at most every 80 ms | — |
| Entries read from one folder | 2,000,000 | a stop against a folder that does not end: reading it ends there, and the folder counts as one that could not be read |
| Depth of a report on the terminal | 1 to 8 levels (`--depth`) | the same as the threads |

The two environment variables are for measuring, not for tuning: snout reads a
disk as fast as it can with the defaults. [The command line](./cli) has them.

## The window

| What | Limit | At the limit |
|---|---|---|
| **Largest Files** | 50 files | the 51st-largest file of everything scanned is not in the list. It is on the map all the same |
| Results of a search | 200 | the 200 largest matches are kept, largest first |
| The way back, and the way forward | 256 steps each | the step farthest away is forgotten |
| Width of the sidebar | 220 to 420 points; 268 to start with | with the keyboard on its edge, `←` and `→` move it by 8 points, by 32 with `⇧` |
| A folder with a name | at least 56 by 44 points | a smaller folder is drawn without its name |
| Height of a folder's name band | 16 points | — |
| A folder that shows what is inside it | at least 14 points | a smaller one is drawn as one block |
| A cell that is drawn | at least 1.5 points on a side | a thinner one is not drawn at all |
| Items merged into one block | those narrower than 4, 8, 16 or 32 points — 8 to start with — or none, with **Off** | the tail of a level is merged only when the level holds more than 12 items and at least 8 of them are below the width. The block keeps 16 of them, largest first, and its tooltip names up to 10 |
| Tooltip of a folder | its 8 largest children | — |
| The map read aloud | its 50 largest cells, as a list | [Accessibility](./accessibility) says how |
| Icon written by `--write-icon` | 16 to 2,048 points | the same as the threads |

The blocks of merged items are the dotted areas of the map:
[Reading the map](../guide/map) says what they are for.

## How long things take

| What | How long | What happens |
|---|---|---|
| A notice in the status bar, or in the sidebar | 9 seconds | it goes away. What it said is still true: a scan that was stopped is still stopped, and **Rescan** is still in the sidebar |
| A scan that reads nothing, with somebody at the window | 2 seconds | the status bar says what it is waiting for: *Waiting for ~/Documents to answer · 5 s* |
| | 8 seconds | it adds the reason that is most often the case — macOS asking whether snout may read the files |
| A scan that reads nothing, with nobody at the window | 30 seconds | it is stopped, and what was read stays. Nobody is at the window in a self-test, a measurement or a showcase scene; with a person there a scan is never stopped on its own. [Scanning](../guide/scanning) says what to do when one waits |
| The window, before it opens | 800 milliseconds at most | it waits that long for the system's font and accent colour, and opens without whichever has not come |
| One frame, while a scan runs | 3 milliseconds | what the scanner has read is worked into the tree for at most that long; the rest waits for the next frame, so the window keeps its pace however fast the scanner runs |
| A search | 100 milliseconds after the last key | the results are looked for once the typing pauses |
| The largest files, and the legend | — | they follow each entry in as it is read. When something was taken out of the tree — a rescan, a location removed, a file trashed — they are rebuilt from it, at most once a second while a scan runs |
| A zoom | 170 milliseconds | the old map moves into the new one |
| The ring on the keyboard's cell | 2.4 seconds | it pulses after the keyboard arrives; not at all with *Reduce Motion* on |
| A double-click | the system's interval | as in the Finder |

## The self-test

For the project's own checks, not for use: [Tests and
checks](../contributing/testing) says what it is.

| | Limit |
|---|---|
| One pass of the self-test | 180 seconds, then it fails |
| One pass in CI | 480 seconds, then it is stopped and the job fails |
| The off-screen window it drives | 1,320 by 860 points |
