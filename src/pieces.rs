//! Interactive pieces ([`Ui`] kinds, painted from their state) and small
//! static ones (sections, badges, key caps, dividers).
use bevy::picking::hover::Hovered;
use bevy::prelude::*;

#[allow(unused_imports)]
use crate::*;

/// What a piece is, which sets how [`paint`] draws its states.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Mode buttons and segment items: dim text, RAISE when on.
    Tab,
    /// Tree / list rows: RAISE on hover, ACCENT_SOFT when on.
    Row,
    /// HUD chips over the 3D view: translucent, bordered.
    Chip,
    /// Flush chip in a viewport overlay group.
    ViewportChip,
    /// Ordinary buttons: RAISE, lighter on hover.
    Button,
    /// The one main action: ACCENT with dark text.
    Primary,
    /// Icon-only: no fill, RAISE on hover.
    IconButton,
    /// A card (grid tile, graph node): PANEL, border LINE, accent when on.
    Card,
}

/// State of an interactive piece; change `on` / `disabled` and [`paint`]
/// restyles it (and its [`Ink`] descendants).
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct Ui {
    pub kind: Kind,
    pub on: bool,
    pub disabled: bool,
}

impl Ui {
    pub fn new(kind: Kind) -> Self {
        Ui {
            kind,
            on: false,
            disabled: false,
        }
    }
    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }
}

/// A piece's text or icon whose colour follows the piece's state:
/// `Main` (labels), `Meta` (counts, kbd hints), `Icon`, or `Fixed` (leave it).
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ink {
    Main,
    Meta,
    Icon,
    Fixed,
}

/// The node for a piece of `kind` (padding, radius, row direction).
pub fn piece(kind: Kind) -> impl Bundle {
    let (pad, radius, border) = match kind {
        Kind::Tab => (UiRect::horizontal(Val::Px(PAD)), 0.0, 0.0),
        Kind::Row => (UiRect::axes(Val::Px(6.0), Val::Px(0.0)), 5.0, 0.0),
        Kind::Chip => (UiRect::axes(Val::Px(8.0), Val::Px(4.0)), RADIUS, 1.0),
        Kind::ViewportChip => (UiRect::axes(Val::Px(GAP), Val::Px(4.0)), RADIUS, 0.0),
        Kind::Button => (UiRect::horizontal(Val::Px(PAD)), RADIUS, 0.0),
        Kind::Primary => (UiRect::horizontal(Val::Px(PAD)), RADIUS, 0.0),
        Kind::IconButton => (UiRect::all(Val::Px(4.0)), 5.0, 0.0),
        Kind::Card => (UiRect::all(Val::Px(0.0)), 10.0, 1.0),
    };
    (
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(GAP),
            padding: pad,
            border: if kind == Kind::Tab {
                UiRect::bottom(Val::Px(TAB_INDICATOR))
            } else {
                UiRect::all(Val::Px(border))
            },
            border_radius: BorderRadius::all(Val::Px(radius)),
            min_height: match kind {
                Kind::Tab
                | Kind::Row
                | Kind::Chip
                | Kind::ViewportChip
                | Kind::Button
                | Kind::Primary => Val::Px(ROW_H),
                _ => Val::Auto,
            },
            ..default()
        },
        Ui::new(kind),
        Hovered::default(),
        BackgroundColor(Color::NONE),
        BorderColor::all(Color::NONE),
        Pickable::default(),
    )
}

/// A [`piece`] that is also a headless `Button` (it sends `Activate`), with
/// a text label in the kind's ink.
pub fn button(kind: Kind, label: impl Into<String>) -> impl Bundle {
    (
        piece(kind),
        bevy::ui_widgets::Button,
        children![(
            Text::new(label),
            TextFont {
                font: face(Face::Regular).into(),
                font_size: bevy::text::FontSize::Px(13.0),
                ..default()
            },
            Ink::Main,
            Pickable::IGNORE,
        )],
    )
}

/// An [`Kind::IconButton`] `Button` showing a fixed icon ([`fixed_icon`]).
pub fn icon_button(icon: Icon, size: f32) -> impl Bundle {
    (
        piece(Kind::IconButton),
        bevy::ui_widgets::Button,
        children![(
            ImageNode::new(fixed_icon(icon).unwrap_or_default()).with_color(DIM),
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                ..default()
            },
            Ink::Icon,
            Pickable::IGNORE,
        )],
    )
}

/// Colours for a piece in a state: (fill, border, main ink, meta ink).
pub(crate) fn look(ui: Ui, hover: bool) -> (Color, Color, Color, Color) {
    let none = Color::NONE;
    if ui.disabled {
        return match ui.kind {
            Kind::Chip | Kind::ViewportChip | Kind::Button | Kind::Primary => {
                (DISABLED, none, FAINT, FAINT)
            }
            _ => (none, none, FAINT.with_alpha(0.6), FAINT.with_alpha(0.6)),
        };
    }
    match (ui.kind, ui.on, hover) {
        (Kind::Tab, true, _) => (none, ACCENT, FG, DIM),
        (Kind::Tab, false, true) => (none, none, FG, FAINT),
        (Kind::Tab, false, false) => (none, none, DIM, FAINT),
        (Kind::Row, true, _) => (ACCENT_SOFT, none, FG, DIM),
        (Kind::Row, false, true) => (HOVER, none, FG, FAINT),
        (Kind::Row, false, false) => (none, none, FG, FAINT),
        (Kind::Chip | Kind::ViewportChip, on, h) => (
            match (on, h) {
                (true, hovered) => toggle_fill(hovered),
                (false, true) => HOVER,
                (false, false) if ui.kind == Kind::Chip => CHIP_BG,
                (false, false) => none,
            },
            none,
            if on || h { FG } else { DIM },
            DIM,
        ),
        (Kind::Button, _, h) => (if h { HOVER } else { RAISE }, none, FG, DIM),
        (Kind::Primary, _, h) => (
            if h { hex(0x8bb9ff) } else { ACCENT },
            none,
            ON_ACCENT,
            ON_ACCENT,
        ),
        (Kind::IconButton, on, h) => (
            match (on, h) {
                (true, hovered) => toggle_fill(hovered),
                (false, true) => RAISE,
                (false, false) => none,
            },
            none,
            if h || on { FG } else { DIM },
            DIM,
        ),
        (Kind::Card, on, h) => (
            PANEL,
            if on {
                ACCENT
            } else if h {
                FAINT
            } else {
                LINE
            },
            FG,
            FAINT,
        ),
    }
}

/// Restyles pieces whose state or hover changed, and their inks.
#[allow(clippy::type_complexity)]
pub fn paint(
    pieces: Query<
        (
            Entity,
            &Ui,
            &Hovered,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        Or<(Changed<Ui>, Changed<Hovered>, Added<Ui>)>,
    >,
    children: Query<&Children>,
    stops: Query<(), With<Ui>>,
    mut inks: Query<(&Ink, Option<&mut TextColor>, Option<&mut ImageNode>)>,
) {
    for (e, ui, hovered, mut bg, mut border) in pieces {
        let (fill, line, main, meta) = look(*ui, hovered.get());
        bg.set_if_neq(BackgroundColor(fill));
        border.set_if_neq(BorderColor::all(line));
        // Inks below this piece, not inside nested pieces.
        let mut stack: Vec<Entity> = children.get(e).map(|c| c.to_vec()).unwrap_or_default();
        while let Some(c) = stack.pop() {
            if stops.contains(c) {
                continue;
            }
            if let Ok((ink, tc, img)) = inks.get_mut(c) {
                let col = match ink {
                    Ink::Main | Ink::Icon => main,
                    Ink::Meta => meta,
                    Ink::Fixed => continue,
                };
                if let Some(mut t) = tc {
                    t.set_if_neq(TextColor(col));
                }
                if let Some(mut i) = img
                    && i.color != col
                {
                    i.color = col;
                }
            }
            if let Ok(cs) = children.get(c) {
                stack.extend(cs.iter());
            }
        }
    }
}

// ---------- small static pieces ----------

/// A section heading ("LAYERS") with optional meta at the right.
pub fn section(c: &mut Commands, parent: Entity, title: &str, meta: Option<String>) -> Entity {
    let row = c
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::new(Val::Px(PAD), Val::Px(PAD), Val::Px(12.0), Val::Px(6.0)),
                flex_shrink: 0.0,
                ..default()
            },
            ChildOf(parent),
        ))
        .id();
    c.spawn((text(Type::Caption, title), ChildOf(row)));
    if let Some(m) = meta {
        c.spawn((text(Type::Meta, m), ChildOf(row)));
    }
    row
}

/// A small round dot (agents, status).
pub fn dot(color: Color, size: f32) -> impl Bundle {
    (
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            flex_shrink: 0.0,
            border_radius: BorderRadius::all(Val::Px(size / 2.0)),
            ..default()
        },
        BackgroundColor(color),
    )
}

/// A colour swatch (materials).
pub fn swatch(color: Color) -> impl Bundle {
    (
        Node {
            width: Val::Px(14.0),
            height: Val::Px(14.0),
            flex_shrink: 0.0,
            border_radius: BorderRadius::all(Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(color),
    )
}

/// A pill badge with a count or a short word.
pub fn badge(c: &mut Commands, parent: Entity, s: impl Into<String>) -> Entity {
    let b = c
        .spawn((
            Node {
                padding: UiRect::axes(Val::Px(6.0), Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(99.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(RAISE),
            ChildOf(parent),
        ))
        .id();
    c.spawn((text(Type::Meta, s), Ink::Meta, ChildOf(b)));
    b
}

/// A key hint ("1").
pub fn kbd(c: &mut Commands, parent: Entity, key: &str) -> Entity {
    let k = c
        .spawn((
            Node {
                padding: UiRect::axes(Val::Px(4.0), Val::Px(0.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(3.0)),
                ..default()
            },
            BorderColor::all(LINE),
            ChildOf(parent),
        ))
        .id();
    c.spawn((text(Type::Meta, key), Ink::Meta, ChildOf(k)));
    k
}

/// A label / value row (properties).
pub fn kv(c: &mut Commands, parent: Entity, k: &str, v: &str) -> Entity {
    let row = c
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(8.0),
                padding: UiRect::vertical(Val::Px(2.0)),
                ..default()
            },
            ChildOf(parent),
        ))
        .id();
    c.spawn((
        text_in(Type::Small, k, DIM),
        Node {
            width: Val::Px(90.0),
            flex_shrink: 0.0,
            ..default()
        },
        ChildOf(row),
    ));
    c.spawn((
        styled(Type::Mono, v, Some(FG), true),
        Node {
            flex_shrink: 1.0,
            ..default()
        },
        ChildOf(row),
    ));
    row
}

/// A 1 px divider.
pub fn divider(vertical: bool) -> impl Bundle {
    (
        Node {
            width: if vertical {
                Val::Px(1.0)
            } else {
                Val::Percent(100.0)
            },
            height: if vertical {
                Val::Percent(100.0)
            } else {
                Val::Px(1.0)
            },
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(LINE),
    )
}
