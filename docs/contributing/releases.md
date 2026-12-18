---
description: 'How a version of snout is cut: the tag, the changelog, and the workflow that builds and checks it.'
---

# Cutting a release

For maintainers.

A release is a tag; the
[Release workflow](https://github.com/sanbuphy/snout/actions/workflows/release.yml)
does the rest, on GitHub's machines — nothing that is published is built on a
maintainer's Mac.

1. Set the version in `Cargo.toml`, and let `Cargo.lock` follow
   (`cargo update -p snout`).
2. Write that version's section of `CHANGELOG.md`: the workflow copies it into
   the release's notes, and the documentation's
   [changelog](/changelog) is the same file.
3. Run `./scripts/release-gate.sh v0.2.3`. It fails unless the tag,
   `Cargo.toml` and the changelog say the same version.
4. Push, wait for CI, then `git tag v0.2.3 && git push origin v0.2.3`.

## What the workflow does

On a tag, it:

- builds Apple Silicon on an Apple Silicon runner and Intel on an Intel one;
- on each, runs the format check, the lints and the unit tests, then the
  self-test on the binary that is about to be published;
- measures the byte totals of that build against `du -l`, with both scanners,
  on a demo tree and on the runner's `/Applications` — and publishes nothing
  unless they are identical;
- wraps each build as `snout.app`, folds it into
  `snout-macos-arm64.zip` or `snout-macos-x86_64.zip`, and checks what `unzip`
  gets out of it;
- puts the licences in the app — snout's own, the third-party notices and the
  texts they point at, under `Contents/Resources/Licences` — and fails the
  build on a notice that points at a file the app does not carry;
- publishes both archives with `SHA256SUMS`, a signed note of which commit and
  run made them, and the release's notes.

To rehearse without publishing, pick **Run workflow** on the Actions tab: the
files end up as artifacts of the run.

## After it is out

- The [documentation site](https://sanbuphy.github.io/snout/) builds itself
  from `main`; its changelog is the repository's.
- If the release changes what an interface picture shows, the pictures were
  remade before the tag — [the demo disk and the pictures](./pictures).
