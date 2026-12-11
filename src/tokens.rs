//! Colours, spacing, radii and the viewport overlay helpers.
use bevy::prelude::*;

#[allow(unused_imports)]
use crate::*;

pub(crate) const fn hex(rgb: u32) -> Color {
    Color::srgb(
        ((rgb >> 16) & 0xff) as f32 / 255.0,
        ((rgb >> 8) & 0xff) as f32 / 255.0,
        (rgb & 0xff) as f32 / 255.0,
    )
}

/// The window behind everything (and the graph canvas).
pub const BG: Color = hex(0x22242a);
/// The shared 3D viewport background in every workspace.
pub const VIEWPORT: Color = BG;
/// Panes and the top bar.
pub const PANEL: Color = hex(0x292b31);
pub const OVERLAY: Color = hex(0x272930);
pub const OVERLAY_RADIUS: f32 = 8.0;

/// Penpot `elevation.overlay`.
pub fn overlay_shadow() -> BoxShadow {
    BoxShadow::new(
        Color::srgba(0.0, 0.0, 0.0, 0.26),
        Val::ZERO,
        Val::Px(6.0),
        Val::ZERO,
        Val::Px(20.0),
    )
}

/// A flush island of viewport chips, positioned by its caller.
pub fn viewport_group(mut node: Node) -> impl Bundle {
    node.flex_direction = FlexDirection::Row;
    node.align_items = AlignItems::Center;
    node.column_gap = Val::Px(GAP);
    node.border_radius = BorderRadius::all(Val::Px(RADIUS));
    (node, BackgroundColor(OVERLAY), overlay_shadow())
}

/// A floating card over the viewport (a side panel, an inspector): a padded
/// column on the overlay fill with the overlay shadow, positioned by its
/// caller. The HTML kit's `.k-card`.
pub fn overlay_card(mut node: Node) -> impl Bundle {
    node.flex_direction = FlexDirection::Column;
    node.padding = UiRect::all(Val::Px(PAD));
    node.row_gap = Val::Px(18.0);
    node.border_radius = BorderRadius::all(Val::Px(OVERLAY_RADIUS));
    (node, BackgroundColor(OVERLAY), overlay_shadow())
}

pub fn toggle_fill(hovered: bool) -> Color {
    if hovered { TOGGLE_HOVER } else { TOGGLE_ON }
}

pub fn viewport_status() -> impl Bundle {
    (
        text_in(Type::Small, "", DIM),
        Node {
            position_type: PositionType::Absolute,
            padding: UiRect::axes(Val::Px(PAD), Val::Px(GAP / 2.0)),
            ..default()
        },
        BackgroundColor(OVERLAY),
        GlobalZIndex(8),
        Pickable::IGNORE,
        Visibility::Hidden,
    )
}
pub const FIELD: Color = hex(0x41454f);
pub(crate) const HOVER: Color = hex(0x454953);
pub(crate) const TOGGLE_ON: Color = RAISE;
pub(crate) const TOGGLE_HOVER: Color = HOVER;
pub(crate) const DISABLED: Color = hex(0x2e3037);
/// Raised surfaces: the selected tab, buttons, chips' fill on hover, cards.
pub const RAISE: Color = hex(0x3a3d45);
/// Hairlines between areas and around controls.
pub const LINE: Color = hex(0x393c45);
/// Main text.
pub const FG: Color = hex(0xe3e6ec);
/// Secondary text (labels, inactive tabs).
pub const DIM: Color = hex(0xa5aebd);
/// Tertiary text (meta, counts, hints).
pub const FAINT: Color = hex(0x7d8899);
pub const ACCENT: Color = hex(0x6fa8ff);
/// The selected row's fill.
pub const ACCENT_SOFT: Color = hex(0x2b3c55);
pub const OK: Color = hex(0x5fc48a);
pub const WARN: Color = hex(0xe2b24f);
pub const BAD: Color = hex(0xec6d6d);
/// Text on an accent fill.
pub const ON_ACCENT: Color = hex(0x08162b);
/// Chips over the 3D view.
pub const CHIP_BG: Color = OVERLAY;
/// Per-agent colours (pills, dots, feed), picked by name.
pub const AGENT: [Color; 5] = [
    hex(0xc792ea),
    hex(0xf6a04d),
    hex(0x4fd1c5),
    hex(0x6fa8ff),
    hex(0xec6d6d),
];

/// A stable colour for an agent (client) name.
pub fn agent_color(name: &str) -> Color {
    let h = name
        .bytes()
        .fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    AGENT[h as usize % AGENT.len()]
}

pub const GAP: f32 = 8.0;
pub const PAD: f32 = 12.0;
pub const RADIUS: f32 = 5.0;
pub const ROW_H: f32 = 32.0;
pub const TAB_INDICATOR: f32 = 2.0;
