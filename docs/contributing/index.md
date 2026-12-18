---
description: 'How to help snout: report a bug, propose an idea, pick a first issue — and the rules every change goes by.'
---

# Ways to contribute

Thanks for helping. snout is a small project with firm rules — privacy, never
losing data, sizes that match `du`, a frame that stays under budget — and
there is room for help on every side of it.

## First

- **A bug**: open an issue with the
  [bug report template](https://github.com/sanbuphy/snout/issues/new?template=bug_report.yml).
  Say what you did, what you expected, and what happened; `snout --version`,
  the macOS version and the chip (Apple Silicon or Intel) help.
  `SNOUT_DEBUG=1` gives a diagnostic trace — it contains your paths, so read it
  before posting. Reproduce it on the demo disk (`snout --demo`) when you can.
- **An idea**: open an issue with the
  [feature request template](https://github.com/sanbuphy/snout/issues/new?template=feature_request.yml).
  For a big change — a new view, a port, a new scanner — open the issue first,
  so the approach is agreed on before code is written.
- **A security problem** is not a public issue:
  [report it privately](https://github.com/sanbuphy/snout/security/advisories/new).
- **A question** about using snout: [Discussions](https://github.com/sanbuphy/snout/discussions),
  where the answer stays for the next person to look for.

## Then, pick what suits you

| If you like… | Start with |
|---|---|
| using the app and saying what is off | a bug report with a reproduction |
| small, finished things | the [good first issues](#good-first-issues) below |
| writing | these pages: a step that is missing, a sentence that is unclear, a translation |
| drawing an interface | the view options, the list window — with the calm-UI rule in mind |
| making things fast | [Making snout faster](./performance) |
| systems work | [Windows and Linux](./windows-and-linux) — the port is the contribution most wanted |
| making things look real | [the demo disk](./pictures): more of a Mac in it, with tests |
| making it work for everyone | [Accessibility](../reference/accessibility): the keyboard, VoiceOver |

## Good first issues

- **The file-type table** in `src/kind.rs`: add extensions you meet in the
  wild, with a test.
- **The demo disk** in `src/demo.rs`: make it look more like a real Mac.
- **Translations** — of the README, and of these pages.
- **A clearer picture** in the README or here, made on the demo disk only.

Bigger ideas (Quick Look in the list window, a Linux engine)
are welcome — open an issue first so we agree on the approach.

## What every change goes by

[The rules of the project](./setup#rules-of-the-project), in a few words:
privacy is the product; never lose data; a path is personal data; sizes must
match `du -l`; a frame is a budget; ask macOS first.

And the [code of conduct](https://github.com/sanbuphy/snout/blob/main/CODE_OF_CONDUCT.md):
be kind and specific, and assume good faith.

## Where to go

- [Development setup](./setup) — up and running, the project layout, the rules
- [Architecture](./architecture) — what each part does, and how a scan becomes a map
- [Conventions](./conventions) — how a change is written
- [Governance](./governance) — who decides, what is supported, what is wanted next
- [Tests and checks](./testing) — what CI runs, and how to add a check
- [Making snout faster](./performance)
- [Windows and Linux](./windows-and-linux)
- [The demo disk and the pictures](./pictures)
- [Cutting a release](./releases) — for maintainers
- [Improving these docs](./docs)
