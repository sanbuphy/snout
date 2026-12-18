---
description: snout 地图上十种文件的种类，怎么只凭名字定下一种，以及每张表上的全部扩展名。
---

# 文件类型

地图按**种类**给每个文件上色——一共十种。地图下方的图例列出扫过的所有东西里的种类，从大到小；
把指针停在某一种上，会看到它占全部文件的份额和几个例子。点一种，它的文件不管在地图的
哪里都会被高亮：[文件类型](../guide/file-types) 有动图。

这一页说的是一种是怎么定下来的，并把每张表上的扩展名都列出来。

## 一种是怎么定下来的

只凭名字。snout 从不打开一个文件去看它是什么。

1. 扩展名是最后一个点后面的那一段。以点开头的名字——`.bashrc`、`.DS_Store`——没有
   扩展名，以点结尾的也没有。
2. 它至多 16 个字符，只由字母、数字、`-` 和 `_` 组成。不然，这个名字就算没有扩展名。
3. 不分大小写：`Movie.MP4` 和 `movie.mp4` 是一回事。
4. 只算最后一段：`Photos.heic.zip` 是压缩包，不是图片。
5. 不在下面任何一张表上的扩展名是 **Other**——和一个没有扩展名的文件一样，比如
   `Makefile`。

**目录**也有种类。是「包」的目录——macOS 把它当成一个文件来显示的那种，比如
`Safari.app` 或 `Budget.numbers`——算它所代表的那种文件。其余的目录都是 **Other**。
目录里面的文件各算各的，和目录是什么没有关系。

## 十种

图例并不按这个顺序：它按大小排，从大到小。

| 种类 | 图例里的叫法 | 扩展名 | 包 |
|---|---|---|---|
| Video | Video | 30 个 | — |
| Image | Images | 38 个 | — |
| Audio | Audio | 21 个 | — |
| Archive | Archives & disk images | 56 个 | — |
| Document | Documents | 42 个 | 12 个 |
| Code | Code & text | 113 个 | — |
| Data | Data & databases | 59 个 | — |
| App | Apps & binaries | 26 个 | 24 个 |
| Font | Fonts | 12 个 | — |
| Other | Other | 其余一切 | 所有不属于包的目录 |

有四个扩展名在源码里同时出现在两张表上，算数的是靠后的那张：`ts` 和 `mts` 在这里是
TypeScript，不是视频流；`mdown` 和 `pot` 是代码，不是文档，也不是 PowerPoint 模板。
下面只列一次，列在算数的那一处。

## 全部扩展名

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

包：`photoslibrary` `musiclibrary` `imovielibrary` `tlmlibrary` `logicx`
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

包：`app` `appex` `bundle` `framework` `kext` `plugin` `prefpane`
`workflow` `service` `osax` `saver` `mdimporter` `qlgenerator` `dictionary`
`xctest` `dsym` `action` `loginitem` `driver` `xcodeproj` `xcworkspace`
`playground` `unity3d` `asset`

### Fonts

`ttf` `otf` `ttc` `otc` `woff` `woff2` `eot` `fon` `bdf` `pfb` `pfm` `afm`

### 其他

没有表：扩展名不在上面任何一张表里的，没有扩展名的文件，以及所有不属于包的目录。

## 缺一种

snout 还不认识的文件类型欢迎补上：加进 `src/kind.rs` 的表里，带一个测试。
[参与贡献的方式](../contributing/) 列了这个和其他几件小事。
