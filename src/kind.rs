//! File-type classification. Every name gets a [`Kind`] from its extension,
//! which drives the colors of the map and the legend. Classification runs for
//! millions of names per refresh, so the lookup is a single hash of a
//! stack-buffered lowercase key — no allocation.

use std::sync::OnceLock;

use rustc_hash::FxHashMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Kind {
    Video,
    Image,
    Audio,
    Archive,
    Document,
    Code,
    Data,
    App,
    Font,
    #[default]
    Other,
}

pub const ALL: [Kind; 10] = [
    Kind::Video,
    Kind::Image,
    Kind::Audio,
    Kind::Archive,
    Kind::Document,
    Kind::Code,
    Kind::Data,
    Kind::App,
    Kind::Font,
    Kind::Other,
];

pub const COUNT: usize = ALL.len();

impl Kind {
    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn label(self) -> &'static str {
        match self {
            Kind::Video => "Video",
            Kind::Image => "Images",
            Kind::Audio => "Audio",
            Kind::Archive => "Archives & disk images",
            Kind::Document => "Documents",
            Kind::Code => "Code & text",
            Kind::Data => "Data & databases",
            Kind::App => "Apps & binaries",
            Kind::Font => "Fonts",
            Kind::Other => "Other",
        }
    }

    /// A few representative extensions, for tooltips and docs.
    pub const fn examples(self) -> &'static str {
        match self {
            Kind::Video => "mp4 mov mkv avi webm",
            Kind::Image => "jpg png gif heic raw psd",
            Kind::Audio => "mp3 flac wav aac m4a",
            Kind::Archive => "zip tar gz 7z rar dmg iso pkg",
            Kind::Document => "pdf docx xlsx pptx pages epub",
            Kind::Code => "js ts rs py go html css json md",
            Kind::Data => "sqlite db csv parquet plist",
            Kind::App => "app exe dylib bin wasm",
            Kind::Font => "ttf otf woff woff2",
            Kind::Other => "everything else",
        }
    }
}

/// macOS packages are folders that behave like files (`Safari.app`,
/// `Budget.numbers`). They are colored like the kind of file they are.
const APP_PACKAGES: &[&str] = &[
    "app",
    "appex",
    "bundle",
    "framework",
    "kext",
    "plugin",
    "prefpane",
    "workflow",
    "service",
    "osax",
    "saver",
    "mdimporter",
    "qlgenerator",
    "dictionary",
    "xctest",
    "dsym",
    "action",
    "loginitem",
    "driver",
    "xcodeproj",
    "xcworkspace",
    "playground",
    "unity3d",
    "asset",
];
const DOC_PACKAGES: &[&str] = &[
    "photoslibrary",
    "musiclibrary",
    "imovielibrary",
    "tlmlibrary",
    "logicx",
    "garageband",
    "keynote",
    "pages",
    "numbers",
    "curated",
    "mellel",
    "notebook",
];

/// The extension of a file name, without the dot: `Movie.MP4` → `MP4`.
/// Dotfiles (`.bashrc`) and names with odd extensions are not extensions.
pub fn extension(name: &str) -> Option<&str> {
    let (stem, ext) = name.rsplit_once('.')?;
    if stem.is_empty() || ext.is_empty() || ext.len() > 16 {
        return None;
    }
    if !ext
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return None;
    }
    Some(ext)
}

fn table() -> &'static FxHashMap<&'static str, Kind> {
    static TABLE: OnceLock<FxHashMap<&'static str, Kind>> = OnceLock::new();
    TABLE.get_or_init(|| {
        #[rustfmt::skip]
        let groups: [(Kind, &[&str]); 9] = [
            (Kind::Video, &["mp4", "m4v", "mov", "mkv", "avi", "wmv", "flv", "webm", "mpg", "mpeg", "mpe", "m2ts", "ts", "mts", "3gp", "3g2", "ogv", "rm", "rmvb", "vob", "mxf", "dv", "hevc", "h264", "h265", "braw", "r3d", "f4v", "asf", "m1v", "m2v", "vro"]),
            (Kind::Image, &["jpg", "jpeg", "png", "gif", "bmp", "tif", "tiff", "webp", "heic", "heif", "svg", "ico", "icns", "psd", "psb", "raw", "cr2", "cr3", "crw", "nef", "arw", "dng", "orf", "rw2", "raf", "xcf", "ai", "eps", "tga", "avif", "jxl", "jfif", "indd", "sketch", "hdr", "dds", "thm", "exr"]),
            (Kind::Audio, &["mp3", "m4a", "aac", "wav", "flac", "ogg", "oga", "opus", "wma", "aiff", "aif", "aifc", "alac", "ape", "mid", "midi", "mka", "ac3", "caf", "dsf", "wv"]),
            (Kind::Archive, &["zip", "tar", "gz", "tgz", "bz2", "tbz", "tbz2", "xz", "txz", "7z", "rar", "zst", "lz", "lzma", "lz4", "iso", "dmg", "img", "pkg", "jar", "war", "ear", "whl", "egg", "gem", "apk", "ipa", "xpi", "crx", "cab", "sit", "sitx", "arj", "lha", "z", "cpio", "ar", "deb", "rpm", "msi", "msp", "sqf", "vhd", "vmdk", "qcow", "qcow2", "vdi", "hdd", "pvm", "sparseimage", "toast", "wim", "pak", "vpk", "gma", "simdisk"]),
            (Kind::Document, &["pdf", "doc", "docx", "dot", "dotx", "docm", "xls", "xlsx", "xlsm", "xlsb", "xlt", "ppt", "pptx", "pptm", "pps", "ppsx", "pot", "odp", "odt", "ods", "odg", "rtf", "pages", "numbers", "key", "epub", "mobi", "azw", "azw3", "djvu", "tex", "chm", "xmind", "one", "onepkg", "pub", "vsd", "vsdx", "gdoc", "gsheet", "gslides", "fb2", "lit", "mdown"]),
            (Kind::Code, &["txt", "log", "md", "markdown", "mdown", "rst", "adoc", "org", "rs", "c", "h", "cpp", "cc", "cxx", "hpp", "hh", "hxx", "ino", "cs", "go", "py", "pyi", "pyx", "rb", "pl", "pm", "php", "js", "jsx", "mjs", "cjs", "ts", "tsx", "mts", "cts", "java", "kt", "kts", "swift", "m", "mm", "scala", "hs", "lhs", "elm", "ex", "exs", "erl", "lua", "dart", "sh", "bash", "zsh", "fish", "ksh", "ps1", "psm1", "bat", "cmd", "html", "htm", "xhtml", "xml", "xsl", "xsd", "css", "scss", "sass", "less", "styl", "vue", "svelte", "astro", "sql", "json", "jsonl", "json5", "jsonc", "yaml", "yml", "toml", "ini", "cfg", "conf", "config", "properties", "env", "gradle", "cmake", "mk", "ninja", "pro", "lock", "swiftmodule", "swiftinterface", "tbd", "modulemap", "pbxproj", "xcscheme", "entitlements", "ipynb", "erb", "twig", "hbs", "jinja", "pug", "patch", "diff", "po", "pot", "srt", "ass", "vtt"]),
            (Kind::Data, &["sqlite", "sqlite3", "db", "db3", "dbf", "dat", "data", "mdb", "accdb", "accde", "parquet", "feather", "arrow", "orc", "avro", "csv", "tsv", "psv", "pcap", "pcapng", "cap", "npy", "npz", "hdf", "h5", "hdf5", "pkl", "pickle", "pt", "pth", "onnx", "sav", "dmp", "dump", "plist", "realm", "wal", "shm", "idx", "pack", "fdb", "idb", "gdb", "kdbx", "tc", "mn", "weights", "model", "safetensors", "nib", "strings", "stringsdict", "car", "loctable", "csstore", "xcuserstate", "emlx", "keychain-db", "binarycookies"]),
            (Kind::App, &["app", "exe", "dll", "so", "dylib", "bin", "ko", "out", "wasm", "class", "o", "obj", "lib", "a", "pyc", "pyd", "node", "com", "run", "appimage", "dex", "xbap", "cpl", "drv", "sys", "msc"]),
            (Kind::Font, &["ttf", "otf", "ttc", "otc", "woff", "woff2", "eot", "fon", "bdf", "pfb", "pfm", "afm"]),
        ];
        let mut t = FxHashMap::with_capacity_and_hasher(512, Default::default());
        for (kind, exts) in groups {
            for e in exts {
                t.insert(*e, kind);
            }
        }
        t
    })
}

fn lookup(ext: &str) -> Option<Kind> {
    let bytes = ext.as_bytes();
    if bytes.len() > 16 {
        return None;
    }
    let mut buf = [0u8; 16];
    buf[..bytes.len()].copy_from_slice(bytes);
    buf[..bytes.len()].make_ascii_lowercase();
    let key = std::str::from_utf8(&buf[..bytes.len()]).ok()?;
    table().get(key).copied()
}

/// Kind of a plain file.
pub fn kind_of(name: &str) -> Kind {
    extension(name).and_then(lookup).unwrap_or(Kind::Other)
}

/// Kind of a folder: macOS packages are colored as apps (or documents),
/// ordinary folders have no kind.
pub fn package_kind(name: &str) -> Option<Kind> {
    let ext = extension(name)?;
    if APP_PACKAGES.iter().any(|p| p.eq_ignore_ascii_case(ext)) {
        Some(Kind::App)
    } else if DOC_PACKAGES.iter().any(|p| p.eq_ignore_ascii_case(ext)) {
        Some(Kind::Document)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_extraction() {
        assert_eq!(extension("Movie.MP4"), Some("MP4"));
        assert_eq!(extension("archive.tar.gz"), Some("gz"));
        assert_eq!(extension(".bashrc"), None);
        assert_eq!(extension("trailing."), None);
        assert_eq!(extension("noext"), None);
        assert_eq!(extension("weird.a b"), None);
        assert_eq!(
            extension("Photos Library.photoslibrary"),
            Some("photoslibrary")
        );
        assert_eq!(extension("x.toolongextensionname"), None);
    }

    #[test]
    fn classification() {
        assert_eq!(kind_of("Movie.MP4"), Kind::Video);
        assert_eq!(kind_of("IMG_0001.heic"), Kind::Image);
        assert_eq!(kind_of("song.flac"), Kind::Audio);
        assert_eq!(kind_of("Xcode.dmg"), Kind::Archive);
        assert_eq!(kind_of("report.pdf"), Kind::Document);
        assert_eq!(kind_of("main.rs"), Kind::Code);
        assert_eq!(kind_of("notes.txt"), Kind::Code);
        assert_eq!(kind_of("db.sqlite3"), Kind::Data);
        assert_eq!(kind_of("libfoo.dylib"), Kind::App);
        assert_eq!(kind_of("Inter-Regular.ttf"), Kind::Font);
        assert_eq!(kind_of("Makefile"), Kind::Other);
        assert_eq!(kind_of(".DS_Store"), Kind::Other);
    }

    #[test]
    fn packages_are_apps_only_for_folders() {
        assert_eq!(package_kind("Safari.app"), Some(Kind::App));
        assert_eq!(
            package_kind("Photos Library.photoslibrary"),
            Some(Kind::Document)
        );
        assert_eq!(package_kind("Documents"), None);
        assert_eq!(kind_of("book.epub"), Kind::Document);
        assert_eq!(kind_of("Safari.app"), Kind::App);
    }
}
