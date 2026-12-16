#!/usr/bin/env python3
"""The social preview of the repository: the picture GitHub shows beside a
link to snout — in a tweet, a chat, a search result.

    python3 scripts/make-social-preview.py

1280 × 640, made from the app's own icon and a still of the demo disk, so
that it can show no one's files. Needs a release build — the icon is drawn by
the app itself, `snout --write-icon` — and Pillow (`pip install Pillow`).
The result is `assets/social-preview.png`; GitHub takes it by hand, under
Settings → General → Social preview, for its API has no door to it.
"""

import os
import pathlib
import subprocess
import sys
import tempfile

try:
    from PIL import Image, ImageDraw, ImageFilter, ImageFont
except ImportError:
    sys.exit("needs Pillow: pip install Pillow")

ROOT = pathlib.Path(__file__).resolve().parent.parent
BIN = os.environ.get("SNOUT_BIN") or os.path.join(ROOT, "target", "release", "snout")
OUT = ROOT / "assets" / "social-preview.png"
STILL = ROOT / "docs" / "screenshots" / "dark-overview.png"
# the system font, as the interface is set in it
FONTS = [
    "/System/Library/Fonts/SFNS.ttf",
    "/System/Library/Fonts/Helvetica.ttc",
]

W, H = 1280, 640
GROUND = (16, 16, 19, 255)
TEXT = (245, 245, 247, 255)
SOFT = (160, 160, 168, 255)
ACCENT = (120, 190, 255, 255)


def font(size, weight=None):
    """The first font there is, at `size` points — pinned to `weight` on the
    system's variable font, where it can be."""
    for path in FONTS:
        if not os.path.exists(path):
            continue
        f = ImageFont.truetype(path, size)
        if weight is not None:
            try:
                f.set_variation_by_axes([weight])
            except (OSError, AttributeError):
                pass  # a font without axes: its regular weight will do
        return f
    sys.exit("no system font found: " + ", ".join(FONTS))


def icon(path):
    """The app's icon, drawn by the app."""
    subprocess.run([BIN, "--write-icon", str(path), "--icon-size", "1024"], check=True)
    return Image.open(path).convert("RGBA")


def wrapped(draw, text, font_, max_w):
    """`text` broken into lines no wider than `max_w` pixels."""
    lines, line = [], ""
    for word in text.split(" "):
        wider = f"{line} {word}".strip()
        if line and draw.textlength(wider, font=font_) > max_w:
            lines.append(line)
            line = word
        else:
            line = wider
    return lines + [line]


def main():
    canvas = Image.new("RGBA", (W, H), GROUND)

    # the window: a still of the demo disk, in a rounded frame over a shadow,
    # taking the right half
    shot = Image.open(STILL).convert("RGBA")
    width = 600
    shot = shot.resize((width, round(shot.height * width / shot.width)), Image.LANCZOS)
    (x, y) = (W - width - 64, (H - shot.height) // 2)
    shadow = Image.new("RGBA", canvas.size, (0, 0, 0, 0))
    ImageDraw.Draw(shadow).rounded_rectangle(
        (x - 6, y + 14, x + width + 6, y + shot.height + 26), radius=26, fill=(0, 0, 0, 150)
    )
    canvas.alpha_composite(shadow.filter(ImageFilter.GaussianBlur(22)))
    frame = Image.new("L", shot.size, 0)
    ImageDraw.Draw(frame).rounded_rectangle(
        (0, 0, shot.width - 1, shot.height - 1), radius=14, fill=255
    )
    canvas.paste(shot, (x, y), frame)

    # the mark, the name, and what it is — in the left third, clear of the window
    with tempfile.TemporaryDirectory() as tmp:
        mark = icon(pathlib.Path(tmp) / "icon.png")
    mark = mark.resize((152, 152), Image.LANCZOS)
    canvas.alpha_composite(mark, (88, 84))

    draw = ImageDraw.Draw(canvas)
    left, column = 88, W - width - 64 - 88 - 40
    draw.text((left - 3, 254), "snout", font=font(96, 600), fill=TEXT)
    draw.rounded_rectangle((left + 4, 372, left + 124, 377), radius=2, fill=ACCENT)

    lead = font(30)
    y = 404
    for sentence in (
        "Sniff out what's eating your disk.",
        "A treemap disk analyzer for macOS.",
    ):
        for line in wrapped(draw, sentence, lead, column):
            draw.text((left, y), line, font=lead, fill=TEXT)
            y += 40

    small = font(22)
    y += 16
    for line in wrapped(
        draw, "Fast, GPU-rendered, private by default: no logs, no history, no network. Open source.", small, column
    ):
        draw.text((left, y), line, font=small, fill=SOFT)
        y += 30

    OUT.parent.mkdir(parents=True, exist_ok=True)
    canvas.convert("RGB").save(OUT, optimize=True)
    size = OUT.stat().st_size
    print(f"{OUT.relative_to(ROOT)}  {W} × {H}, {size / 1024:.0f} KB")


if __name__ == "__main__":
    main()
