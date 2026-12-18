# Governance

The long version, with the tables, is in the documentation:
[Governance](https://sanbuphy.github.io/snout/contributing/governance).

## Maintainer

snout has one maintainer, [@sanbuphy](https://github.com/sanbuphy), named for
every file in [`.github/CODEOWNERS`](.github/CODEOWNERS). They review every
pull request, merge it, and cut every release.

## How decisions are made

- A fix, a page, a test, an extension for the file-type table: a pull
  request, straight away.
- Anything new that a user will see — a view, a way of deleting, a
  permission, a platform — starts with an issue, and no code is written until
  the approach is agreed on there.
- The rules of the project are not changed by a pull request: privacy is the
  product; nothing is lost; sizes match `du -l`; a frame stays within its
  budget; macOS is asked first. They are on
  [Development setup](https://sanbuphy.github.io/snout/contributing/setup#rules-of-the-project).
- A decision that changes what the project does is written where it was made
  — in the issue — and, when a user sees the difference, in the
  [changelog](CHANGELOG.md).

## Versions

Only the newest release is supported. There is no long-term release and no
branch kept alive for an older one: an update takes a minute, and there is
nothing to carry over. Versions follow
[Semantic Versioning](https://semver.org/), and the changelog follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). A release is a tag,
and the repository's own
[Release workflow](https://github.com/sanbuphy/snout/actions/workflows/release.yml)
builds it on GitHub's machines: nothing that is published is built on a
maintainer's Mac.

## Conduct

[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
