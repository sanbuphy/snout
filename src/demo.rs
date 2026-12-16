//! The demo disk (`snout --demo`): a whole Mac's worth of files and folders,
//! made up in memory. Nothing in it is read from the disk it runs on — the
//! names, the sizes and the capacity of the disk are all invented — so a
//! demo, a recording or a screenshot can show none of the files of the Mac it
//! was made on. It is shaped like the disk `scripts/demo_tree.py` builds for
//! the tests.
//!
//! What the app does with it is what it does with a real tree, with one
//! exception: nothing done to it leaves the tree. A file "moved to the Trash"
//! is taken out of the tree, and there is nothing to open or to show in
//! Finder. It is walked the way a tree on disk is — one batch per folder, at
//! the pace of a disk — so the map fills in as it does on a real one.

use std::collections::VecDeque;
use std::hash::Hasher;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use rustc_hash::{FxHashMap, FxHashSet};

use crate::scan::{DirRec, Msg};

/// Where the demo disk is, as far as the interface is concerned. It is a
/// place on no disk.
pub const ROOT: &str = "/DemoDisk";

const MIB: u64 = 1024 * 1024;
const GIB: u64 = 1024 * MIB;
/// No file is larger; the biggest ones are the disks of virtual machines.
const BIGGEST: u64 = 512 * MIB;

/// The disk's capacity and how much of it is taken, as the sidebar shows it.
pub fn volume() -> crate::app::Volume {
    let total = 512 * GIB;
    crate::app::Volume {
        total,
        free: total - 400 * GIB,
    }
}

// Made from scripts/demo_tree.py: the names its demo disk is built of.
// Same words there and here, so both disks look alike.
const WORDS: [&str; 199] = [
    "acorn", "amber", "aspen", "atlas", "birch", "brass", "brisk", "cedar", "cinder", "clay",
    "cliff", "coral", "crimson", "dawn", "delta", "dusk", "ember", "fable", "fern", "frost",
    "garnet", "ginger", "granite", "harbor", "hazel", "heron", "holly", "ivory", "jade", "juniper",
    "karma", "lark", "laurel", "lilac", "lime", "lotus", "lunar", "maple", "marble", "meadow",
    "mist", "moss", "navy", "nickel", "noble", "north", "oak", "olive", "onyx", "opal", "orchid",
    "ozone", "pine", "plum", "quartz", "raven", "reef", "ridge", "river", "robin", "rosewood",
    "rust", "sage", "sand", "scarlet", "shadow", "slate", "snow", "spruce", "stone", "storm",
    "sunset", "teal", "thistle", "thunder", "topaz", "tulip", "twilight", "velvet", "violet",
    "walnut", "willow", "wren", "yarrow", "zephyr", "cobalt", "copper", "cotton", "dagger",
    "falcon", "grove", "helix", "indigo", "ion", "jet", "kinetic", "lattice", "matrix", "nebula",
    "nova", "orbit", "pixel", "quark", "sigma", "tangent", "vector", "zenith", "apex", "arc",
    "beam", "bolt", "branch", "breeze", "char", "chord", "circuit", "core", "crest", "cube",
    "cycle", "dash", "digit", "dot", "drive", "edge", "engine", "fiber", "flare", "flux", "gear",
    "glyph", "grid", "gust", "hex", "hub", "icon", "index", "junction", "keel", "kernel",
    "lantern", "lens", "lever", "light", "link", "loop", "mast", "mirror", "module", "node",
    "notch", "panel", "path", "pedal", "plane", "plate", "point", "port", "prism", "pulse", "quad",
    "rail", "ratchet", "relay", "ring", "rotor", "router", "sail", "scale", "screw", "sensor",
    "shaft", "shield", "signal", "socket", "spark", "spoke", "spring", "stack", "stage", "stem",
    "strut", "switch", "track", "trigger", "tube", "turret", "valve", "vein", "vent", "vessel",
    "wedge", "wheel", "whip", "widget", "wing", "wire", "yak", "zebra",
];

const LANGS: [&str; 31] = [
    "en", "zh_CN", "zh_TW", "ja", "ko", "fr", "de", "es", "it", "pt_BR", "ru", "ar", "nl", "sv",
    "da", "fi", "no", "pl", "tr", "cs", "hu", "th", "vi", "id", "ms", "hi", "el", "he", "uk", "ro",
    "ca",
];

const FRAMEWORKS: [&str; 29] = [
    "AppKit",
    "SwiftUI",
    "UIKit",
    "Foundation",
    "CoreData",
    "Metal",
    "MetalKit",
    "SwiftUICharts",
    "Combine",
    "CoreML",
    "Vision",
    "ARKit",
    "SceneKit",
    "SpriteKit",
    "AVFoundation",
    "CloudKit",
    "WebKit",
    "PDFKit",
    "MapKit",
    "RealityKit",
    "WidgetKit",
    "SwiftCompiler",
    "SwiftSyntax",
    "SwiftSyntaxBuilder",
    "SwiftDiagnostics",
    "LLVM",
    "clang",
    "sourcekitd",
    "IndexStoreDB",
];

const SDK_FRAMEWORKS: [&str; 144] = [
    "AGL",
    "AVFoundation",
    "Accelerate",
    "Accounts",
    "AddressBook",
    "AppKit",
    "ApplicationServices",
    "AudioToolbox",
    "AudioUnit",
    "AuthenticationServices",
    "BackgroundTasks",
    "CFNetwork",
    "CallKit",
    "CloudKit",
    "Cocoa",
    "ColorSync",
    "Contacts",
    "ContactsUI",
    "CoreAudio",
    "CoreAudioKit",
    "CoreAutomation",
    "CoreBluetooth",
    "CoreData",
    "CoreDisplay",
    "CoreFoundation",
    "CoreHaptics",
    "CoreImage",
    "CoreLocation",
    "CoreMIDI",
    "CoreML",
    "CoreMedia",
    "CoreMediaIO",
    "CoreMotion",
    "CoreServices",
    "CoreSpotlight",
    "CoreTelephony",
    "CoreText",
    "CoreVideo",
    "CoreWLAN",
    "CryptoTokenKit",
    "DataDetection",
    "DirectoryService",
    "DiscRecording",
    "DiscRecordingUI",
    "DiskArbitration",
    "DriverKit",
    "EventKit",
    "ExceptionHandling",
    "ExecutionPolicy",
    "ExtensionFoundation",
    "ExternalAccessory",
    "FileProvider",
    "FileProviderUI",
    "FinderSync",
    "ForceFeedback",
    "Foundation",
    "GLKit",
    "GSS",
    "GameController",
    "GameKit",
    "GameplayKit",
    "HealthKit",
    "IOBluetooth",
    "IOKit",
    "IOSurface",
    "ImageCaptureCore",
    "ImageIO",
    "InputMethodKit",
    "InstantMessage",
    "Intents",
    "JavaScriptCore",
    "JavaRuntimeSupport",
    "Kernel",
    "LDAP",
    "LinkPresentation",
    "LocalAuthentication",
    "MLCompute",
    "MapKit",
    "MediaAccessibility",
    "MediaLibrary",
    "MediaPlayer",
    "MediaToolbox",
    "Metal",
    "MetalKit",
    "MetalPerformanceShaders",
    "MetricKit",
    "ModelIO",
    "MultitouchSupport",
    "NaturalLanguage",
    "NearFieldCommunication",
    "NetFS",
    "Network",
    "NetworkExtension",
    "NotificationCenter",
    "OSLog",
    "OpenAL",
    "OpenCL",
    "OpenDirectory",
    "OpenGL",
    "PCSC",
    "PDFKit",
    "PassKit",
    "PencilKit",
    "Photos",
    "PhotosUI",
    "PreferencePanes",
    "PushKit",
    "Quartz",
    "QuartzCore",
    "QuickLook",
    "QuickLookThumbnailing",
    "RealityKit",
    "ReplayKit",
    "Ruby",
    "SafariServices",
    "SceneKit",
    "ScreenCaptureKit",
    "ScreenSaver",
    "ScriptingBridge",
    "Security",
    "SecurityFoundation",
    "SecurityInterface",
    "SensorKit",
    "ServiceManagement",
    "SharedWithYou",
    "Social",
    "Speech",
    "SpriteKit",
    "StoreKit",
    "SwiftUI",
    "SyncServices",
    "SystemConfiguration",
    "SystemExtensions",
    "Tcl",
    "Tk",
    "Translation",
    "UniformTypeIdentifiers",
    "UserNotifications",
    "UserNotificationsUI",
    "VideoSubscriberAccount",
    "VideoToolbox",
    "Vision",
    "WebKit",
    "WidgetKit",
];

const IOSS: [&str; 10] = [
    "16.2 (20C65)",
    "16.3 (20D47)",
    "16.4 (20E247)",
    "16.5 (20F66)",
    "17.0 (21A329)",
    "17.1 (21B74)",
    "17.2 (21C62)",
    "18.0 (22A3351)",
    "18.1 (22B83)",
    "26.0 (23A5332a)",
];

const REPOS: [&str; 10] = [
    "notes-app",
    "api-gateway",
    "snout",
    "data-pipeline",
    "website-2025",
    "mobile-shell",
    "infra-terraform",
    "ml-notebooks",
    "receipts-ocr",
    "homelab-dash",
];

const BREW: [&str; 66] = [
    "openssl@3",
    "openssl@1.1",
    "python@3.12",
    "python@3.13",
    "node",
    "rustup",
    "git",
    "gh",
    "jq",
    "ripgrep",
    "fd",
    "fzf",
    "imagemagick",
    "ffmpeg",
    "wget",
    "curl",
    "sqlite",
    "readline",
    "zlib",
    "libpng",
    "libjpeg-turbo",
    "libtiff",
    "webp",
    "harfbuzz",
    "freetype",
    "fontconfig",
    "pango",
    "cairo",
    "glib",
    "icu4c",
    "boost",
    "protobuf",
    "grpc",
    "cmake",
    "ninja",
    "llvm",
    "go",
    "rust",
    "openjdk",
    "maven",
    "gradle",
    "postgresql@16",
    "redis",
    "mysql",
    "docker",
    "podman",
    "qemu",
    "wireshark",
    "tesseract",
    "opencv",
    "pyenv",
    "nvm",
    "uv",
    "deno",
    "bun",
    "zig",
    "swiftformat",
    "swiftlint",
    "carthage",
    "cocoapods",
    "xcbeautify",
    "xcodegen",
    "tuist",
    "mint",
    "sourcery",
    "periphery",
];

const MOBILE_ASSETS: [&str; 53] = [
    "UAF_Siri_Understanding",
    "Font8",
    "Font9",
    "Font11",
    "Font12",
    "TTS",
    "Speech",
    "Lexicon",
    "Dictation",
    "MLSpeech",
    "Siri",
    "Safari",
    "Authentication",
    "WebKit",
    "Security",
    "OpenTrust",
    "Localization",
    "Emoji",
    "Animoji",
    "Typeface",
    "Desktop",
    "Bridge",
    "PPD",
    "Fonts",
    "Lexicons",
    "TextToSpeech",
    "IM",
    "Keyboard",
    "AOP",
    "Foundation",
    "LanguageModel",
    "Linguistics",
    "SmartPrompt",
    "TimeZoneUpdate",
    "MACMonitor",
    "Hair",
    "Portrait",
    "Camera",
    "Retina",
    "XRPC",
    "Bedtime",
    "Fitness",
    "Health",
    "HomeKit",
    "Magnifier",
    "Metal",
    "Shazam",
    "Spotlight",
    "Translation",
    "Voice",
    "Wallpaper",
    "Weather",
    "WLAN",
];

const CODE: [&str; 8] = [
    "{}.ts", "{}.tsx", "{}.rs", "{}.go", "{}.py", "{}.vue", "{}.css", "{}.json",
];

const HEADERS: [&str; 4] = ["{}.h", "NS{}.h", "{}_{}.h", "{}Private.h"];

const PLIST: [&str; 3] = ["{}.plist", "ByHost/com.example.{}.{}.plist", "{}.strings"];

const LOCTABLE: [&str; 5] = [
    "{}.loctable",
    "{}.nib",
    "{}.strings",
    "Info.plist",
    "version.plist",
];

const LOGS: [&str; 3] = ["{}.log", "{}-{}.log", "{}_{}.txt"];

// ---------------------------------------------------------------------------
// Chance and size

/// A small deterministic generator: the same disk every time, on every Mac.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// 0 up to `hi`, both ends in.
    fn upto(&mut self, hi: u64) -> u64 {
        self.next() % (hi + 1)
    }

    fn between(&mut self, lo: u64, hi: u64) -> u64 {
        lo + self.upto(hi - lo)
    }

    fn unit(&mut self) -> f64 {
        f64::from_bits(0x3FF0_0000_0000_0000 | (self.next() >> 12)) - 1.0
    }

    /// A word of the made-up vocabulary.
    fn word(&mut self) -> &'static str {
        WORDS[self.upto(WORDS.len() as u64 - 1) as usize]
    }

    /// A language tag, as folders of resources are named by.
    fn lang(&mut self) -> &'static str {
        LANGS[self.upto(LANGS.len() as u64 - 1) as usize]
    }

    /// `digits` random hexadecimal digits.
    fn hex(&mut self, digits: usize) -> String {
        let mut s = String::with_capacity(digits + 16);
        while s.len() < digits {
            s.push_str(&format!("{:016x}", self.next()));
        }
        s.truncate(digits);
        s
    }
}

#[derive(Clone, Copy)]
enum Band {
    Tiny,
    Small,
    Medium,
    Big,
    Photo,
    Video,
    Audio,
    Bulk,
    Backup,
}

/// The ranges of a band — (share of the files in it, smallest, largest) —
/// as on a well-used Mac: many small files, a few big ones.
fn ranges(band: Band) -> &'static [(u32, u64, u64)] {
    use Band::*;
    const K: u64 = 1024;
    match band {
        Tiny => &[(85, 64, 4 * K), (14, 4 * K, 64 * K), (1, 64 * K, 900 * K)],
        Small => &[
            (70, 4 * K, 64 * K),
            (25, 64 * K, 2 * MIB),
            (5, 2 * MIB, 24 * MIB),
        ],
        Medium => &[
            (50, 4 * K, 256 * K),
            (35, 256 * K, 8 * MIB),
            (15, 8 * MIB, 96 * MIB),
        ],
        Big => &[
            (40, MIB, 48 * MIB),
            (45, 48 * MIB, 220 * MIB),
            (15, 220 * MIB, 512 * MIB),
        ],
        Photo => &[
            (85, 1_200 * K, 4_500 * K),
            (13, 4_500 * K, 12 * MIB),
            (2, 12 * MIB, 30 * MIB),
        ],
        Video => &[
            (45, 24 * MIB, 180 * MIB),
            (40, 180 * MIB, 380 * MIB),
            (15, 380 * MIB, 512 * MIB),
        ],
        Audio => &[
            (60, 96 * K, 1_600 * K),
            (30, 1_600 * K, 9 * MIB),
            (10, 9 * MIB, 64 * MIB),
        ],
        Bulk => &[
            (40, 4 * K, 900 * K),
            (50, MIB, 48 * MIB),
            (10, 48 * MIB, 420 * MIB),
        ],
        Backup => &[(70, 4 * K, 2 * MIB), (30, 2 * MIB, 60 * MIB)],
    }
}

/// A size out of `band`: a range picked by its share, then log-uniform in it
/// and leaning to the small end.
fn size_in(rng: &mut Rng, band: Band) -> u64 {
    let all = ranges(band);
    let total: u32 = all.iter().map(|r| r.0).sum();
    let mut pick = rng.unit() * f64::from(total);
    let (_, lo, hi) = all
        .iter()
        .find(|r| {
            pick -= f64::from(r.0);
            pick <= 0.0
        })
        .unwrap_or(&all[all.len() - 1]);
    let frac = rng.unit().powi(3);
    let size = *lo as f64 * (*hi as f64 / *lo as f64).powf(frac);
    (size as u64).min(BIGGEST)
}

// ---------------------------------------------------------------------------
// Planning

/// A file (`dir` is `None`) or a folder of the disk.
struct Entry {
    name: String,
    size: u64,
    dir: Option<u32>,
}

/// A folder of the disk and what is directly in it.
struct Dir {
    path: PathBuf,
    entries: Vec<Entry>,
    /// hashes of the names in it: no two alike
    taken: FxHashSet<u64>,
}

fn name_hash(name: &str) -> u64 {
    let mut h = rustc_hash::FxHasher::default();
    h.write(name.as_bytes());
    h.finish()
}

/// The disk, all of it in memory.
pub struct Disk {
    dirs: Vec<Dir>,
}

impl Disk {
    /// The whole disk. With `scale` under 1, the same disk with fewer files
    /// in each folder — for the tests.
    pub fn build(scale: f32) -> Disk {
        let mut p = Plan {
            dirs: Vec::new(),
            by_path: FxHashMap::default(),
            rng: Rng(2026_1216),
            scale,
        };
        p.dirs.push(Dir {
            path: PathBuf::from(ROOT),
            entries: Vec::new(),
            taken: FxHashSet::default(),
        });
        p.by_path.insert(PathBuf::from(ROOT), 0);
        build(&mut p);
        for d in &mut p.dirs {
            d.taken = FxHashSet::default();
        }
        Disk { dirs: p.dirs }
    }

    /// How many folders the disk has.
    #[cfg(test)]
    pub fn folders(&self) -> u64 {
        (self.dirs.len() - 1) as u64
    }

    /// Read the disk as a scanner reads a tree: one batch per folder, first
    /// the top of the tree and then what is under it. `pace` is how many times
    /// slower than the memory it is in that takes — 1.0 the pace of a disk,
    /// `None` as fast as it goes. Says what a scanner says, on `tx`.
    pub fn walk(&self, scan_id: u64, cancel: &AtomicBool, tx: &Sender<Msg>, pace: Option<f32>) {
        let start = Instant::now();
        let _ = tx.send(Msg::Started);
        let mut queue = VecDeque::from([0u32]);
        let (mut files, mut dirs) = (0u64, 0u64);
        // when the folders sent so far would have been read at that pace
        let mut due = Instant::now();
        while let Some(d) = queue.pop_front() {
            if cancel.load(Ordering::Relaxed) {
                let _ = tx.send(Msg::Cancelled { scan_id });
                return;
            }
            let dir = &self.dirs[d as usize];
            let entries: Vec<DirRec> = dir
                .entries
                .iter()
                .map(|e| DirRec {
                    name: e.name.clone(),
                    size: e.size,
                    is_dir: e.dir.is_some(),
                })
                .collect();
            for e in &dir.entries {
                match e.dir {
                    Some(sub) => {
                        dirs += 1;
                        queue.push_back(sub);
                    }
                    None => files += 1,
                }
            }
            let reading = READ_A_FOLDER + READ_AN_ENTRY * entries.len() as u32;
            if tx
                .send(Msg::Dir {
                    scan_id,
                    dir: dir.path.clone(),
                    entries,
                })
                .is_err()
            {
                return;
            }
            if let Some(factor) = pace {
                due += reading.mul_f64(f64::from(factor));
                let now = Instant::now();
                if due > now && due - now >= LEAST_PAUSE {
                    std::thread::sleep(due - now);
                }
            }
        }
        let _ = tx.send(Msg::Done {
            scan_id,
            files,
            dirs,
            errors: 0,
            skipped: 0,
            ms: start.elapsed().as_millis(),
        });
    }
}

/// How long "reading" a folder takes, and each entry in it, so that the map
/// fills in at the speed it does on a disk: the whole disk in about a second
/// and a half, the making of it included.
const READ_A_FOLDER: Duration = Duration::from_nanos(8_000);
const READ_AN_ENTRY: Duration = Duration::from_nanos(1_100);
/// A pause shorter than this is not taken: a sleep runs for longer than it is
/// asked for, and thousands of little ones would slow the walk down.
const LEAST_PAUSE: Duration = Duration::from_millis(2);

struct Plan {
    dirs: Vec<Dir>,
    by_path: FxHashMap<PathBuf, u32>,
    rng: Rng,
    scale: f32,
}

impl Plan {
    /// `n` files with `--scale` applied, rounding at random.
    fn scaled(&mut self, n: u32) -> u32 {
        (n as f32 * self.scale + self.rng.unit() as f32) as u32
    }

    fn size(&mut self, band: Band) -> u64 {
        size_in(&mut self.rng, band)
    }

    /// The folder at `rel`, below the root, and those on the way to it.
    fn dir(&mut self, rel: &str) -> u32 {
        let mut cur = 0;
        for part in rel.split('/').filter(|p| !p.is_empty()) {
            cur = self.child(cur, part);
        }
        cur
    }

    /// The folder called `name` in `dir`, made if it is not there yet.
    fn child(&mut self, dir: u32, name: &str) -> u32 {
        let path = self.dirs[dir as usize].path.join(name);
        if let Some(&d) = self.by_path.get(&path) {
            return d;
        }
        let d = self.dirs.len() as u32;
        self.dirs.push(Dir {
            path: path.clone(),
            entries: Vec::new(),
            taken: FxHashSet::default(),
        });
        self.by_path.insert(path, d);
        self.dirs[dir as usize].taken.insert(name_hash(name));
        self.dirs[dir as usize].entries.push(Entry {
            name: name.to_owned(),
            size: 0,
            dir: Some(d),
        });
        d
    }

    /// A file of `size` bytes at `rel`. One that is there already is left
    /// as it is.
    fn file(&mut self, rel: &str, size: u64) {
        let Some((folder, name)) = rel.rsplit_once('/') else {
            return;
        };
        let d = self.dir(folder);
        if self.dirs[d as usize].taken.contains(&name_hash(name)) {
            return;
        }
        self.dirs[d as usize].taken.insert(name_hash(name));
        self.dirs[d as usize].entries.push(Entry {
            name: name.to_owned(),
            size,
            dir: None,
        });
    }

    /// Whether a file called `name` can go into `dir`: no file or folder
    /// has the name, and no file stands where a folder on the way down goes
    /// (a name may hold slashes).
    fn free(&self, dir: u32, name: &str) -> bool {
        let mut parts = name.split('/');
        let last = parts.next_back().unwrap_or("");
        let mut d = dir;
        for part in parts {
            let path = self.dirs[d as usize].path.join(part);
            match self.by_path.get(&path) {
                Some(&sub) => d = sub,
                // a folder not made yet: fine, unless a file has the name
                None if self.dirs[d as usize].taken.contains(&name_hash(part)) => return false,
                None => return true,
            }
        }
        !self.dirs[d as usize].taken.contains(&name_hash(last))
    }

    /// Put a file into `dir`, under a name that may hold slashes.
    fn put(&mut self, dir: u32, name: &str, size: u64) {
        let mut parts = name.split('/');
        let last = parts.next_back().unwrap_or("").to_owned();
        let mut d = dir;
        for part in parts {
            d = self.child(d, part);
        }
        self.dirs[d as usize].taken.insert(name_hash(&last));
        self.dirs[d as usize].entries.push(Entry {
            name: last,
            size,
            dir: None,
        });
    }

    /// `count` files directly in `folder`, named from the `names` templates
    /// and sized out of `band`.
    fn files(&mut self, folder: &str, count: u32, names: &[&str], band: Band) {
        let d = self.dir(folder);
        let count = self.scaled(count);
        for i in 0..count {
            let template = names[self.rng.upto(names.len() as u64 - 1) as usize];
            let mut name = String::new();
            let mut free = false;
            for _ in 0..20 {
                name = self.fill(template, i, count);
                if self.free(d, &name) {
                    free = true;
                    break;
                }
            }
            if free {
                let size = self.size(band);
                self.put(d, &name, size);
            }
        }
    }

    /// `count` sub-folders of `folder`, named from `sub`, each with `per`
    /// files.
    fn in_dirs(
        &mut self,
        folder: &str,
        sub: &str,
        count: u32,
        per: u32,
        names: &[&str],
        band: Band,
    ) {
        self.dir(folder);
        let count = self.scaled(count).max(1);
        for i in 0..count {
            let sub = self.fill(sub, i, count);
            let per = self.scaled(per);
            self.files(&format!("{folder}/{sub}"), per, names, band);
        }
    }

    /// Fill in a name template: `{}` a word, `{W}` a capitalized one, `{L}`
    /// a language tag, `{i}` `{n}` index and count, `{d}` a number, `{x}`
    /// `{h}` `{X}` `{b}` random hexadecimal numbers, `{date}` `{time}`
    /// `{stamp}` a random moment; `:0Nz` pads to N digits, decimal or (`x`)
    /// hexadecimal.
    fn fill(&mut self, template: &str, index: u32, count: u32) -> String {
        let (y, mo, d) = (
            self.rng.between(2025, 2026),
            self.rng.between(1, 12),
            self.rng.between(1, 28),
        );
        let (h, mi, s) = (
            self.rng.between(0, 23),
            self.rng.between(0, 59),
            self.rng.between(0, 59),
        );
        let mut out = String::with_capacity(template.len() + 16);
        let mut rest = template;
        while let Some(open) = rest.find('{') {
            out.push_str(&rest[..open]);
            let Some(close) = rest[open..].find('}') else {
                out.push_str(&rest[open..]);
                return out;
            };
            let token = &rest[open + 1..open + close];
            rest = &rest[open + close + 1..];
            let (kind, spec) = token.split_once(':').unwrap_or((token, ""));
            let text = match (kind, spec) {
                ("", _) => self.rng.word().to_owned(),
                ("W", _) => {
                    let w = self.rng.word();
                    let mut c = w.chars();
                    match c.next() {
                        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                        None => String::new(),
                    }
                }
                ("L", _) => self.rng.lang().to_owned(),
                ("i", "") => index.to_string(),
                ("n", "") => count.to_string(),
                ("d", "") => self.rng.between(1, 999).to_string(),
                ("date", _) => format!("{y:04}-{mo:02}-{d:02}"),
                ("time", _) => format!("{h:02}.{mi:02}.{s:02}"),
                ("stamp", _) => format!("{y:04}-{mo:02}-{d:02}-{h:02}{mi:02}{s:02}"),
                (k, s) if s.ends_with('z') => {
                    let pad = s[..s.len() - 1]
                        .trim_start_matches('0')
                        .parse::<usize>()
                        .unwrap_or(0);
                    let n = match k {
                        "i" => u64::from(index),
                        "n" => u64::from(count),
                        _ => self.rng.between(1, 999),
                    };
                    format!("{n:0pad$}")
                }
                (k, s) if s.ends_with('x') || s.is_empty() => {
                    let pad = match s.strip_suffix('x') {
                        Some(w) if !w.is_empty() => {
                            w.trim_start_matches('0').parse::<usize>().unwrap_or(0)
                        }
                        _ => 0,
                    };
                    let made = match k {
                        "x" => 12,
                        "h" => 6,
                        "X" => 38,
                        _ => 2,
                    };
                    let mut t = self.rng.hex(made.max(pad));
                    if pad == 0 {
                        t = t.trim_start_matches('0').to_owned();
                        if t.is_empty() {
                            t.push('0');
                        }
                    } else {
                        t.truncate(pad);
                    }
                    t
                }
                _ => String::new(),
            };
            out.push_str(&text);
        }
        out.push_str(rest);
        out
    }

    /// A macOS framework bundle: its binary, its headers, its resources.
    fn framework(&mut self, base: &str, name: &str, binary: Band) {
        let a = format!("{base}/Versions/A");
        let size = self.size(binary);
        self.file(&format!("{a}/{name}"), size);
        let n = self.rng.between(4, 50) as u32;
        self.files(&format!("{a}/Headers"), n, &HEADERS, Band::Tiny);
        self.files(
            &format!("{a}/Modules"),
            1,
            &["module.modulemap"],
            Band::Tiny,
        );
        let n = self.rng.between(0, 30) as u32;
        self.files(&format!("{a}/Resources"), n, &LOCTABLE, Band::Tiny);
    }

    /// An application bundle: its executable, its frameworks, its resources.
    fn app(
        &mut self,
        name: &str,
        frameworks: &[&str],
        resources: u32,
        res: &[&str],
        extra: &[(&str, u32, &[&str], Band)],
    ) {
        let base = format!("Applications/{name}.app/Contents");
        let size = self.size(Band::Big);
        self.file(&format!("{base}/MacOS/{}", name.replace(' ', "")), size);
        for fw in frameworks {
            self.framework(
                &format!("{base}/Frameworks/{fw}.framework"),
                fw,
                Band::Medium,
            );
        }
        self.files(&format!("{base}/Resources"), resources, res, Band::Small);
        for (d, count, names, band) in extra {
            self.files(&format!("{base}/{d}"), *count, names, *band);
        }
    }
}

/// The disk: a well-used Mac with Xcode, the usual caches, a photo library,
/// virtual machines, Homebrew, the system's own folders. Every name in it is
/// made up.
fn build(p: &mut Plan) {
    use Band::*;
    let u = "Users/demo";
    let l = format!("{u}/Library");

    // Xcode
    let x = "Applications/Xcode.app/Contents".to_owned();
    for fw in FRAMEWORKS {
        p.framework(&format!("{x}/Frameworks/{fw}.framework"), fw, Medium);
    }
    for fw in [
        "XCTest",
        "XCBuild",
        "SWBCore",
        "IDEFoundation",
        "DVTFoundation",
        "DVTDeviceFoundation",
        "XcodeDev",
        "SourceKit",
        "InstrumentsKit",
        "XCTAutomationSupport",
    ] {
        p.framework(&format!("{x}/SharedFrameworks/{fw}.framework"), fw, Big);
    }
    p.in_dirs(
        &format!("{x}/PlugIns"),
        "{i}.xcplugin/Contents",
        90,
        14,
        &["MacOS/{}", "Resources/{}", "Info.plist"],
        Small,
    );
    p.files(
        &format!("{x}/Developer/usr/bin"),
        640,
        &[
            "{}",
            "{}-{}",
            "swift-{}",
            "llvm-{}",
            "xcrun",
            "xcodebuild",
            "ibtool",
        ],
        Bulk,
    );
    let toolchain = format!("{x}/Toolchains/XcodeDefault.xctoolchain");
    for sub in [
        "usr/bin",
        "usr/lib",
        "usr/lib/swift",
        "usr/lib/swift/macosx",
        "usr/lib/clang",
        "usr/local/bin",
        "usr/local/lib",
        "lib",
        "lib/swift",
        "lib/clang",
        "bin",
        "libexec",
    ] {
        let n = p.rng.between(10, 120) as u32;
        p.files(
            &format!("{toolchain}/{sub}"),
            n,
            &[
                "{}",
                "lib{}.dylib",
                "lib{}.a",
                "{}-{}",
                "swift-{}",
                "llvm-{}",
                "{}.swiftmodule",
            ],
            Bulk,
        );
    }
    let sdk = format!("{x}/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk");
    p.files(
        &format!("{sdk}/usr/include"),
        2400,
        &["{}.h", "{}_{}.h", "t_{}.h", "lib{}.h", "i_{}.h"],
        Tiny,
    );
    p.files(
        &format!("{sdk}/usr/include/sys"),
        420,
        &["{}.h", "_{}.h"],
        Tiny,
    );
    p.files(
        &format!("{sdk}/usr/lib"),
        1500,
        &["lib{}.tbd", "lib{}._{}.tbd", "lib{}.dylib"],
        Small,
    );
    for fw in SDK_FRAMEWORKS {
        p.framework(
            &format!("{sdk}/System/Library/Frameworks/{fw}.framework"),
            fw,
            Medium,
        );
    }
    p.in_dirs(
        &format!("{x}/Developer/Library/Xcode/Plug-ins"),
        "{i}.xcplugin/Contents",
        260,
        9,
        &["MacOS/{}", "Resources/{}", "Info.plist"],
        Small,
    );
    p.in_dirs(
        &format!("{x}/Developer/Library/Xcode/Templates"),
        "{i}.xctemplate",
        900,
        5,
        &[
            "___FILEBASENAME___.swift",
            "TemplateInfo.plist",
            "{}.m",
            "{}.h",
            "Diagram/{}.pdf",
        ],
        Tiny,
    );
    p.in_dirs(
        &format!("{x}/Resources"),
        "{L}.lproj",
        40,
        7,
        &["{}.strings", "{}.stringsdict"],
        Tiny,
    );
    p.files(
        &format!("{x}/Resources"),
        1800,
        &["{}.png", "{}.pdf", "{}.tiff", "{}.car", "{}.ttf"],
        Small,
    );
    p.in_dirs(
        &format!("{x}/Resources/PeggedTemplates"),
        "{i}.xctemplate",
        3200 / 6,
        6,
        &[
            "___FILEBASENAME___.swift",
            "TemplateInfo.plist",
            "{}.xib",
            "{}.pdf",
        ],
        Tiny,
    );

    // other applications
    p.app(
        "Safari",
        &["SafariShared", "WebUI", "BrowserEngineCore"],
        260,
        &[
            "{}.png",
            "{}.pdf",
            "{}.nib",
            "{}.strings",
            "Info.plist",
            "ApplicationStub_.icns",
        ],
        &[],
    );
    p.app(
        "Final Cut Pro",
        &[
            "Flexo",
            "ProEngine",
            "Luna",
            "SkyLight",
            "ChunkList",
            "FFCPRendering",
        ],
        4200,
        &[
            "{}.png",
            "{}.tiff",
            "{}.nib",
            "{}.mol",
            "{}.ttf",
            "{}.lproj/{}.strings",
        ],
        &[("Resources/Fonts", 220, &["{}.ttf", "{}.otf"], Medium)],
    );
    p.app(
        "Logic Pro",
        &["Slate", "ARAE", "ACE", "MABundle", "CDSAudioUnits"],
        3800,
        &["{}.png", "{}.nib", "{}.cst", "{}.plist", "{}.lpi"],
        &[(
            "Resources/Impulse Responses",
            140,
            &["{}.wav", "{}.aif", "{}.sdir"],
            Audio,
        )],
    );
    p.app(
        "Steam",
        &["steamhelper", "SteamHelper", "libsteam"],
        900,
        &["{}.pak", "{}.so", "{}.dylib", "{}.png", "steam_ui_{}.json"],
        &[],
    );
    p.app(
        "Visual Studio Code",
        &["Code Helper (Plugin)", "Code Helper (Renderer)"],
        5200,
        &[
            "{}.js",
            "{}.json",
            "{}.css",
            "{}.html",
            "{}.node",
            "{}.ttf",
            "tsconfig_{}.json",
        ],
        &[],
    );
    p.app(
        "Slack",
        &["Slack Helper", "Squirrel"],
        1400,
        &["{}.js", "{}.json", "{}.asar", "{}.pak", "{}.dat"],
        &[],
    );
    p.app(
        "Figma",
        &["Figma Helper"],
        620,
        &["{}.js", "{}.pak", "{}.dat", "{}.png"],
        &[],
    );
    p.app(
        "Docker",
        &["Docker Backend", "com.docker.backend"],
        900,
        &["{}.json", "{}.dylib", "{}.ttf", "{}.png"],
        &[],
    );
    p.app(
        "Microsoft Word",
        &["Microsoft Word", "MSODE"],
        1900,
        &["{}.png", "{}.plist", "{}.lproj/{}.strings", "{}.ttf"],
        &[],
    );
    p.app(
        "Adobe Photoshop 2025",
        &[
            "Adobe Photoshop 2025",
            "ahclient",
            "aicuiv2",
            "CoolType",
            "AGM",
            "BIB",
            "ACE",
            "AdobeXMP",
            "dvaui",
            "dvacore",
            "dvamarshal",
            "mesc",
        ],
        9800,
        &[
            "{}.png",
            "{}.pak",
            "{}.8bi",
            "{}.tpl",
            "{}.acb",
            "{}.ase",
            "{}.ffi",
            "{}.inf",
            "{}.thm",
            "Presets/{}/{}",
        ],
        &[],
    );

    // developer folders
    for i in 0..9u32 {
        let dd = format!("{l}/Developer/Xcode/DerivedData/Notes-{i:02}_Er3xQ1aPlm2NoPqRsTuVwXyZ");
        let n = p.rng.between(300, 1600) as u32;
        p.files(
            &format!("{dd}/Build/Intermediates.noindex"),
            n,
            &[
                "{}.o",
                "{}.d",
                "{}.SwiftFileList",
                "{}.hmap",
                "{}.json",
                "{}.xcfilelist",
            ],
            Tiny,
        );
        let n = p.rng.between(12, 90) as u32;
        p.files(
            &format!("{dd}/Build/Products/Debug"),
            n,
            &[
                "{}.app/Contents/MacOS/{}",
                "{}.framework/{}",
                "{}.dylib",
                "{}.swiftmodule",
            ],
            Medium,
        );
        let n = p.rng.between(500, 2400) as u32;
        p.files(
            &format!("{dd}/Index.noindex/DataStore"),
            n,
            &["{}.ots", "{}.owi", "{}.o", "{}.uidx", "{}.refs", "{}.pairs"],
            Tiny,
        );
        let n = p.rng.between(0, 400) as u32;
        p.files(
            &format!("{dd}/Index.noindex/NoIndex"),
            n,
            &["{}.txt", "{}.json", "{}.plist", "{}.strings"],
            Tiny,
        );
        let n = p.rng.between(2, 40) as u32;
        p.files(
            &format!("{dd}/Logs/Build"),
            n,
            &["{}.xcactivitylog", "LogStoreManifest.data", "{}.xcbkptlist"],
            Small,
        );
        let n = p.rng.between(20, 200) as u32;
        p.files(
            &format!("{dd}/ModuleCache.noindex"),
            n,
            &["{}.pcm", "{}.swiftmodule", "{}.swiftdoc", "{}.timestamp"],
            Tiny,
        );
    }
    for ver in IOSS {
        let s = format!("{l}/Developer/Xcode/iOS DeviceSupport/{ver}/Symbols");
        p.files(
            &s,
            5,
            &[
                "dyld_shared_cache_arm64e",
                "dyld_shared_cache_arm64",
                "dyld_shared_cache_arm64e.01",
                "dyld_shared_cache_arm64e.{d}",
                "dyld_shared_cache_arm64e.symbols",
            ],
            Big,
        );
        p.files(
            &format!("{s}/usr/lib"),
            300,
            &["lib{}.dylib", "lib{}._{}.dylib", "{}.dylib"],
            Small,
        );
        for fw in [
            "UIKit",
            "Foundation",
            "CoreFoundation",
            "SwiftUI",
            "UIKitCore",
            "CoreAnimation",
            "CoreText",
            "CoreGraphics",
        ] {
            let size = p.size(Big);
            p.file(
                &format!("{s}/System/Library/Frameworks/{fw}.framework/{fw}"),
                size,
            );
        }
    }
    for _ in 0..8 {
        let dev = format!(
            "{l}/Developer/CoreSimulator/Devices/{:08x}-{:04x}-4{:03x}-9{:03x}-{:012x}",
            p.rng.upto(16u64.pow(8) - 1),
            p.rng.upto(16u64.pow(4) - 1),
            p.rng.upto(16u64.pow(3) - 1),
            p.rng.upto(16u64.pow(3) - 1),
            p.rng.upto(16u64.pow(12) - 1)
        );
        for j in 0..p.rng.between(3, 9) {
            let app = format!("{dev}/data/Containers/Bundle/Application/{:08x}-0000-4000-8000-{:012x}/Notes {j}.app",
                              p.rng.upto(16u64.pow(8) - 1), p.rng.upto(16u64.pow(12) - 1));
            let n = p.rng.between(2, 8) as u32;
            p.files(
                &app,
                n,
                &[
                    "Notes",
                    "Info.plist",
                    "{}.png",
                    "Assets.car",
                    "embedded.mobileprovision",
                ],
                Small,
            );
            let c = format!(
                "{dev}/data/Containers/Data/Application/{:08x}-1111-4111-8111-{:012x}/Library",
                p.rng.upto(16u64.pow(8) - 1),
                p.rng.upto(16u64.pow(12) - 1)
            );
            let n = p.rng.between(10, 240) as u32;
            p.files(
                &format!("{c}/Caches"),
                n,
                &[
                    "{}.db",
                    "{}.sqlite",
                    "{}.sqlite-wal",
                    "{}.plist",
                    "Cache.db",
                    "{}.json",
                    "{i}.bin",
                ],
                Small,
            );
            let n = p.rng.between(2, 9) as u32;
            p.files(
                &format!("{c}/Preferences"),
                n,
                &["com.example.notes{}.plist", "{}.plist"],
                Tiny,
            );
        }
    }
    for i in 0..6u32 {
        let arc = format!(
            "{l}/Developer/Xcode/Archives/2026-0{}-1{i}/Notes {i}.xcarchive",
            i + 1
        );
        let n = p.rng.between(20, 120) as u32;
        p.files(
            &arc,
            n,
            &[
                "{}.swiftmodule",
                "{}.d",
                "{}.o",
                "{}.hmap",
                "Info.plist",
                "{}.strings",
            ],
            Tiny,
        );
        p.in_dirs(
            &format!("{arc}/dSYMs"),
            "{i}.app.dSYM/Contents/Resources/DWARF",
            3,
            3,
            &["Notes"],
            Big,
        );
    }
    p.files(
        &format!("{l}/Developer/Xcode/UserData/IB Support"),
        12,
        &["{}.dsd", "{}.plist", "{}.nib"],
        Small,
    );

    // caches
    let c = format!("{l}/Caches");
    p.files(
        &format!("{c}/Homebrew/downloads"),
        34,
        &[
            "{}--{}.pkg",
            "{}--{}.tar.gz",
            "{}--{}.bottle.tar.gz",
            "{}--{}.zip",
            "{}--{}.rb",
        ],
        Big,
    );
    p.files(
        &format!("{c}/Homebrew/api"),
        4,
        &[
            "formula.jws.json",
            "cask.jws.json",
            "formula_names.txt",
            "all.json",
        ],
        Tiny,
    );
    p.files(
        &format!("{c}/Google/Chrome/Default/Cache/Cache_Data"),
        3000,
        &["f_{x:016x}", "data_{d}", "index-dir/the-real-index", "_{}_"],
        Small,
    );
    p.files(
        &format!("{c}/Google/Chrome/Profile 1/Cache/Cache_Data"),
        1500,
        &["f_{x:016x}", "data_{d}"],
        Small,
    );
    p.files(
        &format!("{c}/Google/Chrome/Default/Code Cache/js"),
        2500,
        &["f_{x:016x}", "index-dir/the-real-index"],
        Tiny,
    );
    p.files(
        &format!("{c}/com.apple.helpd"),
        80,
        &["{}.psp", "{}.helpd", "{}.cache"],
        Medium,
    );
    p.files(
        &format!("{c}/com.apple.dt.Xcode"),
        1200,
        &["{x}/{x}", "{}.xcactivitylog", "{}.plist", "snapshots/{}/{}"],
        Small,
    );
    p.files(
        &format!("{c}/com.apple.iconservices.store"),
        2600,
        &["{}.csstore", "store_{}.db"],
        Small,
    );
    p.in_dirs(
        &format!("{c}/TypeScript"),
        "{x}/node_modules",
        20,
        40,
        &[
            "{}/{}/index.js",
            "{}/{}/package.json",
            "{}/{}/README.md",
            ".package-lock.json",
        ],
        Tiny,
    );
    p.in_dirs(
        &format!("{c}/pip"),
        "{x}",
        60,
        60,
        &["{}/{}/{}.whl", "{}/{}/{}.tar.gz", "body", "control"],
        Small,
    );
    p.in_dirs(
        &format!("{c}/yarn/v6"),
        "npm-{i}-integrity",
        400,
        8,
        &[
            "node_modules/{}/index.js",
            "node_modules/{}/package.json",
            ".yarn-integrity",
        ],
        Tiny,
    );
    p.in_dirs(
        &format!("{c}/ms-playwright"),
        "{i}",
        4,
        180,
        &[
            "chrome-mac/Chromium Framework.framework/Versions/Current/Chromium Framework",
            "resources/{}",
            "{}.pak",
            "{}.dat",
        ],
        Medium,
    );
    p.files(
        &format!("{c}/JetBrains/PyCharm2025.2"),
        900,
        &["{}.idx", "{}.values", "{}.keystream", "{}.storage"],
        Small,
    );
    p.files(
        &format!("{c}/com.apple.Safari"),
        3200,
        &[
            "f_{x:016x}",
            "Cache.db",
            "DbMarker.plist",
            "{}.binarycookies",
        ],
        Small,
    );
    p.files(
        &format!("{c}/com.apple.mail"),
        480,
        &["{}.external", "{}.abc", "{}.plist", "{}.emlx"],
        Small,
    );
    p.files(
        &format!("{c}/CloudKit"),
        360,
        &["{}.ckrecord", "{}.db", "record-map_{}.sqlite", "{}.plist"],
        Small,
    );
    p.files(
        &format!("{c}/com.apple.CoreSimulator.Caches"),
        900,
        &["{}.dylib", "{}.plist", "{}.db"],
        Small,
    );
    p.files(
        &format!("{c}/CocoaPods"),
        900,
        &["{}-{}.tar.gz", "{}-{}.zip", "Specs/{}/{}/{}"],
        Small,
    );

    // application support
    let a = format!("{l}/Application Support");
    p.in_dirs(
        &format!("{a}/Steam/steamapps/shadercache"),
        "{i}",
        12,
        900,
        &["{x}", "{x}_{i}", "shader_cache_{}.bin"],
        Small,
    );
    p.in_dirs(
        &format!("{a}/Steam/steamapps/common"),
        "{W} {W}",
        4,
        1400,
        &["{}.pak", "{}.so", "{}.dylib", "data/{}", "textures/{}.dds"],
        Medium,
    );
    p.in_dirs(
        &format!("{a}/Steam/steamapps/workshop/content/292030"),
        "{i}",
        40,
        120,
        &["{}.vpk", "{}.gma", "{}.zip", "preview.jpg"],
        Small,
    );
    p.files(
        &format!("{a}/Steam/logs"),
        60,
        &["{}.txt", "connection_log_{}.txt", "content_log_{}.txt"],
        Small,
    );
    p.in_dirs(
        &format!("{a}/Code/User/workspaceStorage"),
        "{x}",
        40,
        14,
        &["state.vscdb", "state.vscdb.backup", "{}.json"],
        Small,
    );
    p.in_dirs(
        &format!("{a}/Code/CachedData"),
        "{i}",
        40,
        20,
        &["data_{d}", "f_{x:016x}", "index"],
        Small,
    );
    p.files(
        &format!("{a}/Code/Cache"),
        700,
        &["data_{d}", "f_{x:016x}", "index"],
        Small,
    );
    p.files(
        &format!("{a}/Code/CachedExtensionVSIXs"),
        40,
        &["{}-{}.vsix"],
        Medium,
    );
    p.files(
        &format!("{a}/Slack/Cache"),
        1800,
        &["data_{d}", "f_{x:016x}", "{}.ldb", "{}.sst"],
        Small,
    );
    p.in_dirs(
        &format!("{a}/Slack/Service Worker/CacheStorage"),
        "{x}",
        60,
        15,
        &["index", "{}_0", "{}_1"],
        Small,
    );
    p.files(
        &format!("{a}/Discord/Cache"),
        2600,
        &["data_{d}", "f_{x:016x}"],
        Small,
    );
    p.files(
        &format!("{a}/Figma"),
        600,
        &["{}.db", "{}.ld", "{}.sst", "{}.json", "settings.json"],
        Small,
    );
    p.files(
        &format!("{a}/Docker Desktop"),
        40,
        &["{}.json", "{}.log", "daemon-{}.log"],
        Small,
    );
    p.files(
        &format!("{a}/Adobe/Common/Media Cache Files"),
        1400,
        &["{}.cfa", "{}.pek", "{}.qpk"],
        Medium,
    );
    p.files(
        &format!("{a}/Adobe/Common/Plug-ins/7.0/MediaCore/cc/2025"),
        400,
        &["{}.plist", "{}.json"],
        Tiny,
    );
    p.files(
        &format!("{a}/Adobe/Color"),
        120,
        &["{}.ase", "{}.acb", "{}.csf"],
        Tiny,
    );
    p.files(
        &format!("{a}/CrashReporter"),
        90,
        &["Preferences_{}.plist"],
        Tiny,
    );
    p.in_dirs(
        &format!("{a}/MobileSync/Backup"),
        "{x:040x}",
        2,
        3000,
        &["{x:040x}", "Info.plist", "Manifest.db", "Status.plist"],
        Backup,
    );
    p.files(
        &format!("{a}/CallHistoryDB"),
        30,
        &["call_history.db", "{}.db-wal", "{}.db-shm", "{}.plist"],
        Small,
    );
    p.files(
        &format!("{a}/SyncServices"),
        400,
        &["{}.tdb", "{}.db", "{}.plist", "{}.txt"],
        Small,
    );
    p.files(
        &format!("{a}/com.apple.TCC"),
        4,
        &["TCC.db", "TCC.db-wal", "TCC.db-shm", "adpmap.plist"],
        Tiny,
    );
    p.files(
        &format!("{a}/Knowledge"),
        60,
        &["knowledgeC.db", "{}.db", "{}.db-wal", "{}.plist"],
        Small,
    );
    p.in_dirs(
        &format!("{a}/Sublime Text/Packages"),
        "{i}",
        60,
        40,
        &["{}.py", "{}.sublime-settings", "{}.json"],
        Tiny,
    );
    p.files(
        &format!("{a}/Zotero"),
        20,
        &["zotero.sqlite", "{}.sqlite", "{}.json"],
        Small,
    );
    p.in_dirs(
        &format!("{a}/Anki2/profiles/default/collection.media"),
        "{i}",
        20,
        160,
        &["{}.png", "{}.jpg", "{}.mp3", "{}.webp"],
        Small,
    );

    p.files(
        &format!("{l}/Containers/com.apple.Safari/Data/Library/Caches"),
        1800,
        &["f_{x:016x}", "data_{d}", "Cache.db"],
        Small,
    );
    p.files(
        &format!("{l}/Containers/com.apple.Safari/Data/Library/Saved Application State"),
        6,
        &[
            "com.apple.Safari.savedState/windows.plist",
            "{}.plist",
            "{}.data",
        ],
        Tiny,
    );
    p.in_dirs(
        &format!("{l}/Containers/com.apple.PhotosAgent"),
        "{x}/Data/Library/Caches",
        20,
        220,
        &["{}.db", "{}.sqlite-wal", "{}.bin", "{}.json"],
        Small,
    );
    p.files(
        &format!("{l}/Containers/com.apple.mail/Data/Library/Mail Downloads"),
        180,
        &["{}.eml", "{}.partial", "Message-{}.emlxpart"],
        Small,
    );
    p.files(
        &format!("{l}/Group Containers/group.com.apple.secure-control-center-preferences"),
        40,
        &["{}.plist", "{}.db", "{}.sqlite"],
        Tiny,
    );
    p.files(
        &format!("{l}/Group Containers/group.com.apple.notes"),
        60,
        &[
            "NoteStore.sqlite",
            "NoteStore.sqlite-wal",
            "NoteStore.sqlite-shm",
            "{}.plist",
            "{}.json",
        ],
        Small,
    );
    p.in_dirs(
        &format!("{l}/Group Containers/UBF8T346G9.OneDriveFileSync"),
        "{i}",
        10,
        350,
        &["{}.dat", "{}.odb", "{}.tmp", "Business1/{}"],
        Small,
    );
    p.files(
        &format!("{l}/Group Containers/UBF8T346G9.Office/Outlook"),
        240,
        &["{}.xml", "{}.odb", "{}.idx", "{}.dat"],
        Small,
    );
    p.in_dirs(
        &format!("{l}/Group Containers/EQHX358LY8.com.adobe.PDFViewer"),
        "{i}/DC",
        20,
        60,
        &["{}.json", "{}.nlp", "{}.dat"],
        Small,
    );
    p.files(
        &format!("{l}/Messages"),
        12,
        &["chat.db", "chat.db-wal", "chat.db-shm", "{}.db"],
        Bulk,
    );
    p.files(
        &format!("{l}/Messages/Signatures"),
        6,
        &["{}.mailsignature", "{}.webarchive"],
        Tiny,
    );
    p.in_dirs(
        &format!("{l}/Mail/V9"),
        "{i}",
        20,
        400,
        &["{}.emlx", "{}.emlxpart", "Info.plist", "mbox/{}"],
        Small,
    );
    p.files(
        &format!("{l}/Mail/V9/MailData"),
        30,
        &[
            "Envelope Index",
            "Envelope Index-wal",
            "Envelope Index-shm",
            "{}.plist",
            "Accounts.plist",
        ],
        Small,
    );
    p.files(
        &format!("{l}/Logs/DiagnosticReports"),
        900,
        &[
            "{W}-{stamp}.ips",
            "{W}-{stamp}.crash",
            "{W}-{stamp}.diag",
            "Retired/{W}-{stamp}.ips",
        ],
        Tiny,
    );
    p.files(
        &format!("{l}/Logs/CrashReporter"),
        60,
        &["{}.plist", "{}.diag"],
        Tiny,
    );
    p.files(
        &format!("{l}/Logs/Adobe"),
        220,
        &["{}-{}-{}.log", "Adobe_{}-{}.log"],
        Small,
    );
    p.files(
        &format!("{l}/Logs/Google"),
        80,
        &["chrome_{}.log", "google_update_{}.log", "{}.log"],
        Small,
    );
    p.files(&format!("{l}/Logs/Transmission"), 40, &LOGS, Small);
    p.in_dirs(
        &format!("{l}/Logs/JetBrains"),
        "threadDumps-freeze-{i}-{x}",
        30,
        10,
        &["idea.log", "idea_{}.log", "{}.log", "{}.json"],
        Small,
    );
    p.files(
        &format!("{l}/Logs/CoreSimulator"),
        400,
        &["{}-{}.log", "{}.log"],
        Small,
    );
    p.in_dirs(
        &format!("{l}/Saved Application State"),
        "com.example.{}.savedState",
        120,
        3,
        &["windows.plist", "data.data", "Data.data"],
        Tiny,
    );
    p.in_dirs(
        &format!("{l}/WebKit"),
        "{W}.{W}.{W}",
        30,
        300,
        &[
            "WebsiteData/ResourceLoadStatistics/{}-{}.binarycookies",
            "{}/Storage/{}.sqlite3",
            "{}/LocalStorage/{}.localstorage.sqlite3",
        ],
        Small,
    );
    p.in_dirs(
        &format!("{l}/HTTPStorages"),
        "{W}.{W}.{W}",
        80,
        25,
        &["{}.binarycookies", "{}.plist", "{}.db"],
        Tiny,
    );
    p.files(
        &format!("{l}/Cookies"),
        12,
        &["Cookies.binarycookies", "HSTS.plist", "{}.binarycookies"],
        Tiny,
    );
    p.files(&format!("{l}/Preferences"), 420, &PLIST, Tiny);
    p.files(
        &format!("{l}/Keychains"),
        8,
        &[
            "login.keychain-db",
            "metadata.keychain-db",
            "{}.keychain-db",
        ],
        Small,
    );
    p.files(
        &format!("{l}/Fonts"),
        240,
        &["{}-{}.ttf", "{}.otf", "{}{}.ttf", "{}-{}.woff2"],
        Medium,
    );
    p.files(
        &format!("{l}/Sounds"),
        12,
        &["{}.aif", "{}.caf", "{}.wav"],
        Small,
    );
    p.in_dirs(
        &format!("{l}/CloudStorage/Dropbox"),
        "{i}",
        20,
        180,
        &["{}.pdf", "{}.docx", "{}.sketch", "{}/{}"],
        Small,
    );
    p.in_dirs(
        &format!("{l}/CloudStorage/OneDrive-Personal"),
        "{i}",
        40,
        420,
        &["{}.docx", "{}.xlsx", "{}.pptx", "{}.pdf", "{}/{}"],
        Small,
    );
    p.in_dirs(
        &format!("{l}/CloudStorage/GoogleDrive"),
        "{W}",
        15,
        130,
        &["{}.gdoc", "{}.gsheet", "{}.pdf", "{}.jpg", "{}/{}"],
        Small,
    );

    // media
    p.in_dirs(
        &format!("{u}/Movies/iMovie Library.imovielibrary/Theater"),
        "{i}",
        4,
        6,
        &["{}.mov", "{}.m4v", "ThumbnailTile.jpg"],
        Video,
    );
    p.in_dirs(
        &format!("{u}/Movies/Final Cut Events"),
        "{i} Event/Original Media",
        2,
        10,
        &["{}.mov", "{}.mp4", "{}.wav"],
        Video,
    );
    p.in_dirs(
        &format!("{u}/Movies/Final Cut Events"),
        "{i} Event/Transcoded Media",
        2,
        10,
        &["{}.m4v", "{}.mov"],
        Video,
    );
    p.in_dirs(
        &format!("{u}/Movies/Final Cut Events"),
        "{i} Event/Render Files",
        2,
        10,
        &["{}.mov", "{}.m4v"],
        Video,
    );
    p.files(
        &format!("{u}/Movies/Screen Recordings"),
        90,
        &[
            "Screen Recording {date} at {time}.mov",
            "Recording {date} {time}.mov",
        ],
        Video,
    );
    p.files(
        &format!("{u}/Movies/Zoom"),
        20,
        &["Zoom Meeting {date} {time}.mp4", "Zoom_{}.mp4"],
        Video,
    );
    p.files(
        &format!("{u}/Movies/Exports"),
        22,
        &["{}.mp4", "{}_final_final_v2.mp4", "{}-1080p.mov"],
        Video,
    );
    for (show, season, n) in [
        ("Planet Unknown", 1u32, 8u32),
        ("Blue Horizon", 2, 10),
        ("The Long Night", 1, 6),
        ("City of Statues", 1, 8),
    ] {
        let first = format!("S{season:02}E{{}}.mkv");
        let second = format!("S{season:02}E{{}}.mkv");
        p.files(
            &format!("{u}/Movies/TV/{show}/Season {season:02}"),
            n,
            &[first.as_str(), second.as_str()],
            Video,
        );
    }

    let ph = format!("{u}/Pictures/Photos Library.photoslibrary");
    p.in_dirs(
        &format!("{ph}/originals"),
        "{b:02x}",
        96,
        300,
        &["IMG_{i:04z}.HEIC", "IMG_{i:04z}.JPG", "IMG_{i:04z}.MOV"],
        Photo,
    );
    p.in_dirs(
        &format!("{ph}/resources/derivatives"),
        "{b:02x}/masters",
        64,
        200,
        &["{}.thm", "{}.tiny", "{}.heic"],
        Small,
    );
    p.files(
        &format!("{ph}/database"),
        40,
        &[
            "Photos.sqlite",
            "Photos.sqlite-wal",
            "Photos.sqlite-shm",
            "db/manifest.db",
            "db/{}.sqlite",
            "{}.plist",
        ],
        Small,
    );
    p.files(
        &format!("{ph}/database/db"),
        30,
        &["uuid_svd", "uuid_dvd", "dbTestMap.db", "{}.db"],
        Small,
    );
    p.files(
        &format!("{u}/Pictures/Lightroom"),
        60,
        &["{}-{}-{}.lrprev", "{}.json"],
        Medium,
    );
    let size = p.size(Medium);
    p.file(
        &format!("{u}/Pictures/Lightroom/Lightroom Catalog.lrcat"),
        size,
    );
    let size = p.size(Big);
    p.file(
        &format!("{u}/Pictures/Lightroom/Lightroom Catalog.lrcat-data"),
        size,
    );
    p.files(
        &format!("{u}/Pictures/Lightroom/Backups"),
        12,
        &["Lightroom Catalog-{date} {time}.lrcat"],
        Medium,
    );
    p.in_dirs(
        &format!("{u}/Pictures/RAW Imports"),
        "IMG_{i:04z}",
        20,
        240,
        &[
            "DSC_{i:04z}.NEF",
            "DSC_{i:04z}.CR3",
            "DSC_{i:04z}.ARW",
            "_DSF{}_{}.DNG",
        ],
        Photo,
    );
    p.in_dirs(
        &format!("{u}/Pictures/Exports"),
        "{W} export",
        20,
        130,
        &["{}.jpg", "{}.png", "{}.tif"],
        Photo,
    );
    p.files(
        &format!("{u}/Pictures/Photo Booth"),
        80,
        &["Photo {d}.jpg", "Photo on {date}.jpg", "Photo {d} (1).jpg"],
        Photo,
    );
    p.files(
        &format!("{u}/Pictures/屏幕截图"),
        160,
        &["截屏{date} {time}.png", "Screen Shot {date} at {time}.png"],
        Small,
    );
    p.files(
        &format!("{u}/Pictures/Wallpapers"),
        40,
        &["{}.jpg", "{}.heic", "{}.png"],
        Photo,
    );

    p.in_dirs(
        &format!("{u}/Music/Music/Media/Music"),
        "{W}",
        60,
        12,
        &[
            "{W} - {W}.m4a",
            "{} - {}.mp3",
            "{}.aiff",
            "{}.m4p",
            "Cover Art/{}.itc",
        ],
        Audio,
    );
    p.files(
        &format!("{u}/Music/_Logic Projects"),
        30,
        &["{}.logicx", "Untitled {d}.logicx", "{}.als"],
        Medium,
    );
    p.in_dirs(
        &format!("{u}/Music/Samples"),
        "{W}",
        6,
        300,
        &["{}.wav", "{}.aif", "{}.sd", "{}.exm"],
        Audio,
    );
    p.files(
        &format!("{u}/Music/Impulse Responses"),
        140,
        &["{}.wav", "{}.aif", "{}.sdir"],
        Audio,
    );
    p.in_dirs(
        &format!("{u}/Music/iTunes/iTunes Media/Music"),
        "{W}",
        40,
        11,
        &["{}.m4a", "{}.mp3", "{}.m4p", "Cover Art/{}.itc"],
        Audio,
    );
    p.files(
        &format!("{u}/Music/GarageBand"),
        20,
        &["{}.band", "{}.aif", "{}.logicx"],
        Medium,
    );

    // documents
    let d = format!("{u}/Documents");
    let vms = format!("{d}/Virtual Machines.localized");
    for (vm, n) in [
        ("Ubuntu 24.04 Dev.vmwarevm", 9u32),
        ("Windows 11 Eval.vmwarevm", 7),
        ("macOS Testing.pvm", 5),
    ] {
        for i in 0..n {
            let size = p.rng.between(260 * MIB, 512 * MIB);
            p.file(&format!("{vms}/{vm}/Virtual Disk-s{:03}.vmdk", i + 1), size);
        }
    }
    for repo in REPOS {
        let base = format!("{d}/Projects/{repo}");
        let n = p.rng.between(3, 12) as u32;
        p.files(
            &base,
            n,
            &[
                "README.md",
                "LICENSE",
                "package.json",
                "Cargo.toml",
                "go.mod",
                "pyproject.toml",
                "Makefile",
                "Dockerfile",
                ".env.example",
                "docker-compose.yml",
            ],
            Tiny,
        );
        p.in_dirs(&format!("{base}/src"), "{i}", 8, 28, &CODE, Tiny);
        let n = p.rng.between(20, 120) as u32;
        p.files(&format!("{base}/src"), n, &CODE, Tiny);
        let n = p.rng.between(8, 80) as u32;
        p.files(
            &format!("{base}/tests"),
            n,
            &[
                "test_{}.py",
                "{}.test.ts",
                "{}_test.go",
                "{}_spec.rb",
                "{}.spec.ts",
            ],
            Tiny,
        );
        p.in_dirs(
            &format!("{base}/.git/objects"),
            "{b:02x}",
            60,
            30,
            &["{X:038x}"],
            Tiny,
        );
        p.files(
            &format!("{base}/.git"),
            14,
            &[
                "index",
                "HEAD",
                "config",
                "packed-refs",
                "ORIG_HEAD",
                "description",
                "hooks/{}",
                "info/exclude",
            ],
            Tiny,
        );
        let n = p.rng.between(2, 30) as u32;
        p.files(
            &format!("{base}/docs"),
            n,
            &["{}.md", "{}.png", "{}.svg", "{}.pdf"],
            Small,
        );
        if p.rng.unit() < 0.6 {
            p.in_dirs(
                &format!("{base}/node_modules"),
                "{i}",
                40,
                30,
                &[
                    "index.js",
                    "package.json",
                    "README.md",
                    "dist/{}.js",
                    "src/{}.ts",
                ],
                Tiny,
            );
        }
        if p.rng.unit() < 0.5 {
            p.in_dirs(
                &format!("{base}/target/debug"),
                "{i}",
                3,
                180,
                &["deps/{}", "build/{}-{}-{}/out/{}", "incremental/{i}/{}"],
                Small,
            );
        }
        if p.rng.unit() < 0.4 {
            p.in_dirs(
                &format!("{base}/.venv/lib/python3.12/site-packages"),
                "{i}",
                20,
                40,
                &["__init__.py", "{}/{}.py", "{}.so", "{}.pyi"],
                Tiny,
            );
        }
    }
    p.files(
        &format!("{d}/设计稿/官网改版 2026"),
        120,
        &[
            "首页 v{}.fig",
            "详情页-{}.fig",
            "组件库{}.fig",
            "{}.sketch",
            "切图/{}/{}.png",
            "标注-{}.pdf",
        ],
        Medium,
    );
    p.in_dirs(
        &format!("{d}/设计稿"),
        "{i} 项目",
        8,
        60,
        &["{}.fig", "{}.sketch", "导出/{}.png", "{}.pdf"],
        Medium,
    );
    p.in_dirs(
        &format!("{d}/プロジェクト"),
        "{i}",
        10,
        45,
        &["{}.indd", "{}.ai", "{}.psd", "書き出し/{}.pdf", "{}.zip"],
        Medium,
    );
    p.files(
        &format!("{d}/财务"),
        40,
        &[
            "{}年报表.xlsx",
            "{}季度汇总.xlsx",
            "发票_{}.pdf",
            "预算-{}.numbers",
            "{}.csv",
            "报销单{}.docx",
        ],
        Small,
    );
    p.files(
        &format!("{d}/Contracts"),
        60,
        &[
            "{}_Contract_signed.pdf",
            "{}-NDA.pdf",
            "{} Agreement.pdf",
            "Scan_{}.pdf",
        ],
        Small,
    );
    p.files(
        &format!("{d}/Resume"),
        14,
        &[
            "Resume_{}.pdf",
            "Resume {}.docx",
            "cover-letter-{}.pdf",
            "{}.pages",
        ],
        Tiny,
    );
    p.files(
        &format!("{d}/Blender"),
        20,
        &[
            "{}.blend",
            "{}.blend1",
            "renders/{}.png",
            "textures/{}.exr",
            "{}.hdr",
        ],
        Big,
    );
    p.in_dirs(
        &format!("{d}/Unity Projects"),
        "{i}/Assets",
        4,
        500,
        &[
            "{}.prefab",
            "{}.unity",
            "{}.png",
            "Scripts/{}.cs",
            "{}/{}.fbx",
        ],
        Small,
    );
    p.in_dirs(
        &format!("{d}/Unity Projects"),
        "{i}/Library",
        4,
        500,
        &["Artifacts/{}", "ArtWork/{}", "SourceAssetDB", "{}.bin"],
        Small,
    );
    p.in_dirs(
        &format!("{d}/WeChat Files"),
        "{i}/Msg/File",
        4,
        200,
        &["{}.docx", "{}.xlsx", "{}.pdf", "{}.zip", "{}.mp4"],
        Medium,
    );
    p.in_dirs(
        &format!("{d}/WeChat Files"),
        "{i}/Video",
        4,
        40,
        &["{}.mp4", "{}.jpg"],
        Medium,
    );
    p.in_dirs(
        &format!("{d}/Unreal Projects"),
        "{i}",
        3,
        400,
        &[
            "Content/{}.uasset",
            "Content/{}.umap",
            "DerivedDataCache/{}",
            "Saved/Logs/{}.log",
        ],
        Small,
    );
    p.in_dirs(
        &format!("{d}/Xcode Projects"),
        "{i}",
        30,
        6,
        &[
            "{}.xcodeproj/project.pbxproj",
            "{i}/{}.swift",
            "{i}/Assets.xcassets/{}.imageset/{}.png",
            "{i}/Base.lproj/{}.storyboard",
        ],
        Tiny,
    );
    p.files(
        &d,
        26,
        &[
            "{}.pages",
            "{}.numbers",
            "{}.key",
            "Untitled {d}.rtf",
            "notes-{date}.md",
            "{}.docx",
            "Scanned Document {d}.pdf",
            "{}.txt",
            "meeting-notes-{date}.md",
        ],
        Small,
    );

    let w = format!("{u}/Downloads");
    p.files(
        &w,
        180,
        &[
            "{}.dmg",
            "{}-{}.dmg",
            "{}Setup.zip",
            "{}-installer{}.pkg",
            "{}.pkg",
            "{}-{}.tar.gz",
            "{}-latest.zip",
            "{}.iso",
            "{}-{}.whl",
            "{}-{}.xip",
            "{}.AppImage",
            "{}-{}.tgz",
            "{}_{}.deb",
            "unnamed-{}.jpg",
            "image{}.png",
            "{}.pdf",
        ],
        Big,
    );
    p.files(
        &format!("{w}/Torrents"),
        40,
        &["{}.torrent", "{}-{}.torrent", "{} [{}].torrent"],
        Tiny,
    );
    p.files(
        &format!("{w}/Ubuntu ISOs"),
        6,
        &[
            "ubuntu-24.04.2-desktop-amd64.iso",
            "ubuntu-22.04.5-desktop-amd64.iso",
            "ubuntu-24.10-live-server-amd64.iso",
            "debian-12.9.0-amd64-DVD-1.iso",
            "Fedora-Live-Workstation-x86_64-41-1.4.iso",
            "Rocky-9.5-x86_64-dvd.iso",
        ],
        Big,
    );
    p.files(
        &format!("{w}/Old backups"),
        14,
        &[
            "backup-{date}.zip",
            "{W}-backup-{date}.tar.gz",
            "macbook-{date}.sparseimage",
        ],
        Big,
    );
    p.files(
        &format!("{w}/收到文件"),
        90,
        &[
            "{}.docx",
            "{}.xlsx",
            "{}.pdf",
            "{}.zip",
            "微信图片_{}.jpg",
            "{}.mp4",
            "{}.mov",
        ],
        Medium,
    );
    p.files(
        &format!("{u}/Desktop"),
        90,
        &[
            "{}.png",
            "Screenshot {}.png",
            "{}.pdf",
            "{}.docx",
            "{}.zip",
            "{}.key",
            "{}.csv",
            "{}.sketch",
            "{}.mp4",
            "clean-this-up.txt",
        ],
        Small,
    );
    p.files(
        &format!("{u}/Desktop/untitled folder"),
        40,
        &["{}.png", "{}.jpg", "{}.txt", "{}.pdf"],
        Small,
    );
    p.files(
        &format!("{u}/Public/Drop Box"),
        12,
        &["{}.pdf", "{}.zip", "{}.png"],
        Small,
    );
    p.files(
        &format!("{u}/.ssh"),
        8,
        &[
            "id_ed25519",
            "id_ed25519.pub",
            "known_hosts",
            "config",
            "id_rsa",
            "authorized_keys",
        ],
        Tiny,
    );
    p.in_dirs(
        &format!("{u}/.config"),
        "{i}",
        30,
        2,
        &["config.json", "config.toml", "settings.json", "{}.toml"],
        Tiny,
    );
    p.files(
        &format!("{u}/.config"),
        30,
        &["starship.toml", "git/config", "{}.json"],
        Tiny,
    );
    p.in_dirs(
        &format!("{u}/.npm/_cacache/content-v2/sha512"),
        "{b:02x}/{b:02x}",
        30,
        150,
        &["{X:0120x}"],
        Small,
    );
    p.in_dirs(
        &format!("{u}/.cargo/registry/cache"),
        "index.crates.io-{h:016x}",
        6,
        450,
        &["{}-{}.crate"],
        Small,
    );
    p.in_dirs(
        &format!("{u}/.cargo/registry/src"),
        "index.crates.io-{h:016x}",
        4,
        260,
        &["src/{}.rs", "Cargo.toml", "README.md", "src/{}/{}.rs"],
        Tiny,
    );
    p.in_dirs(
        &format!("{u}/.rustup/toolchains"),
        "{i}",
        4,
        400,
        &["lib/rustlib/{}", "lib/rustlib/{i}/lib/{}", "bin/{}"],
        Small,
    );
    p.in_dirs(
        &format!("{u}/.docker/overlay2"),
        "{x}/diff",
        20,
        350,
        &["usr/lib/{}", "usr/bin/{}", "var/lib/{}", "etc/{}"],
        Small,
    );
    p.in_dirs(
        &format!("{u}/.gradle/caches"),
        "{i}",
        10,
        250,
        &["{}/{}.jar", "{}/{}.pom", "{}.lock", "{}.bin"],
        Small,
    );
    p.in_dirs(
        &format!("{u}/.m2/repository"),
        "{i}/{i}/{i}",
        40,
        12,
        &["{}-{}.jar", "{}-{}.pom", "{}-{}.sha1"],
        Small,
    );
    p.in_dirs(
        &format!("{u}/.pyenv/versions"),
        "3.12.{d}/lib/python3.12/site-packages",
        3,
        450,
        &[
            "{}/__init__.py",
            "{}/{}.py",
            "{}.so",
            "{}.dist-info/METADATA",
        ],
        Tiny,
    );
    p.in_dirs(
        &format!("{u}/.vscode/extensions"),
        "{W}.{W}-1.{d}.0",
        30,
        70,
        &[
            "extension.js",
            "package.json",
            "{}.json",
            "out/{}.js",
            "node_modules/{}/index.js",
        ],
        Tiny,
    );
    p.files(
        &format!("{u}/.Trash"),
        90,
        &[
            "{}.dmg", "{}.zip", "{}.pdf", "{}.mp4", "{}.png", "{}.iso", "{}.docx",
        ],
        Big,
    );
    p.files(
        u,
        14,
        &[
            ".zsh_history",
            ".zshrc",
            ".bash_profile",
            ".gitconfig",
            ".viminfo",
            ".DS_Store",
            ".gitignore",
            ".eslintrc.json",
            ".tool-versions",
        ],
        Tiny,
    );

    // the system
    let s = "System/Library".to_owned();
    for asset in MOBILE_ASSETS {
        let base = format!("{s}/AssetsV2/com_apple_MobileAsset_{asset}");
        let n = p.rng.between(2, 40) as u32;
        let per = p.rng.between(1, 6) as u32;
        p.in_dirs(
            &base,
            "{X:040x}.asset",
            n,
            per,
            &[
                "asset.xml",
                "assetMetaData.xml",
                "{}.plist",
                "{}.bin",
                "{}.mlmodelc",
                "{}.dat",
                "{}.ttc",
                "{}.onnx",
            ],
            Small,
        );
    }
    p.files(
        &format!("{s}/Caches/com.apple.coresymbolicationd"),
        40,
        &["symbols_{}", "data_{d}", "shared_cache_{}", "pc_{}"],
        Big,
    );
    p.files(
        &format!("{s}/Caches/com.apple.iconservices.store"),
        900,
        &["{}.csstore", "store_{}.db", "{}.db"],
        Medium,
    );
    p.files(
        &format!("{s}/Caches/com.apple.dyld"),
        8,
        &[
            "dyld_shared_cache_arm64e",
            "dyld_shared_cache_x86_64h",
            "dyld_shared_cache_arm64e.{}",
            "dyld_shared_cache_arm64e.01",
        ],
        Big,
    );
    p.files(
        &format!("{s}/Caches/com.apple.kext"),
        20,
        &["{}.kext", "{}.mkext", "{}.plist"],
        Small,
    );
    p.files(
        &format!("{s}/Fonts"),
        90,
        &["{}.ttc", "{}.ttf", "{}.otf"],
        Medium,
    );
    p.files(
        &format!("{s}/Fonts/Supplemental"),
        330,
        &["{}.ttf", "{}.otf", "{}.ttc", "{} Sans {}.ttf"],
        Medium,
    );
    p.in_dirs(
        &format!("{s}/PrivateFrameworks"),
        "{i}.framework/Versions/A/Resources",
        140,
        30,
        &["{}.plist", "{}.nib", "{}.loctable", "{}.png", "{}.strings"],
        Tiny,
    );
    p.in_dirs(
        &format!("{s}/PrivateFrameworks"),
        "{i}.framework/Versions/A",
        140,
        1,
        &["{}"],
        Medium,
    );
    p.in_dirs(
        &format!("{s}/Frameworks"),
        "{i}.framework/Versions/A/Resources",
        150,
        45,
        &[
            "{}.plist",
            "{}.nib",
            "{}.loctable",
            "{}.png",
            "{}.strings",
            "{}.lproj/{}.strings",
        ],
        Small,
    );
    p.in_dirs(
        &format!("{s}/CoreServices"),
        "{i}.app/Contents/Resources",
        60,
        70,
        &[
            "{}.plist",
            "{}.nib",
            "{}.png",
            "{}.icns",
            "{}.lproj/{}.strings",
        ],
        Small,
    );
    p.in_dirs(
        &format!("{s}/CoreServices/CoreTypes.bundle/Contents/Resources"),
        "{i}.lproj",
        40,
        4,
        &["{}.strings"],
        Tiny,
    );
    p.files(
        &format!("{s}/Extensions"),
        300,
        &[
            "{}.kext/Contents/MacOS/{}",
            "{}.kext/Contents/Info.plist",
            "{}.kext/Contents/Resources/{}",
        ],
        Small,
    );
    p.files(
        &format!("{s}/ExtensionKit/Extensions"),
        120,
        &[
            "{}.appex/Contents/MacOS/{}",
            "{}.appex/Contents/Resources/{}",
            "{}.appex/Contents/Info.plist",
        ],
        Small,
    );
    p.files(
        &format!("{s}/LoginPlugins"),
        30,
        &["{}.loginPlugin/Contents/MacOS/{}"],
        Small,
    );
    p.files(
        &format!("{s}/UserEventPlugins"),
        90,
        &[
            "{}.appex/Contents/MacOS/{}",
            "{}.appex/Contents/Resources/{}",
        ],
        Small,
    );
    p.files(
        &format!("{s}/Accessibility"),
        60,
        &["{}.bundle/Contents/MacOS/{}", "{}.plist"],
        Small,
    );
    p.in_dirs(
        &format!("{s}/Speech"),
        "Recognizers/{}.speechrecognizer/Contents/Resources",
        12,
        40,
        &["{}.json", "{}.plist", "{}.lproj/{}.strings", "{}.gram"],
        Small,
    );
    p.in_dirs(
        &format!("{s}/Speech"),
        "Voices/{}.SpeechVoiceBundle/Contents/Resources",
        24,
        12,
        &["{}.pcm", "{}.json", "TimeAnnouncement.plist"],
        Medium,
    );
    p.in_dirs(
        &format!("{s}/OnDemandResources"),
        "{i}/AssetData",
        40,
        30,
        &["{}.car", "{}.png", "Assets.xml"],
        Small,
    );
    p.in_dirs(
        &format!("{s}/InstallerBundles"),
        "{i}.bundle/Contents/Resources",
        30,
        50,
        &["{}.plist", "{}.strings", "{}.png", "{}.supp"],
        Small,
    );
    p.in_dirs(
        &format!("{s}/PreferencePanes"),
        "{i}.prefPane/Contents/Resources",
        90,
        18,
        &["{}.nib", "{}.lproj/{}.strings", "{}.tiff", "{}.icns"],
        Small,
    );
    p.in_dirs(
        &format!("{s}/PreferencePanes"),
        "{i}.prefPane/Contents/MacOS",
        90,
        1,
        &["{}"],
        Small,
    );
    p.in_dirs(
        &format!("{s}/Screen Savers"),
        "{i}.saver/Contents/Resources",
        50,
        6,
        &["{}.plist", "{}.tiff", "{}.lproj/{}.strings"],
        Small,
    );
    p.files(
        &format!("{s}/Screen Savers"),
        50,
        &[
            "{}.saver/Contents/MacOS/{}",
            "{}.slideSaver/Contents/MacOS/{}",
        ],
        Medium,
    );
    p.in_dirs(
        &format!("{s}/Spotlight"),
        "{i}.mdimporter/Contents/Resources",
        40,
        8,
        &["schema.xml", "{}.plist", "{}.png"],
        Tiny,
    );
    p.in_dirs(
        &format!("{s}/Spotlight"),
        "{i}.mdimporter/Contents/MacOS",
        40,
        1,
        &["{}"],
        Small,
    );
    p.in_dirs(
        &format!("{s}/QuickLook"),
        "{i}.qlgenerator/Contents/Resources",
        30,
        9,
        &["{}.plist", "{}.png", "{}.nib"],
        Small,
    );
    p.in_dirs(
        &format!("{s}/QuickLook"),
        "{i}.qlgenerator/Contents/MacOS",
        30,
        1,
        &["{}"],
        Small,
    );
    p.files(
        &format!("{s}/ColorPickers"),
        12,
        &["{}.colorPicker/Contents/MacOS/{}"],
        Small,
    );
    p.files(
        &format!("{s}/DictionaryServices"),
        20,
        &["{}.dictionary/Contents/Resources/Body.data", "{}.plist"],
        Medium,
    );
    p.files(
        &format!("{s}/Tuples"),
        30,
        &["{}.plist", "{}.strings"],
        Tiny,
    );
    p.files(
        &format!("{s}/OpenDirectory"),
        20,
        &["{}.plist", "{}.conf"],
        Tiny,
    );
    p.in_dirs(
        &format!("{s}/Filesystems"),
        "{i}.fs/Contents/Resources",
        10,
        12,
        &["{}.plist", "{}.strings"],
        Tiny,
    );
    p.in_dirs(
        &format!("{s}/Audio"),
        "Plug-Ins/{}.component/Contents/Resources",
        20,
        5,
        &["{}.plist", "{}.png"],
        Small,
    );
    p.files(
        &format!("{s}/Audio"),
        30,
        &[
            "Plug-Ins/{}.component/Contents/MacOS/{}",
            "Plug-Ins/HAL/{}.plugin/Contents/MacOS/{}",
        ],
        Small,
    );
    p.files(
        &format!("{s}/AppleApplicationSupport"),
        60,
        &["{}.plist", "{}.bundle/Contents/Resources/{}", "{}.db"],
        Small,
    );
    p.in_dirs(
        &format!("{s}/Messages"),
        "{i}.appex/Contents/Resources",
        20,
        30,
        &["{}.plist", "{}.nib", "{}.lproj/{}.strings"],
        Small,
    );
    p.files(
        &format!("{s}/TelemetryTemplates"),
        300,
        &["{}.template", "{}.plist"],
        Tiny,
    );
    p.in_dirs(
        &format!("{s}/SystemProfiler"),
        "SP{i}Reporter.spreporter/Contents/MacOS",
        30,
        1,
        &["{}"],
        Small,
    );
    p.files(
        &format!("{s}/Scripts"),
        20,
        &["{}.scpt", "{}.scriptSuite", "{}.sh"],
        Tiny,
    );
    p.files(
        &format!("{s}/BaseSetup"),
        10,
        &["{}.plist", "{}.json"],
        Tiny,
    );

    // Command Line Tools
    let t = "Library/Developer/CommandLineTools".to_owned();
    let tsdk = format!("{t}/SDKs/MacOSX.sdk");
    p.files(
        &format!("{tsdk}/usr/include"),
        2300,
        &["{}.h", "_{}.h", "{}_{}.h", "lib{}.h", "t_{}.h"],
        Tiny,
    );
    p.files(
        &format!("{tsdk}/usr/include/sys"),
        430,
        &["{}.h", "_{}.h"],
        Tiny,
    );
    p.files(
        &format!("{tsdk}/usr/lib"),
        1600,
        &["lib{}.tbd", "lib{}._{}.tbd", "lib{}.dylib"],
        Small,
    );
    p.files(
        &format!("{tsdk}/usr/share"),
        900,
        &[
            "man/man{}/{}.1",
            "man/man3/{}.3",
            "zoneinfo/{}",
            "locale/{}",
            "doc/{}/README",
        ],
        Tiny,
    );
    for fw in SDK_FRAMEWORKS.iter().step_by(3) {
        p.framework(
            &format!("{tsdk}/System/Library/Frameworks/{fw}.framework"),
            fw,
            Medium,
        );
    }
    p.files(
        &format!("{t}/usr/lib"),
        1200,
        &[
            "lib{}.dylib",
            "lib{}.a",
            "lib{}._{}.dylib",
            "{}.swiftmodule",
            "lib{}.tbd",
        ],
        Small,
    );
    p.files(
        &format!("{t}/usr/bin"),
        420,
        &["{}", "{}-{}", "swift-{}", "llvm-{}", "lldb", "clang-{}"],
        Bulk,
    );
    p.in_dirs(
        &format!("{t}/usr/lib/swift"),
        "{i}",
        30,
        60,
        &[
            "{}.swiftmodule",
            "{}.swiftinterface",
            "{}.swiftdoc",
            "{}.json",
        ],
        Small,
    );
    p.in_dirs(
        &format!("{t}/usr/share"),
        "{i}",
        40,
        80,
        &["man/man{}/{}.1", "{}.1", "{}/{}", "{}.plist"],
        Tiny,
    );
    p.in_dirs(
        &format!("{t}/Library/Frameworks"),
        "{i}.framework/Versions/A",
        20,
        4,
        &["{}", "Resources/{}", "Headers/{}.h"],
        Small,
    );
    p.files(
        &format!("{t}/usr/include/c++/v1"),
        900,
        &["{}", "__format/{}", "__ranges/{}", "__utility/{}"],
        Tiny,
    );

    // /Library
    p.in_dirs(
        "Library/Caches",
        "{i}",
        30,
        140,
        &["{}.db", "{}.sqlite", "{}.cache", "{}/{}", "{}.plist"],
        Small,
    );
    p.in_dirs(
        "Library/Application Support",
        "{i}",
        30,
        60,
        &["{}.json", "{}.plist", "{}/{}", "{}.db"],
        Small,
    );
    p.files(
        "Library/Apple/System/Library/Fonts",
        40,
        &["{}.ttc", "{}.otf"],
        Medium,
    );
    p.files(
        "Library/Logs/DiagnosticReports",
        700,
        &[
            "{W}-{stamp}.ips",
            "{W}-{stamp}.diag",
            "Retired/{W}-{stamp}.ips",
            "ProxiedDevice-Bridge/{W}-{stamp}.ips",
        ],
        Tiny,
    );
    p.files(
        "Library/Logs",
        30,
        &["{}.log", "DiagnosticMessages_{}.tracev3"],
        Small,
    );
    p.files(
        "Library/Updates",
        14,
        &["{}.pkg", "{}-{}.pkg", "{}.ipsw", "{}.dmg"],
        Big,
    );
    p.files(
        "Library/Preferences",
        120,
        &["com.apple.{}.plist", "{}.plist"],
        Tiny,
    );
    p.files(
        "Library/Keychains",
        4,
        &["System.keychain", "{}.keychain-db"],
        Small,
    );
    p.files(
        "Library/PrivilegedHelperTools",
        40,
        &["com.{}.helper", "com.{}.{}", "{}.helper"],
        Small,
    );
    p.files(
        "Library/LaunchAgents",
        90,
        &["com.{}.{}.plist", "{}.plist"],
        Tiny,
    );
    p.files(
        "Library/LaunchDaemons",
        110,
        &["com.{}.{}.plist", "{}.plist"],
        Tiny,
    );
    p.in_dirs(
        "Library/Frameworks",
        "{i}.framework/Versions/A/Resources",
        20,
        20,
        &["{}.plist", "{}.nib", "{}.png"],
        Small,
    );
    p.in_dirs(
        "Library/Frameworks",
        "{i}.framework/Versions/A",
        20,
        1,
        &["{}"],
        Medium,
    );
    p.in_dirs(
        "Library/Input Methods",
        "{i}.app/Contents/MacOS",
        20,
        1,
        &["{}"],
        Small,
    );
    p.in_dirs(
        "Library/Input Methods",
        "{i}.app/Contents/Resources",
        20,
        6,
        &["{}.plist", "{}.lproj/{}.strings", "{}.tiff"],
        Small,
    );
    p.in_dirs(
        "Library/ScriptingAdditions",
        "{i}.osax/Contents/MacOS",
        5,
        1,
        &["{}"],
        Small,
    );
    p.in_dirs(
        "Library/ScriptingAdditions",
        "{i}.osax/Contents/Resources",
        5,
        4,
        &["{}.scriptSuite", "{}.scriptTerminology"],
        Tiny,
    );
    p.in_dirs(
        "Library/QuickLook",
        "{i}.qlgenerator/Contents/Resources",
        12,
        12,
        &["{}.plist", "{}.png", "{}.nib"],
        Small,
    );
    p.in_dirs(
        "Library/Spotlight",
        "{i}.mdimporter/Contents/Resources",
        8,
        8,
        &["schema.xml", "{}.plist"],
        Tiny,
    );
    p.files(
        "Library/Screen Savers",
        10,
        &["{}.saver/Contents/Resources/{}"],
        Medium,
    );
    p.in_dirs(
        "Library/Python",
        "{i}/site-packages",
        6,
        500,
        &[
            "{}/__init__.py",
            "{}/{}.py",
            "{}.so",
            "{}.dist-info/METADATA",
        ],
        Tiny,
    );
    p.in_dirs(
        "Library/Developer/CoreSimulator/Profiles/Runtimes",
        "iOS {}.simruntime/Contents/Resources/RuntimeRoot/System/Library/Frameworks",
        8,
        8,
        &["{}.framework/{}", "{}.framework/Info.plist"],
        Small,
    );
    p.in_dirs(
        "Library/Developer/CoreSimulator/Volumes",
        "iOSSimulator/{}/Library/Caches/com.apple.dyld",
        2,
        6,
        &["dyld_shared_cache_arm64", "dyld_shared_cache_arm64.{}"],
        Big,
    );
    p.files(
        "Library/Caches/com.apple.helpd",
        20,
        &["{}.psp", "{}.helpd"],
        Medium,
    );
    p.in_dirs(
        "Library/Mobile Documents",
        "{i}",
        30,
        90,
        &["{}.pages", "{}.numbers", "{}.pdf", "{}.jpg", "{}/{}"],
        Small,
    );
    p.files("Library/Fonts", 70, &["{}.ttf", "{}.otf", "{}.ttc"], Medium);

    // Homebrew
    let o = "opt/homebrew".to_owned();
    for name in BREW {
        let ver = format!(
            "{}.{}.{}",
            p.rng.between(0, 30),
            p.rng.between(0, 20),
            p.rng.between(0, 9)
        );
        let base = format!("{o}/Cellar/{name}/{ver}");
        let n = p.rng.between(2, 200) as u32;
        p.files(
            &format!("{base}/lib"),
            n,
            &[
                "lib{}.dylib",
                "lib{}.a",
                "{}.dylib",
                "pkgconfig/{}.pc",
                "{}.so",
                "{}.jar",
            ],
            Small,
        );
        let n = p.rng.between(1, 20) as u32;
        p.files(&format!("{base}/bin"), n, &["{}", "{}-{}"], Bulk);
        let n = p.rng.between(0, 100) as u32;
        p.files(
            &format!("{base}/include"),
            n,
            &["{}.h", "{}/{}.h", "{}.hpp"],
            Tiny,
        );
        let n = p.rng.between(0, 300) as u32;
        p.files(
            &format!("{base}/share"),
            n,
            &[
                "doc/{}/{}",
                "man/man1/{}.1",
                "man/man3/{}.3",
                "{}/{}",
                "locale/{}/LC_MESSAGES/{}.mo",
            ],
            Tiny,
        );
        let n = p.rng.between(0, 8) as u32;
        p.files(
            &format!("{base}/etc"),
            n,
            &["{}.cnf", "{}.conf", "{}.cfg"],
            Tiny,
        );
        let n = p.rng.between(0, 100) as u32;
        p.files(
            &format!("{base}/libexec"),
            n,
            &["{}/{}", "{}", "lib/{}/{}"],
            Small,
        );
    }
    p.in_dirs(
        &format!("{o}/Caskroom"),
        "{W}",
        40,
        6,
        &["{}.rb", "{}/{}", "metadata/{}.rb"],
        Small,
    );
    p.in_dirs(
        "usr/local",
        "{i}",
        20,
        40,
        &["{}", "lib/{}", "share/{}/{}", "include/{}.h"],
        Small,
    );

    // /private/var
    let v = "private/var".to_owned();
    p.in_dirs(
        &format!("{v}/folders"),
        "{b:02x}/{b:02x}/{b:02x}/{x:x}",
        40,
        80,
        &["C/{}", "T/{}", "T/com.{}.{}.{}", "0/{}"],
        Small,
    );
    p.files(
        &format!("{v}/log"),
        60,
        &[
            "{}.log",
            "{}.tracev3",
            "DiagnosticMessages/{}-{}.tracev3",
            "core.{}",
        ],
        Bulk,
    );
    p.files(
        &format!("{v}/tmp"),
        140,
        &[
            "{}.tmp",
            "temp{}.tmp",
            "{}.download",
            "{}.part",
            "{}.log",
            "{}.out",
        ],
        Small,
    );
    p.files(
        &format!("{v}/db"),
        120,
        &[
            "{}.db",
            "{}.sqlite",
            "{}.plist",
            "{}/{}.db",
            "uuidtext/{}/{}",
            "diagnostics/Persist/{}",
        ],
        Small,
    );
    p.files(
        &format!("{v}/vm"),
        4,
        &["sleepimage", "swapfile{}", "swapfile{d}"],
        Big,
    );
    p.files(
        &format!("{v}/root"),
        10,
        &[
            ".zsh_history",
            ".bash_history",
            ".ssh/known_hosts",
            "Library/Caches/{}",
            ".cache/{}",
        ],
        Small,
    );
    p.in_dirs(
        &format!("{v}/protected"),
        "{i}",
        20,
        20,
        &["{}.db", "{}.plist", "{}.xml"],
        Small,
    );
    p.files(
        &format!("{v}/run"),
        40,
        &["{}.pid", "{}.lock", "{}.plist"],
        Tiny,
    );
    p.files(&format!("{v}/mail"), 20, &["{}.eml", "{}.idx"], Small);
    p.in_dirs(
        &format!("{v}/cache"),
        "{i}",
        20,
        90,
        &["{}", "{}/{}", "{}.bin"],
        Small,
    );
    p.files(
        &format!("{v}/db/ConfigurationProfiles/Store"),
        20,
        &["{}.plist", "PayloadV2_{}.plist"],
        Tiny,
    );
    p.files(
        &format!("{v}/MobileSoftwareUpdate"),
        8,
        &["{}.ipsw", "{}.dmg", "{}.pkg"],
        Big,
    );

    // the folders macOS keeps to itself
    p.in_dirs(
        ".DocumentRevisions-V100",
        "{b:02x}",
        40,
        30,
        &["{X}", "{}.plist", "{}.db"],
        Small,
    );
    p.in_dirs(
        ".DocumentRevisions-V100/PerUID/501",
        "{b:02x}",
        20,
        30,
        &["{X}", "{}.csdata"],
        Small,
    );
    p.in_dirs(
        ".DocumentRevisions-V100/.cs",
        "ChunkStorage",
        20,
        40,
        &["{X}"],
        Small,
    );
    p.files(
        ".DocumentRevisions-V100/.cs",
        40,
        &["ChunkList/{}", "db.sqlite", "{}.db"],
        Small,
    );
    p.files(
        ".fseventsd",
        14,
        &[
            "{}.fseventsd",
            "fsevents.log",
            "no_log",
            "snapshot",
            "{x:016x}",
        ],
        Small,
    );
    p.in_dirs(
        ".Spotlight-V100",
        "Store-{h:08x}",
        12,
        60,
        &["{}.db", "{}.index", "{}.plist", "dbStrIdx.map"],
        Small,
    );
    p.in_dirs(
        ".Spotlight-V100/Store-V2",
        "{b:02x}",
        20,
        90,
        &["{}.db", "{}.index", "{}.plist"],
        Small,
    );
    p.files(
        ".Trashes",
        26,
        &[
            "{}.dmg",
            "{}.zip",
            "{}.mp4",
            "{}.iso",
            "{}.pkg",
            "{}-backup.zip",
            "{}.sparseimage",
        ],
        Big,
    );
    p.files(".PKInstallSandboxManager", 8, &["{}", "{}.plist"], Small);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(disk: &Disk) -> (u64, u64, u64) {
        let (mut files, mut dirs, mut bytes) = (0, 0, 0);
        for d in &disk.dirs {
            for e in &d.entries {
                if e.dir.is_some() {
                    dirs += 1;
                } else {
                    files += 1;
                    bytes += e.size;
                }
            }
        }
        (files, dirs, bytes)
    }

    #[test]
    fn the_same_disk_every_time() {
        let a = Disk::build(0.02);
        let b = Disk::build(0.02);
        assert_eq!(count(&a), count(&b));
        let paths: Vec<_> = a.dirs.iter().map(|d| d.path.clone()).collect();
        assert!(b.dirs.iter().all(|d| paths.contains(&d.path)));
    }

    #[test]
    fn nothing_in_it_twice_or_out_of_place() {
        let disk = Disk::build(0.05);
        for d in &disk.dirs {
            let mut seen = FxHashSet::default();
            assert!(d.path.starts_with(ROOT), "{}", d.path.display());
            for e in &d.entries {
                assert!(
                    !e.name.is_empty() && !e.name.contains('/'),
                    "{:?} in {}",
                    e.name,
                    d.path.display()
                );
                assert!(
                    seen.insert(name_hash(&e.name)),
                    "{:?} twice in {}",
                    e.name,
                    d.path.display()
                );
                match e.dir {
                    Some(sub) => {
                        assert_eq!(disk.dirs[sub as usize].path, d.path.join(&e.name));
                        assert_eq!(e.size, 0);
                    }
                    None => assert!(e.size > 0 && e.size <= BIGGEST, "{}: {}", e.name, e.size),
                }
            }
        }
    }

    #[test]
    fn a_whole_disk_of_it() {
        let started = Instant::now();
        let disk = Disk::build(1.0);
        let (files, dirs, bytes) = count(&disk);
        println!(
            "{} files, {} folders, {:.1} GiB, made in {:.0?}",
            files,
            dirs,
            bytes as f64 / GIB as f64,
            started.elapsed()
        );
        assert_eq!(dirs, disk.folders());
        assert!((340_000..420_000).contains(&files), "{files} files");
        assert!((60_000..90_000).contains(&dirs), "{dirs} folders");
        assert!(
            bytes / GIB > 250 && bytes / GIB < 395,
            "{} GiB",
            bytes / GIB
        );
        // the disk holds it all, with room to spare
        let v = volume();
        assert!(bytes < v.total - v.free);
    }

    #[test]
    fn walked_like_a_tree_with_something_in_every_folder_name() {
        let (tx, rx) = std::sync::mpsc::channel();
        let disk = Disk::build(0.02);
        let cancel = AtomicBool::new(false);
        let root = PathBuf::from(ROOT);
        disk.walk(7, &cancel, &tx, None);
        let mut folders = 0;
        while let Ok(msg) = rx.try_recv() {
            match msg {
                Msg::Dir { dir, entries, .. } => {
                    assert!(dir.starts_with(&root), "{}", dir.display());
                    folders += 1;
                    assert!(entries.iter().all(|e| !e.name.contains('/')));
                }
                Msg::Done {
                    files,
                    dirs,
                    scan_id,
                    errors,
                    ..
                } => {
                    assert_eq!((scan_id, errors), (7, 0));
                    assert_eq!((files, dirs), {
                        let (f, d, _) = count(&disk);
                        (f, d)
                    });
                }
                _ => {}
            }
        }
        assert_eq!(folders, disk.dirs.len());
    }
}
