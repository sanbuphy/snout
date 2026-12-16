#!/usr/bin/env python3
"""Run snout's GUI self-test on a throwaway demo tree and keep the screenshots.

    python3 scripts/selftest.py                 # screenshots in target/selftest
    python3 scripts/selftest.py OUT_DIR

Each theme runs twice. First off screen, with the interface driven by real
clicks and keystrokes (no window); then in a window, to take a screenshot of
every step — and to end by closing the window as its red button does, which
must end the program. Two demo files are moved to your Trash on each pass and
put back right after, so nothing stays behind.

Needs macOS with an APFS disk (the demo tree is built from clones) and a
release build: `cargo build --release` first. Exits with 1 when any check
fails.
"""

import os
import shutil
import subprocess
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BIN = os.path.join(ROOT, "target", "release", "snout")
GEOMETRY = "60,60,1360,850"  # x,y,width,height of the window on screen

# The number of snout's window, to capture that window alone whatever else
# happens to be on top of it.
WINDOW_ID = r"""
ObjC.import('CoreGraphics');
var list = $.CGWindowListCopyWindowInfo($.kCGWindowListOptionOnScreenOnly | $.kCGWindowListExcludeDesktopElements, $.kCGNullWindowID);
var arr = ObjC.deepUnwrap(ObjC.castRefToObject(list));
var out = [];
for (var i = 0; i < arr.length; i++) { var w = arr[i]; if (w.kCGWindowOwnerName === 'snout' && w.kCGWindowLayer === 0) out.push(w.kCGWindowNumber); }
out.join(' ');
"""


def window_id():
    r = subprocess.run(["osascript", "-l", "JavaScript", "-e", WINDOW_ID],
                       capture_output=True, text=True)
    ids = r.stdout.split()
    return ids[0] if ids else None


def run(theme, tree, out, windowed):
    """One pass. Off screen the interface is driven by input events; in a
    window it is driven through its state, pausing wherever a screenshot
    belongs. A pass in a window ends by closing the window as its red
    button does: the program must then end by itself."""
    cmd = [BIN, "--selftest", "--theme", theme]
    cmd += ["--window", GEOMETRY] if windowed else ["--headless"]
    proc = subprocess.Popen(cmd + [tree], stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, text=True, bufsize=1)
    closed = False
    for line in proc.stdout:
        line = line.rstrip()
        print("  " + line)
        if "[selftest] CLOSE " in line:
            closed = True
        if windowed and "[selftest] SHOT " in line:
            name = line.split("SHOT ")[1].strip()
            # the view stays up for a couple of seconds; give it a moment to settle
            time.sleep(1.2)
            wid = window_id()
            if wid:
                subprocess.run(["screencapture", "-x", "-o", "-l" + wid,
                                os.path.join(out, "%s-%s.png" % (theme, name))])
    code = proc.wait()
    if not windowed:
        print("  -> exit %d" % code)
        return code == 0
    # the closing of the window must have ended the program: exit code 0, and
    # it is the only thing that can have produced it after the verdict
    if closed and code == 0:
        print("  [selftest] CHECK the program ends when its window is closed OK — by itself")
    else:
        print("  [selftest] CHECK the program ends when its window is closed FAIL — %s"
              % ("the window was never closed" if not closed else "exit %d" % code))
    return closed and code == 0


def main():
    if not os.access(BIN, os.X_OK):
        sys.exit("no release build at %s — run: cargo build --release" % BIN)
    out = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "target", "selftest"))
    os.makedirs(out, exist_ok=True)
    work = tempfile.mkdtemp(prefix="snout-selftest.")
    try:
        tree = os.path.join(work, "DemoDisk")
        subprocess.run([sys.executable, os.path.join(ROOT, "scripts", "demo_tree.py"), tree,
                        "--scale", "0.04", "--blob-mib", "128"], check=True)
        ok = True
        for theme in ("dark", "light"):
            print("== %s theme" % theme)
            print(" -- off screen, driven by clicks and keystrokes")
            ok = run(theme, tree, out, windowed=False) and ok
            print(" -- in a window, with screenshots")
            ok = run(theme, tree, out, windowed=True) and ok
        print("RESULT %s — screenshots in %s" % ("PASS" if ok else "FAIL", out))
        sys.exit(0 if ok else 1)
    finally:
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
