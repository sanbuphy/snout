#!/usr/bin/env python3
"""The notes of a release: what the changelog says about the version, then
how to install what the release holds. The release workflow writes them into
the release it publishes.

    scripts/release-notes.py 0.2.3 > notes.md
    scripts/release-notes.py 0.2.3 --run https://github.com/OWNER/REPO/actions/runs/1

With --run, the notes end with a link to the run of the Release workflow
that built the files.
"""

import argparse
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
CHANGELOG = ROOT / "CHANGELOG.md"

# The changelog is Keep a Changelog: one `## [version] — date` heading a
# version. The links that end the file, `[0.2.3]: …/compare/…`, belong to
# none of them.
HEADING = re.compile(r"^## \[(.+?)\]")
LINK = re.compile(r"^\[[^\]]+\]: ")


def section(version):
    """The lines under `## [version]`, up to the next heading."""
    lines = CHANGELOG.read_text(encoding="utf-8").splitlines()
    start = next((i + 1 for i, line in enumerate(lines)
                  if (m := HEADING.match(line)) and m.group(1) == version), None)
    if start is None:
        sys.exit(f"CHANGELOG.md has no section for {version}")
    out = []
    for line in lines[start:]:
        if line.startswith("## ") or LINK.match(line):
            break
        out.append(line)
    return "\n".join(out).strip("\n")


INSTALL = """\
---

**Install:** download `snout-macos-arm64.zip` for Apple Silicon, or
`snout-macos-x86_64.zip` for an Intel Mac. Unzip it and put `snout.app` in
`/Applications`. It is not notarized, so macOS holds it back the first time:
right-click the app and choose **Open** once (or run
`xattr -cr /Applications/snout.app`). `SHA256SUMS` has the checksum of each
archive: `shasum -a 256 -c SHA256SUMS`."""


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("version", help="the section of the changelog to publish, like 0.2.3")
    ap.add_argument("--run", help="the run of the Release workflow that built the files")
    args = ap.parse_args()

    notes = f"{section(args.version)}\n\n{INSTALL}"
    if args.run:
        notes += f"\n\nBuilt and tested by [the Release workflow]({args.run}) from the tag, on GitHub's machines."
    print(notes)


if __name__ == "__main__":
    main()
