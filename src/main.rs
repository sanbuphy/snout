//! snout — sniff out what's eating your disk.
//!
//!   snout [PATH…]             Launch the GUI; the paths are scanned on startup
//!   snout --headless PATH…    Print a disk usage report instead

mod a11y;
mod app;
// Vendored `getattrlistbulk` (macOS only); only part of its API is used.
#[cfg(target_os = "macos")]
#[allow(dead_code, unused_imports)]
mod bulk;
mod demo;
mod fmtutil;
mod fonts;
mod gfx;
mod icon;
mod kind;
mod menu;
#[cfg(target_os = "macos")]
mod platform;
mod scan;
mod theme;
mod treemap;
mod util;

// malloc-heavy scan loop: a faster global allocator shows up directly in
// scan throughput (profiled: DirEntries::next dominated by malloc/memmove)
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

use std::path::PathBuf;

use theme::{Style, ThemeMode};

const USAGE: &str = "\
snout — sniff out what's eating your disk

USAGE:
    snout [PATH...]                 Launch the GUI (paths are scanned on startup)
    snout --demo                    Launch the GUI on a demo disk, made up in memory
    snout --headless [OPT] PATH...  Print a disk usage report, no GUI

OPTIONS:
    -h, --help              Show this help
    -V, --version           Show the version
        --theme <THEME>     dark | light | system (default: system)
        --style <NAME>      Colours of the map and of the accent: system ·
                            pastel · vivid · ocean · autumn · berry ·
                            graphite (default: system)
        --headless          Report on the terminal instead of opening the window
        --depth <N>         Report depth for --headless, 1..=8 (default 1)
        --no-progress       Hide the progress line of --headless
        --bench             Measure what a frame costs: off screen with
                            --headless, otherwise in a real window without it
        --demo              Open on the demo disk: a whole Mac's worth of files
                            and folders made up in memory. Nothing on this Mac
                            is read, moved or opened
        --showcase <NAME>   Play a scene in a window, for the README's pictures
                            (scripts/make-pictures.py), on the demo disk
                            (--demo) or on a folder: scan · zoom · search ·
                            trash · list · types · stills
        --selftest          Drive the interface by itself and report, on a
                            folder of no importance: it moves two files of it
                            to the Trash, and puts them back

IN THE WINDOW:
    Click a folder to zoom in · Esc or ⌘↑ to go up · ⌘[ / ⌘] back / forward
    ⌘F search · double-click a file to open it · Space to look at it
    ⌘C copy · ⌥⌘C copy its path · right-click for actions
    Drop a folder anywhere to scan it

ENVIRONMENT:
    SNOUT_DEBUG=1           Diagnostic trace on stderr (off by default: snout
                            never writes logs, history or settings files)
    SNOUT_WALKER=jwalk      The portable scanner, instead of getattrlistbulk
    SNOUT_WORKERS=N         Scanner threads (default: one per core, 4 to 16)
    SNOUT_BULKBUF=N         Bytes read from a folder at once (default: 64 KiB)
";

#[derive(Default)]
struct Args {
    paths: Vec<PathBuf>,
    headless: bool,
    progress: bool,
    selftest: bool,
    bench: bool,
    demo: bool,
    showcase: Option<String>,
    depth: usize,
    theme: Option<ThemeMode>,
    style: Option<Style>,
    window: Option<[f32; 4]>,
    write_icon: Option<PathBuf>,
    icon_size: u32,
}

fn parse(args: Vec<String>) -> Result<Args, String> {
    let mut a = Args {
        progress: true,
        depth: 1,
        icon_size: 1024,
        ..Default::default()
    };
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        let mut value = |flag: &str| -> Result<String, String> {
            it.next().ok_or_else(|| format!("{flag} needs a value"))
        };
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                std::process::exit(0);
            }
            "-V" | "--version" => {
                println!("{} {}", app::NAME, app::VERSION);
                std::process::exit(0);
            }
            "--headless" => a.headless = true,
            "--no-progress" => a.progress = false,
            "--selftest" => a.selftest = true,
            "--bench" => a.bench = true,
            "--demo" => a.demo = true,
            "--showcase" => a.showcase = Some(value("--showcase")?),
            "--depth" => {
                let v = value("--depth")?;
                a.depth = v
                    .parse::<usize>()
                    .map_err(|_| format!("--depth: '{v}' is not a whole number"))?
                    .clamp(1, 8);
            }
            "--theme" => {
                let v = value("--theme")?;
                a.theme =
                    Some(ThemeMode::parse(&v).ok_or_else(|| {
                        format!("--theme: '{v}' (expected dark, light or system)")
                    })?);
            }
            "--style" => {
                let v = value("--style")?;
                a.style = Some(Style::parse(&v).ok_or_else(|| {
                    format!("--style: '{v}' (expected one of: {})", Style::keys())
                })?);
            }
            "--window" => {
                let v = value("--window")?;
                let nums: Vec<f32> = v
                    .split(',')
                    .map(|p| p.trim().parse::<f32>())
                    .collect::<Result<_, _>>()
                    .map_err(|_| format!("--window: '{v}' (expected X,Y,W,H"))?;
                if nums.len() != 4 || nums.iter().any(|n| !n.is_finite()) {
                    return Err(format!("--window: '{v}' (expected X,Y,W,H"));
                }
                a.window = Some([nums[0], nums[1], nums[2], nums[3]]);
            }
            "--write-icon" => a.write_icon = Some(PathBuf::from(value("--write-icon")?)),
            "--icon-size" => {
                let v = value("--icon-size")?;
                a.icon_size = v
                    .parse::<u32>()
                    .map_err(|_| format!("--icon-size: '{v}' is not a whole number"))?;
            }
            s if s.starts_with('-') && s.len() > 1 => {
                return Err(format!("unknown option '{s}'"));
            }
            s => a.paths.push(PathBuf::from(s)),
        }
    }
    Ok(a)
}

fn main() {
    app::launch();
    let args = match parse(std::env::args().skip(1).collect()) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}\n\n{USAGE}");
            std::process::exit(2);
        }
    };

    if args.demo {
        if args.headless || args.bench || args.selftest {
            eprintln!("error: --demo opens a window on the demo disk: it goes with the window, or with --showcase\n");
            std::process::exit(2);
        }
        if !args.paths.is_empty() {
            eprintln!("error: --demo takes no folder — the disk it shows is made up\n");
            std::process::exit(2);
        }
    }

    if let Some(path) = &args.write_icon {
        let size = args.icon_size.clamp(16, 2048);
        match icon::write_png(&icon::render(size), path) {
            Ok(()) => return,
            Err(e) => {
                eprintln!("error: could not write {}: {e}", path.display());
                std::process::exit(1);
            }
        }
    }

    if args.bench {
        if args.paths.is_empty() {
            eprintln!("error: --bench needs a folder to scan\n");
            std::process::exit(2);
        }
        let opts = app::Options {
            initial: args.paths,
            theme: args.theme.unwrap_or(ThemeMode::Dark),
            style: args.style.unwrap_or_default(),
            window: if args.headless { None } else { args.window },
            selftest: false,
            demo: false,
        };
        if args.headless {
            app::bench::offscreen(&opts);
        }
        if let Err(e) = app::bench::windowed(&opts) {
            eprintln!("Could not open the window: {e}");
            std::process::exit(1);
        }
        return;
    }

    if let Some(name) = &args.showcase {
        let Some(scene) = app::showcase::scene_named(name) else {
            eprintln!("error: --showcase: '{name}' is not a scene");
            eprintln!("The scenes are: {}\n", app::showcase::SCENES.join(" · "));
            std::process::exit(2);
        };
        let places = if args.demo { 0 } else { 1 };
        if args.headless || args.paths.len() != places {
            eprintln!("error: --showcase plays on the demo disk (--demo) or on one folder, and opens a window\n");
            std::process::exit(2);
        }
        let opts = app::Options {
            initial: args.paths,
            theme: args.theme.unwrap_or(ThemeMode::Dark),
            style: args.style.unwrap_or_default(),
            window: args.window,
            selftest: false,
            demo: args.demo,
        };
        if let Err(e) = app::showcase::run(&opts, scene) {
            eprintln!("Could not open the window: {e}");
            std::process::exit(1);
        }
        return;
    }

    if args.headless {
        if args.selftest {
            // with --headless the self-test runs the interface off screen
            if args.paths.is_empty() {
                eprintln!("error: --selftest needs a folder to scan\n");
                std::process::exit(2);
            }
            app::selftest::offscreen(&app::Options {
                initial: args.paths,
                theme: args.theme.unwrap_or(ThemeMode::Dark),
                style: args.style.unwrap_or_default(),
                window: None,
                selftest: false,
                demo: false,
            });
        }
        if args.paths.is_empty() {
            eprintln!("error: --headless needs at least one folder\n\n{USAGE}");
            std::process::exit(2);
        }
        if !scan::run_headless(&args.paths, args.depth, args.progress) {
            std::process::exit(2);
        }
        return;
    }

    let opts = app::Options {
        initial: args.paths,
        theme: args.theme.unwrap_or(ThemeMode::System),
        style: args.style.unwrap_or_default(),
        window: args.window,
        selftest: args.selftest,
        demo: args.demo,
    };
    if let Err(e) = app::run(opts) {
        eprintln!("Could not open the window: {e}");
        eprintln!("The command-line mode still works: snout --headless <folder>");
        std::process::exit(1);
    }
}
