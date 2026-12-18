---
layout: home
title: snout — Sniff out what’s eating your disk
titleTemplate: false
description: Sniff out what’s eating your disk. A lightweight, high-performance treemap disk-usage analyzer for macOS — fast, GPU-rendered, private by default.

hero:
  name: snout
  text: Sniff out what’s eating your disk.
  tagline: A lightweight, high-performance treemap disk-usage analyzer for macOS — fast, GPU-rendered, private by default.
  actions:
    - theme: brand
      text: Get started
      link: /guide/getting-started
    - theme: alt
      text: Download for macOS
      link: https://github.com/sanbuphy/snout/releases/latest

features:
  - title: Fast
    details: About 500,000 files and folders a second. A whole disk in seconds, and the map keeps up while it fills in.
    link: /reference/performance
    linkText: How fast
  - title: Accurate
    details: Sizes are the blocks allocated on disk — the number du prints. Every release is checked against <code>du -l</code> to the byte before it goes out.
    link: /reference/sizes
    linkText: How sizes are counted
  - title: Private by default
    details: No logs, no history, no settings file, no network. Close the window and it is gone.
    link: /reference/privacy
    linkText: What it does and does not touch
  - title: Native on macOS
    details: The system font, SF Symbols, your accent colour — and seven themes for the map. Dark or light, it follows the system.
    link: /guide/window
    linkText: A tour of the window
  - title: Safe
    details: Deleting goes through the Trash and asks first. Opening a file asks first too.
    link: /guide/clean-up
    linkText: Freeing space
  - title: Lightweight
    details: One executable of about 13 MB, and nothing else. MIT — no account, no nag screen.
    link: /guide/getting-started
    linkText: Install
---

<div class="shot">

![A whole disk filling in while snout reads it](./gif/scan.gif)

<p class="caption">The real interface, at its own speed, on a disk snout makes up in memory — <a href="./guide/demo-disk">the demo disk</a>.</p>

<p class="caption">These pages describe snout as it is on <code>main</code>, which is what the next release will hold. The newest release is always at <a href="https://github.com/sanbuphy/snout/releases/latest">releases/latest</a>; what changed in each one is in the <a href="./changelog">changelog</a>.</p>

</div>

## In motion

<div class="clips">

<figure>

![Clicking into a folder twice, then pressing ⌘↑ twice to come back out](./gif/zoom.gif)

<figcaption><a href="./guide/zoom">Zoom, don’t navigate.</a> Click a folder to go in; <kbd>Esc</kbd> to come back out. The old map animates into the new one, so you never lose your bearings.</figcaption>

</figure>

<figure>

![Searching for vmdk: the matches listed largest first, outlined on the map](./gif/search.gif)

<figcaption><a href="./guide/search">Search as you type.</a> <kbd>⌘F</kbd>, and the matches come largest first, each one outlined on the map. <kbd>Enter</kbd> jumps to the top one.</figcaption>

</figure>

<figure>

![The right-click menu, the confirmation, and the map updating in place](./gif/trash.gif)

<figcaption><a href="./guide/clean-up">To the Trash, after a yes.</a> Right-click, confirm, and the map updates in place. Nothing is deleted for good, and nothing happens without the confirmation.</figcaption>

</figure>

</div>

## Why “snout”?

A snout sniffs out what is hidden. This one sniffs out what is taking the
space on your disk.
