//! What the system knows better than any palette: the accent colour the user
//! chose, the accessibility settings, its symbols. All of it is asked for;
//! nothing is written anywhere. And three things only the system can do: put
//! a file on the pasteboard, show it with Quick Look, and say when two clicks
//! are a double-click.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use eframe::egui::{self, Color32, ColorImage, TextureHandle, TextureOptions};
use objc2::rc::Allocated;
use objc2::rc::{autoreleasepool, Retained};
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{define_class, msg_send, MainThreadOnly, Message};
use objc2_app_kit::{
    NSAppearance, NSAppearanceName, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication,
    NSBitmapImageRep, NSColor, NSColorSpace, NSCompositingOperation, NSDeviceRGBColorSpace,
    NSEvent, NSEventModifierFlags, NSEventType, NSGraphicsContext, NSImage,
    NSImageSymbolConfiguration, NSImageSymbolScale, NSPasteboard, NSPasteboardWriting, NSToolbar,
    NSToolbarDelegate, NSToolbarDisplayMode, NSToolbarItemIdentifier, NSWindowToolbarStyle,
    NSWorkspace,
};
use objc2_foundation::{NSArray, NSObject, NSObjectProtocol, NSPoint, NSRect, NSString, NSURL};
use objc2_quick_look_ui::{QLPreviewPanel, QLPreviewPanelDataSource};

/// Weights on the scale `NSFont` uses.
pub type Weight = f64;
pub const REGULAR: Weight = 0.0;
pub const MEDIUM: Weight = 0.23;
pub const SEMIBOLD: Weight = 0.3;
pub const BOLD: Weight = 0.4;

/// (accent, selected row) as they look in one appearance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Accent {
    pub accent: Color32,
    pub selected: Color32,
}

static ACCENTS: OnceLock<Option<[Accent; 2]>> = OnceLock::new();

/// The accent colour for `[dark, light]`: the one picked in System Settings.
/// `None` until the thread that reads it has finished — and for good on a
/// system that has none.
pub fn accents() -> Option<[Accent; 2]> {
    ACCENTS.get().copied().flatten()
}

/// Whether the accent colour has been read, whatever it turned out to be.
pub fn colours_read() -> bool {
    ACCENTS.get().is_some()
}

fn read_accents() {
    // SAFETY: pointers to constant strings the system keeps for good
    let (dark, light) = unsafe { (NSAppearanceNameDarkAqua, NSAppearanceNameAqua) };
    let _ = ACCENTS.set(
        in_appearance(dark, accent)
            .zip(in_appearance(light, accent))
            .map(|(dark, light)| [dark, light]),
    );
}

fn accent() -> Option<Accent> {
    let accent = NSColor::controlAccentColor();
    let selected = NSColor::selectedContentBackgroundColor();
    Some(Accent {
        accent: rgb(&accent)?,
        selected: rgb(&selected)?,
    })
}

// A toolbar with nothing in it. Snout draws the contents of its title bar
// itself, but the window still gets one, because that is what makes AppKit
// lay a window out the way people expect: a 52 pt strip across the top with
// the traffic lights in the middle of its height, instead of a bare 32 pt
// title bar with them tucked into the corner.
define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    struct NoToolbarItems;

    unsafe impl NSObjectProtocol for NoToolbarItems {}

    impl NoToolbarItems {
        #[unsafe(method_id(init))]
        fn init(this: Allocated<Self>) -> Retained<Self> {
            // it has no data of its own: straight on to NSObject
            let this = this.set_ivars(());
            unsafe { msg_send![super(this), init] }
        }
    }

    unsafe impl NSToolbarDelegate for NoToolbarItems {
        #[unsafe(method_id(toolbarAllowedItemIdentifiers:))]
        #[unsafe(method_family = none)]
        fn allowed(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSToolbarItemIdentifier>> {
            NSArray::new()
        }

        #[unsafe(method_id(toolbarDefaultItemIdentifiers:))]
        #[unsafe(method_family = none)]
        fn defaults(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSToolbarItemIdentifier>> {
            NSArray::new()
        }
    }
);

/// Give the snout window the strip of a window with a toolbar. Returns false
/// while there is no window to give it to, so the caller can try again.
pub fn dress_window() -> bool {
    let Some(main) = objc2::MainThreadMarker::new() else {
        return false;
    };
    let app = NSApplication::sharedApplication(main);
    // the one window there is; it is dressed before anyone sees it
    let window = app.windows().iter().next().map(|w| w.retain());
    let Some(window) = window else {
        return false;
    };
    unsafe {
        if window.toolbar().is_none() {
            let toolbar = NSToolbar::initWithIdentifier(
                NSToolbar::alloc(main),
                &NSString::from_str("snout-title-bar"),
            );
            let delegate: Retained<NoToolbarItems> = msg_send![NoToolbarItems::alloc(main), init];
            toolbar.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
            // the toolbar keeps its delegate without owning it: this one lives as long as the app
            std::mem::forget(delegate);
            toolbar.setDisplayMode(NSToolbarDisplayMode::IconOnly);
            toolbar.setAllowsUserCustomization(false);
            window.setToolbarStyle(NSWindowToolbarStyle::Unified);
            window.setToolbar(Some(&toolbar));
        }
    }
    true
}

/// Close the window the way its red button does: the system asks the window
/// whether it should close, and the answer goes the same way a click's
/// does. For the self-test, which proves with it that closing the window
/// ends the program. Returns false while there is no window to close.
pub fn close_window() -> bool {
    let Some(main) = objc2::MainThreadMarker::new() else {
        return false;
    };
    let app = NSApplication::sharedApplication(main);
    let Some(window) = app.windows().iter().next().map(|w| w.retain()) else {
        return false;
    };
    window.performClose(None);
    true
}

/// Whether the user asked macOS — in Accessibility, *Reduce Motion* — to do
/// without animation. Then the map goes from one view to the next without
/// the zoom, and the ring of a located item is steady instead of pulsing.
pub fn reduce_motion() -> bool {
    NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}

/// The time macOS gives two clicks to count as a double-click: the user's
/// own setting, which a toolkit's guess can be shorter than.
pub fn double_click_interval() -> Duration {
    Duration::from_secs_f64(NSEvent::doubleClickInterval())
}

/// A key a check can press.
#[derive(Clone, Copy)]
pub enum KeyPress {
    A,
    C,
    F,
    R,
    S,
    Down,
    Left,
    Right,
    Up,
    Space,
    Tab,
    Backspace,
    Enter,
    Num2,
    Escape,
}

/// Hand the application a key the way the keyboard would — down, then up
/// — through the system's own dispatch: the menu bar first, then the
/// window, then the toolkit, and so through everything a real key goes
/// through. For the self-test in a window. `false` while there is no
/// window to send it to.
pub fn press_key(key: KeyPress, command: bool, option: bool, control: bool) -> bool {
    press_keys(key, command, option, control, false)
}

/// [`press_key`], with the shift key held as well.
pub fn press_keys(key: KeyPress, command: bool, option: bool, control: bool, shift: bool) -> bool {
    if !hand_over(key, command, option, control, shift) {
        return false;
    }
    // the frames of a run in a window let this key, held like this, through — and no other
    crate::app::selftest::key_sent(
        key,
        eframe::egui::Modifiers {
            alt: option,
            ctrl: control,
            shift,
            mac_cmd: command,
            command,
        },
    );
    true
}

/// A key handed to the window as [`press_keys`] hands one — but not in the
/// name of the run: what the frames of a run in a window must keep out, as
/// they keep out the keys of whoever is at the Mac. For the self-test.
pub fn stray_key(key: KeyPress, command: bool) -> bool {
    hand_over(key, command, false, false, false)
}

/// [`press_keys`] without the telling of the run: the key alone. `false`
/// while there is no window to send it to.
fn hand_over(key: KeyPress, command: bool, option: bool, control: bool, shift: bool) -> bool {
    let Some(main) = objc2::MainThreadMarker::new() else {
        return false;
    };
    let app = NSApplication::sharedApplication(main);
    let window = app
        .keyWindow()
        .or_else(|| app.windows().firstObject().map(|w| w.retain()));
    let Some(window) = window else {
        return false;
    };
    // what the keyboard sends: the key's code, and its character
    let (code, characters): (u16, &str) = match key {
        KeyPress::A => (0x00, "a"),
        KeyPress::C => (0x08, "c"),
        KeyPress::F => (0x03, "f"),
        KeyPress::R => (0x0F, "r"),
        KeyPress::S => (0x01, "s"),
        KeyPress::Down => (0x7D, "\u{F701}"),
        KeyPress::Left => (0x7B, "\u{F702}"),
        KeyPress::Right => (0x7C, "\u{F703}"),
        KeyPress::Up => (0x7E, "\u{F700}"),
        KeyPress::Space => (0x31, " "),
        KeyPress::Tab => (0x30, "\t"),
        KeyPress::Backspace => (0x33, "\u{8}"),
        KeyPress::Enter => (0x24, "\r"),
        KeyPress::Num2 => (0x19, "2"),
        KeyPress::Escape => (0x35, "\u{1B}"),
    };
    let mut flags = NSEventModifierFlags::empty();
    flags.set(NSEventModifierFlags::Command, command);
    flags.set(NSEventModifierFlags::Option, option);
    flags.set(NSEventModifierFlags::Control, control);
    flags.set(NSEventModifierFlags::Shift, shift);
    // the shift key shows in the character's case, as it does for a real
    // key: the menu bar tells ⇧⌘R from ⌘R by it
    let characters = if shift {
        characters.to_uppercase()
    } else {
        characters.to_owned()
    };
    let characters = NSString::from_str(&characters);
    for kind in [NSEventType::KeyDown, NSEventType::KeyUp] {
        let Some(event) = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
            kind,
            NSPoint::new(0.0, 0.0),
            flags,
            0.0,
            window.windowNumber(),
            None,
            &characters,
            &characters,
            false,
            code,
        ) else {
            return false;
        };
        app.sendEvent(&event);
    }
    true
}

/// Put a file on the pasteboard the way the Finder's *Copy* does, so that
/// the Finder's *Paste* can put it somewhere else. `false` for a path that is
/// not text.
pub fn copy_file(path: &Path) -> bool {
    let Some(text) = path.to_str() else {
        return false;
    };
    let url = NSURL::fileURLWithPath(&NSString::from_str(text));
    let object: Retained<ProtocolObject<dyn NSPasteboardWriting>> =
        ProtocolObject::from_ref(&*url).retain();
    let board = NSPasteboard::generalPasteboard();
    board.clearContents();
    board.writeObjects(&NSArray::from_retained_slice(&[object]))
}

// Quick Look: the panel the Finder opens for the space bar, showing the one
// file snout names. The panel keeps its data source without owning it, so the
// source is made once and lives as long as the app; the file it names is kept
// apart from it, and replaced each time.
define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    struct OnePreviewItem;

    impl OnePreviewItem {
        #[unsafe(method_id(init))]
        fn init(this: Allocated<Self>) -> Retained<Self> {
            // it has no data of its own: straight on to NSObject
            let this = this.set_ivars(());
            unsafe { msg_send![super(this), init] }
        }
    }

    unsafe impl NSObjectProtocol for OnePreviewItem {}

    unsafe impl QLPreviewPanelDataSource for OnePreviewItem {
        #[unsafe(method(numberOfPreviewItemsInPreviewPanel:))]
        fn count(&self, _panel: Option<&QLPreviewPanel>) -> isize {
            1
        }

        #[unsafe(method(previewPanel:previewItemAtIndex:))]
        fn item(
            &self,
            _panel: Option<&QLPreviewPanel>,
            _index: isize,
        ) -> Option<&'static AnyObject> {
            PREVIEW_URL.with_borrow(|url| {
                url.as_ref()
                    .map(|url| unsafe { Retained::as_ptr(url).cast::<AnyObject>().as_ref() }.expect("a URL"))
            })
        }
    }
);

thread_local! {
    /// the file the panel is showing, for as long as it shows it
    static PREVIEW_URL: RefCell<Option<Retained<NSURL>>> = const { RefCell::new(None) };
    static PREVIEW_SOURCE: RefCell<Option<Retained<OnePreviewItem>>> = const { RefCell::new(None) };
}

/// Show a file or a folder the way the Finder's space bar does. `false` when
/// there is no main thread to show it from, or the path is not text.
pub fn quick_look(path: &Path, is_dir: bool) -> bool {
    let Some(main) = objc2::MainThreadMarker::new() else {
        return false;
    };
    let Some(text) = path.to_str() else {
        return false;
    };
    unsafe {
        let url = NSURL::fileURLWithPath_isDirectory(&NSString::from_str(text), is_dir);
        PREVIEW_URL.with_borrow_mut(|slot| *slot = Some(url));
        let source: Retained<OnePreviewItem> = PREVIEW_SOURCE.with_borrow_mut(|slot| {
            slot.get_or_insert_with(|| msg_send![OnePreviewItem::alloc(main), init])
                .retain()
        });
        let Some(panel) = QLPreviewPanel::sharedPreviewPanel(main) else {
            return false;
        };
        panel.setDataSource(Some(ProtocolObject::from_ref(&*source)));
        panel.reloadData();
        panel.makeKeyAndOrderFront(None);
    }
    true
}

fn rgb(c: &NSColor) -> Option<Color32> {
    let c = c.colorUsingColorSpace(&NSColorSpace::sRGBColorSpace())?;
    let channel = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Some(Color32::from_rgb(
        channel(c.redComponent()),
        channel(c.greenComponent()),
        channel(c.blueComponent()),
    ))
}

/// Read colours the way they look in `appearance`: they do not all match
/// between dark and light.
#[allow(deprecated)] // the way that is not deprecated needs a block, which costs more than it says
fn in_appearance(name: &NSAppearanceName, read: fn() -> Option<Accent>) -> Option<Accent> {
    let appearance = NSAppearance::appearanceNamed(name)?;
    let before = NSAppearance::currentAppearance();
    unsafe { NSAppearance::setCurrentAppearance(Some(&appearance)) };
    let read = read();
    unsafe { NSAppearance::setCurrentAppearance(before.as_deref()) };
    read
}

static SYMBOLS: AtomicBool = AtomicBool::new(false);

/// Whether the system's symbols are loaded.
pub fn symbols_ready() -> bool {
    SYMBOLS.load(Ordering::SeqCst)
}

fn load_symbols() {
    // Asking for the first symbol makes the system bring up the whole
    // catalogue it picks them from — a good part of a tenth of a second. One
    // is asked for here, so that no frame pays for it later.
    autoreleasepool(|_| {
        let config = NSImageSymbolConfiguration::configurationWithPointSize_weight_scale(
            17.0,
            MEDIUM,
            NSImageSymbolScale::Medium,
        );
        NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &NSString::from_str("folder"),
            None,
        )?
        .imageWithSymbolConfiguration(&config)
    });
    SYMBOLS.store(true, Ordering::SeqCst);
}

/// Start the thread that asks the system for what the interface is drawn
/// with. The first of anything from AppKit costs the system a good part of a
/// second in set-up — the first colour, the first symbol — and none of it
/// belongs in a frame. It runs while the window is still being created.
pub fn warm_up(wake: egui::Context) {
    std::thread::Builder::new()
        .name("snout-system".into())
        .spawn(move || {
            read_accents();
            load_symbols();
            // the window waits for this, and runs no frame while it does
            wake.request_repaint();
        })
        .ok();
}

/// Whether everything has been asked for and answered.
pub fn ready() -> bool {
    colours_read() && symbols_ready()
}

/// One rendering of a symbol: which symbol, at what weight and size, for
/// which display scale.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Key {
    name: String,
    weight: u64,
    points: u32,
    scale: u32,
}

/// A symbol as white on nothing: every pixel is `theme::white(alpha)`, so it
/// takes whatever colour it is drawn in. `size` is in points.
#[derive(Clone)]
struct Raster {
    image: Arc<ColorImage>,
    size: egui::Vec2,
}

static RASTERS: OnceLock<Mutex<HashMap<Key, Option<Raster>>>> = OnceLock::new();

fn rasters() -> &'static Mutex<HashMap<Key, Option<Raster>>> {
    RASTERS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// The symbol drawn the way the system draws it when asked for it at `points`
/// with `weight`, straight into a bitmap of its own pixels: what
/// `TIFFRepresentation` gives, without the detour through TIFF and PNG that
/// cost ten times as much. The image is asked for at `scale` times its size
/// and kept the way a Retina asset is kept: every point covered by `scale`
/// pixels. `None` for a symbol this system does not have.
fn raster(key: &Key) -> Option<Raster> {
    let main = objc2::MainThreadMarker::new()?;
    unsafe {
        let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &NSString::from_str(&key.name),
            None,
        )?;
        let (points, scale) = (f32::from_bits(key.points), f32::from_bits(key.scale));
        let config = NSImageSymbolConfiguration::configurationWithPointSize_weight_scale(
            (points * scale) as f64,
            f64::from_bits(key.weight),
            NSImageSymbolScale::Medium,
        );
        let image = image.imageWithSymbolConfiguration(&config)?;
        let size = image.size();
        let (w, h) = (size.width.round() as usize, size.height.round() as usize);
        if w == 0 || h == 0 {
            return None;
        }
        let rep = NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            main.alloc::<NSBitmapImageRep>(),
            std::ptr::null_mut(),
            w as isize,
            h as isize,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            0,
            0,
        )?;
        rep.setSize(size);
        let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
        NSGraphicsContext::saveGraphicsState_class();
        NSGraphicsContext::setCurrentContext(Some(&context));
        image.drawInRect_fromRect_operation_fraction(
            NSRect::new(NSPoint::new(0.0, 0.0), size),
            NSRect::new(NSPoint::new(0.0, 0.0), size),
            NSCompositingOperation::SourceOver,
            1.0,
        );
        context.flushGraphics();
        NSGraphicsContext::restoreGraphicsState_class();
        let stride = rep.bytesPerRow() as usize;
        let data = rep.bitmapData();
        // nothing was allocated for the pixels: there is no picture to take
        if data.is_null() {
            return None;
        }
        let mut pixels = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            let row = std::slice::from_raw_parts(data.add(y * stride), w * 4);
            for px in row.as_chunks::<4>().0 {
                pixels.extend_from_slice(&crate::theme::white(px[3]).to_array());
            }
        }
        Some(Raster {
            image: Arc::new(ColorImage::from_rgba_premultiplied([w, h], &pixels)),
            size: egui::vec2(w as f32, h as f32) / scale,
        })
    }
}

/// A texture of the symbol, made once and kept by the context. `None` when
/// the system has no such symbol.
pub fn texture(
    ctx: &egui::Context,
    id: egui::Id,
    name: &str,
    points: f32,
    weight: Weight,
) -> Option<(TextureHandle, egui::Vec2)> {
    if let Some(found) = ctx.data_mut(|d| d.get_temp::<(TextureHandle, egui::Vec2)>(id)) {
        return Some(found);
    }
    let key = Key {
        name: name.to_owned(),
        weight: weight.to_bits(),
        points: points.to_bits(),
        scale: ctx.pixels_per_point().max(1.0).to_bits(),
    };
    let mut rasters = rasters().lock().unwrap_or_else(|p| p.into_inner());
    let made = match rasters.get(&key) {
        Some(raster) => raster.clone(),
        None => {
            let made = autoreleasepool(|_| raster(&key));
            rasters.insert(key, made.clone());
            made
        }
    };
    let raster = made?;
    let handle = ctx.load_texture(
        format!("symbol:{name}"),
        egui::ImageData::Color(raster.image),
        TextureOptions::LINEAR,
    );
    let made = (handle, raster.size);
    ctx.data_mut(|d| d.insert_temp(id, made.clone()));
    Some(made)
}
