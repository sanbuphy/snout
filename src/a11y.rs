//! What snout tells macOS about its interface — for VoiceOver above all.
//!
//! The window is drawn here, every frame, as one image. The toolkit it is
//! drawn with carries AccessKit, and hands macOS the standard controls, the
//! text fields among them; what snout draws itself says nothing unless it is
//! told to. Every button, row and item drawn by hand is given a role and a
//! name here. The map, which has no text of its own, is given a list of what
//! is largest in view, with the way to the folder as a list. And the status
//! line and a dialog are said aloud as they come.
//!
//! None of this shows on screen, and none of it is built while no screen
//! reader is asking: [`ask`] is told once a frame whether one is, and every
//! helper here does nothing while none is — a frame costs what it did. The
//! self-test asks for the tree off screen and reads it — [`Tree`] — so what a
//! screen reader is *given* is checked. What VoiceOver makes of it is for
//! someone who uses VoiceOver to say: that is #5, and it cannot be closed
//! from here.

use std::cell::Cell;
use std::collections::HashMap;

use eframe::egui::{self, accesskit, Response, Role};

thread_local! {
    /// Whether a screen reader asked for the tree this frame.
    static ASKING: Cell<bool> = const { Cell::new(false) };
}

/// The node where what is said aloud is put — and where the frame asks
/// whether anyone is listening, since it is there anyway.
fn said_id() -> egui::Id {
    egui::Id::unique("snout-status")
}

/// Once a frame, before anything is named: whether a screen reader is asking
/// for the tree. The toolkit makes it only then, and says so here by making
/// the node of the status line or by making nothing.
pub fn ask(ctx: &egui::Context) {
    ASKING.set(
        ctx.accesskit_node_builder(said_id(), |node| node.set_role(Role::Status))
            .is_some(),
    );
}

/// Whether a screen reader is asking for the tree this frame.
pub fn asking() -> bool {
    ASKING.get()
}

/// The one the others are made of: of `role`, enabled or not, chosen or not
/// where that means something, and called `name`.
pub fn control(
    resp: &Response,
    role: Role,
    enabled: bool,
    on: Option<bool>,
    name: impl ToString,
) -> &Response {
    if !asking() {
        return resp;
    }
    let name = name.to_string();
    resp.widget_info(move || egui::WidgetInfo {
        role,
        enabled,
        selected: on,
        label: Some(name.clone()),
        ..egui::WidgetInfo::new(role)
    });
    resp
}

/// `resp` as a screen reader is to know it: of `role`, called `name`, and
/// enabled as it is.
pub fn named(resp: &Response, role: Role, name: impl ToString) -> &Response {
    control(resp, role, resp.enabled(), None, name)
}

/// The same, for one of several of which one is chosen, or a thing that is on
/// or off: a ticked menu item, a theme, a kind of file that is highlighted.
pub fn toggled(resp: &Response, role: Role, on: bool, name: impl ToString) -> &Response {
    control(resp, role, resp.enabled(), Some(on), name)
}

/// The same, of one that cannot be used now.
pub fn disabled(resp: &Response, role: Role, name: impl ToString) -> &Response {
    control(resp, role, false, None, name)
}

/// What else there is to say of it: where it leads, the key that does the same.
pub fn described<'a>(ui: &egui::Ui, resp: &'a Response, text: impl Into<String>) -> &'a Response {
    if !asking() {
        return resp;
    }
    let text = text.into();
    ui.ctx()
        .accesskit_node_builder(resp.id, move |node| node.set_description(text));
    resp
}

/// Whether a screen reader pressed it this frame. The toolkit turns that into
/// a click for a widget that senses clicks — but not into the pointer's
/// click, which is what a control that reads the keyboard itself waits for.
pub fn pressed(ui: &egui::Ui, resp: &Response) -> bool {
    asking()
        && ui
            .ctx()
            .input(|i| i.has_accesskit_action_request(resp.id, accesskit::Action::Click))
}

/// Whether it was chosen this frame: by the pointer's primary click, or by a
/// screen reader — and not by `Enter` or `Space`, which such a control reads
/// itself.
pub fn chosen(ui: &egui::Ui, resp: &Response) -> bool {
    resp.clicked_by(egui::PointerButton::Primary) || pressed(ui, resp)
}

/// Let a screen reader press it though the pointer cannot click it there: a
/// cell of the map is clicked through the map.
pub fn pressable<'a>(ui: &egui::Ui, resp: &'a Response) -> &'a Response {
    if !asking() {
        return resp;
    }
    ui.ctx().accesskit_node_builder(resp.id, |node| {
        node.add_action(accesskit::Action::Click);
    });
    resp
}

/// A thing that only catches the pointer's click — the invisible sheet under
/// a popup — is taken out of a screen reader's way: nothing to press there.
pub fn silent<'a>(ui: &egui::Ui, resp: &'a Response) -> &'a Response {
    if !asking() {
        return resp;
    }
    ui.ctx().accesskit_node_builder(resp.id, |node| {
        node.clear_actions();
    });
    resp
}

/// Words that are only painted — a title, a line of a first screen — as text
/// a screen reader can read: a node where the words are, nothing for the
/// pointer.
pub fn painted(
    ui: &mut egui::Ui,
    id_salt: impl egui::AsIdSalt,
    rect: egui::Rect,
    text: impl ToString,
    role: Role,
) {
    if !asking() {
        return;
    }
    let resp = ui.interact(rect, ui.make_persistent_id(id_salt), egui::Sense::hover());
    named(&resp, role, text);
}

/// Something to be said aloud as it comes — the status line as it changes. A
/// node of its own over `rect`, carrying `text` while there is one; macOS
/// announces it when the text is new.
pub fn said(
    ctx: &egui::Context,
    rect: egui::Rect,
    role: Role,
    live: accesskit::Live,
    text: Option<&str>,
) {
    if !asking() {
        return;
    }
    let text = text.map(str::to_owned);
    ctx.accesskit_node_builder(said_id(), move |node| {
        node.set_role(role);
        node.set_live(live);
        node.set_bounds(bounds(rect));
        if let Some(text) = text {
            node.set_label(text);
        } else {
            node.clear_label();
        }
    });
}

/// `rect` as the toolkit says where a node is: in points, from the top left.
fn bounds(rect: egui::Rect) -> accesskit::Rect {
    accesskit::Rect {
        x0: rect.min.x.into(),
        y0: rect.min.y.into(),
        x1: rect.max.x.into(),
        y1: rect.max.y.into(),
    }
}

/// A node of the tree, and where it lies: how deep, and which node it is.
pub type Placed<'a> = (usize, accesskit::NodeId, &'a accesskit::Node);

/// The tree of one frame as the toolkit hands it to macOS: every node, and
/// what is under what.
#[derive(Clone, Debug, Default)]
pub struct Tree {
    root: Option<accesskit::NodeId>,
    nodes: HashMap<accesskit::NodeId, accesskit::Node>,
}

impl Tree {
    pub fn of(update: &accesskit::TreeUpdate) -> Self {
        Self {
            root: update.tree.as_ref().map(|t| t.root),
            nodes: update.nodes.iter().cloned().collect(),
        }
    }

    /// How many nodes it holds.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Whether it holds nothing — no screen reader asked, or nothing was drawn.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// The nodes from the root down, each with how deep it lies.
    pub fn walk(&self) -> Vec<Placed<'_>> {
        fn go<'a>(
            nodes: &'a HashMap<accesskit::NodeId, accesskit::Node>,
            id: accesskit::NodeId,
            depth: usize,
            out: &mut Vec<Placed<'a>>,
        ) {
            let Some(node) = nodes.get(&id) else {
                return;
            };
            out.push((depth, id, node));
            for child in node.children() {
                go(nodes, *child, depth + 1, out);
            }
        }
        let mut out = Vec::new();
        if let Some(root) = self.root {
            go(&self.nodes, root, 0, &mut out);
        }
        out
    }

    /// What a node is called: its label; the text of a label; or, of a text
    /// field that is empty, the hint it shows.
    pub fn name(node: &accesskit::Node) -> Option<&str> {
        if let Some(label) = node.label().filter(|l| !l.is_empty()) {
            return Some(label);
        }
        if let Some(text) = node.value().filter(|t| !t.is_empty()) {
            return Some(text);
        }
        node.placeholder().filter(|p| !p.is_empty())
    }

    /// Whether a screen reader stops here to act or to choose: something to
    /// press, to type in, to pick from.
    pub fn interactive(node: &accesskit::Node) -> bool {
        node.supports_action(accesskit::Action::Click)
            || node.supports_action(accesskit::Action::Focus)
            || matches!(
                node.role(),
                Role::TextInput
                    | Role::SearchInput
                    | Role::MultilineTextInput
                    | Role::MenuItem
                    | Role::MenuItemCheckBox
                    | Role::MenuItemRadio
                    | Role::CheckBox
                    | Role::RadioButton
                    | Role::Link
                    | Role::Tab
                    | Role::Slider
                    | Role::ListItem
                    | Role::TreeItem
                    | Role::Dialog
                    | Role::AlertDialog
                    | Role::Menu
                    | Role::List
            )
    }

    /// The nodes a screen reader stops at that are not said right — with
    /// their role and where they are. A control that was never given a role
    /// and a name is in the tree all the same, as a thing of no role: with
    /// its tooltip for a name if it has one, and with nothing if not. So
    /// this finds every control drawn by hand that was forgotten — root
    /// excepted, which the system names.
    pub fn nameless(&self) -> Vec<(String, egui::Rect)> {
        self.walk()
            .into_iter()
            .filter(|(depth, _, node)| {
                *depth > 0
                    && Self::interactive(node)
                    // a scroll bar says what it is by its role, as a ruler does
                    && !matches!(node.role(), Role::ScrollBar)
                    && (node.role() == Role::Unknown || Self::name(node).is_none())
            })
            .filter_map(|(_, _, node)| {
                let b = node.bounds()?;
                Some((
                    format!("{:?}", node.role()),
                    egui::Rect::from_min_max(
                        egui::pos2(b.x0 as f32, b.y0 as f32),
                        egui::pos2(b.x1 as f32, b.y1 as f32),
                    ),
                ))
            })
            .collect()
    }

    /// The first node of `role` called `name`.
    pub fn find(&self, role: Role, name: &str) -> Option<Placed<'_>> {
        self.walk()
            .into_iter()
            .find(|(_, _, node)| node.role() == role && Self::name(node) == Some(name))
    }

    /// Whether a node of `role` called `name` is in the tree.
    pub fn has(&self, role: Role, name: &str) -> bool {
        self.find(role, name).is_some()
    }

    /// The nodes of `role`, from the root down.
    pub fn of_role(&self, role: Role) -> Vec<Placed<'_>> {
        self.walk()
            .into_iter()
            .filter(|(_, _, node)| node.role() == role)
            .collect()
    }

    /// The nodes of `role` whose name begins with `prefix`.
    pub fn starting(&self, role: Role, prefix: &str) -> Vec<Placed<'_>> {
        self.of_role(role)
            .into_iter()
            .filter(|(_, _, node)| Self::name(node).is_some_and(|n| n.starts_with(prefix)))
            .collect()
    }

    /// Whether `node` is in the tree under `root`.
    pub fn is_under(&self, root: accesskit::NodeId, node: accesskit::NodeId) -> bool {
        fn below(
            nodes: &HashMap<accesskit::NodeId, accesskit::Node>,
            at: accesskit::NodeId,
            want: accesskit::NodeId,
        ) -> bool {
            if at == want {
                return true;
            }
            nodes
                .get(&at)
                .is_some_and(|n| n.children().iter().any(|c| below(nodes, *c, want)))
        }
        below(&self.nodes, root, node)
    }

    /// Of the nodes looked for, those not in the tree — empty when all are.
    pub fn missing(&self, wanted: &[(Role, &str)]) -> String {
        wanted
            .iter()
            .filter(|(role, name)| !self.has(*role, name))
            .map(|(_, name)| *name)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// What macOS sends on when a screen reader presses a node: the toolkit makes
/// it a click on the widget there, if it senses clicks — and the widget reads
/// it itself otherwise ([`pressed`]).
pub fn press(id: accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(accesskit::ActionRequest {
        target_node: id,
        action: accesskit::Action::Click,
        data: None,
        target_tree: accesskit::TreeId::ROOT,
    })
}

/// What only the tests read of a tree.
impl Tree {
    /// The node of the widget `id`, if it has one — for the self-test, which
    /// says which control has the keyboard by the name it is given here.
    pub fn get(&self, id: egui::Id) -> Option<&accesskit::Node> {
        self.nodes.get(&id.accesskit_id())
    }
}

#[cfg(test)]
impl Tree {
    /// Every name in the tree, from the root down, in reading order.
    pub fn names(&self) -> Vec<String> {
        self.walk()
            .into_iter()
            .filter_map(|(_, _, node)| Self::name(node).map(str::to_owned))
            .collect()
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use eframe::egui;

    /// The tree after `n` frames off screen of the same thing, with the tree
    /// asked for, in a window 400 × 300. A popup drawn in a frame is a node of
    /// the tree only from the next frame on: give it two.
    pub fn frames(
        ctx: &egui::Context,
        n: usize,
        events: Vec<egui::Event>,
        mut run: impl FnMut(&mut egui::Ui),
    ) -> super::Tree {
        let mut tree = None;
        for _ in 0..n {
            tree = Some(frame(ctx, events.clone(), &mut run));
        }
        tree.expect("a frame")
    }

    /// One frame off screen, with the tree asked for, in a window 400 × 300.
    pub fn frame(
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        mut run: impl FnMut(&mut egui::Ui),
    ) -> super::Tree {
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(400.0, 300.0),
            )),
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw, |ui| {
            // as a frame of the app begins: is a screen reader asking?
            super::ask(ui.ctx());
            run(ui);
        });
        // the frame's textures are the renderer's to take, and there is none here
        out.textures_delta.clear();
        out.platform_output
            .accesskit_update
            .as_ref()
            .map(super::Tree::of)
            .expect("the tree is asked for")
    }

    /// [`frames`] without events, twice.
    pub fn twice(ctx: &egui::Context, run: impl FnMut(&mut egui::Ui)) -> super::Tree {
        frames(ctx, 2, vec![], run)
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{self, accesskit};

    use super::testing::twice;
    use super::{testing::frame, *};

    const SIZE: egui::Vec2 = egui::vec2(80.0, 24.0);

    /// A context with the tree asked for — by a screen reader, and by the
    /// frame, as every frame does.
    fn asked() -> egui::Context {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        ctx
    }

    fn click_at(pos: egui::Pos2) -> Vec<egui::Event> {
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            },
        ]
    }

    fn enter(pressed: bool) -> egui::Event {
        egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Default::default(),
        }
    }

    /// What macOS sends on when a screen reader presses a node.
    fn press(id: egui::Id) -> egui::Event {
        egui::Event::AccessKitActionRequest(accesskit::ActionRequest {
            target_node: id.accesskit_id(),
            action: accesskit::Action::Click,
            data: None,
            target_tree: accesskit::TreeId::ROOT,
        })
    }

    /// A button drawn by hand, as snout draws its own: a rectangle that
    /// senses clicks, named after. Its id, and whether it was chosen.
    fn hand_button(ui: &mut egui::Ui, name: &str) -> (egui::Id, bool) {
        let (rect, resp) = ui.allocate_exact_size(SIZE, egui::Sense::click());
        let id = resp.id;
        let _ = rect;
        let resp = named(&resp, Role::Button, name);
        described(ui, resp, "where it leads");
        (id, chosen(ui, resp))
    }

    /// A menu item as snout draws them: it waits for the pointer's own click,
    /// for the keyboard is read elsewhere.
    fn menu_item(ui: &mut egui::Ui) -> egui::Response {
        let (rect, resp) = ui.allocate_exact_size(SIZE, egui::Sense::click());
        let _ = rect;
        let resp = resp.on_hover_text("Zoom in");
        named(&resp, Role::MenuItem, "Zoom in");
        resp
    }

    #[test]
    fn a_control_drawn_by_hand_is_given_a_role_a_name_and_the_rest() {
        let ctx = asked();
        let tree = frame(&ctx, vec![], |ui| {
            hand_button(ui, "Back");
        });
        let (_, _, node) = tree.find(Role::Button, "Back").expect("the button");
        assert_eq!(node.label(), Some("Back"));
        assert_eq!(node.description(), Some("where it leads"));
        assert!(node.supports_action(accesskit::Action::Click));
        assert!(!node.is_disabled());
        assert_eq!(tree.names(), ["Back"]);
        assert!(tree.nameless().is_empty(), "{:?}", tree.nameless());
    }

    #[test]
    fn what_is_on_or_chosen_says_so() {
        let ctx = asked();
        let tree = frame(&ctx, vec![], |ui| {
            let (rect, resp) = ui.allocate_exact_size(SIZE, egui::Sense::click());
            let _ = rect;
            toggled(&resp, Role::MenuItemCheckBox, true, "Show Files");
        });
        let (_, _, node) = tree
            .find(Role::MenuItemCheckBox, "Show Files")
            .expect("the item");
        assert_eq!(node.toggled(), Some(accesskit::Toggled::True));
    }

    #[test]
    fn a_disabled_control_is_said_to_be() {
        let ctx = asked();
        let tree = frame(&ctx, vec![], |ui| {
            ui.add_enabled_ui(false, |ui| {
                hand_button(ui, "Back");
            });
        });
        let (_, _, node) = tree.find(Role::Button, "Back").expect("the button");
        assert!(node.is_disabled());
    }

    #[test]
    fn painted_words_are_text_a_screen_reader_reads_and_the_pointer_does_not_feel() {
        let ctx = asked();
        let tree = frame(&ctx, vec![], |ui| {
            painted(
                ui,
                "title",
                egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(100.0, 14.0)),
                "Favorites",
                Role::Label,
            );
        });
        let (_, _, node) = tree.find(Role::Label, "Favorites").expect("the words");
        assert_eq!(node.bounds().map(|b| b.x0), Some(10.0));
        assert!(!node.supports_action(accesskit::Action::Click));
    }

    #[test]
    fn a_screen_reader_presses_what_the_pointer_cannot_click() {
        let ctx = asked();
        let mut id = egui::Id::NULL;
        let tree = frame(&ctx, vec![], |ui| {
            let (rect, resp) = ui.allocate_exact_size(SIZE, egui::Sense::hover());
            id = resp.id;
            let _ = rect;
            named(&resp, Role::ListItem, "Users, 198.6 GiB");
            pressable(ui, &resp);
        });
        assert!(tree
            .get(id)
            .expect("the cell")
            .supports_action(accesskit::Action::Click));
        frame(&ctx, vec![press(id)], |ui| {
            let (rect, resp) = ui.allocate_exact_size(SIZE, egui::Sense::hover());
            let _ = rect;
            let resp = named(&resp, Role::ListItem, "Users, 198.6 GiB");
            assert!(pressed(ui, resp), "the press reaches the cell");
            assert!(chosen(ui, resp));
        });
    }

    #[test]
    fn a_control_that_waits_for_the_pointer_takes_a_screen_reader_too() {
        let ctx = asked();
        let mut id = egui::Id::NULL;
        frame(&ctx, vec![], |ui| {
            id = menu_item(ui).id;
        });
        // the pointer: a click on release
        frame(&ctx, click_at(egui::pos2(20.0, 10.0)), |ui| {
            let resp = menu_item(ui);
            assert!(resp.clicked_by(egui::PointerButton::Primary));
            assert!(chosen(ui, &resp));
        });
        // a screen reader's press: not the pointer's click, but a click
        frame(&ctx, vec![press(id)], |ui| {
            let resp = menu_item(ui);
            assert!(!resp.clicked_by(egui::PointerButton::Primary));
            assert!(resp.clicked(), "the toolkit makes it a click");
            assert!(pressed(ui, &resp));
            assert!(chosen(ui, &resp));
        });
        // the keyboard's Enter, with the control focused: not a choice — such
        // a control reads the keyboard itself
        frame(&ctx, vec![], |ui| {
            menu_item(ui).request_focus();
        });
        frame(&ctx, vec![enter(true)], |ui| {
            let resp = menu_item(ui);
            assert!(resp.has_focus());
            assert!(resp.clicked(), "the toolkit counts Enter a click");
            assert!(
                !chosen(ui, &resp),
                "a choice is the pointer's or a screen reader's"
            );
        });
    }

    #[test]
    fn a_menu_named_from_a_fixed_source_is_the_same_menu_every_frame() {
        // what a screen reader needs: a node it has come to is there still the
        // next frame. `Id::unique` hashes its source with seeds of its own —
        // the same source is the same id, every time
        let ctx = asked();
        let item_id = |source: &str| {
            twice(&ctx, |ui| {
                egui::Area::new(egui::Id::unique(source))
                    .order(egui::Order::Foreground)
                    .fixed_pos(egui::pos2(10.0, 10.0))
                    .role(Role::Menu)
                    .show(ui.ctx(), |ui| {
                        menu_item(ui);
                    });
            })
            .find(Role::MenuItem, "Zoom in")
            .expect("the item")
            .1
        };
        assert_eq!(item_id("menu"), item_id("menu"));
        assert_ne!(item_id("menu"), item_id("another menu"));
    }

    #[test]
    fn what_is_drawn_inside_a_menu_hangs_under_it() {
        let ctx = asked();
        let tree = twice(&ctx, |ui| {
            let id = egui::Id::unique("menu");
            egui::Area::new(id)
                .order(egui::Order::Foreground)
                .fixed_pos(egui::pos2(10.0, 10.0))
                .role(Role::Menu)
                .accessible_name("The menu of Users")
                .show(ui.ctx(), |ui| {
                    menu_item(ui);
                });
            // and is said aloud as it opens
            ui.ctx().accesskit_node_builder(id, |node| {
                node.set_live(accesskit::Live::Assertive);
            });
        });
        // the status line's node is there too: every frame asks of it first
        let walked: Vec<(usize, Role, Option<&str>)> = tree
            .walk()
            .into_iter()
            .filter(|(_, _, n)| n.role() != Role::Status)
            .map(|(d, _, n)| (d, n.role(), Tree::name(n)))
            .collect();
        assert_eq!(
            walked,
            vec![
                (0, Role::Window, None),
                (1, Role::GenericContainer, None),
                (1, Role::Menu, Some("The menu of Users")),
                (2, Role::MenuItem, Some("Zoom in")),
            ]
        );
        let (_, _, menu) = tree
            .find(Role::Menu, "The menu of Users")
            .expect("the menu");
        assert_eq!(menu.live(), Some(accesskit::Live::Assertive));
    }

    #[test]
    fn what_is_said_is_said_again_when_it_changes() {
        let ctx = asked();
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 280.0), egui::vec2(400.0, 20.0));
        fn said_now(ctx: &egui::Context, rect: egui::Rect, text: &str) -> Tree {
            frame(ctx, vec![], move |ui| {
                said(
                    ui.ctx(),
                    rect,
                    Role::Status,
                    accesskit::Live::Polite,
                    (!text.is_empty()).then_some(text),
                );
            })
        }
        fn status(tree: &Tree) -> Option<Placed<'_>> {
            tree.walk()
                .into_iter()
                .find(|(_, _, n)| n.role() == Role::Status)
        }
        let first = said_now(&ctx, rect, "");
        let (_, first_id, node) =
            status(&first).expect("a place for what is said, before anything is");
        assert_eq!(node.label(), None, "nothing to say yet");
        let then = said_now(&ctx, rect, "Scanned DemoDisk in 1.0 s");
        let (_, id, node) = status(&then).expect("the status");
        assert_eq!(id, first_id);
        assert_eq!(node.label(), Some("Scanned DemoDisk in 1.0 s"));
        assert_eq!(node.live(), Some(accesskit::Live::Polite));
        assert_eq!(node.bounds().map(|b| b.y0), Some(280.0));
    }

    #[test]
    fn a_control_that_was_never_named_is_found_by_what_it_lacks() {
        let ctx = asked();
        let tree = frame(&ctx, vec![], |ui| {
            hand_button(ui, "Back");
            ui.allocate_exact_size(SIZE, egui::Sense::click());
        });
        // in the tree all the same — as a thing of no role and no name
        assert_eq!(tree.names(), ["Back"]);
        let found = tree.nameless();
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].0, "Unknown");
    }

    #[test]
    fn a_tooltip_is_not_a_name() {
        // the toolkit hands a tooltip on as the label of the node of a thing
        // of no role: a screen reader would read the tip, and not say that
        // the thing is a button — so a tip alone is found too
        let ctx = asked();
        let tree = frame(&ctx, vec![], |ui| {
            let (rect, resp) = ui.allocate_exact_size(SIZE, egui::Sense::click());
            let _ = rect;
            resp.on_hover_text("Back  ⌘[");
        });
        let (_, _, node) = tree.walk()[2];
        assert_eq!(node.role(), Role::Unknown);
        assert_eq!(Tree::name(node), Some("Back  ⌘["));
        assert!(node.supports_action(accesskit::Action::Click));
        assert_eq!(tree.nameless().len(), 1, "{:?}", tree.nameless());
    }

    #[test]
    fn a_sheet_that_only_catches_a_click_is_out_of_a_screen_reader_s_way() {
        let ctx = asked();
        let tree = frame(&ctx, vec![], |ui| {
            let resp = ui.allocate_rect(ui.max_rect(), egui::Sense::click());
            silent(ui, &resp);
        });
        assert!(tree.nameless().is_empty(), "{:?}", tree.nameless());
        let node = tree.walk()[2].2;
        assert!(!node.supports_action(accesskit::Action::Click));
    }

    #[test]
    fn what_is_in_the_tree_without_a_name_is_found() {
        let ctx = asked();
        let tree = frame(&ctx, vec![], |ui| {
            hand_button(ui, "Back");
            // the toolkit's stock button is named by its text
            ui.add(egui::Button::new("Forward"));
            let (rect, resp) = ui.allocate_exact_size(SIZE, egui::Sense::click());
            let _ = rect;
            // a node of a control's role that says nothing
            ui.ctx().accesskit_node_builder(resp.id, |node| {
                node.set_role(Role::Button);
            });
        });
        let found = tree.nameless();
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].0, "Button");
        assert!(tree.has(Role::Button, "Back") && tree.has(Role::Button, "Forward"));
    }

    #[test]
    fn a_text_field_is_named_by_its_hint_until_it_has_a_name() {
        let ctx = asked();
        let mut text = String::new();
        fn field(tree: &Tree) -> Placed<'_> {
            tree.walk()
                .into_iter()
                .find(|(_, _, n)| Tree::interactive(n))
                .expect("the field")
        }
        let tree = frame(&ctx, vec![], |ui| {
            ui.add(egui::TextEdit::singleline(&mut text).hint_text("Search"));
        });
        assert_eq!(
            Tree::name(field(&tree).2),
            Some("Search"),
            "the hint names it while it is empty"
        );
        assert!(tree.nameless().is_empty(), "{:?}", tree.nameless());
        let tree = frame(&ctx, vec![], |ui| {
            ui.add(egui::TextEdit::singleline(&mut text).hint_text("Search"))
                .accessible_name("Search");
        });
        assert_eq!(field(&tree).2.label(), Some("Search"));
    }

    #[test]
    fn a_control_of_several_parts_is_one_named_group_with_the_parts_under_it() {
        use crate::gfx::{self, SegText, Segment};
        let ctx = asked();
        let part = |name: &'static str, selected: bool| Segment {
            content: SegText::Text(name),
            name,
            selected,
            enabled: true,
            tooltip: "One of the looks of the window",
        };
        let tree = frame(&ctx, vec![], |ui| {
            gfx::segmented(
                ui,
                "looks",
                "Appearance",
                true,
                &[part("Light", true), part("Dark", false)],
            );
        });
        let (_, group, node) = tree
            .find(Role::RadioGroup, "Appearance")
            .expect("the group");
        assert_eq!(node.label(), Some("Appearance"));
        let (_, light, node) = tree.find(Role::RadioButton, "Light").expect("the part");
        assert_eq!(node.toggled(), Some(accesskit::Toggled::True));
        assert_eq!(
            tree.find(Role::RadioButton, "Dark")
                .expect("the other part")
                .2
                .toggled(),
            Some(accesskit::Toggled::False)
        );
        // the parts hang under the group, as a screen reader expects of it
        assert!(tree.is_under(group, light));
        // and a check looks for them by what they are
        assert_eq!(
            tree.missing(&[
                (Role::RadioGroup, "Appearance"),
                (Role::RadioButton, "Dark")
            ]),
            ""
        );
        assert_eq!(tree.missing(&[(Role::RadioButton, "Dusk")]), "Dusk");
        assert_eq!(tree.starting(Role::RadioButton, "Li").len(), 1);
        assert_eq!(tree.of_role(Role::RadioButton).len(), 2);
    }
}
