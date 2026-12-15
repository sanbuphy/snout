#!/usr/bin/env python3
"""Build a disposable demo disk tree for snout: screenshots, demos, tests.

The tree looks like a well-used Mac (Xcode, app caches, photo library, VMs,
hidden system folders, a few Chinese and Japanese folder names), but every
name is made up. Each file is an APFS clone of the smallest of a few hidden
blobs that is big enough, trimmed to size, so the only real disk space used
is those blobs (roughly --blob-mib).

    python3 scripts/demo_tree.py ~/Desktop/DemoDisk                 # full tree
    python3 scripts/demo_tree.py OUT --scale 0.1                    # small, quick
    python3 scripts/demo_tree.py OUT --blob-mib 2048 --seed 7

The same --seed builds the same tree. Delete the folder to get the space
back. Needs APFS (clonefile).
"""

import argparse
import ctypes
import os
import multiprocessing
import random
import sys
import time

MIB = 1024 * 1024
BLOB_NAME = ".demo-blob"
BLOB_STEPS = (64 * 1024, MIB, 16 * MIB)  # smaller blobs; cloning a big one is slow
# The largest blob doubles as a virtual-machine disk, so the biggest file in
# the tree has a believable name instead of a dot-file's.
BIGGEST_BLOB = "Users/demo/Documents/Virtual Machines.localized/Ubuntu 24.04 Dev.vmwarevm/Virtual Disk-s000.vmdk"

# Invented name parts, so no real project, customer or person can turn up
# in a screenshot.
WORDS = """acorn amber aspen atlas birch brass brisk cedar cinder clay cliff coral
crimson dawn delta dusk ember fable fern frost garnet ginger granite harbor hazel
heron holly ivory jade juniper karma lark laurel lilac lime lotus lunar maple
marble meadow mist moss navy nickel noble north oak olive onyx opal orchid ozone
pine plum quartz raven reef ridge river robin rosewood rust sage sand scarlet
shadow slate snow spruce stone storm sunset teal thistle thunder topaz tulip
twilight velvet violet walnut willow wren yarrow zephyr cobalt copper cotton
dagger falcon grove helix indigo ion jet kinetic lattice matrix nebula nova
orbit pixel quark sigma tangent vector zenith apex arc beam bolt branch breeze
char chord circuit core crest cube cycle dash digit dot drive edge engine fiber
flare flux gear glyph grid gust hex hub icon index junction keel kernel lantern
lens lever light link loop mast mirror module node notch panel path pedal plane
plate point port prism pulse quad rail ratchet relay ring rotor router sail
scale screw sensor shaft shield signal socket spark spoke spring stack stage
stem strut switch track trigger tube turret valve vein vent vessel wedge wheel
whip widget wing wire yak zebra""".split()

LANGS = ["en", "zh_CN", "zh_TW", "ja", "ko", "fr", "de", "es", "it", "pt_BR", "ru", "ar", "nl",
         "sv", "da", "fi", "no", "pl", "tr", "cs", "hu", "th", "vi", "id", "ms", "hi", "el",
         "he", "uk", "ro", "ca"]


# ---------------------------------------------------------------------------
# Creating files: clone the smallest big-enough blob, trim it to size

_CLONEFILE = None


def clonefile():
    """libc's clonefile(src, dst, flags). Only macOS has it."""
    global _CLONEFILE
    if _CLONEFILE is None:
        libc = ctypes.CDLL("/usr/lib/libSystem.B.dylib", use_errno=True)
        fn = libc.clonefile
        fn.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint32]
        fn.restype = ctypes.c_int
        _CLONEFILE = fn
    return _CLONEFILE


def _create_chunk(job):
    """Worker body: create the files of one chunk of the plan."""
    root, blobs, chunk = job
    clone = clonefile()
    parent = None
    for rel, size in chunk:
        path = os.path.join(root, rel)
        if size == 0:
            open(path, "wb").close()
            continue
        p = os.path.dirname(path)
        if p != parent:
            os.makedirs(p, exist_ok=True)
            parent = p
        src = next(blob for cap, blob in blobs if size <= cap)
        dst = os.fsencode(path)
        if clone(src, dst, 0) != 0:
            if os.path.lexists(path):  # clonefile will not replace a name in use
                os.remove(path)
            if clone(src, dst, 0) != 0:
                raise OSError(ctypes.get_errno(), "cloning into %s" % path)
        os.truncate(path, size)
    return len(chunk)


def create_files(root, blobs, plan, workers):
    """Create every planned file, split over `workers` processes: trimming each
    clone is kernel work, so it speeds up with more cores."""
    chunk_size = 2000
    jobs = [(root, blobs, plan[i:i + chunk_size]) for i in range(0, len(plan), chunk_size)]
    show = sys.stdout.isatty()
    done = 0
    if workers > 1 and len(jobs) > 1:
        with multiprocessing.get_context("fork").Pool(workers) as pool:
            for n in pool.imap_unordered(_create_chunk, jobs):
                done += n
                if show:
                    print("\r  creating files: %d%%" % (done * 100 // len(plan)), end="", flush=True)
    else:
        for job in jobs:
            done += _create_chunk(job)
    if show and done:
        print("\r" + " " * 40 + "\r", end="")


class Tree:
    """Plans the tree: names, sizes and folders. The files themselves are
    created afterwards, all at once, by `create_files`."""

    def __init__(self, root, blob_bytes, seed, scale):
        self.root = root
        self.blob_bytes = blob_bytes
        self.rng = random.Random(seed)
        self.scale = scale
        self.n_files = 0
        self.bytes = 0
        self.dirs = set()
        self.plan = []  # (path below the root, size) for every file
        self.plan_paths = set()  # absolute paths of planned files
        # The only files that occupy disk space; everything else clones one of
        # them. Trimming a clone costs time in proportion to the blob, so each
        # file takes the smallest blob that is big enough. Smallest first.
        self.blobs = []
        for n in sorted(set(BLOB_STEPS + (blob_bytes,))):
            rel = BIGGEST_BLOB if n == blob_bytes else "%s.%d" % (BLOB_NAME, len(self.blobs))
            blob = os.path.join(root, rel)
            os.makedirs(os.path.dirname(blob), exist_ok=True)
            with open(blob, "wb") as f:
                left = n
                while left > 0:
                    part = min(left, 8 * MIB)
                    f.write(b"\0" * part)
                    left -= part
            self.blobs.append((n, os.fsencode(blob)))

    def scaled(self, n):
        """Apply --scale to an entry count, rounding at random."""
        return int(n * self.scale + self.rng.random())

    def name(self, template, index, total):
        """Fill in a name template.

        {}  a random word           {i} {n}  index and count
        {W} a capitalized word      {x} {X} {h} {b}  random hex numbers
        {d} a number from 1 to 999  {L}      a language tag
        {date} {time} {stamp}       a random moment: 2026-03-14 10.30.46
        """
        rng = self.rng
        y, mo, d = rng.randint(2025, 2026), rng.randint(1, 12), rng.randint(1, 28)
        hms = (rng.randint(0, 23), rng.randint(0, 59), rng.randint(0, 59))
        return template.format(
            *[rng.choice(WORDS) for _ in range(template.count("{}"))],
            i=index, n=total, d=rng.randint(1, 999),
            h=rng.randrange(16 ** 6), x=rng.randrange(16 ** 12), X=rng.randrange(16 ** 38),
            b=rng.randrange(256), W=rng.choice(WORDS).capitalize(), L=rng.choice(LANGS),
            date="%04d-%02d-%02d" % (y, mo, d), time="%02d.%02d.%02d" % hms,
            stamp="%04d-%02d-%02d-%02d%02d%02d" % ((y, mo, d) + hms))

    def dir(self, rel):
        path = os.path.join(self.root, rel)
        os.makedirs(path, exist_ok=True)
        self.dirs.add(path)

    def file(self, rel, size):
        """Add a file of `size` bytes at `rel` (below the root) to the plan."""
        path = os.path.join(self.root, rel)
        self.dirs.add(os.path.dirname(path))
        self.plan_paths.add(path)
        size = min(size, self.blob_bytes)
        self.plan.append((rel, size))
        self.n_files += 1
        self.bytes += size

    def files(self, folder, count, names, sampler):
        """`count` files directly in `folder`; names are drawn from the
        `names` templates and sizes from `sampler()`."""
        self.dir(folder)
        for i in range(self.scaled(count)):
            for _ in range(20):  # a few tries at a path nothing else here occupies
                name = self.name(self.rng.choice(names), i, count)
                if self.free(os.path.join(folder, name)):
                    break
            else:
                continue
            self.file(os.path.join(folder, name), sampler())

    def free(self, rel):
        """Can a file go at `rel`? No if a file already has that path, if a
        folder has that name, or if a folder on the way down is a file (names
        may contain slashes, which create folders)."""
        path = os.path.join(self.root, rel)
        if path in self.dirs or path in self.plan_paths:
            return False
        parts = rel.split("/")
        return all(
            os.path.join(self.root, *parts[:k]) not in self.plan_paths
            for k in range(1, len(parts))
        )

    def in_dirs(self, folder, sub, sub_count, per_sub, names, sampler):
        """`sub_count` sub-folders of `folder`, named by the `sub` template,
        each holding `per_sub` files."""
        self.dir(folder)
        sub_count = max(1, self.scaled(sub_count))
        for i in range(sub_count):
            self.files(os.path.join(folder, self.name(sub, i, sub_count)),
                       self.scaled(per_sub), names, sampler)

# ---------------------------------------------------------------------------
# Size samplers


def skewed(rng, lo, hi, power=3.0):
    """Log-uniform between lo and hi, leaning toward lo (power >= 1)."""
    frac = rng.random() ** power
    return int(lo * (hi / lo) ** frac)


def one_of(rng, buckets):
    """buckets: [(weight, lo, hi), ...] -> pick a bucket by weight, sample in it."""
    pick = rng.uniform(0, sum(b[0] for b in buckets))
    for weight, lo, hi in buckets:
        pick -= weight
        if pick <= 0:
            return skewed(rng, lo, hi)
    return skewed(rng, buckets[-1][1], buckets[-1][2])


K = 1024
SIZES = {
    #      share of files by size band
    "tiny":   [(85, 64, 4 * K), (14, 4 * K, 64 * K), (1, 64 * K, 900 * K)],
    "small":  [(70, 4 * K, 64 * K), (25, 64 * K, 2 * MIB), (5, 2 * MIB, 24 * MIB)],
    "medium": [(50, 4 * K, 256 * K), (35, 256 * K, 8 * MIB), (15, 8 * MIB, 96 * MIB)],
    "big":    [(40, 1 * MIB, 48 * MIB), (45, 48 * MIB, 220 * MIB), (15, 220 * MIB, 512 * MIB)],
    "photo":  [(85, 1.2 * MIB, 4.5 * MIB), (13, 4.5 * MIB, 12 * MIB), (2, 12 * MIB, 30 * MIB)],
    "video":  [(45, 24 * MIB, 180 * MIB), (40, 180 * MIB, 380 * MIB), (15, 380 * MIB, 512 * MIB)],
    "audio":  [(60, 96 * K, 1.6 * MIB), (30, 1.6 * MIB, 9 * MIB), (10, 9 * MIB, 64 * MIB)],
    "bulk":   [(40, 4 * K, 900 * K), (50, 1 * MIB, 48 * MIB), (10, 48 * MIB, 420 * MIB)],
    "backup": [(70, 4 * K, 2 * MIB), (30, 2 * MIB, 60 * MIB)],
}


def sizes(t, kind):
    return lambda: one_of(t.rng, SIZES[kind])


# ---------------------------------------------------------------------------
# The tree

FRAMEWORKS = [
    "AppKit", "SwiftUI", "UIKit", "Foundation", "CoreData", "Metal", "MetalKit", "SwiftUICharts",
    "Combine", "CoreML", "Vision", "ARKit", "SceneKit", "SpriteKit", "AVFoundation", "CloudKit",
    "WebKit", "PDFKit", "MapKit", "RealityKit", "WidgetKit", "SwiftCompiler", "SwiftSyntax",
    "SwiftSyntaxBuilder", "SwiftDiagnostics", "LLVM", "clang", "sourcekitd", "IndexStoreDB",
]
SDK_FRAMEWORKS = [
    "AGL", "AVFoundation", "Accelerate", "Accounts", "AddressBook", "AppKit", "ApplicationServices",
    "AudioToolbox", "AudioUnit", "AuthenticationServices", "BackgroundTasks", "CFNetwork", "CallKit",
    "CloudKit", "Cocoa", "ColorSync", "Contacts", "ContactsUI", "CoreAudio", "CoreAudioKit",
    "CoreAutomation", "CoreBluetooth", "CoreData", "CoreDisplay", "CoreFoundation", "CoreHaptics",
    "CoreImage", "CoreLocation", "CoreMIDI", "CoreML", "CoreMedia", "CoreMediaIO", "CoreMotion",
    "CoreServices", "CoreSpotlight", "CoreTelephony", "CoreText", "CoreVideo", "CoreWLAN",
    "CryptoTokenKit", "DataDetection", "DirectoryService", "DiscRecording", "DiscRecordingUI",
    "DiskArbitration", "DriverKit", "EventKit", "ExceptionHandling", "ExecutionPolicy",
    "ExtensionFoundation", "ExternalAccessory", "FileProvider", "FileProviderUI", "FinderSync",
    "ForceFeedback", "Foundation", "GLKit", "GSS", "GameController", "GameKit", "GameplayKit",
    "HealthKit", "IOBluetooth", "IOKit", "IOSurface", "ImageCaptureCore", "ImageIO", "InputMethodKit",
    "InstantMessage", "Intents", "JavaScriptCore", "JavaRuntimeSupport", "Kernel", "LDAP", "LinkPresentation",
    "LocalAuthentication", "MLCompute", "MapKit", "MediaAccessibility", "MediaLibrary", "MediaPlayer",
    "MediaToolbox", "Metal", "MetalKit", "MetalPerformanceShaders", "MetricKit", "ModelIO",
    "MultitouchSupport", "NaturalLanguage", "NearFieldCommunication", "NetFS", "Network",
    "NetworkExtension", "NotificationCenter", "OSLog", "OpenAL", "OpenCL", "OpenDirectory", "OpenGL",
    "PCSC", "PDFKit", "PassKit", "PencilKit", "Photos", "PhotosUI", "PreferencePanes", "PushKit",
    "Quartz", "QuartzCore", "QuickLook", "QuickLookThumbnailing", "RealityKit", "ReplayKit",
    "Ruby", "SafariServices", "SceneKit", "ScreenCaptureKit", "ScreenSaver", "ScriptingBridge",
    "Security", "SecurityFoundation", "SecurityInterface", "SensorKit", "ServiceManagement",
    "SharedWithYou", "Social", "Speech", "SpriteKit", "StoreKit", "SwiftUI", "SyncServices",
    "SystemConfiguration", "SystemExtensions", "Tcl", "Tk", "Translation", "UniformTypeIdentifiers",
    "UserNotifications", "UserNotificationsUI", "VideoSubscriberAccount", "VideoToolbox", "Vision",
    "WebKit", "WidgetKit",
]
IOSS = ["16.2 (20C65)", "16.3 (20D47)", "16.4 (20E247)", "16.5 (20F66)", "17.0 (21A329)", "17.1 (21B74)",
        "17.2 (21C62)", "18.0 (22A3351)", "18.1 (22B83)", "26.0 (23A5332a)"]
REPOS = ["notes-app", "api-gateway", "snout", "data-pipeline", "website-2025", "mobile-shell",
         "infra-terraform", "ml-notebooks", "receipts-ocr", "homelab-dash"]
BREW = ["openssl@3", "openssl@1.1", "python@3.12", "python@3.13", "node", "rustup", "git", "gh", "jq",
        "ripgrep", "fd", "fzf", "imagemagick", "ffmpeg", "wget", "curl", "sqlite", "readline", "zlib",
        "libpng", "libjpeg-turbo", "libtiff", "webp", "harfbuzz", "freetype", "fontconfig", "pango",
        "cairo", "glib", "icu4c", "boost", "protobuf", "grpc", "cmake", "ninja", "llvm", "go", "rust",
        "openjdk", "maven", "gradle", "postgresql@16", "redis", "mysql", "docker", "podman", "qemu",
        "wireshark", "tesseract", "opencv", "pyenv", "nvm", "uv", "deno", "bun", "zig", "swiftformat",
        "swiftlint", "carthage", "cocoapods", "xcbeautify", "xcodegen", "tuist", "mint", "sourcery", "periphery"]
MOBILE_ASSETS = [
    "UAF_Siri_Understanding", "Font8", "Font9", "Font11", "Font12", "TTS", "Speech", "Lexicon",
    "Dictation", "MLSpeech", "Siri", "Safari", "Authentication", "WebKit", "Security", "OpenTrust",
    "Localization", "Emoji", "Animoji", "Typeface", "Desktop", "Bridge", "PPD", "Fonts", "Lexicons",
    "TextToSpeech", "IM", "Keyboard", "AOP", "Foundation", "LanguageModel", "Linguistics", "SmartPrompt",
    "TimeZoneUpdate", "MACMonitor", "Hair", "Portrait", "Camera", "Retina", "XRPC", "Bedtime", "Fitness",
    "Health", "HomeKit", "Magnifier", "Metal", "Shazam", "Spotlight", "Translation", "Voice", "Wallpaper",
    "Weather", "WLAN",
]

CODE = ["{}.ts", "{}.tsx", "{}.rs", "{}.go", "{}.py", "{}.vue", "{}.css", "{}.json"]
HEADERS = ["{}.h", "NS{}.h", "{}_{}.h", "{}Private.h"]
PLIST = ["{}.plist", "ByHost/com.example.{}.{}.plist", "{}.strings"]
LOCTABLE = ["{}.loctable", "{}.nib", "{}.strings", "Info.plist", "version.plist"]
LOGS = ["{}.log", "{}-{}.log", "{}_{}.txt"]


def framework(t, base, name, binary):
    """A macOS framework bundle: binary, headers, resources."""
    a = base + "/Versions/A"
    t.file(a + "/" + name, one_of(t.rng, SIZES[binary]))
    t.files(a + "/Headers", t.rng.randint(4, 50), HEADERS, sizes(t, "tiny"))
    t.files(a + "/Modules", 1, ["module.modulemap"], sizes(t, "tiny"))
    t.files(a + "/Resources", t.rng.randint(0, 30), LOCTABLE, sizes(t, "tiny"))


def app(t, name, frameworks, resource_count, resources, extra=()):
    base = "Applications/" + name + ".app/Contents"
    t.file(base + "/MacOS/" + name.replace(" ", ""), one_of(t.rng, SIZES["big"]))
    for fw in frameworks:
        framework(t, base + "/Frameworks/" + fw + ".framework", fw, "medium")
    t.files(base + "/Resources", resource_count, resources, sizes(t, "small"))
    for d, count, names, kind in extra:
        t.files(base + "/" + d, count, names, sizes(t, kind))


def build(t):
    rng = t.rng
    U = "Users/demo"
    L = U + "/Library"

    # ---- Xcode -------------------------------------------------------------
    X = "Applications/Xcode.app/Contents"
    for fw in FRAMEWORKS:
        framework(t, X + "/Frameworks/" + fw + ".framework", fw, "medium")
    for fw in ["XCTest", "XCBuild", "SWBCore", "IDEFoundation", "DVTFoundation", "DVTDeviceFoundation",
               "XcodeDev", "SourceKit", "InstrumentsKit", "XCTAutomationSupport"]:
        framework(t, X + "/SharedFrameworks/" + fw + ".framework", fw, "big")
    t.in_dirs(X + "/PlugIns", "{i}.xcplugin/Contents", 90, 14, ["MacOS/{}", "Resources/{}", "Info.plist"], sizes(t, "small"))
    t.files(X + "/Developer/usr/bin", 640, ["{}", "{}-{}", "swift-{}", "llvm-{}", "xcrun", "xcodebuild", "ibtool"],
            sizes(t, "bulk"))
    toolchain = X + "/Toolchains/XcodeDefault.xctoolchain"
    for sub in ["usr/bin", "usr/lib", "usr/lib/swift", "usr/lib/swift/macosx", "usr/lib/clang",
                "usr/local/bin", "usr/local/lib", "lib", "lib/swift", "lib/clang", "bin", "libexec"]:
        t.files(toolchain + "/" + sub, rng.randint(10, 120),
                ["{}", "lib{}.dylib", "lib{}.a", "{}-{}", "swift-{}", "llvm-{}", "{}.swiftmodule"], sizes(t, "bulk"))
    sdk = X + "/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk"
    t.files(sdk + "/usr/include", 2400, ["{}.h", "{}_{}.h", "t_{}.h", "lib{}.h", "i_{}.h"], sizes(t, "tiny"))
    t.files(sdk + "/usr/include/sys", 420, ["{}.h", "_{}.h"], sizes(t, "tiny"))
    t.files(sdk + "/usr/lib", 1500, ["lib{}.tbd", "lib{}._{}.tbd", "lib{}.dylib"], sizes(t, "small"))
    for fw in SDK_FRAMEWORKS:
        framework(t, sdk + "/System/Library/Frameworks/" + fw + ".framework", fw, "medium")
    t.in_dirs(X + "/Developer/Library/Xcode/Plug-ins", "{i}.xcplugin/Contents", 260, 9, ["MacOS/{}", "Resources/{}", "Info.plist"], sizes(t, "small"))
    t.in_dirs(X + "/Developer/Library/Xcode/Templates", "{i}.xctemplate", 900, 5, ["___FILEBASENAME___.swift", "TemplateInfo.plist", "{}.m", "{}.h", "Diagram/{}.pdf"], sizes(t, "tiny"))
    t.in_dirs(X + "/Resources", "{L}.lproj", 40, 7, ["{}.strings", "{}.stringsdict"], sizes(t, "tiny"))
    t.files(X + "/Resources", 1800, ["{}.png", "{}.pdf", "{}.tiff", "{}.car", "{}.ttf"], sizes(t, "small"))
    t.in_dirs(X + "/Resources/PeggedTemplates", "{i}.xctemplate", 3200 // 6, 6, ["___FILEBASENAME___.swift", "TemplateInfo.plist", "{}.xib", "{}.pdf"], sizes(t, "tiny"))

    # ---- other applications ------------------------------------------------
    app(t, "Safari", ["SafariShared", "WebUI", "BrowserEngineCore"], 260, ["{}.png", "{}.pdf", "{}.nib", "{}.strings", "Info.plist", "ApplicationStub_.icns"])
    app(t, "Final Cut Pro", ["Flexo", "ProEngine", "Luna", "SkyLight", "ChunkList", "FFCPRendering"], 4200,
        ["{}.png", "{}.tiff", "{}.nib", "{}.mol", "{}.ttf", "{}.lproj/{}.strings"], [("Resources/Fonts", 220, ["{}.ttf", "{}.otf"], "medium")])
    app(t, "Logic Pro", ["Slate", "ARAE", "ACE", "MABundle", "CDSAudioUnits"], 3800,
        ["{}.png", "{}.nib", "{}.cst", "{}.plist", "{}.lpi"], [("Resources/Impulse Responses", 140, ["{}.wav", "{}.aif", "{}.sdir"], "audio")])
    app(t, "Steam", ["steamhelper", "SteamHelper", "libsteam"], 900, ["{}.pak", "{}.so", "{}.dylib", "{}.png", "steam_ui_{}.json"])
    app(t, "Visual Studio Code", ["Code Helper (Plugin)", "Code Helper (Renderer)"], 5200, ["{}.js", "{}.json", "{}.css", "{}.html", "{}.node", "{}.ttf", "tsconfig_{}.json"])
    app(t, "Slack", ["Slack Helper", "Squirrel"], 1400, ["{}.js", "{}.json", "{}.asar", "{}.pak", "{}.dat"])
    app(t, "Figma", ["Figma Helper"], 620, ["{}.js", "{}.pak", "{}.dat", "{}.png"])
    app(t, "Docker", ["Docker Backend", "com.docker.backend"], 900, ["{}.json", "{}.dylib", "{}.ttf", "{}.png"])
    app(t, "Microsoft Word", ["Microsoft Word", "MSODE"], 1900, ["{}.png", "{}.plist", "{}.lproj/{}.strings", "{}.ttf"])
    app(t, "Adobe Photoshop 2025", ["Adobe Photoshop 2025", "ahclient", "aicuiv2", "CoolType", "AGM", "BIB", "ACE",
                                    "AdobeXMP", "dvaui", "dvacore", "dvamarshal", "mesc"], 9800,
        ["{}.png", "{}.pak", "{}.8bi", "{}.tpl", "{}.acb", "{}.ase", "{}.ffi", "{}.inf", "{}.thm", "Presets/{}/{}"])

    # ---- developer libraries ----------------------------------------------
    for i in range(9):
        dd = L + "/Developer/Xcode/DerivedData/Notes-%02d_Er3xQ1aPlm2NoPqRsTuVwXyZ" % i
        t.files(dd + "/Build/Intermediates.noindex", rng.randint(300, 1600), ["{}.o", "{}.d", "{}.SwiftFileList", "{}.hmap", "{}.json", "{}.xcfilelist"], sizes(t, "tiny"))
        t.files(dd + "/Build/Products/Debug", rng.randint(12, 90), ["{}.app/Contents/MacOS/{}", "{}.framework/{}", "{}.dylib", "{}.swiftmodule"], sizes(t, "medium"))
        t.files(dd + "/Index.noindex/DataStore", rng.randint(500, 2400), ["{}.ots", "{}.owi", "{}.o", "{}.uidx", "{}.refs", "{}.pairs"], sizes(t, "tiny"))
        t.files(dd + "/Index.noindex/NoIndex", rng.randint(0, 400), ["{}.txt", "{}.json", "{}.plist", "{}.strings"], sizes(t, "tiny"))
        t.files(dd + "/Logs/Build", rng.randint(2, 40), ["{}.xcactivitylog", "LogStoreManifest.data", "{}.xcbkptlist"], sizes(t, "small"))
        t.files(dd + "/ModuleCache.noindex", rng.randint(20, 200), ["{}.pcm", "{}.swiftmodule", "{}.swiftdoc", "{}.timestamp"], sizes(t, "tiny"))
    for ver in IOSS:
        s = L + "/Developer/Xcode/iOS DeviceSupport/" + ver + "/Symbols"
        t.files(s, 5, ["dyld_shared_cache_arm64e", "dyld_shared_cache_arm64", "dyld_shared_cache_arm64e.01",
                        "dyld_shared_cache_arm64e.{d}", "dyld_shared_cache_arm64e.symbols"], sizes(t, "big"))
        t.files(s + "/usr/lib", 300, ["lib{}.dylib", "lib{}._{}.dylib", "{}.dylib"], sizes(t, "small"))
        for fw in ["UIKit", "Foundation", "CoreFoundation", "SwiftUI", "UIKitCore", "CoreAnimation", "CoreText", "CoreGraphics"]:
            t.file(s + "/System/Library/Frameworks/" + fw + ".framework/" + fw, one_of(rng, SIZES["big"]))
    for i in range(8):
        dev = L + "/Developer/CoreSimulator/Devices/%08x-%04x-4%03x-9%03x-%012x" % (
            rng.randrange(16 ** 8), rng.randrange(16 ** 4), rng.randrange(16 ** 3), rng.randrange(16 ** 3), rng.randrange(16 ** 12))
        for j in range(rng.randint(3, 9)):
            t.files(dev + "/data/Containers/Bundle/Application/%08x-0000-4000-8000-%012x/Notes %d.app" % (rng.randrange(16 ** 8), rng.randrange(16 ** 12), j),
                    rng.randint(2, 8), ["Notes", "Info.plist", "{}.png", "Assets.car", "embedded.mobileprovision"], sizes(t, "small"))
            c = dev + "/data/Containers/Data/Application/%08x-1111-4111-8111-%012x/Library" % (rng.randrange(16 ** 8), rng.randrange(16 ** 12))
            t.files(c + "/Caches", rng.randint(10, 240), ["{}.db", "{}.sqlite", "{}.sqlite-wal", "{}.plist", "Cache.db", "{}.json", "{i}.bin"], sizes(t, "small"))
            t.files(c + "/Preferences", rng.randint(2, 9), ["com.example.notes{}.plist", "{}.plist"], sizes(t, "tiny"))
    for i in range(6):
        arc = L + "/Developer/Xcode/Archives/2026-0%d-1%d/Notes %d.xcarchive" % (i + 1, i, i)
        t.files(arc, rng.randint(20, 120), ["{}.swiftmodule", "{}.d", "{}.o", "{}.hmap", "Info.plist", "{}.strings"], sizes(t, "tiny"))
        t.in_dirs(arc + "/dSYMs", "{i}.app.dSYM/Contents/Resources/DWARF", 3, 3, ["Notes"], sizes(t, "big"))
    t.files(L + "/Developer/Xcode/UserData/IB Support", 12, ["{}.dsd", "{}.plist", "{}.nib"], sizes(t, "small"))

    # ---- caches ------------------------------------------------------------
    C = L + "/Caches"
    t.files(C + "/Homebrew/downloads", 34, ["{}--{}.pkg", "{}--{}.tar.gz", "{}--{}.bottle.tar.gz", "{}--{}.zip", "{}--{}.rb"], sizes(t, "big"))
    t.files(C + "/Homebrew/api", 4, ["formula.jws.json", "cask.jws.json", "formula_names.txt", "all.json"], sizes(t, "tiny"))
    t.files(C + "/Google/Chrome/Default/Cache/Cache_Data", 3000, ["f_{x:016x}", "data_{d}", "index-dir/the-real-index", "_{}_"], sizes(t, "small"))
    t.files(C + "/Google/Chrome/Profile 1/Cache/Cache_Data", 1500, ["f_{x:016x}", "data_{d}"], sizes(t, "small"))
    t.files(C + "/Google/Chrome/Default/Code Cache/js", 2500, ["f_{x:016x}", "index-dir/the-real-index"], sizes(t, "tiny"))
    t.files(C + "/com.apple.helpd", 80, ["{}.psp", "{}.helpd", "{}.cache"], sizes(t, "medium"))
    t.files(C + "/com.apple.dt.Xcode", 1200, ["{x}/{x}", "{}.xcactivitylog", "{}.plist", "snapshots/{}/{}"], sizes(t, "small"))
    t.files(C + "/com.apple.iconservices.store", 2600, ["{}.csstore", "store_{}.db"], sizes(t, "small"))
    t.in_dirs(C + "/TypeScript", "{x}/node_modules", 20, 40, ["{}/{}/index.js", "{}/{}/package.json", "{}/{}/README.md", ".package-lock.json"], sizes(t, "tiny"))
    t.in_dirs(C + "/pip", "{x}", 60, 60, ["{}/{}/{}.whl", "{}/{}/{}.tar.gz", "body", "control"], sizes(t, "small"))
    t.in_dirs(C + "/yarn/v6", "npm-{i}-integrity", 400, 8, ["node_modules/{}/index.js", "node_modules/{}/package.json", ".yarn-integrity"], sizes(t, "tiny"))
    t.in_dirs(C + "/ms-playwright", "{i}", 4, 180, ["chrome-mac/Chromium Framework.framework/Versions/Current/Chromium Framework", "resources/{}", "{}.pak", "{}.dat"], sizes(t, "medium"))
    t.files(C + "/JetBrains/PyCharm2025.2", 900, ["{}.idx", "{}.values", "{}.keystream", "{}.storage"], sizes(t, "small"))
    t.files(C + "/com.apple.Safari", 3200, ["f_{x:016x}", "Cache.db", "DbMarker.plist", "{}.binarycookies"], sizes(t, "small"))
    t.files(C + "/com.apple.mail", 480, ["{}.external", "{}.abc", "{}.plist", "{}.emlx"], sizes(t, "small"))
    t.files(C + "/CloudKit", 360, ["{}.ckrecord", "{}.db", "record-map_{}.sqlite", "{}.plist"], sizes(t, "small"))
    t.files(C + "/com.apple.CoreSimulator.Caches", 900, ["{}.dylib", "{}.plist", "{}.db"], sizes(t, "small"))
    t.files(C + "/CocoaPods", 900, ["{}-{}.tar.gz", "{}-{}.zip", "Specs/{}/{}/{}"], sizes(t, "small"))

    # ---- application support -----------------------------------------------
    A = L + "/Application Support"
    t.in_dirs(A + "/Steam/steamapps/shadercache", "{i}", 12, 900, ["{x}", "{x}_{i}", "shader_cache_{}.bin"], sizes(t, "small"))
    t.in_dirs(A + "/Steam/steamapps/common", "{W} {W}", 4, 1400, ["{}.pak", "{}.so", "{}.dylib", "data/{}", "textures/{}.dds"], sizes(t, "medium"))
    t.in_dirs(A + "/Steam/steamapps/workshop/content/292030", "{i}", 40, 120, ["{}.vpk", "{}.gma", "{}.zip", "preview.jpg"], sizes(t, "small"))
    t.files(A + "/Steam/logs", 60, ["{}.txt", "connection_log_{}.txt", "content_log_{}.txt"], sizes(t, "small"))
    t.in_dirs(A + "/Code/User/workspaceStorage", "{x}", 40, 14, ["state.vscdb", "state.vscdb.backup", "{}.json"], sizes(t, "small"))
    t.in_dirs(A + "/Code/CachedData", "{i}", 40, 20, ["data_{d}", "f_{x:016x}", "index"], sizes(t, "small"))
    t.files(A + "/Code/Cache", 700, ["data_{d}", "f_{x:016x}", "index"], sizes(t, "small"))
    t.files(A + "/Code/CachedExtensionVSIXs", 40, ["{}-{}.vsix"], sizes(t, "medium"))
    t.files(A + "/Slack/Cache", 1800, ["data_{d}", "f_{x:016x}", "{}.ldb", "{}.sst"], sizes(t, "small"))
    t.in_dirs(A + "/Slack/Service Worker/CacheStorage", "{x}", 60, 15, ["index", "{}_0", "{}_1"], sizes(t, "small"))
    t.files(A + "/Discord/Cache", 2600, ["data_{d}", "f_{x:016x}"], sizes(t, "small"))
    t.files(A + "/Figma", 600, ["{}.db", "{}.ld", "{}.sst", "{}.json", "settings.json"], sizes(t, "small"))
    t.files(A + "/Docker Desktop", 40, ["{}.json", "{}.log", "daemon-{}.log"], sizes(t, "small"))
    t.files(A + "/Adobe/Common/Media Cache Files", 1400, ["{}.cfa", "{}.pek", "{}.qpk"], sizes(t, "medium"))
    t.files(A + "/Adobe/Common/Plug-ins/7.0/MediaCore/cc/2025", 400, ["{}.plist", "{}.json"], sizes(t, "tiny"))
    t.files(A + "/Adobe/Color", 120, ["{}.ase", "{}.acb", "{}.csf"], sizes(t, "tiny"))
    t.files(A + "/CrashReporter", 90, ["Preferences_{}.plist"], sizes(t, "tiny"))
    t.in_dirs(A + "/MobileSync/Backup", "{x:040x}", 2, 3000, ["{x:040x}", "Info.plist", "Manifest.db", "Status.plist"], sizes(t, "backup"))
    t.files(A + "/CallHistoryDB", 30, ["call_history.db", "{}.db-wal", "{}.db-shm", "{}.plist"], sizes(t, "small"))
    t.files(A + "/SyncServices", 400, ["{}.tdb", "{}.db", "{}.plist", "{}.txt"], sizes(t, "small"))
    t.files(A + "/com.apple.TCC", 4, ["TCC.db", "TCC.db-wal", "TCC.db-shm", "adpmap.plist"], sizes(t, "tiny"))
    t.files(A + "/Knowledge", 60, ["knowledgeC.db", "{}.db", "{}.db-wal", "{}.plist"], sizes(t, "small"))
    t.in_dirs(A + "/Sublime Text/Packages", "{i}", 60, 40, ["{}.py", "{}.sublime-settings", "{}.json"], sizes(t, "tiny"))
    t.files(A + "/Zotero", 20, ["zotero.sqlite", "{}.sqlite", "{}.json"], sizes(t, "small"))
    t.in_dirs(A + "/Anki2/profiles/default/collection.media", "{i}", 20, 160, ["{}.png", "{}.jpg", "{}.mp3", "{}.webp"], sizes(t, "small"))

    t.files(L + "/Containers/com.apple.Safari/Data/Library/Caches", 1800, ["f_{x:016x}", "data_{d}", "Cache.db"], sizes(t, "small"))
    t.files(L + "/Containers/com.apple.Safari/Data/Library/Saved Application State", 6, ["com.apple.Safari.savedState/windows.plist", "{}.plist", "{}.data"], sizes(t, "tiny"))
    t.in_dirs(L + "/Containers/com.apple.PhotosAgent", "{x}/Data/Library/Caches", 20, 220, ["{}.db", "{}.sqlite-wal", "{}.bin", "{}.json"], sizes(t, "small"))
    t.files(L + "/Containers/com.apple.mail/Data/Library/Mail Downloads", 180, ["{}.eml", "{}.partial", "Message-{}.emlxpart"], sizes(t, "small"))
    t.files(L + "/Group Containers/group.com.apple.secure-control-center-preferences", 40, ["{}.plist", "{}.db", "{}.sqlite"], sizes(t, "tiny"))
    t.files(L + "/Group Containers/group.com.apple.notes", 60, ["NoteStore.sqlite", "NoteStore.sqlite-wal", "NoteStore.sqlite-shm", "{}.plist", "{}.json"], sizes(t, "small"))
    t.in_dirs(L + "/Group Containers/UBF8T346G9.OneDriveFileSync", "{i}", 10, 350, ["{}.dat", "{}.odb", "{}.tmp", "Business1/{}"], sizes(t, "small"))
    t.files(L + "/Group Containers/UBF8T346G9.Office/Outlook", 240, ["{}.xml", "{}.odb", "{}.idx", "{}.dat"], sizes(t, "small"))
    t.in_dirs(L + "/Group Containers/EQHX358LY8.com.adobe.PDFViewer", "{i}/DC", 20, 60, ["{}.json", "{}.nlp", "{}.dat"], sizes(t, "small"))
    t.files(L + "/Messages", 12, ["chat.db", "chat.db-wal", "chat.db-shm", "{}.db"], sizes(t, "bulk"))
    t.files(L + "/Messages/Signatures", 6, ["{}.mailsignature", "{}.webarchive"], sizes(t, "tiny"))
    t.in_dirs(L + "/Mail/V9", "{i}", 20, 400, ["{}.emlx", "{}.emlxpart", "Info.plist", "mbox/{}"], sizes(t, "small"))
    t.files(L + "/Mail/V9/MailData", 30, ["Envelope Index", "Envelope Index-wal", "Envelope Index-shm", "{}.plist", "Accounts.plist"], sizes(t, "small"))
    t.files(L + "/Logs/DiagnosticReports", 900, ["{W}-{stamp}.ips", "{W}-{stamp}.crash", "{W}-{stamp}.diag", "Retired/{W}-{stamp}.ips"], sizes(t, "tiny"))
    t.files(L + "/Logs/CrashReporter", 60, ["{}.plist", "{}.diag"], sizes(t, "tiny"))
    t.files(L + "/Logs/Adobe", 220, ["{}-{}-{}.log", "Adobe_{}-{}.log"], sizes(t, "small"))
    t.files(L + "/Logs/Google", 80, ["chrome_{}.log", "google_update_{}.log", "{}.log"], sizes(t, "small"))
    t.files(L + "/Logs/Transmission", 40, LOGS, sizes(t, "small"))
    t.in_dirs(L + "/Logs/JetBrains", "threadDumps-freeze-{i}-{x}", 30, 10, ["idea.log", "idea_{}.log", "{}.log", "{}.json"], sizes(t, "small"))
    t.files(L + "/Logs/CoreSimulator", 400, ["{}-{}.log", "{}.log"], sizes(t, "small"))
    t.in_dirs(L + "/Saved Application State", "com.example.{}.savedState", 120, 3, ["windows.plist", "data.data", "Data.data"], sizes(t, "tiny"))
    t.in_dirs(L + "/WebKit", "{W}.{W}.{W}", 30, 300, ["WebsiteData/ResourceLoadStatistics/{}-{}.binarycookies", "{}/Storage/{}.sqlite3", "{}/LocalStorage/{}.localstorage.sqlite3"], sizes(t, "small"))
    t.in_dirs(L + "/HTTPStorages", "{W}.{W}.{W}", 80, 25, ["{}.binarycookies", "{}.plist", "{}.db"], sizes(t, "tiny"))
    t.files(L + "/Cookies", 12, ["Cookies.binarycookies", "HSTS.plist", "{}.binarycookies"], sizes(t, "tiny"))
    t.files(L + "/Preferences", 420, PLIST, sizes(t, "tiny"))
    t.files(L + "/Keychains", 8, ["login.keychain-db", "metadata.keychain-db", "{}.keychain-db"], sizes(t, "small"))
    t.files(L + "/Fonts", 240, ["{}-{}.ttf", "{}.otf", "{}{}.ttf", "{}-{}.woff2"], sizes(t, "medium"))
    t.files(L + "/Sounds", 12, ["{}.aif", "{}.caf", "{}.wav"], sizes(t, "small"))
    t.in_dirs(L + "/CloudStorage/Dropbox", "{i}", 20, 180, ["{}.pdf", "{}.docx", "{}.sketch", "{}/{}"], sizes(t, "small"))
    t.in_dirs(L + "/CloudStorage/OneDrive-Personal", "{i}", 40, 420, ["{}.docx", "{}.xlsx", "{}.pptx", "{}.pdf", "{}/{}"], sizes(t, "small"))
    t.in_dirs(L + "/CloudStorage/GoogleDrive", "{W}", 15, 130, ["{}.gdoc", "{}.gsheet", "{}.pdf", "{}.jpg", "{}/{}"], sizes(t, "small"))

    # ---- media -------------------------------------------------------------
    t.in_dirs(U + "/Movies/iMovie Library.imovielibrary/Theater", "{i}", 4, 6, ["{}.mov", "{}.m4v", "ThumbnailTile.jpg"], sizes(t, "video"))
    t.in_dirs(U + "/Movies/Final Cut Events", "{i} Event/Original Media", 2, 10, ["{}.mov", "{}.mp4", "{}.wav"], sizes(t, "video"))
    t.in_dirs(U + "/Movies/Final Cut Events", "{i} Event/Transcoded Media", 2, 10, ["{}.m4v", "{}.mov"], sizes(t, "video"))
    t.in_dirs(U + "/Movies/Final Cut Events", "{i} Event/Render Files", 2, 10, ["{}.mov", "{}.m4v"], sizes(t, "video"))
    t.files(U + "/Movies/Screen Recordings", 90, ["Screen Recording {date} at {time}.mov", "Recording {date} {time}.mov"], sizes(t, "video"))
    t.files(U + "/Movies/Zoom", 20, ["Zoom Meeting {date} {time}.mp4", "Zoom_{}.mp4"], sizes(t, "video"))
    t.files(U + "/Movies/Exports", 22, ["{}.mp4", "{}_final_final_v2.mp4", "{}-1080p.mov"], sizes(t, "video"))
    for show, season, n in [("Planet Unknown", 1, 8), ("Blue Horizon", 2, 10), ("The Long Night", 1, 6), ("City of Statues", 1, 8)]:
        t.files("%s/Movies/TV/%s/Season %02d" % (U, show, season), n, ["S%02dE0{}.mkv" % season, "S%02dE{}.mkv" % season], sizes(t, "video"))

    P = U + "/Pictures/Photos Library.photoslibrary"
    t.in_dirs(P + "/originals", "{b:02x}", 96, 300, ["IMG_{i:04d}.HEIC", "IMG_{i:04d}.JPG", "IMG_{i:04d}.MOV"], sizes(t, "photo"))
    t.in_dirs(P + "/resources/derivatives", "{b:02x}/masters", 64, 200, ["{}.thm", "{}.tiny", "{}.heic"], sizes(t, "small"))
    t.files(P + "/database", 40, ["Photos.sqlite", "Photos.sqlite-wal", "Photos.sqlite-shm", "db/manifest.db", "db/{}.sqlite", "{}.plist"], sizes(t, "small"))
    t.files(P + "/database/db", 30, ["uuid_svd", "uuid_dvd", "dbTestMap.db", "{}.db"], sizes(t, "small"))
    t.files(U + "/Pictures/Lightroom", 60, ["{}-{}-{}.lrprev", "{}.json"], sizes(t, "medium"))
    t.file(U + "/Pictures/Lightroom/Lightroom Catalog.lrcat", one_of(rng, SIZES["medium"]))
    t.file(U + "/Pictures/Lightroom/Lightroom Catalog.lrcat-data", one_of(rng, SIZES["big"]))
    t.files(U + "/Pictures/Lightroom/Backups", 12, ["Lightroom Catalog-{date} {time}.lrcat"], sizes(t, "medium"))
    t.in_dirs(U + "/Pictures/RAW Imports", "IMG_{i:04d}", 20, 240, ["DSC_{i:04d}.NEF", "DSC_{i:04d}.CR3", "DSC_{i:04d}.ARW", "_DSF{}_{}.DNG"], sizes(t, "photo"))
    t.in_dirs(U + "/Pictures/Exports", "{W} export", 20, 130, ["{}.jpg", "{}.png", "{}.tif"], sizes(t, "photo"))
    t.files(U + "/Pictures/Photo Booth", 80, ["Photo {d}.jpg", "Photo on {date}.jpg", "Photo {d} (1).jpg"], sizes(t, "photo"))
    t.files(U + "/Pictures/屏幕截图", 160, ["截屏{date} {time}.png", "Screen Shot {date} at {time}.png"], sizes(t, "small"))
    t.files(U + "/Pictures/Wallpapers", 40, ["{}.jpg", "{}.heic", "{}.png"], sizes(t, "photo"))

    t.in_dirs(U + "/Music/Music/Media/Music", "{W}", 60, 12, ["{W} - {W}.m4a", "{} - {}.mp3", "{}.aiff", "{}.m4p", "Cover Art/{}.itc"], sizes(t, "audio"))
    t.files(U + "/Music/_Logic Projects", 30, ["{}.logicx", "Untitled {d}.logicx", "{}.als"], sizes(t, "medium"))
    t.in_dirs(U + "/Music/Samples", "{W}", 6, 300, ["{}.wav", "{}.aif", "{}.sd", "{}.exm"], sizes(t, "audio"))
    t.files(U + "/Music/Impulse Responses", 140, ["{}.wav", "{}.aif", "{}.sdir"], sizes(t, "audio"))
    t.in_dirs(U + "/Music/iTunes/iTunes Media/Music", "{W}", 40, 11, ["{}.m4a", "{}.mp3", "{}.m4p", "Cover Art/{}.itc"], sizes(t, "audio"))
    t.files(U + "/Music/GarageBand", 20, ["{}.band", "{}.aif", "{}.logicx"], sizes(t, "medium"))

    # ---- documents ---------------------------------------------------------
    D = U + "/Documents"
    vms = D + "/Virtual Machines.localized"
    for vm, n in [("Ubuntu 24.04 Dev.vmwarevm", 9), ("Windows 11 Eval.vmwarevm", 7), ("macOS Testing.pvm", 5)]:
        for i in range(n):
            t.file("%s/%s/Virtual Disk-s%03d.vmdk" % (vms, vm, i + 1), rng.randint(260 * MIB, 512 * MIB))
    for repo in REPOS:
        base = D + "/Projects/" + repo
        t.files(base, rng.randint(3, 12), ["README.md", "LICENSE", "package.json", "Cargo.toml", "go.mod", "pyproject.toml", "Makefile", "Dockerfile", ".env.example", "docker-compose.yml"], sizes(t, "tiny"))
        t.in_dirs(base + "/src", "{i}", 8, 28, CODE, sizes(t, "tiny"))
        t.files(base + "/src", rng.randint(20, 120), CODE, sizes(t, "tiny"))
        t.files(base + "/tests", rng.randint(8, 80), ["test_{}.py", "{}.test.ts", "{}_test.go", "{}_spec.rb", "{}.spec.ts"], sizes(t, "tiny"))
        t.in_dirs(base + "/.git/objects", "{b:02x}", 60, 30, ["{X:038x}"], sizes(t, "tiny"))
        t.files(base + "/.git", 14, ["index", "HEAD", "config", "packed-refs", "ORIG_HEAD", "description", "hooks/{}", "info/exclude"], sizes(t, "tiny"))
        t.files(base + "/docs", rng.randint(2, 30), ["{}.md", "{}.png", "{}.svg", "{}.pdf"], sizes(t, "small"))
        if rng.random() < 0.6:
            t.in_dirs(base + "/node_modules", "{i}", 40, 30, ["index.js", "package.json", "README.md", "dist/{}.js", "src/{}.ts"], sizes(t, "tiny"))
        if rng.random() < 0.5:
            t.in_dirs(base + "/target/debug", "{i}", 3, 180, ["deps/{}", "build/{}-{}-{}/out/{}", "incremental/{i}/{}"], sizes(t, "small"))
        if rng.random() < 0.4:
            t.in_dirs(base + "/.venv/lib/python3.12/site-packages", "{i}", 20, 40, ["__init__.py", "{}/{}.py", "{}.so", "{}.pyi"], sizes(t, "tiny"))
    t.files(D + "/设计稿/官网改版 2026", 120, ["首页 v{}.fig", "详情页-{}.fig", "组件库{}.fig", "{}.sketch", "切图/{}/{}.png", "标注-{}.pdf"], sizes(t, "medium"))
    t.in_dirs(D + "/设计稿", "{i} 项目", 8, 60, ["{}.fig", "{}.sketch", "导出/{}.png", "{}.pdf"], sizes(t, "medium"))
    t.in_dirs(D + "/プロジェクト", "{i}", 10, 45, ["{}.indd", "{}.ai", "{}.psd", "書き出し/{}.pdf", "{}.zip"], sizes(t, "medium"))
    t.files(D + "/财务", 40, ["{}年报表.xlsx", "{}季度汇总.xlsx", "发票_{}.pdf", "预算-{}.numbers", "{}.csv", "报销单{}.docx"], sizes(t, "small"))
    t.files(D + "/Contracts", 60, ["{}_Contract_signed.pdf", "{}-NDA.pdf", "{} Agreement.pdf", "Scan_{}.pdf"], sizes(t, "small"))
    t.files(D + "/Resume", 14, ["Resume_{}.pdf", "Resume {}.docx", "cover-letter-{}.pdf", "{}.pages"], sizes(t, "tiny"))
    t.files(D + "/Blender", 20, ["{}.blend", "{}.blend1", "renders/{}.png", "textures/{}.exr", "{}.hdr"], sizes(t, "big"))
    t.in_dirs(D + "/Unity Projects", "{i}/Assets", 4, 500, ["{}.prefab", "{}.unity", "{}.png", "Scripts/{}.cs", "{}/{}.fbx"], sizes(t, "small"))
    t.in_dirs(D + "/Unity Projects", "{i}/Library", 4, 500, ["Artifacts/{}", "ArtWork/{}", "SourceAssetDB", "{}.bin"], sizes(t, "small"))
    t.in_dirs(D + "/WeChat Files", "{i}/Msg/File", 4, 200, ["{}.docx", "{}.xlsx", "{}.pdf", "{}.zip", "{}.mp4"], sizes(t, "medium"))
    t.in_dirs(D + "/WeChat Files", "{i}/Video", 4, 40, ["{}.mp4", "{}.jpg"], sizes(t, "medium"))
    t.in_dirs(D + "/Unreal Projects", "{i}", 3, 400, ["Content/{}.uasset", "Content/{}.umap", "DerivedDataCache/{}", "Saved/Logs/{}.log"], sizes(t, "small"))
    t.in_dirs(D + "/Xcode Projects", "{i}", 30, 6, ["{}.xcodeproj/project.pbxproj", "{i}/{}.swift", "{i}/Assets.xcassets/{}.imageset/{}.png", "{i}/Base.lproj/{}.storyboard"], sizes(t, "tiny"))
    t.files(D, 26, ["{}.pages", "{}.numbers", "{}.key", "Untitled {d}.rtf", "notes-{date}.md", "{}.docx", "Scanned Document {d}.pdf", "{}.txt", "meeting-notes-{date}.md"], sizes(t, "small"))

    W = U + "/Downloads"
    t.files(W, 180, ["{}.dmg", "{}-{}.dmg", "{}Setup.zip", "{}-installer{}.pkg", "{}.pkg", "{}-{}.tar.gz", "{}-latest.zip", "{}.iso",
                     "{}-{}.whl", "{}-{}.xip", "{}.AppImage", "{}-{}.tgz", "{}_{}.deb", "unnamed-{}.jpg", "image{}.png", "{}.pdf"], sizes(t, "big"))
    t.files(W + "/Torrents", 40, ["{}.torrent", "{}-{}.torrent", "{} [{}].torrent"], sizes(t, "tiny"))
    t.files(W + "/Ubuntu ISOs", 6, ["ubuntu-24.04.2-desktop-amd64.iso", "ubuntu-22.04.5-desktop-amd64.iso", "ubuntu-24.10-live-server-amd64.iso",
                     "debian-12.9.0-amd64-DVD-1.iso", "Fedora-Live-Workstation-x86_64-41-1.4.iso", "Rocky-9.5-x86_64-dvd.iso"], sizes(t, "big"))
    t.files(W + "/Old backups", 14, ["backup-{date}.zip", "{W}-backup-{date}.tar.gz", "macbook-{date}.sparseimage"], sizes(t, "big"))
    t.files(W + "/收到文件", 90, ["{}.docx", "{}.xlsx", "{}.pdf", "{}.zip", "微信图片_{}.jpg", "{}.mp4", "{}.mov"], sizes(t, "medium"))
    t.files(U + "/Desktop", 90, ["{}.png", "Screenshot {}.png", "{}.pdf", "{}.docx", "{}.zip", "{}.key", "{}.csv", "{}.sketch", "{}.mp4", "clean-this-up.txt"], sizes(t, "small"))
    t.files(U + "/Desktop/untitled folder", 40, ["{}.png", "{}.jpg", "{}.txt", "{}.pdf"], sizes(t, "small"))
    t.files(U + "/Public/Drop Box", 12, ["{}.pdf", "{}.zip", "{}.png"], sizes(t, "small"))
    t.files(U + "/.ssh", 8, ["id_ed25519", "id_ed25519.pub", "known_hosts", "config", "id_rsa", "authorized_keys"], sizes(t, "tiny"))
    t.in_dirs(U + "/.config", "{i}", 30, 2, ["config.json", "config.toml", "settings.json", "{}.toml"], sizes(t, "tiny"))
    t.files(U + "/.config", 30, ["starship.toml", "git/config", "{}.json"], sizes(t, "tiny"))
    t.in_dirs(U + "/.npm/_cacache/content-v2/sha512", "{b:02x}/{b:02x}", 30, 150, ["{X:0120x}"], sizes(t, "small"))
    t.in_dirs(U + "/.cargo/registry/cache", "index.crates.io-{h:016x}", 6, 450, ["{}-{}.crate"], sizes(t, "small"))
    t.in_dirs(U + "/.cargo/registry/src", "index.crates.io-{h:016x}", 4, 260, ["src/{}.rs", "Cargo.toml", "README.md", "src/{}/{}.rs"], sizes(t, "tiny"))
    t.in_dirs(U + "/.rustup/toolchains", "{i}", 4, 400, ["lib/rustlib/{}", "lib/rustlib/{i}/lib/{}", "bin/{}"], sizes(t, "small"))
    t.in_dirs(U + "/.docker/overlay2", "{x}/diff", 20, 350, ["usr/lib/{}", "usr/bin/{}", "var/lib/{}", "etc/{}"], sizes(t, "small"))
    t.in_dirs(U + "/.gradle/caches", "{i}", 10, 250, ["{}/{}.jar", "{}/{}.pom", "{}.lock", "{}.bin"], sizes(t, "small"))
    t.in_dirs(U + "/.m2/repository", "{i}/{i}/{i}", 40, 12, ["{}-{}.jar", "{}-{}.pom", "{}-{}.sha1"], sizes(t, "small"))
    t.in_dirs(U + "/.pyenv/versions", "3.12.{d}/lib/python3.12/site-packages", 3, 450, ["{}/__init__.py", "{}/{}.py", "{}.so", "{}.dist-info/METADATA"], sizes(t, "tiny"))
    t.in_dirs(U + "/.vscode/extensions", "{W}.{W}-1.{d}.0", 30, 70, ["extension.js", "package.json", "{}.json", "out/{}.js", "node_modules/{}/index.js"], sizes(t, "tiny"))
    t.files(U + "/.Trash", 90, ["{}.dmg", "{}.zip", "{}.pdf", "{}.mp4", "{}.png", "{}.iso", "{}.docx"], sizes(t, "big"))
    t.files(U, 14, [".zsh_history", ".zshrc", ".bash_profile", ".gitconfig", ".viminfo", ".DS_Store", ".gitignore", ".eslintrc.json", ".tool-versions"], sizes(t, "tiny"))

    # ---- system ------------------------------------------------------------
    S = "System/Library"
    for a in MOBILE_ASSETS:
        base = S + "/AssetsV2/com_apple_MobileAsset_" + a
        t.in_dirs(base, "{X:040x}.asset", rng.randint(2, 40), rng.randint(1, 6),
                  ["asset.xml", "assetMetaData.xml", "{}.plist", "{}.bin", "{}.mlmodelc", "{}.dat", "{}.ttc", "{}.onnx"], sizes(t, "small"))
    t.files(S + "/Caches/com.apple.coresymbolicationd", 40, ["symbols_{}", "data_{d}", "shared_cache_{}", "pc_{}"], sizes(t, "big"))
    t.files(S + "/Caches/com.apple.iconservices.store", 900, ["{}.csstore", "store_{}.db", "{}.db"], sizes(t, "medium"))
    t.files(S + "/Caches/com.apple.dyld", 8, ["dyld_shared_cache_arm64e", "dyld_shared_cache_x86_64h", "dyld_shared_cache_arm64e.{}", "dyld_shared_cache_arm64e.01"], sizes(t, "big"))
    t.files(S + "/Caches/com.apple.kext", 20, ["{}.kext", "{}.mkext", "{}.plist"], sizes(t, "small"))
    t.files(S + "/Fonts", 90, ["{}.ttc", "{}.ttf", "{}.otf"], sizes(t, "medium"))
    t.files(S + "/Fonts/Supplemental", 330, ["{}.ttf", "{}.otf", "{}.ttc", "{} Sans {}.ttf"], sizes(t, "medium"))
    t.in_dirs(S + "/PrivateFrameworks", "{i}.framework/Versions/A/Resources", 140, 30, ["{}.plist", "{}.nib", "{}.loctable", "{}.png", "{}.strings"], sizes(t, "tiny"))
    t.in_dirs(S + "/PrivateFrameworks", "{i}.framework/Versions/A", 140, 1, ["{}"], sizes(t, "medium"))
    t.in_dirs(S + "/Frameworks", "{i}.framework/Versions/A/Resources", 150, 45, ["{}.plist", "{}.nib", "{}.loctable", "{}.png", "{}.strings", "{}.lproj/{}.strings"], sizes(t, "small"))
    t.in_dirs(S + "/CoreServices", "{i}.app/Contents/Resources", 60, 70, ["{}.plist", "{}.nib", "{}.png", "{}.icns", "{}.lproj/{}.strings"], sizes(t, "small"))
    t.in_dirs(S + "/CoreServices/CoreTypes.bundle/Contents/Resources", "{i}.lproj", 40, 4, ["{}.strings"], sizes(t, "tiny"))
    t.files(S + "/Extensions", 300, ["{}.kext/Contents/MacOS/{}", "{}.kext/Contents/Info.plist", "{}.kext/Contents/Resources/{}"], sizes(t, "small"))
    t.files(S + "/ExtensionKit/Extensions", 120, ["{}.appex/Contents/MacOS/{}", "{}.appex/Contents/Resources/{}", "{}.appex/Contents/Info.plist"], sizes(t, "small"))
    t.files(S + "/LoginPlugins", 30, ["{}.loginPlugin/Contents/MacOS/{}"], sizes(t, "small"))
    t.files(S + "/UserEventPlugins", 90, ["{}.appex/Contents/MacOS/{}", "{}.appex/Contents/Resources/{}"], sizes(t, "small"))
    t.files(S + "/Accessibility", 60, ["{}.bundle/Contents/MacOS/{}", "{}.plist"], sizes(t, "small"))
    t.in_dirs(S + "/Speech", "Recognizers/{}.speechrecognizer/Contents/Resources", 12, 40, ["{}.json", "{}.plist", "{}.lproj/{}.strings", "{}.gram"], sizes(t, "small"))
    t.in_dirs(S + "/Speech", "Voices/{}.SpeechVoiceBundle/Contents/Resources", 24, 12, ["{}.pcm", "{}.json", "TimeAnnouncement.plist"], sizes(t, "medium"))
    t.in_dirs(S + "/OnDemandResources", "{i}/AssetData", 40, 30, ["{}.car", "{}.png", "Assets.xml"], sizes(t, "small"))
    t.in_dirs(S + "/InstallerBundles", "{i}.bundle/Contents/Resources", 30, 50, ["{}.plist", "{}.strings", "{}.png", "{}.supp"], sizes(t, "small"))
    t.in_dirs(S + "/PreferencePanes", "{i}.prefPane/Contents/Resources", 90, 18, ["{}.nib", "{}.lproj/{}.strings", "{}.tiff", "{}.icns"], sizes(t, "small"))
    t.in_dirs(S + "/PreferencePanes", "{i}.prefPane/Contents/MacOS", 90, 1, ["{}"], sizes(t, "small"))
    t.in_dirs(S + "/Screen Savers", "{i}.saver/Contents/Resources", 50, 6, ["{}.plist", "{}.tiff", "{}.lproj/{}.strings"], sizes(t, "small"))
    t.files(S + "/Screen Savers", 50, ["{}.saver/Contents/MacOS/{}", "{}.slideSaver/Contents/MacOS/{}"], sizes(t, "medium"))
    t.in_dirs(S + "/Spotlight", "{i}.mdimporter/Contents/Resources", 40, 8, ["schema.xml", "{}.plist", "{}.png"], sizes(t, "tiny"))
    t.in_dirs(S + "/Spotlight", "{i}.mdimporter/Contents/MacOS", 40, 1, ["{}"], sizes(t, "small"))
    t.in_dirs(S + "/QuickLook", "{i}.qlgenerator/Contents/Resources", 30, 9, ["{}.plist", "{}.png", "{}.nib"], sizes(t, "small"))
    t.in_dirs(S + "/QuickLook", "{i}.qlgenerator/Contents/MacOS", 30, 1, ["{}"], sizes(t, "small"))
    t.files(S + "/ColorPickers", 12, ["{}.colorPicker/Contents/MacOS/{}"], sizes(t, "small"))
    t.files(S + "/DictionaryServices", 20, ["{}.dictionary/Contents/Resources/Body.data", "{}.plist"], sizes(t, "medium"))
    t.files(S + "/Tuples", 30, ["{}.plist", "{}.strings"], sizes(t, "tiny"))
    t.files(S + "/OpenDirectory", 20, ["{}.plist", "{}.conf"], sizes(t, "tiny"))
    t.in_dirs(S + "/Filesystems", "{i}.fs/Contents/Resources", 10, 12, ["{}.plist", "{}.strings"], sizes(t, "tiny"))
    t.in_dirs(S + "/Audio", "Plug-Ins/{}.component/Contents/Resources", 20, 5, ["{}.plist", "{}.png"], sizes(t, "small"))
    t.files(S + "/Audio", 30, ["Plug-Ins/{}.component/Contents/MacOS/{}", "Plug-Ins/HAL/{}.plugin/Contents/MacOS/{}"], sizes(t, "small"))
    t.files(S + "/AppleApplicationSupport", 60, ["{}.plist", "{}.bundle/Contents/Resources/{}", "{}.db"], sizes(t, "small"))
    t.in_dirs(S + "/Messages", "{i}.appex/Contents/Resources", 20, 30, ["{}.plist", "{}.nib", "{}.lproj/{}.strings"], sizes(t, "small"))
    t.files(S + "/TelemetryTemplates", 300, ["{}.template", "{}.plist"], sizes(t, "tiny"))
    t.in_dirs(S + "/SystemProfiler", "SP{i}Reporter.spreporter/Contents/MacOS", 30, 1, ["{}"], sizes(t, "small"))
    t.files(S + "/Scripts", 20, ["{}.scpt", "{}.scriptSuite", "{}.sh"], sizes(t, "tiny"))
    t.files(S + "/BaseSetup", 10, ["{}.plist", "{}.json"], sizes(t, "tiny"))

    # ---- Command Line Tools -----------------------------------------------
    T = "Library/Developer/CommandLineTools"
    tsdk = T + "/SDKs/MacOSX.sdk"
    t.files(tsdk + "/usr/include", 2300, ["{}.h", "_{}.h", "{}_{}.h", "lib{}.h", "t_{}.h"], sizes(t, "tiny"))
    t.files(tsdk + "/usr/include/sys", 430, ["{}.h", "_{}.h"], sizes(t, "tiny"))
    t.files(tsdk + "/usr/lib", 1600, ["lib{}.tbd", "lib{}._{}.tbd", "lib{}.dylib"], sizes(t, "small"))
    t.files(tsdk + "/usr/share", 900, ["man/man{}/{}.1", "man/man3/{}.3", "zoneinfo/{}", "locale/{}", "doc/{}/README"], sizes(t, "tiny"))
    for fw in SDK_FRAMEWORKS[::3]:
        framework(t, tsdk + "/System/Library/Frameworks/" + fw + ".framework", fw, "medium")
    t.files(T + "/usr/lib", 1200, ["lib{}.dylib", "lib{}.a", "lib{}._{}.dylib", "{}.swiftmodule", "lib{}.tbd"], sizes(t, "small"))
    t.files(T + "/usr/bin", 420, ["{}", "{}-{}", "swift-{}", "llvm-{}", "lldb", "clang-{}"], sizes(t, "bulk"))
    t.in_dirs(T + "/usr/lib/swift", "{i}", 30, 60, ["{}.swiftmodule", "{}.swiftinterface", "{}.swiftdoc", "{}.json"], sizes(t, "small"))
    t.in_dirs(T + "/usr/share", "{i}", 40, 80, ["man/man{}/{}.1", "{}.1", "{}/{}", "{}.plist"], sizes(t, "tiny"))
    t.in_dirs(T + "/Library/Frameworks", "{i}.framework/Versions/A", 20, 4, ["{}", "Resources/{}", "Headers/{}.h"], sizes(t, "small"))
    t.files(T + "/usr/include/c++/v1", 900, ["{}", "__format/{}", "__ranges/{}", "__utility/{}"], sizes(t, "tiny"))

    # ---- /Library ----------------------------------------------------------
    t.in_dirs("Library/Caches", "{i}", 30, 140, ["{}.db", "{}.sqlite", "{}.cache", "{}/{}", "{}.plist"], sizes(t, "small"))
    t.in_dirs("Library/Application Support", "{i}", 30, 60, ["{}.json", "{}.plist", "{}/{}", "{}.db"], sizes(t, "small"))
    t.files("Library/Apple/System/Library/Fonts", 40, ["{}.ttc", "{}.otf"], sizes(t, "medium"))
    t.files("Library/Logs/DiagnosticReports", 700, ["{W}-{stamp}.ips", "{W}-{stamp}.diag", "Retired/{W}-{stamp}.ips", "ProxiedDevice-Bridge/{W}-{stamp}.ips"], sizes(t, "tiny"))
    t.files("Library/Logs", 30, ["{}.log", "DiagnosticMessages_{}.tracev3"], sizes(t, "small"))
    t.files("Library/Updates", 14, ["{}.pkg", "{}-{}.pkg", "{}.ipsw", "{}.dmg"], sizes(t, "big"))
    t.files("Library/Preferences", 120, ["com.apple.{}.plist", "{}.plist"], sizes(t, "tiny"))
    t.files("Library/Keychains", 4, ["System.keychain", "{}.keychain-db"], sizes(t, "small"))
    t.files("Library/PrivilegedHelperTools", 40, ["com.{}.helper", "com.{}.{}", "{}.helper"], sizes(t, "small"))
    t.files("Library/LaunchAgents", 90, ["com.{}.{}.plist", "{}.plist"], sizes(t, "tiny"))
    t.files("Library/LaunchDaemons", 110, ["com.{}.{}.plist", "{}.plist"], sizes(t, "tiny"))
    t.in_dirs("Library/Frameworks", "{i}.framework/Versions/A/Resources", 20, 20, ["{}.plist", "{}.nib", "{}.png"], sizes(t, "small"))
    t.in_dirs("Library/Frameworks", "{i}.framework/Versions/A", 20, 1, ["{}"], sizes(t, "medium"))
    t.in_dirs("Library/Input Methods", "{i}.app/Contents/MacOS", 20, 1, ["{}"], sizes(t, "small"))
    t.in_dirs("Library/Input Methods", "{i}.app/Contents/Resources", 20, 6, ["{}.plist", "{}.lproj/{}.strings", "{}.tiff"], sizes(t, "small"))
    t.in_dirs("Library/ScriptingAdditions", "{i}.osax/Contents/MacOS", 5, 1, ["{}"], sizes(t, "small"))
    t.in_dirs("Library/ScriptingAdditions", "{i}.osax/Contents/Resources", 5, 4, ["{}.scriptSuite", "{}.scriptTerminology"], sizes(t, "tiny"))
    t.in_dirs("Library/QuickLook", "{i}.qlgenerator/Contents/Resources", 12, 12, ["{}.plist", "{}.png", "{}.nib"], sizes(t, "small"))
    t.in_dirs("Library/Spotlight", "{i}.mdimporter/Contents/Resources", 8, 8, ["schema.xml", "{}.plist"], sizes(t, "tiny"))
    t.files("Library/Screen Savers", 10, ["{}.saver/Contents/Resources/{}"], sizes(t, "medium"))
    t.in_dirs("Library/Python", "{i}/site-packages", 6, 500, ["{}/__init__.py", "{}/{}.py", "{}.so", "{}.dist-info/METADATA"], sizes(t, "tiny"))
    t.in_dirs("Library/Developer/CoreSimulator/Profiles/Runtimes", "iOS {}.simruntime/Contents/Resources/RuntimeRoot/System/Library/Frameworks", 8, 8, ["{}.framework/{}", "{}.framework/Info.plist"], sizes(t, "small"))
    t.in_dirs("Library/Developer/CoreSimulator/Volumes", "iOSSimulator/{}/Library/Caches/com.apple.dyld", 2, 6, ["dyld_shared_cache_arm64", "dyld_shared_cache_arm64.{}"], sizes(t, "big"))
    t.files("Library/Caches/com.apple.helpd", 20, ["{}.psp", "{}.helpd"], sizes(t, "medium"))
    t.in_dirs("Library/Mobile Documents", "{i}", 30, 90, ["{}.pages", "{}.numbers", "{}.pdf", "{}.jpg", "{}/{}"], sizes(t, "small"))
    t.files("Library/Fonts", 70, ["{}.ttf", "{}.otf", "{}.ttc"], sizes(t, "medium"))

    # ---- Homebrew ----------------------------------------------------------
    O = "opt/homebrew"
    for name in BREW:
        ver = "%d.%d.%d" % (rng.randint(0, 30), rng.randint(0, 20), rng.randint(0, 9))
        base = O + "/Cellar/" + name + "/" + ver
        t.files(base + "/lib", rng.randint(2, 200), ["lib{}.dylib", "lib{}.a", "{}.dylib", "pkgconfig/{}.pc", "{}.so", "{}.jar"], sizes(t, "small"))
        t.files(base + "/bin", rng.randint(1, 20), ["{}", "{}-{}"], sizes(t, "bulk"))
        t.files(base + "/include", rng.randint(0, 100), ["{}.h", "{}/{}.h", "{}.hpp"], sizes(t, "tiny"))
        t.files(base + "/share", rng.randint(0, 300), ["doc/{}/{}", "man/man1/{}.1", "man/man3/{}.3", "{}/{}", "locale/{}/LC_MESSAGES/{}.mo"], sizes(t, "tiny"))
        t.files(base + "/etc", rng.randint(0, 8), ["{}.cnf", "{}.conf", "{}.cfg"], sizes(t, "tiny"))
        t.files(base + "/libexec", rng.randint(0, 100), ["{}/{}", "{}", "lib/{}/{}"], sizes(t, "small"))
    t.in_dirs(O + "/Caskroom", "{W}", 40, 6, ["{}.rb", "{}/{}", "metadata/{}.rb"], sizes(t, "small"))
    t.in_dirs("usr/local", "{i}", 20, 40, ["{}", "lib/{}", "share/{}/{}", "include/{}.h"], sizes(t, "small"))

    # ---- /private/var ------------------------------------------------------
    V = "private/var"
    t.in_dirs(V + "/folders", "{b:02x}/{b:02x}/{b:02x}/{x:x}", 40, 80, ["C/{}", "T/{}", "T/com.{}.{}.{}", "0/{}"], sizes(t, "small"))
    t.files(V + "/log", 60, ["{}.log", "{}.tracev3", "DiagnosticMessages/{}-{}.tracev3", "core.{}"], sizes(t, "bulk"))
    t.files(V + "/tmp", 140, ["{}.tmp", "temp{}.tmp", "{}.download", "{}.part", "{}.log", "{}.out"], sizes(t, "small"))
    t.files(V + "/db", 120, ["{}.db", "{}.sqlite", "{}.plist", "{}/{}.db", "uuidtext/{}/{}", "diagnostics/Persist/{}"], sizes(t, "small"))
    t.files(V + "/vm", 4, ["sleepimage", "swapfile{}", "swapfile{d}"], sizes(t, "big"))
    t.files(V + "/root", 10, [".zsh_history", ".bash_history", ".ssh/known_hosts", "Library/Caches/{}", ".cache/{}"], sizes(t, "small"))
    t.in_dirs(V + "/protected", "{i}", 20, 20, ["{}.db", "{}.plist", "{}.xml"], sizes(t, "small"))
    t.files(V + "/run", 40, ["{}.pid", "{}.lock", "{}.plist"], sizes(t, "tiny"))
    t.files(V + "/mail", 20, ["{}.eml", "{}.idx"], sizes(t, "small"))
    t.in_dirs(V + "/cache", "{i}", 20, 90, ["{}", "{}/{}", "{}.bin"], sizes(t, "small"))
    t.files(V + "/db/ConfigurationProfiles/Store", 20, ["{}.plist", "PayloadV2_{}.plist"], sizes(t, "tiny"))
    t.files(V + "/MobileSoftwareUpdate", 8, ["{}.ipsw", "{}.dmg", "{}.pkg"], sizes(t, "big"))

    # ---- hidden system folders --------------------------------------------
    t.in_dirs(".DocumentRevisions-V100", "{b:02x}", 40, 30, ["{X}", "{}.plist", "{}.db"], sizes(t, "small"))
    t.in_dirs(".DocumentRevisions-V100/PerUID/501", "{b:02x}", 20, 30, ["{X}", "{}.csdata"], sizes(t, "small"))
    t.in_dirs(".DocumentRevisions-V100/.cs", "ChunkStorage", 20, 40, ["{X}"], sizes(t, "small"))
    t.files(".DocumentRevisions-V100/.cs", 40, ["ChunkList/{}", "db.sqlite", "{}.db"], sizes(t, "small"))
    t.files(".fseventsd", 14, ["{}.fseventsd", "fsevents.log", "no_log", "snapshot", "{x:016x}"], sizes(t, "small"))
    t.in_dirs(".Spotlight-V100", "Store-{h:08x}", 12, 60, ["{}.db", "{}.index", "{}.plist", "dbStrIdx.map"], sizes(t, "small"))
    t.in_dirs(".Spotlight-V100/Store-V2", "{b:02x}", 20, 90, ["{}.db", "{}.index", "{}.plist"], sizes(t, "small"))
    t.files(".Trashes", 26, ["{}.dmg", "{}.zip", "{}.mp4", "{}.iso", "{}.pkg", "{}-backup.zip", "{}.sparseimage"], sizes(t, "big"))
    t.files(".PKInstallSandboxManager", 8, ["{}", "{}.plist"], sizes(t, "small"))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("out", help="folder to create (must not exist, or be empty)")
    ap.add_argument("--blob-mib", type=int, default=512,
                    help="largest file size; about this much real disk space is used (default 512)")
    ap.add_argument("--seed", type=int, default=20261216, help="random seed (the same seed builds the same tree)")
    ap.add_argument("--scale", type=float, default=1.0,
                    help="shrink every file count by this factor, e.g. 0.1 for a quick small tree")
    ap.add_argument("--workers", type=int, default=min(8, os.cpu_count() or 1),
                    help="processes used to create the files")
    args = ap.parse_args()

    out = os.path.abspath(os.path.expanduser(args.out))
    if os.path.exists(out) and any(f != ".DS_Store" for f in os.listdir(out)):
        sys.exit("error: %s already exists and is not empty" % out)
    os.makedirs(out, exist_ok=True)

    t0 = time.time()
    t = Tree(out, args.blob_mib * MIB, args.seed, args.scale)
    build(t)
    create_files(out, t.blobs, t.plan, max(1, args.workers))

    gib = 1024 ** 3
    taken = sum(n for n, _ in t.blobs) // MIB
    print("demo tree: %s" % out)
    print("  %s files in %s folders, %.1f GiB the way du counts it"
          % (format(t.n_files, ","), format(len(t.dirs), ","), t.bytes / gib))
    print("  real disk space taken: about %d MiB (a few blobs; every other file shares their blocks)" % taken)
    print("  built in %.1fs" % (time.time() - t0))
    print("  try:  snout '%s'" % out)


if __name__ == "__main__":
    main()
