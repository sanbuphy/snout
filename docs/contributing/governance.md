---
description: Who maintains snout and how decisions are made, what is supported, where to ask for help, and what is wanted next.
---

# Governance

## The maintainer

snout has one maintainer, [sanbuphy](https://github.com/sanbuphy), who
reviews every pull request, merges it, and cuts every release.
[`CODEOWNERS`](https://github.com/sanbuphy/snout/blob/main/.github/CODEOWNERS)
names them for every file of the repository, so GitHub asks for a review from
them on any pull request.

## How a decision is made

| The change | How it is made |
|---|---|
| A fix, an extension for the file-type table, a page, a test | a pull request, straight away |
| Anything new that a user will see — a view, a way of deleting, a permission, a platform | an issue first. The form asks what you are trying to do and what would help; nothing is written until the approach is agreed on there |
| A question about how to go at something | [Discussions](https://github.com/sanbuphy/snout/discussions), where the answer stays for the next person |
| A release | the maintainer's, from `main`, on a tag. [Cutting a release](./releases) |

The [rules of the project](./setup#rules-of-the-project) are not changed by a
pull request: privacy is the product; nothing is lost; sizes match `du -l`;
a frame stays within its budget; macOS is asked first. A pull request that
breaks one of them is closed, with the reason.

A decision that changes what the project does is written where it was made —
in the issue — and, when a user sees the difference, in the changelog.

## Support

| For | Where | What to expect |
|---|---|---|
| A bug | [an issue, with the bug form](https://github.com/sanbuphy/snout/issues/new?template=bug_report.yml) | it is fixed in the newest release. In an older one, the answer is to update |
| A security problem | [the private report form](https://github.com/sanbuphy/snout/security/advisories/new) — never a public issue | an answer within a few days. [The policy](https://github.com/sanbuphy/snout/security/policy) |
| A question about using snout | [Discussions](https://github.com/sanbuphy/snout/discussions) | an answer as time allows; the ones that come again become a page of [the documentation](../reference/troubleshooting) |
| An idea | [an issue, with the feature form](https://github.com/sanbuphy/snout/issues/new?template=feature_request.yml) | a word on whether it fits, before any code is written |

This is a project of one person. Issues are taken in the order of what is
broken for the most people, and a report that can be reproduced on the demo
disk is the quickest to act on: [Diagnostics](../reference/diagnostics).

## Versions

The newest release is the one that is supported. There is no long-term release
and no branch kept alive for an older one: each release takes a minute to
install and there is nothing to carry over, so the answer to a problem in an
older version is to update.
[Releases and updates](../reference/releases) says how.

## What is wanted

There is no schedule. There is an order, though — what the project would most
like to have next:

1. **The word from an Intel Mac, and from macOS 12 to 14.** Both builds are
   checked by automation on macOS 15; an Intel Mac itself, and macOS 12 to
   14, the project has not tried.
   [Compatibility](../reference/compatibility)
2. **A port to Windows or Linux.** The ground is prepared for more of it
   than it looks: [Windows and Linux](./windows-and-linux).
3. **VoiceOver**: what is left of it is on its issue,
   [#5](https://github.com/sanbuphy/snout/issues/5).
4. **Translations** of the README and of these pages. The interface itself
   is in English only.
5. **The file-type table and the demo disk** — small, and always welcome.

Something else is welcome too, as an issue first. Not on any list, by rule:
anything that writes a file of its own, reaches the network, or deletes for
good.
