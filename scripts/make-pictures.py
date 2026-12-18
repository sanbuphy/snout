#!/usr/bin/env python3
"""Make the README's pictures on the demo disk: the animations and the stills.

    python3 scripts/make-pictures.py                   # every animation, every still
    python3 scripts/make-pictures.py gif zoom search   # some of the animations
    python3 scripts/make-pictures.py stills dark-menu  # some of the stills

snout makes the demo disk up in memory (`snout --demo`): no file of the Mac
this runs on is read, moved or shown, so the pictures can show none. An
animation is a scene played by `snout --showcase` in a window of its own and
captured frame after frame while it plays — that window alone, whatever else
is on screen. Each frame keeps the moment it was taken at, so a picture runs
at the speed of the interface itself; frames in which nothing moves are left
out of it. A still is a state the interface is put in (`--showcase stills`),
captured once.

Needs macOS, a release build (`cargo build --release`) and Pillow for the
animations (`pip install Pillow`, or `uvx --from pillow python
scripts/make-pictures.py …`). The frames stay in target/gif/SCENE; the
animations go to docs/gif/SCENE.gif, the stills to docs/screenshots/NAME.png.
Screen recording permission is needed, for the window alone is captured.
"""

import argparse
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent
BIN = os.environ.get("SNOUT_BIN") or os.path.join(ROOT, "target", "release", "snout")
SCENES = ["scan", "zoom", "search", "trash", "list", "types"]
# x,y,w,h of the window on screen, in points
WINDOW = "200,140,1040,680"
# how long a picture shows the scene's start before anything moves, and its
# end after everything has, in seconds. The window closes 0.4 s after the
# scene is over, so the end is cut before that.
LEAD = 0.4
TAIL = 0.3
# how long a still is left alone before it is captured, for what the state
# set in motion — a zoom, a search — to be over
SETTLE = 0.45

# The window of snout that is on screen: its number, to capture that window
# alone, whatever else happens to be on top of it.
FIND_WINDOW = r"""
ObjC.import('CoreGraphics');
var l = $.CGWindowListCopyWindowInfo($.kCGWindowListOptionOnScreenOnly | $.kCGWindowListExcludeDesktopElements, $.kCGNullWindowID);
var a = ObjC.deepUnwrap(ObjC.castRefToObject(l));
var out = [];
for (var i = 0; i < a.length; i++) { var w = a[i]; if (w.kCGWindowOwnerName === 'snout' && w.kCGWindowLayer === 0) out.push(w.kCGWindowNumber); }
out.join(' ');
"""

# Capture one window as fast as it goes, each frame a PNG with the moment it
# was taken at, until the window is gone or `max` seconds have passed.
CAPTURE = r"""
ObjC.import('CoreGraphics');
ObjC.import('ImageIO');
ObjC.import('Foundation');
function run(argv) {
    var wid = parseInt(argv[0]), dir = argv[1], max = parseFloat(argv[2]);
    var t0 = $.NSDate.date.timeIntervalSince1970;
    var times = [];
    for (var i = 0; ; i++) {
        var t = $.NSDate.date.timeIntervalSince1970;
        var img = $.CGWindowListCreateImage($.CGRectNull, $.kCGWindowListOptionIncludingWindow, wid,
            $.kCGWindowImageBoundsIgnoreFraming | $.kCGWindowImageNominalResolution);
        // the window is gone once it closes; the last image of it, taken while
        // it goes, cannot always be written — the end of the capture either way
        if (!img || !$.CGImageGetWidth(img)) break;
        var url = $.NSURL.fileURLWithPath($(dir + '/f' + ('00000' + i).slice(-5) + '.png'));
        var dest = $.CGImageDestinationCreateWithURL(url, $('public.png'), 1, $());
        $.CGImageDestinationAddImage(dest, img, $());
        if (!$.CGImageDestinationFinalize(dest)) break;
        times.push((t * 1000).toFixed(0));
        if ($.NSDate.date.timeIntervalSince1970 - t0 > max) break;
    }
    $(times.join('\n')).writeToFileAtomically($(dir + '/times.txt'), true);
    return String(i);
}
"""


def launch(scene, window):
    """`snout --showcase SCENE` on the demo disk, its window as large as the
    pictures are."""
    return subprocess.Popen(
        [BIN, "--showcase", scene, "--window", window, "--theme", "dark", "--demo"],
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, bufsize=1)


def window_id(timeout=15.0):
    """The number of snout's window on screen, once it is there."""
    end = time.time() + timeout
    while time.time() < end:
        out = subprocess.run(["osascript", "-l", "JavaScript", "-e", FIND_WINDOW],
                             capture_output=True, text=True).stdout.split()
        if out:
            return out[0]
        time.sleep(0.02)
    sys.exit("snout's window did not come up")


def check(scene, app, said, code):
    """Whether the scene was played as meant: the program ended well, and
    did not say it could not play."""
    if code != 0:
        sys.exit("snout --showcase %s ended with %s:\n%s" % (scene, code, said))
    for line in said.splitlines():
        if line.startswith("[showcase]") and " START " not in line and " END " not in line \
                and " STILL " not in line and " put '" not in line:
            sys.exit("the scene '%s' could not be played on the demo disk:\n   %s" % (scene, line))


def record(scene, window, frames):
    """Play `scene` and capture the window while it plays. Returns the times
    of the frames and the scene's START and END."""
    for old in frames.glob("*"):
        old.unlink()
    frames.mkdir(parents=True, exist_ok=True)
    app = launch(scene, window)
    wid = window_id()
    with tempfile.NamedTemporaryFile("w", suffix=".js", delete=False) as js:
        js.write(CAPTURE)
    try:
        cap = subprocess.run(["osascript", "-l", "JavaScript", js.name, wid, str(frames), "25"],
                             capture_output=True, text=True, timeout=60)
    finally:
        os.unlink(js.name)
    said = app.communicate(timeout=30)[0]
    if cap.returncode != 0:
        sys.exit("the capture failed: " + cap.stderr.strip())
    check(scene, app, said, app.returncode)
    print("   " + cap.stdout.strip() + " frames captured")
    marks = {}
    for line in said.splitlines():
        parts = line.split()
        if line.startswith("[showcase]") and len(parts) == 3 and parts[1] in ("START", "END"):
            marks[parts[1]] = int(parts[2])
        elif " put '" in line:
            print("   " + line)
    if "START" not in marks or "END" not in marks:
        sys.exit("the scene did not say when it started and ended:\n" + said)
    stamp = frames / "times.txt"
    if not stamp.exists():
        sys.exit("the capture left no frame times in %s:\n%s%s" % (frames, cap.stdout, cap.stderr))
    times = [int(t) for t in stamp.read_text().split()]
    if len(times) != len(list(frames.glob("f*.png"))):
        sys.exit("the capture wrote %d frames but timed %d" % (
            len(list(frames.glob("f*.png"))), len(times)))
    return times, marks["START"], marks["END"]


def encode(frames, times, start, end, out, lead, dither):
    """The frames from `start` to `end` as one GIF: one palette for all of
    them, the still moments left to a single frame, each frame shown for as
    long as the interface took to get to the next."""
    from PIL import Image, ImageStat
    keep = [(t, frames / ("f%05d.png" % i)) for i, t in enumerate(times)
            if start - lead * 1000 <= t <= end + TAIL * 1000]
    if len(keep) < 2:
        sys.exit("too few frames were captured: %d" % len(keep))
    # no two closer than 50 ms: a GIF of an interface reads well at 20 frames
    # a second, and every frame left out is one not carried
    thin = []
    for t, path in keep:
        if not thin or t - thin[-1][0] >= 50:
            thin.append((t, path))
    keep = thin

    images = [Image.open(path).convert("RGB") for _, path in keep]
    # a frame of the window on its way out, should the capture have caught
    # one: nothing drawn in it, where the interface never leaves a frame plain
    while len(images) > 2 and ImageStat.Stat(images[-1].convert("L")).stddev[0] < 8.0:
        images.pop()
        keep.pop()
    # the palette: cut from about a dozen frames spread over the scene, with
    # one colour to spare for what does not change from one frame to the next
    step = max(1, len(images) // 12)
    sample = images[::step] + [images[-1]]
    w, h = images[0].size
    sheet = Image.new("RGB", (w, h * len(sample)))
    for i, im in enumerate(sample):
        sheet.paste(im, (0, h * i))
    palette = sheet.quantize(colors=255)
    indexed = [im.quantize(palette=palette, dither=dither) for im in images]

    # how long each frame shows: until the next one; the last one a while
    gaps = [b - a for (a, _), (b, _) in zip(keep, keep[1:])]
    delays = [max(3, round(g / 10.0)) * 10 for g in gaps] + [1200]
    indexed[0].save(out, save_all=True, append_images=indexed[1:], duration=delays,
                    loop=0, optimize=False, disposal=1)
    # counted in the file itself: frames that repeat the one before are kept
    # in it once, with the time of both
    with Image.open(out) as gif:
        frames_in_file, ms = gif.n_frames, 0
        for i in range(frames_in_file):
            gif.seek(i)
            ms += gif.info.get("duration", 0)
    return frames_in_file, ms


def animations(names, window, out, dither):
    try:
        import PIL  # noqa: F401
    except ImportError:
        sys.exit("Pillow is needed for the animations: pip install Pillow, or run this with `uvx --from pillow python …`")
    from PIL import Image
    out.mkdir(parents=True, exist_ok=True)
    dither = Image.Dither.FLOYDSTEINBERG if dither else Image.Dither.NONE
    for scene in names:
        print("recording %s …" % scene)
        frames = ROOT / "target" / "gif" / scene
        times, start, end = record(scene, window, frames)
        lead = 0.25 if scene == "scan" else LEAD
        n, ms = encode(frames, times, start, end, out / (scene + ".gif"), lead, dither)
        print("   %s.gif: %d frames, %.1f s, %.2f MB" % (scene, n, ms / 1000.0,
              (out / (scene + ".gif")).stat().st_size / 1048576))


def strip_metadata(path):
    """Take what the capture says of itself out of the file — the time it was
    taken, the software, the place on the screen. The picture stays as it is:
    only the chunks that carry pixels and colour are kept."""
    keep = {b"IHDR", b"PLTE", b"tRNS", b"gAMA", b"cHRM", b"sRGB", b"iCCP", b"IDAT", b"IEND"}
    data = path.read_bytes()
    out, i = [data[:8]], 8
    while i < len(data):
        size = int.from_bytes(data[i:i + 4], "big")
        block = data[i:i + 12 + size]
        if data[i + 4:i + 8] in keep:
            out.append(block)
        i += 12 + size
    path.write_bytes(b"".join(out))


def stills(names, window, out):
    """Capture each still as the interface says it is showing it."""
    out.mkdir(parents=True, exist_ok=True)
    app = launch("stills", window)
    wid = window_id()
    taken, said = [], []
    for line in app.stdout:
        said.append(line)
        line = line.rstrip("\n")
        if not line.startswith("[showcase] STILL "):
            continue
        name = line.split()[-1]
        if names and name not in names and not any(name.endswith("-" + n) for n in names):
            continue
        time.sleep(SETTLE)
        still = out / (name + ".png")
        subprocess.run(["screencapture", "-x", "-o", "-l" + wid, str(still)], check=True)
        strip_metadata(still)
        taken.append(name)
        print("   %s.png" % name)
    check("stills", app, "".join(said), app.wait())
    if not taken:
        sys.exit("no still was shown")
    # the picture of a link to the documentation: the light overview, kept
    # where the site serves it from an address of its own
    overview = out / "light-overview.png"
    if "light-overview" in taken:
        (out.parent / "public").mkdir(parents=True, exist_ok=True)
        shutil.copyfile(overview, out.parent / "public" / "share.png")
        print("   public/share.png — a copy of light-overview.png")


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("what", nargs="*",
                    help="gif and/or stills, each followed by the names wanted (default: all of them)")
    ap.add_argument("--window", default=WINDOW, help="x,y,w,h of the window on screen")
    ap.add_argument("--dither", action="store_true",
                    help="scatter the colours the palette has no room for (bigger files)")
    args = ap.parse_args()

    gifs, shots, kinds = [], [], []
    for word in args.what:
        if word == "gif":
            kinds.append("gif")
        elif word == "stills":
            kinds.append("stills")
        elif not kinds:
            ap.error("say 'gif' or 'stills' before a name: %r is neither" % word)
        elif kinds[-1] == "gif":
            gifs.append(word)
        else:
            shots.append(word)
    for scene in gifs:
        if scene not in SCENES:
            sys.exit("no scene called '%s'; the scenes are: %s" % (scene, " · ".join(SCENES)))

    if subprocess.run(["pgrep", "-x", "snout"], capture_output=True).returncode == 0:
        sys.exit("snout is running already: close it, so that the recording captures its window only")
    if not kinds:
        kinds = ["gif", "stills"]
    if "gif" in kinds:
        print("the animations …")
        animations(gifs or SCENES, args.window, ROOT / "docs" / "gif", args.dither)
    if "stills" in kinds:
        print("the stills …")
        stills(shots, args.window, ROOT / "docs" / "screenshots")


if __name__ == "__main__":
    main()
