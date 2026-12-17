//! The menu bar, as macOS draws it: snout, File, Edit, View, Window and Help.
//!
//! macOS hands a key to the menu bar before the window sees it. So an item
//! that carries a key takes that key from the map — and does with it what the
//! map would have done, through the same code. The Edit items are the
//! exception: they are alive only while a text field has the keyboard, they
//! carry their keys only then, and what they ask for is handed to the field.
//!
//! Nothing here is a copy of what the window shows. The ticks, the greyed-out
//! items and the enabled state are put right from the app's own state at the
//! end of every frame in which that state has changed.

use std::cell::{Cell, RefCell};

use eframe::egui;
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyObject, Sel};
use objc2::{define_class, msg_send, sel, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAboutPanelOptionApplicationName, NSAboutPanelOptionApplicationVersion,
    NSAboutPanelOptionVersion, NSApplication, NSBitmapImageRep, NSControlStateValueOff,
    NSControlStateValueOn, NSDeviceRGBColorSpace, NSEventModifierFlags, NSImage, NSMenu,
    NSMenuItem, NSWorkspace,
};
use objc2_foundation::{NSDictionary, NSObject, NSSize, NSString, NSURL};

use crate::app::{App, NAME, VERSION};
use crate::theme::{Style, ThemeMode};

/// What an item of the menu bar asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    About,
    Rescan,
    StopScan,
    Close,
    Fullscreen,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    ShowFiles,
    ShowFree,
    Sidebar,
    Appearance(ThemeMode),
    Theme(Style),
    /// which of the widths below which items are merged
    Merge(usize),
    Documentation,
    Ask,
    Report,
}

/// The widths below which items are merged — the `…` menu's choice, in its order.
pub const MERGE: [f32; 5] = [0.0, 4.0, 8.0, 16.0, 32.0];
const MERGE_NAMES: [&str; 5] = ["Off", "4 px", "8 px", "16 px", "32 px"];

const DOCS: &str = "https://sanbuphy.github.io/snout/";
const ISSUES: &str = "https://github.com/sanbuphy/snout/issues/new/choose";
const ASK: &str = "https://github.com/sanbuphy/snout/discussions";

// The target of every item that does something of its own: one object, whose
// one method is told which item was chosen.
define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    struct Target;

    impl Target {
        #[unsafe(method_id(init))]
        fn init(this: Allocated<Self>) -> Retained<Self> {
            // it has no data of its own: straight on to NSObject
            let this = this.set_ivars(());
            unsafe { msg_send![super(this), init] }
        }

        /// An item was chosen. Its number says which one; what it asks for is
        /// kept for the next frame, which is asked for at once.
        #[unsafe(method(choose:))]
        fn choose(&self, item: &NSMenuItem) {
            // While a check runs, an item acts when the check chooses it, as
            // a click would — and at no other time: a key of whoever is at
            // the Mac is not the check's
            if crate::app::selftest::running() && !CLICKING.with(|c| c.replace(false)) {
                return;
            }
            let action = REGISTRY.with_borrow(|r| r.get(item.tag() as usize).copied());
            let Some(action) = action else {
                return;
            };
            PENDING.with_borrow_mut(|pending| pending.push(action));
            if let Some(ctx) = WAKE.with_borrow(|ctx| ctx.clone()) {
                ctx.request_repaint();
            }
        }
    }
);

thread_local! {
    /// the context of the interface, to ask for a frame when an item is chosen
    static WAKE: RefCell<Option<egui::Context>> = const { RefCell::new(None) };
    /// what the items chosen since the last frame ask for
    static PENDING: RefCell<Vec<Action>> = const { RefCell::new(Vec::new()) };
    /// what each item's number stands for
    static REGISTRY: RefCell<Vec<Action>> = const { RefCell::new(Vec::new()) };
    /// the items that do something of their own, to put their state right
    static ITEMS: RefCell<Vec<(Action, Retained<NSMenuItem>)>> = const { RefCell::new(Vec::new()) };
    /// the state the items were last put in
    static SHOWN: RefCell<Option<State>> = const { RefCell::new(None) };
    /// the target, which the items keep without owning it
    static TARGET: RefCell<Option<Retained<Target>>> = const { RefCell::new(None) };
    /// whether a check is choosing an item as a click would right now: the one
    /// time an item acts while one runs
    static CLICKING: Cell<bool> = const { Cell::new(false) };
    /// the bar as it was built: what the application shows while no check
    /// runs in a window, and where a check finds an item to choose
    static BAR: RefCell<Option<Retained<NSMenu>>> = const { RefCell::new(None) };
    /// an empty bar, for while a check runs in a window
    static BLANK: RefCell<Option<Retained<NSMenu>>> = const { RefCell::new(None) };
}

/// What the menu bar shows of the app. Compared from frame to frame.
#[derive(Clone, PartialEq)]
struct State {
    typing: bool,
    show_files: bool,
    show_free: bool,
    sidebar_hidden: bool,
    appearance: ThemeMode,
    style: Style,
    merge: usize,
    fullscreen: bool,
    located: bool,
    scanning: bool,
    /// a check is running in a window: the bar shows nothing then
    guarded: bool,
}

/// Put the menu bar up, once — eframe may try a second renderer, and ask
/// again — and give the application its icon, which a binary outside a
/// bundle otherwise lacks.
pub fn install(ctx: &egui::Context) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    if WAKE.with(|ctx| ctx.borrow().is_some()) {
        return;
    }
    WAKE.with_borrow_mut(|slot| *slot = Some(ctx.clone()));
    unsafe { build(mtm) };
}

unsafe fn build(mtm: MainThreadMarker) {
    let app = NSApplication::sharedApplication(mtm);
    let target: Retained<Target> = msg_send![Target::alloc(mtm), init];
    TARGET.with_borrow_mut(|slot| *slot = Some(target.clone()));

    let bar = NSMenu::new(mtm);
    bar.setAutoenablesItems(false);

    // snout: about, the services of other apps, hiding, quitting
    let own = menu(mtm, NAME);
    own.addItem(&item(
        mtm,
        &target,
        &format!("About {NAME}"),
        "",
        NSEventModifierFlags::empty(),
        Action::About,
    ));
    own.addItem(&separator(mtm));
    let services = menu(mtm, "Services");
    let services_item = NSMenuItem::initWithTitle_action_keyEquivalent(
        mtm.alloc(),
        &NSString::from_str("Services"),
        None,
        &NSString::from_str(""),
    );
    services_item.setSubmenu(Some(&services));
    own.addItem(&services_item);
    own.addItem(&separator(mtm));
    own.addItem(&stock(
        mtm,
        &format!("Hide {NAME}"),
        Some(sel!(hide:)),
        "h",
        NSEventModifierFlags::Command,
    ));
    own.addItem(&stock(
        mtm,
        "Hide Others",
        Some(sel!(hideOtherApplications:)),
        "h",
        NSEventModifierFlags::Command | NSEventModifierFlags::Option,
    ));
    own.addItem(&stock(
        mtm,
        "Show All",
        Some(sel!(unhideAllApplications:)),
        "",
        NSEventModifierFlags::empty(),
    ));
    own.addItem(&separator(mtm));
    own.addItem(&stock(
        mtm,
        &format!("Quit {NAME}"),
        Some(sel!(terminate:)),
        "q",
        NSEventModifierFlags::Command,
    ));
    top(mtm, &bar, NAME, &own);

    // File
    let file = menu(mtm, "File");
    file.addItem(&item(
        mtm,
        &target,
        "Rescan",
        "r",
        NSEventModifierFlags::Command,
        Action::Rescan,
    ));
    // alive only while a scan runs; the status bar's Stop is the same thing
    file.addItem(&item(
        mtm,
        &target,
        "Stop Scan",
        "",
        NSEventModifierFlags::empty(),
        Action::StopScan,
    ));
    file.addItem(&separator(mtm));
    file.addItem(&item(
        mtm,
        &target,
        "Close Window",
        "w",
        NSEventModifierFlags::Command,
        Action::Close,
    ));
    top(mtm, &bar, "File", &file);

    // Edit: alive only while a text field has the keyboard
    let edit = menu(mtm, "Edit");
    edit.addItem(&item(
        mtm,
        &target,
        "Undo",
        "z",
        NSEventModifierFlags::Command,
        Action::Undo,
    ));
    edit.addItem(&item(
        mtm,
        &target,
        "Redo",
        "z",
        NSEventModifierFlags::Command | NSEventModifierFlags::Shift,
        Action::Redo,
    ));
    edit.addItem(&separator(mtm));
    edit.addItem(&item(
        mtm,
        &target,
        "Cut",
        "x",
        NSEventModifierFlags::Command,
        Action::Cut,
    ));
    edit.addItem(&item(
        mtm,
        &target,
        "Copy",
        "c",
        NSEventModifierFlags::Command,
        Action::Copy,
    ));
    edit.addItem(&item(
        mtm,
        &target,
        "Paste",
        "v",
        NSEventModifierFlags::Command,
        Action::Paste,
    ));
    edit.addItem(&separator(mtm));
    edit.addItem(&item(
        mtm,
        &target,
        "Select All",
        "a",
        NSEventModifierFlags::Command,
        Action::SelectAll,
    ));
    top(mtm, &bar, "Edit", &edit);

    // View: the view options of the `…` menu, and full screen
    let view = menu(mtm, "View");
    view.addItem(&item(
        mtm,
        &target,
        "Show Files",
        "",
        NSEventModifierFlags::empty(),
        Action::ShowFiles,
    ));
    view.addItem(&item(
        mtm,
        &target,
        "Show Free Space",
        "",
        NSEventModifierFlags::empty(),
        Action::ShowFree,
    ));
    view.addItem(&item(
        mtm,
        &target,
        "Show Sidebar",
        "s",
        NSEventModifierFlags::Command | NSEventModifierFlags::Control,
        Action::Sidebar,
    ));
    view.addItem(&separator(mtm));
    let appearance = menu(mtm, "Appearance");
    for (mode, title) in [
        (ThemeMode::System, "System"),
        (ThemeMode::Light, "Light"),
        (ThemeMode::Dark, "Dark"),
    ] {
        appearance.addItem(&item(
            mtm,
            &target,
            title,
            "",
            NSEventModifierFlags::empty(),
            Action::Appearance(mode),
        ));
    }
    view.addItem(&subitem(mtm, "Appearance", &appearance));
    let themes = menu(mtm, "Theme");
    for style in Style::ALL {
        themes.addItem(&item(
            mtm,
            &target,
            style.name(),
            "",
            NSEventModifierFlags::empty(),
            Action::Theme(style),
        ));
    }
    view.addItem(&subitem(mtm, "Theme", &themes));
    let merge = menu(mtm, "Merge Items Smaller Than");
    for (k, title) in MERGE_NAMES.iter().enumerate() {
        merge.addItem(&item(
            mtm,
            &target,
            title,
            "",
            NSEventModifierFlags::empty(),
            Action::Merge(k),
        ));
    }
    view.addItem(&subitem(mtm, "Merge Items Smaller Than", &merge));
    view.addItem(&separator(mtm));
    view.addItem(&item(
        mtm,
        &target,
        "Enter Full Screen",
        "f",
        NSEventModifierFlags::Command | NSEventModifierFlags::Control,
        Action::Fullscreen,
    ));
    top(mtm, &bar, "View", &view);

    // Window
    let window = menu(mtm, "Window");
    window.addItem(&stock(
        mtm,
        "Minimize",
        Some(sel!(performMiniaturize:)),
        "m",
        NSEventModifierFlags::Command,
    ));
    window.addItem(&stock(
        mtm,
        "Zoom",
        Some(sel!(performZoom:)),
        "",
        NSEventModifierFlags::empty(),
    ));
    top(mtm, &bar, "Window", &window);

    // Help
    let help = menu(mtm, "Help");
    help.addItem(&item(
        mtm,
        &target,
        &format!("{NAME} Documentation"),
        "",
        NSEventModifierFlags::empty(),
        Action::Documentation,
    ));
    help.addItem(&item(
        mtm,
        &target,
        "Ask a Question",
        "",
        NSEventModifierFlags::empty(),
        Action::Ask,
    ));
    help.addItem(&item(
        mtm,
        &target,
        "Report a Problem…",
        "",
        NSEventModifierFlags::empty(),
        Action::Report,
    ));
    top(mtm, &bar, "Help", &help);

    BAR.with_borrow_mut(|built| *built = Some(bar.clone()));
    app.setMainMenu(Some(&bar));
    app.setServicesMenu(Some(&services));
    app.setWindowsMenu(Some(&window));
    if let Some(image) = app_image(mtm) {
        app.setApplicationIconImage(Some(&image));
    }
}

/// A menu, with its items enabled and disabled by hand rather than by the
/// system's guess.
fn menu(mtm: MainThreadMarker, title: &str) -> Retained<NSMenu> {
    let menu = NSMenu::initWithTitle(mtm.alloc(), &NSString::from_str(title));
    menu.setAutoenablesItems(false);
    menu
}

fn separator(mtm: MainThreadMarker) -> Retained<NSMenuItem> {
    NSMenuItem::separatorItem(mtm)
}

/// An item that does something of snout's own: it asks the target for it.
#[allow(clippy::too_many_arguments)]
fn item(
    mtm: MainThreadMarker,
    target: &Target,
    title: &str,
    key: &str,
    flags: NSEventModifierFlags,
    action: Action,
) -> Retained<NSMenuItem> {
    unsafe {
        let item = NSMenuItem::initWithTitle_action_keyEquivalent(
            mtm.alloc(),
            &NSString::from_str(title),
            Some(sel!(choose:)),
            &NSString::from_str(key),
        );
        item.setKeyEquivalentModifierMask(flags);
        item.setTag(REGISTRY.with_borrow(|r| r.len()) as isize);
        REGISTRY.with_borrow_mut(|r| r.push(action));
        let target: &AnyObject = target;
        item.setTarget(Some(target));
        ITEMS.with_borrow_mut(|items| items.push((action, item.clone())));
        item
    }
}

/// An item macOS does itself — hiding, quitting, minimizing — by the message
/// it is sent along the responder chain.
fn stock(
    mtm: MainThreadMarker,
    title: &str,
    action: Option<Sel>,
    key: &str,
    flags: NSEventModifierFlags,
) -> Retained<NSMenuItem> {
    unsafe {
        let item = NSMenuItem::initWithTitle_action_keyEquivalent(
            mtm.alloc(),
            &NSString::from_str(title),
            action,
            &NSString::from_str(key),
        );
        item.setKeyEquivalentModifierMask(flags);
        item
    }
}

/// A menu of the bar: a title with a menu under it.
fn top(mtm: MainThreadMarker, bar: &NSMenu, title: &str, submenu: &NSMenu) {
    let item = NSMenuItem::new(mtm);
    item.setTitle(&NSString::from_str(title));
    item.setSubmenu(Some(submenu));
    bar.addItem(&item);
}

/// A menu inside a menu.
fn subitem(mtm: MainThreadMarker, title: &str, submenu: &NSMenu) -> Retained<NSMenuItem> {
    let item = NSMenuItem::new(mtm);
    item.setTitle(&NSString::from_str(title));
    item.setSubmenu(Some(submenu));
    item
}

/// The app mark as an image the system shows: in the Dock, in the switcher,
/// in the About panel. Drawn by the same code as the icon of the bundle.
fn app_image(mtm: MainThreadMarker) -> Option<Retained<NSImage>> {
    let rgba = crate::icon::render(512);
    let (w, h) = (rgba.width as isize, rgba.height as isize);
    let side = 128.0;
    unsafe {
        let rep = NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            mtm.alloc::<NSBitmapImageRep>(),
            std::ptr::null_mut(),
            w,
            h,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            w * 4,
            32,
        )?;
        std::ptr::copy_nonoverlapping(rgba.pixels.as_ptr(), rep.bitmapData(), rgba.pixels.len());
        rep.setSize(NSSize::new(side, side));
        let image = NSImage::initWithSize(mtm.alloc(), NSSize::new(side, side));
        image.addRepresentation(&rep);
        Some(image)
    }
}

/// What the items chosen since the last frame ask for.
pub fn take() -> Vec<Action> {
    PENDING.with_borrow_mut(std::mem::take)
}

/// Every item of a menu and of the menus in it, as where it is — the titles
/// from the bar down to it — and the item.
fn walk(menu: &NSMenu, path: &str, of: &mut impl FnMut(&str, &NSMenuItem)) {
    for item in menu.itemArray().iter() {
        let title = item.title().to_string();
        let at = if path.is_empty() {
            title
        } else {
            format!("{path} > {title}")
        };
        match item.submenu() {
            Some(sub) => walk(&sub, &at, of),
            None => of(&at, &item),
        }
    }
}

/// The items of the menu bar the application shows that answer a key, each
/// as where it is.
pub fn keyed() -> Vec<String> {
    let Some(mtm) = MainThreadMarker::new() else {
        return Vec::new();
    };
    let app = NSApplication::sharedApplication(mtm);
    let Some(bar) = app.mainMenu() else {
        return Vec::new();
    };
    let mut keyed = Vec::new();
    walk(&bar, "", &mut |at, item| {
        if item.keyEquivalent().length() > 0 {
            keyed.push(at.to_owned());
        }
    });
    keyed
}

/// Put the menu bar right after a frame: the ticks, the enabled state, and
/// the one title that changes. Only when something has changed.
pub fn sync(app: &App, ctx: &egui::Context) {
    if ITEMS.with(|items| items.borrow().is_empty()) {
        return;
    }
    let state = State {
        typing: app.typing(ctx),
        show_files: app.show_files,
        show_free: app.show_free,
        sidebar_hidden: app.sidebar_hidden,
        appearance: app.theme,
        style: app.style,
        merge: MERGE
            .iter()
            .position(|&v| (v - app.tiny_px).abs() < 0.5)
            .unwrap_or(2),
        fullscreen: ctx.input(|i| i.viewport().fullscreen.unwrap_or(false)),
        located: !app.roots.is_empty(),
        scanning: app.any_scanning(),
        guarded: crate::app::selftest::in_a_window(),
    };
    if SHOWN.with(|shown| shown.borrow().as_ref() == Some(&state)) {
        return;
    }
    SHOWN.with_borrow_mut(|shown| *shown = Some(state.clone()));
    ITEMS.with_borrow(|items| {
        for (action, item) in items {
            let (enabled, on) = state_of(*action, &state);
            item.setEnabled(enabled);
            if let Some(on) = on {
                item.setState(if on {
                    NSControlStateValueOn
                } else {
                    NSControlStateValueOff
                });
            }
            if let Some(key) = key_of(*action) {
                item.setKeyEquivalent(&NSString::from_str(if state.typing { key } else { "" }));
            }
            if *action == Action::Fullscreen {
                item.setTitle(&NSString::from_str(if state.fullscreen {
                    "Exit Full Screen"
                } else {
                    "Enter Full Screen"
                }));
            }
        }
    });
    // While a check runs in a window, the bar shows nothing: the check has
    // the keyboard, and the keys of whoever is at the Mac must meet no item.
    // An item does not act while a check runs (`Target::choose`), so a key an
    // item answers would be taken off the window and change nothing — ⌃⌘S,
    // for one. Taking the keys off the items instead is not enough: the
    // system gives its own items, dictation and the emoji picker, their keys
    // back at once, and adds more of them while the run lasts.
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let shown = if state.guarded {
        Some(BLANK.with_borrow_mut(|blank| blank.get_or_insert_with(|| menu(mtm, "")).clone()))
    } else {
        BAR.with_borrow(|bar| bar.clone())
    };
    if let Some(shown) = shown {
        NSApplication::sharedApplication(mtm).setMainMenu(Some(&shown));
    }
}

/// The key an Edit item carries — while a text field has the keyboard, and
/// only then. macOS gives the menu a key before the window sees it, even when
/// the item that carries it is greyed out: a greyed-out *Copy* would take ⌘C
/// from the map for good.
fn key_of(action: Action) -> Option<&'static str> {
    match action {
        Action::Undo | Action::Redo => Some("z"),
        Action::Cut => Some("x"),
        Action::Copy => Some("c"),
        Action::Paste => Some("v"),
        Action::SelectAll => Some("a"),
        _ => None,
    }
}

/// Whether an item can be chosen now, and — for one that can be ticked —
/// whether it is.
fn state_of(action: Action, state: &State) -> (bool, Option<bool>) {
    match action {
        Action::Undo
        | Action::Redo
        | Action::Cut
        | Action::Copy
        | Action::Paste
        | Action::SelectAll => (state.typing, None),
        Action::Rescan => (state.located && !state.typing, None),
        Action::StopScan => (state.scanning && !state.typing, None),
        Action::ShowFiles => (true, Some(state.show_files)),
        Action::ShowFree => (true, Some(state.show_free)),
        Action::Sidebar => (true, Some(!state.sidebar_hidden)),
        Action::Appearance(mode) => (true, Some(state.appearance == mode)),
        Action::Theme(style) => (true, Some(state.style == style)),
        Action::Merge(k) => (true, Some(state.merge == k)),
        _ => (true, None),
    }
}

/// The About panel, with snout's name, version and icon.
pub fn show_about() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let app = NSApplication::sharedApplication(mtm);
    let name = NSString::from_str(NAME);
    let version = NSString::from_str(VERSION);
    let licence = NSString::from_str("MIT licence");
    let options = unsafe {
        NSDictionary::from_slices(
            &[
                NSAboutPanelOptionApplicationName,
                NSAboutPanelOptionApplicationVersion,
                NSAboutPanelOptionVersion,
            ],
            &[&*name as &AnyObject, &*version, &*licence],
        )
    };
    unsafe { app.orderFrontStandardAboutPanelWithOptions(&options) };
}

/// Open a page in the default browser.
pub fn open(url: &str) {
    let Some(url) = NSURL::URLWithString(&NSString::from_str(url)) else {
        return;
    };
    NSWorkspace::sharedWorkspace().openURL(&url);
}

pub fn documentation() {
    open(DOCS);
}

pub fn ask() {
    open(ASK);
}

pub fn report() {
    open(ISSUES);
}

/// The titles of the menus in the bar as it was built, and of the items in
/// each — for a check to read: while one runs in a window, the bar the
/// application shows is empty.
pub fn outline() -> Vec<(String, Vec<String>)> {
    let Some(bar) = BAR.with_borrow(|bar| bar.clone()) else {
        return Vec::new();
    };
    bar.itemArray()
        .iter()
        .map(|top| {
            let title = top.title().to_string();
            let items = top
                .submenu()
                .map(|menu| {
                    menu.itemArray()
                        .iter()
                        .filter(|item| !item.isSeparatorItem())
                        .map(|item| item.title().to_string())
                        .collect()
                })
                .unwrap_or_default();
            (title, items)
        })
        .collect()
}

/// Whether an item can be chosen now.
pub fn enabled(action: Action) -> bool {
    ITEMS
        .with_borrow(|items| {
            items
                .iter()
                .find(|(a, _)| *a == action)
                .map(|(_, item)| item.isEnabled())
        })
        .unwrap_or(false)
}

/// Choose the item called `title`, as a click on it would: the message it
/// carries goes to the one it is aimed at. `false` when there is no such item.
pub fn click(title: &str) -> bool {
    let Some(mtm) = MainThreadMarker::new() else {
        return false;
    };
    let app = NSApplication::sharedApplication(mtm);
    let Some(bar) = BAR.with_borrow(|bar| bar.clone()) else {
        return false;
    };
    let title = NSString::from_str(title);
    for top in bar.itemArray().iter() {
        let Some(menu) = top.submenu() else {
            continue;
        };
        for item in menu.itemArray().iter() {
            if item.title() == title {
                let Some(action) = item.action() else {
                    return false;
                };
                // an item acts while a check runs only when the check chooses it
                CLICKING.with(|c| c.set(true));
                unsafe {
                    app.sendAction_to_from(action, item.target().as_deref(), Some(&*item));
                }
                CLICKING.with(|c| c.set(false));
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> State {
        State {
            typing: false,
            show_files: true,
            show_free: false,
            sidebar_hidden: false,
            appearance: ThemeMode::System,
            style: Style::System,
            merge: 2,
            fullscreen: false,
            located: true,
            scanning: false,
            guarded: false,
        }
    }

    const EDITING: [Action; 6] = [
        Action::Undo,
        Action::Redo,
        Action::Cut,
        Action::Copy,
        Action::Paste,
        Action::SelectAll,
    ];

    #[test]
    fn the_edit_items_live_only_while_a_field_has_the_keyboard() {
        for action in EDITING {
            assert_eq!(state_of(action, &state()), (false, None));
            let mut typing = state();
            typing.typing = true;
            assert_eq!(state_of(action, &typing), (true, None), "{action:?}");
        }
    }

    #[test]
    fn the_edit_items_carry_their_keys_and_no_other_item_carries_them() {
        for (action, key) in [
            (Action::Undo, "z"),
            (Action::Redo, "z"),
            (Action::Cut, "x"),
            (Action::Copy, "c"),
            (Action::Paste, "v"),
            (Action::SelectAll, "a"),
        ] {
            assert_eq!(key_of(action), Some(key));
        }
        for action in [
            Action::About,
            Action::Rescan,
            Action::StopScan,
            Action::Close,
            Action::Fullscreen,
            Action::ShowFiles,
            Action::ShowFree,
            Action::Sidebar,
            Action::Appearance(ThemeMode::Dark),
            Action::Theme(Style::Ocean),
            Action::Merge(0),
            Action::Documentation,
            Action::Ask,
            Action::Report,
        ] {
            assert_eq!(key_of(action), None, "{action:?}");
        }
    }

    #[test]
    fn what_the_view_items_tick() {
        let mut s = state();
        assert_eq!(state_of(Action::ShowFiles, &s), (true, Some(true)));
        assert_eq!(state_of(Action::ShowFree, &s), (true, Some(false)));
        assert_eq!(state_of(Action::Sidebar, &s), (true, Some(true)));
        assert_eq!(
            state_of(Action::Appearance(ThemeMode::System), &s),
            (true, Some(true))
        );
        assert_eq!(
            state_of(Action::Appearance(ThemeMode::Dark), &s),
            (true, Some(false))
        );
        assert_eq!(state_of(Action::Merge(2), &s), (true, Some(true)));
        assert_eq!(state_of(Action::Merge(0), &s), (true, Some(false)));
        s.style = Style::Ocean;
        assert_eq!(
            state_of(Action::Theme(Style::Ocean), &s),
            (true, Some(true))
        );
        assert_eq!(
            state_of(Action::Theme(Style::System), &s),
            (true, Some(false))
        );
        s.sidebar_hidden = true;
        assert_eq!(state_of(Action::Sidebar, &s), (true, Some(false)));
    }

    #[test]
    fn a_rescan_needs_a_location_and_no_field_in_use() {
        let mut s = state();
        assert_eq!(state_of(Action::Rescan, &s), (true, None));
        s.typing = true;
        assert_eq!(state_of(Action::Rescan, &s), (false, None));
        s.typing = false;
        s.located = false;
        assert_eq!(state_of(Action::Rescan, &s), (false, None));
    }

    #[test]
    fn a_stop_lives_only_while_a_scan_runs() {
        let mut s = state();
        assert_eq!(state_of(Action::StopScan, &s), (false, None));
        s.scanning = true;
        assert_eq!(state_of(Action::StopScan, &s), (true, None));
        s.typing = true;
        assert_eq!(state_of(Action::StopScan, &s), (false, None));
    }
}
