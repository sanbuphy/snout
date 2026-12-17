//! The controls of macOS, drawn on egui's painter with the system's measures
//! and the system's own symbols: a push button, a toolbar item, a segmented
//! control, a text field's frame, a tooltip, a menu's frame.

use eframe::egui;
use egui::{
    Color32, ColorImage, FontId, Painter, Pos2, Rect, Response, Role, Sense, Stroke, TextureHandle,
    TextureOptions, Vec2,
};

use crate::a11y;
use crate::platform::{self, Weight};
use crate::theme::{self, metrics, num, palette_for, semibold, Palette};

thread_local! {
    /// Where the pointer is while the interface is being recorded for a
    /// picture (`--showcase`), which has no mouse of its own: a hover, and
    /// the cursor drawn on top, come from here. Empty whenever the app is
    /// used.
    static DEMO_POINTER: std::cell::Cell<Option<Pos2>> = const { std::cell::Cell::new(None) };
}

thread_local! {
    /// The rings of the keyboard drawn this frame: where the control that has
    /// it lies, and the rounding of its corners. They are painted over
    /// everything once the frame is drawn (`paint_focus`).
    static RINGS: std::cell::RefCell<Vec<(Rect, f32)>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// whether the control that has the keyboard shows it its own way
    static RINGS_SHOWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    /// The last stop Tab comes to, as the frame is drawn: its id and the layer
    /// it is on. None until the first one is drawn (`stops_begin`).
    static LAST_STOP: std::cell::Cell<Option<(egui::Id, egui::LayerId)>> =
        const { std::cell::Cell::new(None) };
}

/// The frame begins, and no stop has been drawn yet (`App::offer_map`, just
/// before the map is registered as the first).
pub fn stops_begin() {
    LAST_STOP.set(None);
}

/// `id` is a stop Tab comes to: the last one drawn is the last in the window.
fn stop(ui: &egui::Ui, id: egui::Id) {
    LAST_STOP.set(Some((id, ui.layer_id())));
}

/// The last stop drawn is registered again as the last one. The map is the
/// first stop, registered as the frame begins (`App::offer_map`), but its
/// widget is drawn after everything else and registers it again there, as the
/// last: so Shift+Tab from the map would come back to the map. This is called
/// right after that, and puts the last control back where it was.
pub fn last_stop(ctx: &egui::Context) {
    if let Some((id, layer)) = LAST_STOP.get() {
        ctx.memory_mut(|m| m.interested_in_focus(id, layer));
    }
}

/// `resp` is a stop Tab comes to. While the keyboard is on it, the system's
/// focus ring goes round it — a little outside it, off its border — and as the
/// keyboard comes to it, it is scrolled into view. Where the ring is, is said
/// for a check. A control that is no stop (one that cannot be used now, a row
/// of a list the keyboard is not on) does not call this.
pub fn focus_ring(ui: &egui::Ui, resp: &Response, radius: f32) {
    stop(ui, resp.id);
    if !ui.ctx().memory(|m| m.has_focus(resp.id)) {
        return;
    }
    if resp.gained_focus() {
        resp.scroll_to_me(Some(egui::Align::Center));
    }
    crate::app::hit("focus-ring", resp.rect);
    RINGS.with(|r| r.borrow_mut().push((resp.rect, radius)));
}

/// The same ring round a rectangle — for a button of a dialog, which keeps
/// its own place for the keyboard.
pub fn ring(rect: Rect, radius: f32) {
    RINGS.with(|r| r.borrow_mut().push((rect, radius)));
}

/// The control that has the keyboard shows it its own way — a field with a
/// glow, the map with its ringed cell: no ring is drawn round it, and none is
/// drawn in its place.
pub fn focus_shown() {
    RINGS_SHOWN.with(|s| s.set(true));
}

/// The rings of the keyboard, over everything drawn in the frame. A control
/// that has the keyboard and shows it in no way of its own — the toolkit's
/// own, a splitter — gets the ring there.
pub fn paint_focus(ctx: &egui::Context) {
    let rings: Vec<(Rect, f32)> = RINGS.with(|r| std::mem::take(&mut *r.borrow_mut()));
    let mut rings: Vec<(Rect, f32)> = rings
        .into_iter()
        .filter(|(r, _)| *r != Rect::NOTHING)
        .collect();
    if rings.is_empty() && RINGS_SHOWN.with(|s| !s.get()) {
        let focused = ctx.memory(|m| m.focused());
        if let Some(resp) = focused.and_then(|id| ctx.read_response(id)) {
            crate::app::hit("focus-ring", resp.rect);
            rings.push((resp.rect, metrics::CORNER));
        }
    }
    RINGS_SHOWN.with(|s| s.set(false));
    if rings.is_empty() {
        return;
    }
    let pal = palette_for(ctx.global_style().visuals.dark_mode);
    let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("focus-ring"));
    let p = egui::Painter::new(ctx.clone(), layer, ctx.content_rect());
    for (rect, radius) in rings {
        p.rect_stroke(
            rect.expand(3.0),
            radius + 3.0,
            Stroke::new(3.0_f32, pal.focus_ring),
            egui::StrokeKind::Middle,
        );
    }
}

/// Whether `ids[k]` is the stop the keyboard comes to among `ids` — a list of
/// rows, a row of chips: the one the keyboard is on, or else the first.
pub fn is_stop(ctx: &egui::Context, ids: &[egui::Id], k: usize) -> bool {
    let on = |id: egui::Id| ctx.memory(|m| m.has_focus(id));
    ids.get(k).is_some_and(|&id| on(id)) || (k == 0 && !ids.iter().any(|&id| on(id)))
}

thread_local! {
    /// The lists drawn this frame that are one stop for the keyboard — the
    /// rows of a list, the chips of a row of them — as `one_stop` is told of
    /// them: whether the arrow along them is the horizontal one, and their
    /// ids in order. `App` takes them when the frame is drawn.
    static GROUPS: std::cell::RefCell<Vec<(bool, Vec<egui::Id>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// One stop for the keyboard among many controls — the rows of a list, the
/// chips of a row of them, the segments of a segmented control — made with
/// `is_stop`. Tab comes to the first, or to the one the keyboard is on, and
/// goes on from there. The arrow along them is `App`'s, which takes the
/// keyboard from one to the next (`App::handle_keys`).
pub fn one_stop(ids: &[egui::Id], horizontal: bool) {
    GROUPS.with(|g| g.borrow_mut().push((horizontal, ids.to_vec())));
}

/// The lists the frame drew, in the order it drew them — and none left for
/// the next.
pub fn take_groups() -> Vec<(bool, Vec<egui::Id>)> {
    GROUPS.with(|g| std::mem::take(&mut *g.borrow_mut()))
}

/// What a panel shows, in a `Ui` with an id of its own. The toolkit makes a
/// widget's id from its panel's place among the others in the window: hiding
/// the sidebar, or the legend's coming back, would change the id of every
/// control after it — and the keyboard is kept by id. With this a control is
/// the same control wherever its panel is drawn.
pub fn own(ui: &mut egui::Ui, id: &'static str, contents: impl FnOnce(&mut egui::Ui)) {
    ui.scope_builder(
        egui::UiBuilder::new().scope_id(egui::Id::unique(id)),
        contents,
    );
}

/// No stop for the keyboard: a thing that only the pointer or the toolkit's
/// own keys reach — the sheet under a popup, an item of a menu, a row of the
/// contents browser.
pub fn no_stop(ctx: &egui::Context, resp: &Response) {
    ctx.memory_mut(|m| m.ignore_focus(resp.id));
}

/// Move the pointer a recording works with; `None` leaves the real one in
/// charge.
pub fn set_demo_pointer(pos: Option<Pos2>) {
    DEMO_POINTER.with(|p| p.set(pos));
}

/// Where the pointer is while a recording moves it.
pub fn demo_pointer() -> Option<Pos2> {
    DEMO_POINTER.with(|p| p.get())
}

/// Whether a pointer at `pos` reaches `rect` on `layer`, judged the way egui
/// judges the real one: whatever is on top, where the pointer is, comes
/// first — the shield behind a context menu or a dialog, a window.
fn reaches(ctx: &egui::Context, layer: egui::LayerId, rect: Rect, pos: Pos2) -> bool {
    rect.contains(pos) && ctx.layer_id_at(pos) == Some(layer)
}

/// Whether the pointer is over `resp` — the real one, or the one a recording
/// moves, when nothing is in the way.
pub fn hovered(resp: &Response) -> bool {
    resp.hovered()
        || demo_pointer().is_some_and(|p| reaches(&resp.ctx, resp.layer_id, resp.interact_rect, p))
}

/// Where the pointer is over `resp`: the real one, or the one a recording
/// moves.
pub fn hover_pos(resp: &Response) -> Option<Pos2> {
    resp.hover_pos()
        .or_else(|| demo_pointer().filter(|_| hovered(resp)))
}

/// [`egui::Ui::rect_contains_pointer`], for the real pointer and for the one
/// a recording moves.
pub fn rect_contains_pointer(ui: &egui::Ui, rect: Rect) -> bool {
    ui.rect_contains_pointer(rect)
        || demo_pointer().is_some_and(|p| reaches(ui.ctx(), ui.layer_id(), rect, p))
}

/// A symbol of the system's set (SF Symbols), with the weight the system
/// draws it at in the same place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Sidebar,
    Back,
    Forward,
    Up,
    Search,
    Folder,
    Trash,
    Refresh,
    Close,
    List,
    Locate,
    Eye,
    Open,
    Disk,
    Copy,
    Home,
    Downloads,
    Documents,
    Applications,
    SortUp,
    SortDown,
    Check,
    Clear,
    Chevron,
    More,
}

impl Icon {
    fn symbol(self) -> (&'static str, Weight) {
        use platform::{BOLD, MEDIUM, REGULAR, SEMIBOLD};
        match self {
            Icon::Sidebar => ("sidebar.leading", MEDIUM),
            Icon::Back => ("chevron.backward", SEMIBOLD),
            Icon::Forward => ("chevron.forward", SEMIBOLD),
            Icon::Up => ("arrow.up", MEDIUM),
            Icon::Search => ("magnifyingglass", MEDIUM),
            Icon::Folder => ("folder", MEDIUM),
            Icon::Trash => ("trash", MEDIUM),
            Icon::Refresh => ("arrow.clockwise", MEDIUM),
            Icon::Close => ("xmark", SEMIBOLD),
            Icon::List => ("list.bullet", MEDIUM),
            Icon::Locate => ("scope", MEDIUM),
            Icon::Eye => ("eye", MEDIUM),
            Icon::Open => ("arrow.up.forward.app", MEDIUM),
            Icon::Disk => ("internaldrive", MEDIUM),
            Icon::Copy => ("doc.on.doc", MEDIUM),
            Icon::Home => ("house", MEDIUM),
            Icon::Downloads => ("arrow.down.circle", MEDIUM),
            Icon::Documents => ("doc.richtext", MEDIUM),
            Icon::Applications => ("square.grid.2x2", MEDIUM),
            Icon::SortUp => ("chevron.up", SEMIBOLD),
            Icon::SortDown => ("chevron.down", SEMIBOLD),
            Icon::Check => ("checkmark", BOLD),
            Icon::Clear => ("xmark.circle.fill", REGULAR),
            Icon::Chevron => ("chevron.right", SEMIBOLD),
            Icon::More => ("ellipsis", BOLD),
        }
    }
}

/// Paint the symbol for `icon` with its centre at `center`, drawn `points`
/// big — the size the system would give it. The texture is made once per size.
pub fn icon(p: &Painter, icon: Icon, center: Pos2, points: f32, color: Color32) {
    let (name, weight) = icon.symbol();
    let id = egui::Id::unique(("symbol", name, weight.to_bits(), points.to_bits()));
    match platform::texture(p.ctx(), id, name, points, weight) {
        Some((texture, size)) => {
            let rect = Rect::from_center_size(center, size);
            p.image(
                texture.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                color,
            );
        }
        None => {
            // a system without that symbol: a dot, so the control is still there
            p.circle_filled(center, (points * 0.22).max(1.5), color);
        }
    }
}

/// Text cut with an ellipsis so it fits `max_w` points (binary search on the
/// character count). `None` when not even a few characters fit.
pub fn fit_text(
    ctx: &egui::Context,
    text: &str,
    font: FontId,
    color: Color32,
    max_w: f32,
) -> Option<std::sync::Arc<egui::Galley>> {
    if text.is_empty() || max_w < 8.0 {
        return None;
    }
    let g = text_galley(ctx, text, &font, color);
    if g.size().x <= max_w {
        return Some(g);
    }
    let n = text.chars().count();
    let mut lo = 0usize; // leading characters kept by a candidate that fits
    let mut hi = n; // kept by one that does not
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if text_galley(ctx, &middle_cut(text, mid), &font, color)
            .size()
            .x
            <= max_w
        {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    if lo == 0 {
        return None;
    }
    Some(text_galley(ctx, &middle_cut(text, lo), &font, color))
}

/// How many characters to keep at the end of a name that gets cut in the
/// middle: enough to keep a file extension, otherwise a third, 1..=14.
fn tail_len(text: &str) -> usize {
    let n = text.chars().count();
    let ext = text
        .rfind('.')
        .filter(|&i| i > 0 && n - i <= 17)
        .map_or(0, |i| n - i);
    (n / 3).clamp(1, 14).max(ext)
}

/// `text` cut in the middle: its first `head` characters, an ellipsis, then
/// the last `tail_len` ones. The end of a name tells names apart better than
/// yet another shared prefix.
pub fn middle_cut(text: &str, head: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let tail = tail_len(text).min(n.saturating_sub(head).saturating_sub(1));
    let mut s: String = chars[..head.min(n)].iter().collect();
    s.push('\u{2026}');
    s.extend(chars[n - tail..].iter());
    s
}

/// Single-line text layout with explicit font and color.
pub fn text_galley(
    ctx: &egui::Context,
    text: &str,
    font: &FontId,
    color: Color32,
) -> std::sync::Arc<egui::Galley> {
    ctx.fonts_mut(|f| {
        f.layout_job(egui::text::LayoutJob::simple_singleline(
            text.to_owned(),
            font.clone(),
            color,
        ))
    })
}

/// The kinds a push button comes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// bordered, for everything that is not the way forward
    Regular,
    /// filled with the accent colour: the default button
    Accent,
    /// bordered, with its title in red: an action that cannot be undone, the
    /// way an alert offers it
    Destructive,
}

/// A push button of macOS, 24 pt tall: the text in the body size, 10 pt of
/// air on each side, and never less than `min_w` (52 pt by default) wide.
pub fn push_button_min(ui: &mut egui::Ui, text: &str, kind: Button, min_w: f32) -> Response {
    button(
        ui,
        text,
        kind,
        min_w,
        metrics::CONTROL,
        theme::size::BODY,
        20.0,
    )
}

/// A push button of macOS, 24 pt tall and the system's least width.
pub fn push_button(ui: &mut egui::Ui, text: &str, kind: Button) -> Response {
    push_button_min(ui, text, kind, 52.0)
}

/// The same button in the small size — 20 pt tall, its title a size smaller
/// — for a strip that is 24 pt tall: the status bar.
pub fn small_button(ui: &mut egui::Ui, text: &str, kind: Button) -> Response {
    button(
        ui,
        text,
        kind,
        44.0,
        metrics::CONTROL_SMALL,
        theme::size::CALL_OUT,
        16.0,
    )
}

/// A push button: `height` tall, its title in `text_size`, `pad` of air in
/// all, and never less than `min_w` wide. Called by its title, so that it is
/// the same widget whatever comes up around it — and the keyboard stays on
/// it.
fn button(
    ui: &mut egui::Ui,
    text: &str,
    kind: Button,
    min_w: f32,
    height: f32,
    text_size: f32,
    pad: f32,
) -> Response {
    let pal = palette_for(ui.visuals().dark_mode);
    let font = FontId::new(text_size, egui::FontFamily::Proportional);
    // no colour of its own: the title takes the one the button's kind gives
    // it below — white on the accent, red for what cannot be undone
    let g = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), Color32::PLACEHOLDER);
    let size = Vec2::new((g.size().x + pad).max(min_w), height);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let resp = ui.interact(
        rect,
        ui.make_persistent_id(("button", text)),
        Sense::click(),
    );
    // a button to a screen reader too, called what it says — and the default,
    // the way forward, is said to be that
    a11y::named(
        &resp,
        if kind == Button::Accent {
            Role::DefaultButton
        } else {
            Role::Button
        },
        text,
    );
    focus_ring(ui, &resp, metrics::CORNER);
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    // the fill first, the border after it: drawn together, an opaque fill
    // covers half of the border
    let p = ui.painter();
    let (fill, stroke, text) = button_colors(&pal, kind, &resp);
    p.rect_filled(rect, metrics::CORNER, fill);
    // the border just inside the button, where the system draws it
    p.rect_stroke(
        rect.shrink(0.5),
        metrics::CORNER - 0.5,
        stroke,
        egui::StrokeKind::Middle,
    );
    p.galley(rect.center() - g.size() / 2.0, g, text);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The same button, greyed out and inert while `enabled` is false.
pub fn push_button_if(
    ui: &mut egui::Ui,
    text: &str,
    kind: Button,
    enabled: bool,
    min_w: f32,
) -> Response {
    if enabled {
        return push_button_min(ui, text, kind, min_w);
    }
    let font = FontId::new(theme::size::BODY, egui::FontFamily::Proportional);
    let g = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER);
    let size = Vec2::new((g.size().x + 20.0).max(min_w), metrics::CONTROL);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    // to a screen reader a button still, said to be one that cannot be used now
    a11y::disabled(&resp, Role::Button, text);
    if ui.is_rect_visible(rect) {
        let pal = palette_for(ui.visuals().dark_mode);
        let p = ui.painter();
        p.rect_filled(rect, metrics::CORNER, quiet_fill(&pal));
        p.rect_stroke(
            rect.shrink(0.5),
            metrics::CORNER - 0.5,
            Stroke::new(1.0_f32, pal.border),
            egui::StrokeKind::Middle,
        );
        p.galley(rect.center() - g.size() / 2.0, g, pal.text_faint);
    }
    resp
}

fn button_colors(pal: &Palette, kind: Button, resp: &Response) -> (Color32, Stroke, Color32) {
    let over = hovered(resp);
    let down = over && resp.is_pointer_button_down_on();
    match kind {
        Button::Accent => {
            let fill = if down {
                pal.accent_active
            } else if over {
                pal.accent_hover
            } else {
                pal.accent
            };
            (fill, Stroke::NONE, pal.on_accent)
        }
        Button::Destructive => {
            let (fill, stroke, _) = button_colors(pal, Button::Regular, resp);
            (fill, stroke, pal.danger)
        }
        Button::Regular => {
            let fill = if down {
                pal.card_hover
            } else if over {
                hover_fill(pal)
            } else {
                quiet_fill(pal)
            };
            (fill, Stroke::new(1.0_f32, pal.border_strong), pal.text)
        }
    }
}

/// The fill of a bordered button at rest: a shade off the background.
pub fn quiet_fill(pal: &Palette) -> Color32 {
    if pal.dark {
        theme::white(28)
    } else {
        Color32::from_rgb(0xFE, 0xFE, 0xFE)
    }
}

/// The fill of a bordered button under the pointer.
pub fn hover_fill(pal: &Palette) -> Color32 {
    if pal.dark {
        theme::white(44)
    } else {
        Color32::from_rgb(0xF3, 0xF3, 0xF5)
    }
}

/// A toolbar item: a 32 × 28 pt target around a symbol, lit only under the
/// pointer, as the system's toolbar items are. `id` tells it apart from the
/// others where it is — it does not change when its name does, so that the
/// keyboard stays on it.
pub fn icon_button(
    ui: &mut egui::Ui,
    id: &'static str,
    icon: Icon,
    name: &str,
    enabled: bool,
    tooltip: &str,
) -> Response {
    toolbar_item(ui, id, icon, name, 15.0, enabled, tooltip)
}

pub fn toolbar_item(
    ui: &mut egui::Ui,
    id: &'static str,
    symbol: Icon,
    name: &str,
    points: f32,
    enabled: bool,
    tooltip: &str,
) -> Response {
    // one that cannot be used now is no stop for the keyboard either
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::CLICK
    };
    let (rect, _) = ui.allocate_exact_size(Vec2::new(32.0, 28.0), Sense::hover());
    let resp = ui.interact(rect, ui.make_persistent_id(("toolbar-item", id)), sense);
    // to a screen reader: a button called `name`, with the tip for what else
    // there is to say of it
    if enabled {
        a11y::named(&resp, Role::Button, name);
    } else {
        a11y::disabled(&resp, Role::Button, name);
    }
    a11y::described(ui, &resp, tooltip);
    if enabled {
        focus_ring(ui, &resp, metrics::CORNER);
    }
    if ui.is_rect_visible(rect) {
        let pal = palette_for(ui.visuals().dark_mode);
        let p = ui.painter_at(rect);
        if enabled {
            if resp.is_pointer_button_down_on() {
                p.rect_filled(rect, metrics::CORNER, pal.card_hover);
            } else if hovered(&resp) {
                p.rect_filled(rect, metrics::CORNER, pal.card);
            }
        }
        let color = if enabled { pal.text } else { pal.text_faint };
        icon(&p, symbol, rect.center(), points, color);
    }
    let resp = resp.on_hover_text(tooltip);
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// What a segment of a segmented control shows: a symbol, or a word.
#[derive(Clone, Copy)]
pub enum SegText<'a> {
    Symbol(Icon),
    Text(&'a str),
}

#[derive(Clone, Copy)]
pub struct Segment<'a> {
    pub content: SegText<'a>,
    /// what it is called — for a screen reader, which cannot read a symbol
    pub name: &'a str,
    pub selected: bool,
    pub enabled: bool,
    pub tooltip: &'a str,
}

/// A segmented control in the regular size: 24 pt tall, symbols at 14 pt,
/// text at 13 pt. `one_of` of a control whose segments are choices, one of
/// which is on. `group` is what the whole control is called — a screen reader
/// comes to the segments through it. Returns the segment that was clicked.
pub fn segmented(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    group: &str,
    one_of: bool,
    segments: &[Segment],
) -> Option<usize> {
    segment_control(
        ui,
        id_salt,
        group,
        one_of,
        segments,
        metrics::CONTROL,
        theme::size::BODY,
    )
}

/// The same in the small size: 20 pt tall, text at 11 pt.
pub fn small_segmented(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    group: &str,
    one_of: bool,
    segments: &[Segment],
) -> Option<usize> {
    segment_control(
        ui,
        id_salt,
        group,
        one_of,
        segments,
        metrics::CONTROL_SMALL,
        theme::size::SMALL,
    )
}

/// A row of segments in one bordered capsule, the chosen one lit. In the
/// tree a screen reader reads, the control is a node of its own — a group of
/// choices where they are choices, called as the control is — with the
/// segments under it.
fn segment_control(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    group: &str,
    one_of: bool,
    segments: &[Segment],
    height: f32,
    text_size: f32,
) -> Option<usize> {
    let font = FontId::new(text_size, egui::FontFamily::Proportional);
    let widths: Vec<f32> = segments
        .iter()
        .map(|seg| match seg.content {
            SegText::Symbol(_) => 32.0,
            SegText::Text(text) => {
                let w = ui
                    .painter()
                    .layout_no_wrap(text.to_owned(), font.clone(), Color32::PLACEHOLDER)
                    .size()
                    .x;
                (w + 20.0).max(32.0)
            }
        })
        .collect();
    let size = Vec2::new(widths.iter().sum::<f32>() + 4.0, height);
    let (rect, frame) = ui.allocate_exact_size(size, Sense::hover());
    if !ui.is_rect_visible(rect) {
        return None;
    }
    let pal = palette_for(ui.visuals().dark_mode);
    let p = ui.painter_at(rect);
    p.rect(
        rect,
        height / 2.0,
        pal.card,
        Stroke::new(1.0_f32, pal.border_strong),
        egui::StrokeKind::Middle,
    );
    let mut clicked = None;
    let inner_h = height - 4.0;
    let base = ui.scope_id().with(id_salt);
    // One stop for the keyboard, as a segmented control is: Tab comes to the
    // first segment that can be used — or to the one the keyboard is on —
    // and ← and → go along them
    let ids: Vec<egui::Id> = (0..segments.len())
        .filter(|&k| segments[k].enabled)
        .map(|k| base.with(k))
        .collect();
    // the control itself is a node, and the segments hang under it
    a11y::named(
        &frame,
        if one_of {
            Role::RadioGroup
        } else {
            Role::Group
        },
        group,
    );
    let row = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(base)
            .max_rect(rect)
            .accessibility_parent(frame.id),
    );
    let mut x = rect.left() + 2.0;
    for (k, seg) in segments.iter().enumerate() {
        let inner = Rect::from_min_size(
            Pos2::new(x, rect.top() + 2.0),
            Vec2::new(widths[k], inner_h),
        );
        x += widths[k];
        // one that cannot be used now is no stop for the keyboard either
        let at = ids.iter().position(|&id| id == base.with(k));
        let stop = seg.enabled && at.is_some_and(|at| is_stop(ui.ctx(), &ids, at));
        let sense = if stop { Sense::click() } else { Sense::CLICK };
        let resp = row.interact(inner, base.with(k), sense);
        // to a screen reader: a button, or one of the choices where the
        // control is one of several
        a11y::control(
            &resp,
            if one_of {
                Role::RadioButton
            } else {
                Role::Button
            },
            seg.enabled,
            one_of.then_some(seg.selected),
            seg.name,
        );
        a11y::described(ui, &resp, seg.tooltip);
        if seg.selected {
            let lit = if pal.dark {
                theme::white(48)
            } else {
                Color32::WHITE
            };
            p.rect_filled(inner, inner_h / 2.0, lit);
            if !pal.dark {
                p.rect_stroke(
                    inner,
                    inner_h / 2.0,
                    Stroke::new(1.0_f32, theme::black(26)),
                    egui::StrokeKind::Middle,
                );
            }
        } else if seg.enabled && hovered(&resp) && !resp.is_pointer_button_down_on() {
            p.rect_filled(inner, inner_h / 2.0, hover_fill(&pal));
        }
        let color = if seg.enabled {
            pal.text
        } else {
            pal.text_faint
        };
        match seg.content {
            SegText::Symbol(symbol) => icon(&p, symbol, inner.center(), 14.0, color),
            SegText::Text(text) => {
                let g = p.layout_no_wrap(text.to_owned(), font.clone(), color);
                p.galley(inner.center() - g.size() / 2.0, g, color);
            }
        }
        let resp = resp.on_hover_text(seg.tooltip);
        // the keyboard's ring round the segment it is on
        if stop {
            focus_ring(ui, &resp, inner_h / 2.0);
        }
        if resp.clicked() && seg.enabled {
            clicked = Some(k);
        }
        if seg.enabled {
            resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        }
    }
    one_stop(&ids, true);
    clicked
}

/// The background of a row in a source list: a neutral pill when selected, a
/// quiet tint under the pointer — in that order of precedence.
pub fn row_background(ui: &egui::Ui, rect: Rect, selected: bool, hovered: bool) {
    let pal = palette_for(ui.visuals().dark_mode);
    let p = ui.painter_at(rect);
    if selected {
        p.rect_filled(rect, 6.0, pal.selected_sidebar);
    } else if hovered {
        p.rect_filled(rect, 6.0, quiet_fill(&pal));
    }
}

fn quiet_border(pal: &Palette) -> Color32 {
    if pal.dark {
        theme::white(64)
    } else {
        theme::black(70)
    }
}

/// Where the text of a text field goes: the frame is drawn around it, and the
/// caller puts a frameless `TextEdit` inside the rect returned.
pub struct Field {
    /// the frame, clear of its hairline: what a popover is placed under
    pub rect: Rect,
    /// where the text goes
    pub inner: Rect,
}

/// What sits at the leading edge of a text field.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lead {
    None,
    /// a capsule with a magnifier: a search field
    Search,
    /// a capsule with any other symbol
    Icon(Icon),
}

/// The frame of a text field: its fill, a hairline, the accent colour all
/// round it while it has the focus.
pub fn field_frame(ui: &mut egui::Ui, id: egui::Id, size: Vec2, lead: Lead) -> Field {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    stop(ui, id);
    let pal = palette_for(ui.visuals().dark_mode);
    let focused = ui.memory(|m| m.has_focus(id));
    if focused {
        // the glow is how a field shows the keyboard is on it
        focus_shown();
    }
    let capsule = size.y / 2.0;
    let (rounding, lead_icon) = match lead {
        Lead::Search => (capsule, Some(Icon::Search)),
        Lead::Icon(icon) => (capsule, Some(icon)),
        Lead::None => (metrics::CORNER, None),
    };
    if ui.is_rect_visible(rect) {
        let p = ui.painter_at(rect);
        let fill = if pal.dark {
            theme::white(22)
        } else {
            theme::black(14)
        };
        let stroke = if focused {
            Stroke::new(3.0_f32, pal.accent.gamma_multiply(0.45))
        } else {
            Stroke::new(1.0_f32, quiet_border(&pal))
        };
        p.rect(rect, rounding, fill, stroke, egui::StrokeKind::Middle);
        if let Some(lead_icon) = lead_icon {
            icon(
                &p,
                lead_icon,
                Pos2::new(rect.left() + 12.0, rect.center().y),
                13.0,
                pal.text_weak,
            );
        }
    }
    let left = if lead == Lead::None { 9.0 } else { 24.0 };
    Field {
        rect: rect.shrink(1.0),
        inner: Rect::from_min_max(
            rect.min + Vec2::new(left, 0.0),
            Pos2::new(rect.right() - 8.0, rect.bottom()),
        ),
    }
}

/// A frameless single-line editor that fills `rect`, in the body size, showing
/// `hint` while it is empty, and called `name` for a screen reader.
pub fn text_edit(
    ui: &mut egui::Ui,
    rect: Rect,
    id: egui::Id,
    text: &mut String,
    hint: &str,
    name: &str,
) -> Response {
    text_edit_built(ui, rect, id, text, hint, name, false)
}

/// The same editor with `Tab` kept out of the toolkit's own focus order:
/// the window around the field reads that key itself and moves its own
/// keyboard on.
pub fn text_edit_tab_kept(
    ui: &mut egui::Ui,
    rect: Rect,
    id: egui::Id,
    text: &mut String,
    hint: &str,
    name: &str,
) -> Response {
    text_edit_built(ui, rect, id, text, hint, name, true)
}

fn text_edit_built(
    ui: &mut egui::Ui,
    rect: Rect,
    id: egui::Id,
    text: &mut String,
    hint: &str,
    name: &str,
    keep_tab: bool,
) -> Response {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(id)
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let resp = child.add(
        egui::TextEdit::singleline(text)
            // the id it was given: `field_frame` asks for the keyboard by it
            .id(id)
            // no box of its own: `field_frame` draws it; the text keeps
            // the field's inset
            .frame(egui::Frame::NONE.inner_margin(egui::epaint::Margin::symmetric(4, 2)))
            .desired_width(f32::INFINITY)
            .font(egui::FontId::new(
                theme::size::BODY,
                egui::FontFamily::Proportional,
            ))
            .hint_text(
                egui::RichText::new(hint)
                    .size(theme::size::BODY)
                    .color(palette_for(ui.visuals().dark_mode).text_faint),
            )
            .align(egui::Align2::LEFT_CENTER)
            .lock_focus(keep_tab),
    );
    resp.accessible_name(name)
}

/// The title of a group in a sidebar ("Favorites"): small, bold, quiet.
pub fn section_header(ui: &mut egui::Ui, title: &str) {
    let pal = palette_for(ui.visuals().dark_mode);
    let font = FontId::new(theme::size::SMALL, semibold());
    let g = ui
        .painter()
        .layout_no_wrap(title.to_owned(), font, pal.text_weak);
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), g.size().y + 14.0),
        Sense::hover(),
    );
    a11y::named(&resp, Role::SectionHeader, title);
    if ui.is_rect_visible(rect) {
        ui.painter().galley(
            Pos2::new(rect.left() + 12.0, rect.top() + 10.0),
            g,
            pal.text_weak,
        );
    }
}

/// A hairline.
pub fn separator(ui: &mut egui::Ui) {
    let pal = palette_for(ui.visuals().dark_mode);
    let rect = ui.available_rect_before_wrap();
    let y = (rect.top() + 0.5).round();
    ui.painter()
        .hline(rect.x_range(), y, Stroke::new(1.0_f32, pal.border));
    ui.add_space(1.0);
}

/// A volume's capacity as a thin bar: the accent colour for what is used, red
/// when the volume is nearly full.
/// The bar `usage_bar` draws, painted into `rect`.
pub fn paint_usage_bar(p: &Painter, rect: Rect, frac: f32) {
    let dark = p.ctx().global_style().visuals.dark_mode;
    let pal = palette_for(dark);
    let frac = frac.clamp(0.0, 1.0);
    let r = rect.height() / 2.0;
    p.rect_filled(rect, r, quiet_border(&pal));
    if frac > 0.0 {
        let fill = Rect::from_min_size(
            rect.min,
            Vec2::new((rect.width() * frac).max(rect.height()), rect.height()),
        );
        p.rect_filled(fill, r, if frac >= 0.92 { pal.danger } else { pal.accent });
    }
}

/// The app's own icon, `size` points tall, drawn once and kept.
pub fn app_icon(p: &Painter, center: Pos2, size: f32) {
    let ctx = p.ctx();
    let key = egui::Id::unique("app-icon");
    let handle = match ctx.data_mut(|d| d.get_temp::<TextureHandle>(key)) {
        Some(found) => found,
        None => {
            // as many pixels as the display has points under it
            let scale = ctx.pixels_per_point().max(1.0);
            let img = crate::icon::render((size * scale).ceil() as u32);
            let image = ColorImage::from_rgba_unmultiplied(
                [img.width as usize, img.height as usize],
                &img.pixels,
            );
            let made = ctx.load_texture("app-icon", image, TextureOptions::LINEAR);
            ctx.data_mut(|d| d.insert_temp(key, made.clone()));
            made
        }
    };
    p.image(
        handle.id(),
        Rect::from_center_size(center, Vec2::splat(size)),
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );
}

/// The box a menu, a popover or a list of results comes in: the content
/// colour, a hairline, a shadow that falls below it.
pub fn popup_frame(ui: &egui::Ui, margin: f32) -> egui::Frame {
    let pal = palette_for(ui.visuals().dark_mode);
    egui::Frame::popup(ui.style())
        .fill(pal.panel)
        .stroke(Stroke::new(1.0_f32, pal.border_strong))
        .corner_radius(metrics::CORNER_PANEL + 2.0)
        .shadow(egui::epaint::Shadow {
            offset: [0, 6],
            blur: 20,
            spread: 0,
            color: theme::black(if pal.dark { 150 } else { 45 }),
        })
        .inner_margin(inset(margin, margin))
}

/// The margin of a frame with a hairline. Since egui 0.31 a frame's stroke
/// takes a point of room of its own, inside the margin it used to share: this
/// hands that point back, so that a frame keeps the size it had.
pub fn inset(x: f32, y: f32) -> egui::epaint::Margin {
    egui::epaint::MarginF32::symmetric(x - 1.0, y - 1.0).into()
}

/// Paint over the corner of a rounded area that something square was drawn
/// into: `corner` is the square corner, `dir` points into the area (+1 or −1
/// per axis), `radius` the rounding that has to show again.
pub fn cover_corner(p: &Painter, corner: Pos2, dir: Vec2, radius: f32, color: Color32) {
    let mut mesh = egui::Mesh::default();
    let (dx, dy) = (dir.x.signum(), dir.y.signum());
    const STEPS: u32 = 8;
    let vertex = |pos| egui::epaint::Vertex {
        pos,
        uv: egui::epaint::WHITE_UV,
        color,
    };
    // points along the arc, from the vertical edge round to the horizontal one
    for i in 0..=STEPS {
        let a = (i as f32 / STEPS as f32) * std::f32::consts::FRAC_PI_2;
        mesh.vertices.push(vertex(
            corner + Vec2::new(dx * radius * (1.0 - a.cos()), dy * radius * (1.0 - a.sin())),
        ));
    }
    // a fan from the corner of the square covers what the rounding leaves free
    let tip = mesh.vertices.len() as u32;
    mesh.vertices.push(vertex(corner));
    for i in 0..STEPS {
        mesh.add_triangle(tip, i, i + 1);
    }
    p.add(egui::Shape::Mesh(mesh.into()));
}

// ---------------------------------------------------------------------------
// Tooltip

/// One line of a tooltip.
pub struct Tip {
    lines: Vec<TipLine>,
}

struct TipLine {
    text: String,
    size: f32,
    family: egui::FontFamily,
    tone: TipTone,
}

impl Tip {
    pub fn new() -> Self {
        Self { lines: Vec::new() }
    }

    pub fn title(mut self, text: impl Into<String>) -> Self {
        self.push(text, theme::size::CALL_OUT, semibold(), TipTone::Label);
        self
    }

    pub fn row(mut self, text: impl Into<String>) -> Self {
        self.push(
            text,
            theme::size::SMALL,
            egui::FontFamily::Proportional,
            TipTone::Secondary,
        );
        self
    }

    pub fn dim(mut self, text: impl Into<String>) -> Self {
        self.push(
            text,
            theme::size::SMALL,
            egui::FontFamily::Proportional,
            TipTone::Tertiary,
        );
        self
    }

    /// A size, a count: digits of one width.
    pub fn mono(mut self, text: impl Into<String>) -> Self {
        self.push(text, theme::size::SMALL, num(), TipTone::Label);
        self
    }

    fn push(
        &mut self,
        text: impl Into<String>,
        size: f32,
        family: egui::FontFamily,
        tone: TipTone,
    ) {
        self.lines.push(TipLine {
            text: text.into(),
            size,
            family,
            tone,
        });
    }

    /// Paint the tooltip next to `anchor`, kept inside `bounds`.
    pub fn paint(self, ctx: &egui::Context, painter: &Painter, anchor: Pos2, bounds: Rect) {
        let pal = palette_for(ctx.global_style().visuals.dark_mode);
        let mut w = 0.0f32;
        let mut h = 0.0f32;
        let galleys: Vec<_> = self
            .lines
            .iter()
            .map(|line| {
                let color = match line.tone {
                    TipTone::Label => pal.text,
                    TipTone::Secondary => pal.text_weak,
                    TipTone::Tertiary => pal.text_faint,
                };
                ctx.fonts_mut(|f| {
                    f.layout_job(egui::text::LayoutJob::simple_singleline(
                        line.text.clone(),
                        FontId::new(line.size, line.family.clone()),
                        color,
                    ))
                })
            })
            .collect();
        for g in &galleys {
            w = w.max(g.size().x);
            h += g.size().y + 2.0;
        }
        let pad = 8.0;
        let size = Vec2::new(w + pad * 2.0, h + pad * 2.0 - 2.0);
        let mut origin = anchor + Vec2::new(16.0, 18.0);
        if origin.x + size.x > bounds.right() - 2.0 {
            origin.x = anchor.x - size.x - 14.0;
        }
        if origin.y + size.y > bounds.bottom() - 2.0 {
            origin.y = anchor.y - size.y - 14.0;
        }
        let origin = Pos2::new(
            origin.x.max(bounds.left() + 2.0),
            origin.y.max(bounds.top() + 2.0),
        );
        let rect = Rect::from_min_size(origin, size);
        // the system's tooltip: a small opaque box with a hairline and a shadow
        let sh = rect.translate(Vec2::new(0.0, 4.0));
        painter.rect_filled(sh, 6.0, theme::black(if pal.dark { 110 } else { 40 }));
        let fill = if pal.dark {
            Color32::from_rgb(0x36, 0x36, 0x38)
        } else {
            Color32::from_rgb(0xF7, 0xF7, 0xF7)
        };
        painter.rect_filled(rect, 6.0, fill);
        painter.rect_stroke(
            rect,
            6.0,
            Stroke::new(1.0_f32, quiet_border(&pal)),
            egui::StrokeKind::Middle,
        );
        let mut y = rect.min.y + pad;
        for g in &galleys {
            // a galley drawn with its layout colours; this is only the fallback
            painter.galley(Pos2::new(rect.min.x + pad, y), g.clone(), pal.text);
            y += g.size().y + 2.0;
        }
    }
}

enum TipTone {
    Label,
    Secondary,
    Tertiary,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn middle_cut_keeps_the_end_and_the_extension() {
        assert_eq!(
            middle_cut("macbook-2025-08-10.sparseimage", 9),
            "macbook-2….sparseimage"
        );
        assert_eq!(
            middle_cut("Photos Library.photoslibrary", 7),
            "Photos ….photoslibrary"
        );
    }

    #[test]
    fn middle_cut_without_an_extension_keeps_a_third() {
        assert_eq!(middle_cut("Screen Recordings", 6), "Screen…dings");
        assert_eq!(middle_cut("Screen Recordings", 17), "Screen Recordings…");
        // a dot late in the name is not an extension
        assert_eq!(tail_len("a.verylongextensionname"), 7);
    }
}
