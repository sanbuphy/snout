---
description: The ten kinds of file on snout's map, how a kind is decided from a name alone, and every extension on each list.
---

# File types

The map colours every file by its **kind** — there are ten. The legend under
the map lists the kinds among everything scanned, largest total first;
hovering one shows its
share of all files and a few examples. Click one to highlight its files
wherever they are on the map: [File types](../guide/file-types) shows that in
motion.

This page says how a kind is decided, and lists every extension on the lists.

## How a kind is decided

From the name alone. snout never opens a file to find out what it is.

1. The extension is what follows the last dot. A name that begins with a dot
   — `.bashrc`, `.DS_Store` — has none, and neither has a name that ends in
   one.
2. It is at most 16 characters, of letters, digits, `-` and `_`. Anything
   else, and the name counts as having no extension.
3. Case does not count: `Movie.MP4` and `movie.mp4` are the same.
4. Only the last part counts: `Photos.heic.zip` is an archive, not a picture.
5. An extension on none of the lists below is **Other** — the same as a file
   with no extension at all, such as `Makefile`.

A **folder** has a kind too. A folder that is a *package* — one macOS shows
as a single file, such as `Safari.app` or `Budget.numbers` — is the kind of
file it stands for. Every other folder is **Other**. The files inside a
folder are what they are, whatever the folder is.

## The ten kinds

The legend does not keep this order: it sorts the kinds by size, largest total first.

| Kind | As the legend names it | Extensions | Packages |
|---|---|---|---|
| Video | Video | 30 | — |
| Image | Images | 38 | — |
| Audio | Audio | 21 | — |
| Archive | Archives & disk images | 56 | — |
| Document | Documents | 42 | 12 |
| Code | Code & text | 113 | — |
| Data | Data & databases | 59 | — |
| App | Apps & binaries | 26 | 24 |
| Font | Fonts | 12 | — |
| Other | Other | everything else | every folder that is not a package |

Four extensions are on two lists in the source, and the list that comes
later is the one that counts: `ts` and `mts` are TypeScript here, not video
streams, and `mdown` and `pot` are code, not a document or a PowerPoint
template. They are listed once below, where they count.

## Every extension

### Video

`mp4` `m4v` `mov` `mkv` `avi` `wmv` `flv` `webm` `mpg` `mpeg` `mpe` `m2ts`
`3gp` `3g2` `ogv` `rm` `rmvb` `vob` `mxf` `dv` `hevc` `h264` `h265` `braw`
`r3d` `f4v` `asf` `m1v` `m2v` `vro`

### Images

`jpg` `jpeg` `png` `gif` `bmp` `tif` `tiff` `webp` `heic` `heif` `svg` `ico`
`icns` `psd` `psb` `raw` `cr2` `cr3` `crw` `nef` `arw` `dng` `orf` `rw2`
`raf` `xcf` `ai` `eps` `tga` `avif` `jxl` `jfif` `indd` `sketch` `hdr` `dds`
`thm` `exr`

### Audio

`mp3` `m4a` `aac` `wav` `flac` `ogg` `oga` `opus` `wma` `aiff` `aif` `aifc`
`alac` `ape` `mid` `midi` `mka` `ac3` `caf` `dsf` `wv`

### Archives & disk images

`zip` `tar` `gz` `tgz` `bz2` `tbz` `tbz2` `xz` `txz` `7z` `rar` `zst` `lz`
`lzma` `lz4` `iso` `dmg` `img` `pkg` `jar` `war` `ear` `whl` `egg` `gem`
`apk` `ipa` `xpi` `crx` `cab` `sit` `sitx` `arj` `lha` `z` `cpio` `ar` `deb`
`rpm` `msi` `msp` `sqf` `vhd` `vmdk` `qcow` `qcow2` `vdi` `hdd` `pvm`
`sparseimage` `toast` `wim` `pak` `vpk` `gma` `simdisk`

### Documents

`pdf` `doc` `docx` `dot` `dotx` `docm` `xls` `xlsx` `xlsm` `xlsb` `xlt`
`ppt` `pptx` `pptm` `pps` `ppsx` `odp` `odt` `ods` `odg` `rtf` `pages`
`numbers` `key` `epub` `mobi` `azw` `azw3` `djvu` `tex` `chm` `xmind` `one`
`onepkg` `pub` `vsd` `vsdx` `gdoc` `gsheet` `gslides` `fb2` `lit`

Packages: `photoslibrary` `musiclibrary` `imovielibrary` `tlmlibrary` `logicx`
`garageband` `keynote` `pages` `numbers` `curated` `mellel` `notebook`

### Code & text

`txt` `log` `md` `markdown` `mdown` `rst` `adoc` `org` `rs` `c` `h` `cpp`
`cc` `cxx` `hpp` `hh` `hxx` `ino` `cs` `go` `py` `pyi` `pyx` `rb` `pl` `pm`
`php` `js` `jsx` `mjs` `cjs` `ts` `tsx` `mts` `cts` `java` `kt` `kts`
`swift` `m` `mm` `scala` `hs` `lhs` `elm` `ex` `exs` `erl` `lua` `dart` `sh`
`bash` `zsh` `fish` `ksh` `ps1` `psm1` `bat` `cmd` `html` `htm` `xhtml` `xml`
`xsl` `xsd` `css` `scss` `sass` `less` `styl` `vue` `svelte` `astro` `sql`
`json` `jsonl` `json5` `jsonc` `yaml` `yml` `toml` `ini` `cfg` `conf`
`config` `properties` `env` `gradle` `cmake` `mk` `ninja` `pro` `lock`
`swiftmodule` `swiftinterface` `tbd` `modulemap` `pbxproj` `xcscheme`
`entitlements` `ipynb` `erb` `twig` `hbs` `jinja` `pug` `patch` `diff` `po`
`pot` `srt` `ass` `vtt`

### Data & databases

`sqlite` `sqlite3` `db` `db3` `dbf` `dat` `data` `mdb` `accdb` `accde`
`parquet` `feather` `arrow` `orc` `avro` `csv` `tsv` `psv` `pcap` `pcapng`
`cap` `npy` `npz` `hdf` `h5` `hdf5` `pkl` `pickle` `pt` `pth` `onnx` `sav`
`dmp` `dump` `plist` `realm` `wal` `shm` `idx` `pack` `fdb` `idb` `gdb`
`kdbx` `tc` `mn` `weights` `model` `safetensors` `nib` `strings`
`stringsdict` `car` `loctable` `csstore` `xcuserstate` `emlx` `keychain-db`
`binarycookies`

### Apps & binaries

`app` `exe` `dll` `so` `dylib` `bin` `ko` `out` `wasm` `class` `o` `obj`
`lib` `a` `pyc` `pyd` `node` `com` `run` `appimage` `dex` `xbap` `cpl`
`drv` `sys` `msc`

Packages: `app` `appex` `bundle` `framework` `kext` `plugin` `prefpane`
`workflow` `service` `osax` `saver` `mdimporter` `qlgenerator` `dictionary`
`xctest` `dsym` `action` `loginitem` `driver` `xcodeproj` `xcworkspace`
`playground` `unity3d` `asset`

### Fonts

`ttf` `otf` `ttc` `otc` `woff` `woff2` `eot` `fon` `bdf` `pfb` `pfm` `afm`

### Other

No list: everything whose extension is on none of the lists above, every file
without an extension, and every folder that is not a package.

## A kind that is missing

A file type snout does not know yet is welcome. It goes into the table in
`src/kind.rs`, with a test beside the others there.
[Ways to contribute](../contributing/) lists this and the other small ones.
