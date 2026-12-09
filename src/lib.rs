//! The window's design system (from `design/workbench-concept.html`): every
//! pane builds its UI from these tokens and components, so the window reads
//! as one tool.
//!
//! - **Tokens**: the colours ([`BG`], [`PANEL`], [`RAISE`], [`LINE`], [`FG`],
//!   [`DIM`], [`FAINT`], [`ACCENT`], ...), type sizes ([`Type`]), spacing
//!   ([`GAP`], [`PAD`]) and radii. [`theme`] retunes Feathers' own widgets
//!   (text inputs, the few Feathers buttons left) to the same palette.
//! - **Text**: [`text`] with a [`Type`] (body, small, caption = small
//!   uppercase heading, mono, title).
//! - **Icons**: [`Icon`], drawn once into anti-aliased white images
//!   ([`Icons`]) and tinted where used: the concept's line icons.
//! - **Interactive pieces** ([`Ui`] kinds): tabs (mode buttons, segments),
//!   rows (tree and list rows), chips (HUD), buttons and primary buttons, icon
//!   buttons. Each carries [`Ui`] (kind + on / disabled) and `Hovered`;
//!   [`paint`] restyles the background, border and its [`Ink`] children from
//!   that state, so selection and hover look the same everywhere. Clicks go
//!   through ordinary `PointerClick` observers on the entity.

// A kit: some pieces (Card, Primary, badge, ...) wait for their first user.
#![allow(dead_code)]

use bevy::feathers::constants::fonts;
use bevy::feathers::theme::ThemeProps;
use bevy::feathers::tokens::semantic;
use bevy::picking::hover::Hovered;

use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
    render::render_resource::TextureFormat,
};

// ---------- tokens ----------

const fn hex(rgb: u32) -> Color {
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

pub fn toggle_fill(hovered: bool) -> Color {
    if hovered { TOGGLE_HOVER } else { TOGGLE_ON }
}

pub fn viewport_status(assets: &AssetServer) -> impl Bundle {
    (
        text_in(assets, Type::Small, "", DIM),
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
const HOVER: Color = hex(0x454953);
const PRESSED: Color = hex(0x32353c);
const TOGGLE_ON: Color = RAISE;
const TOGGLE_HOVER: Color = HOVER;
const DISABLED: Color = hex(0x2e3037);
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

// ---------- theme ----------

/// Feathers' dark theme retuned to these tokens (its text inputs and any
/// Feathers button left match the rest).
pub fn theme() -> ThemeProps {
    let mut t = bevy::feathers::dark_theme::create_dark_theme();
    for (k, c) in [
        (semantic::SURFACE_WINDOW, BG),
        (semantic::SURFACE_PANE_BODY, PANEL),
        (semantic::SURFACE_PANE_HEADER, OVERLAY),
        (semantic::SURFACE_SUBPANE_BODY, PANEL),
        (semantic::SURFACE_SUBPANE_HEADER, RAISE),
        (semantic::SURFACE_GROUP, RAISE),
        (semantic::SURFACE_DIALOG, PANEL),
        (semantic::SURFACE_MENU, PANEL),
        (semantic::BORDER_DEFAULT, LINE),
        (semantic::TEXT_DEFAULT, FG),
        (semantic::TEXT_DIM, DIM),
        (semantic::TEXT_ON_ACCENT, ON_ACCENT),
        (semantic::FILL_ACCENT_DEFAULT, ACCENT),
        (semantic::FILL_ACCENT_HOVER, hex(0x8bb9ff)),
        (semantic::FILL_ACCENT_PRESSED, hex(0x9cc4ff)),
        (semantic::FILL_SOLID_DEFAULT, RAISE),
        (semantic::FILL_SOLID_HOVER, HOVER),
        (semantic::FILL_SOLID_PRESSED, PRESSED),
        (semantic::FILL_ITEM_HOVER, HOVER),
        (semantic::FILL_ITEM_PRESSED, PRESSED),
        (semantic::FILL_FIELD_DEFAULT, FIELD),
        (semantic::FILL_FIELD_HOVER, FIELD),
        (semantic::FILL_FIELD_PRESSED, FIELD),
        (semantic::FOCUS_RING, ACCENT),
    ] {
        t.semantic_base.insert(k, c);
    }
    t.semantic_overrides.clear();
    // Feathers draws text-input text in "text on accent" (white on its grey
    // fields); here that token is dark, for text on the blue accent.
    t.token_assignments.insert(
        bevy::feathers::tokens::TEXT_INPUT_TEXT,
        semantic::TEXT_DEFAULT,
    );
    t
}

// ---------- text ----------

/// The type scale.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Type {
    /// 14 px: rows, buttons, most text.
    Body,
    /// 13 px: values, comments, secondary lines.
    Small,
    /// 11 px uppercase, dim: section headings ("LAYERS").
    Caption,
    /// 11 px: meta at the end of a row, counts, timestamps.
    Meta,
    /// 12 px monospace: values, node types, tool names.
    Mono,
    /// 15 px semibold: the document name, a pane's subject.
    Title,
}

/// A text bundle in the scale's font, size and default colour.
pub fn text(assets: &AssetServer, ty: Type, s: impl Into<String>) -> impl Bundle {
    styled(assets, ty, s, None, false)
}

/// [`text`] in another colour.
pub fn text_in(assets: &AssetServer, ty: Type, s: impl Into<String>, color: Color) -> impl Bundle {
    styled(assets, ty, s, Some(color), false)
}

/// [`text_wrap`] in another colour.
pub fn text_wrap_in(
    assets: &AssetServer,
    ty: Type,
    s: impl Into<String>,
    color: Color,
) -> impl Bundle {
    styled(assets, ty, s, Some(color), true)
}

/// Wrapping text (comments, hints).
pub fn text_wrap(assets: &AssetServer, ty: Type, s: impl Into<String>) -> impl Bundle {
    styled(assets, ty, s, None, true)
}

fn styled(
    assets: &AssetServer,
    ty: Type,
    s: impl Into<String>,
    color: Option<Color>,
    wrap: bool,
) -> impl Bundle {
    let s: String = s.into();
    let (face, px, base, s) = match ty {
        Type::Body => (Face::Regular, 14.0, FG, s),
        Type::Small => (Face::Regular, 13.0, FG, s),
        Type::Caption => (Face::SemiBold, 11.0, FAINT, s.to_uppercase()),
        Type::Meta => (Face::Regular, 11.0, FAINT, s),
        Type::Mono => (Face::Mono, 12.0, DIM, s),
        Type::Title => (Face::SemiBold, 15.0, FG, s),
    };
    (
        Text::new(s),
        TextFont {
            font: font(assets, face).into(),
            font_size: FontSize::Px(px),
            ..default()
        },
        TextColor(color.unwrap_or(base)),
        if wrap {
            TextLayout::default()
        } else {
            TextLayout::no_wrap()
        },
    )
}

/// The window's typefaces: IBM Plex Sans and Mono (SIL OFL, `fonts/`),
/// the concept's fonts, bundled into the binary.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    Regular,
    Medium,
    SemiBold,
    Mono,
}

static PLEX: std::sync::OnceLock<[Handle<Font>; 4]> = std::sync::OnceLock::new();

/// The handle for a face (Feathers' Fira before [`ds_plugin`] loaded Plex).
pub fn font(assets: &AssetServer, face: Face) -> Handle<Font> {
    match PLEX.get() {
        Some(h) => h[face as usize].clone(),
        None => assets.load(match face {
            Face::Mono => fonts::MONO,
            Face::SemiBold => fonts::BOLD,
            _ => fonts::REGULAR,
        }),
    }
}

fn load_plex(mut fonts: ResMut<Assets<Font>>) {
    if PLEX.get().is_some() {
        return;
    }
    let mut add = |bytes: &'static [u8]| fonts.add(Font::from_bytes(bytes.to_vec()));
    let a = add(include_bytes!("../assets/IBMPlexSans-Regular.ttf"));
    let b = add(include_bytes!("../assets/IBMPlexSans-Medium.ttf"));
    let c = add(include_bytes!("../assets/IBMPlexSans-SemiBold.ttf"));
    let d = add(include_bytes!("../assets/IBMPlexMono-Regular.ttf"));
    let _ = PLEX.set([a, b, c, d]);
}

// ---------- icons ----------

/// The concept's line icons (16 x 16, 1.6 px strokes).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Icon {
    Grid,
    Chevron,
    ChevronRight,
    Cube,
    House,
    Pin,
    Mount,
    Zone,
    Route,
    Block,
    Part,
    Eye,
    Hide,
    Bone,
    Play,
    Pause,
    X,
    View,
    Light,
    Swatch,
    Search,
    Comment,
    Layers,
    Plus,
    FolderOpen,
    Cylinder,
    Magnet,
    Vertex,
    Edge,
    Face,
    Pencil,
    Check,
    Diamond,
    /// The Mac Command key, which the bundled fonts lack.
    Command,
    /// The Mac Shift key, likewise.
    Shift,
    Move,
    CirclePlus,
    Contrast,
    Wedge,
    Sphere,
    Cone,
    Sun,
    Square,
    CircleDot,
    /// A bottom-right triangle marking a button that has a menu.
    Corner,
}

/// Stroke primitives in the 16-unit icon box.
enum Prim {
    Line(&'static [(f32, f32)]),
    Closed(&'static [(f32, f32)]),
    Circle((f32, f32), f32),
    Disc((f32, f32), f32),
    Fill(&'static [(f32, f32)]),
}

fn shapes(i: Icon) -> Vec<Prim> {
    use Prim::*;
    match i {
        Icon::Shift => vec![Closed(&[
            (8.0, 2.0),
            (14.0, 8.0),
            (11.0, 8.0),
            (11.0, 14.0),
            (5.0, 14.0),
            (5.0, 8.0),
            (2.0, 8.0),
        ])],
        Icon::Command => vec![Closed(&[
            (6.0, 4.0),
            (6.0, 12.0),
            (5.41, 13.41),
            (4.0, 14.0),
            (2.59, 13.41),
            (2.0, 12.0),
            (2.59, 10.59),
            (4.0, 10.0),
            (12.0, 10.0),
            (13.41, 10.59),
            (14.0, 12.0),
            (13.41, 13.41),
            (12.0, 14.0),
            (10.59, 13.41),
            (10.0, 12.0),
            (10.0, 4.0),
            (10.59, 2.59),
            (12.0, 2.0),
            (13.41, 2.59),
            (14.0, 4.0),
            (13.41, 5.41),
            (12.0, 6.0),
            (4.0, 6.0),
            (2.59, 5.41),
            (2.0, 4.0),
            (2.59, 2.59),
            (4.0, 2.0),
            (5.41, 2.59),
        ])],
        Icon::Wedge => vec![Closed(&[(2.0, 13.0), (14.0, 13.0), (14.0, 3.0)])],
        Icon::Sphere => vec![
            Circle((8.0, 8.0), 6.667),
            Line(&[(1.333, 8.0), (14.667, 8.0)]),
            Closed(&[
                (8.0, 1.333),
                (10.2, 4.5),
                (10.667, 8.0),
                (10.2, 11.5),
                (8.0, 14.667),
                (5.8, 11.5),
                (5.333, 8.0),
                (5.8, 4.5),
            ]),
        ],
        Icon::Cone => vec![
            Line(&[(3.3, 12.0), (8.0, 2.0), (12.7, 12.0)]),
            Closed(&[
                (3.3, 12.0),
                (5.0, 10.6),
                (8.0, 10.0),
                (11.0, 10.6),
                (12.7, 12.0),
                (11.0, 13.4),
                (8.0, 14.0),
                (5.0, 13.4),
            ]),
        ],
        Icon::Sun => vec![
            Circle((8.0, 8.0), 2.667),
            Line(&[(8.0, 1.3), (8.0, 2.7)]),
            Line(&[(8.0, 13.3), (8.0, 14.7)]),
            Line(&[(1.3, 8.0), (2.7, 8.0)]),
            Line(&[(13.3, 8.0), (14.7, 8.0)]),
            Line(&[(3.3, 3.3), (4.2, 4.2)]),
            Line(&[(11.8, 11.8), (12.7, 12.7)]),
            Line(&[(3.3, 12.7), (4.2, 11.8)]),
            Line(&[(11.8, 4.2), (12.7, 3.3)]),
        ],
        Icon::Square => vec![Closed(&[
            (2.7, 2.7),
            (13.3, 2.7),
            (13.3, 13.3),
            (2.7, 13.3),
        ])],
        Icon::Corner => vec![Fill(&[(10.5, 15.0), (15.0, 15.0), (15.0, 10.5)])],
        Icon::CircleDot => vec![Circle((8.0, 8.0), 6.667), Disc((8.0, 8.0), 1.3)],
        Icon::Move => vec![
            Line(&[(8., 1.333), (8., 14.667)]),
            Line(&[(10., 12.667), (8., 14.667), (6., 12.667)]),
            Line(&[(12.667, 6.), (14.667, 8.), (12.667, 10.)]),
            Line(&[(1.333, 8.), (14.667, 8.)]),
            Line(&[(3.333, 6.), (1.333, 8.), (3.333, 10.)]),
            Line(&[(6., 3.333), (8., 1.333), (10., 3.333)]),
        ],
        Icon::CirclePlus => vec![
            Circle((8., 8.), 6.667),
            Line(&[(5.333, 8.), (10.667, 8.)]),
            Line(&[(8., 5.333), (8., 10.667)]),
        ],
        Icon::Contrast => vec![
            Circle((8., 8.), 6.667),
            Closed(&[
                (8., 4.),
                (9.531, 4.304),
                (10.828, 5.172),
                (11.696, 6.469),
                (12., 8.),
                (11.696, 9.531),
                (10.828, 10.828),
                (9.531, 11.696),
                (8., 12.),
            ]),
        ],
        Icon::Grid => vec![
            Closed(&[(2.0, 2.0), (7.0, 2.0), (7.0, 7.0), (2.0, 7.0)]),
            Closed(&[(9.0, 2.0), (14.0, 2.0), (14.0, 7.0), (9.0, 7.0)]),
            Closed(&[(2.0, 9.0), (7.0, 9.0), (7.0, 14.0), (2.0, 14.0)]),
            Closed(&[(9.0, 9.0), (14.0, 9.0), (14.0, 14.0), (9.0, 14.0)]),
        ],
        Icon::Chevron => vec![Line(&[(4.0, 6.0), (8.0, 10.0), (12.0, 6.0)])],
        Icon::ChevronRight => vec![Line(&[(6.0, 4.0), (10.0, 8.0), (6.0, 12.0)])],
        Icon::Cube => vec![
            Closed(&[
                (8.0, 1.8),
                (13.5, 4.8),
                (13.5, 11.2),
                (8.0, 14.2),
                (2.5, 11.2),
                (2.5, 4.8),
            ]),
            Line(&[(2.5, 4.8), (8.0, 7.8), (13.5, 4.8)]),
            Line(&[(8.0, 7.8), (8.0, 14.2)]),
        ],
        Icon::House => vec![
            Closed(&[
                (2.5, 7.5),
                (8.0, 3.0),
                (13.5, 7.5),
                (13.5, 13.0),
                (2.5, 13.0),
            ]),
            Line(&[(6.5, 13.0), (6.5, 10.0), (9.5, 10.0), (9.5, 13.0)]),
        ],
        Icon::Pin => vec![
            Closed(&[
                (8.0, 14.0),
                (5.0, 10.5),
                (3.6, 7.6),
                (3.8, 5.0),
                (5.2, 3.0),
                (8.0, 2.0),
                (10.8, 3.0),
                (12.2, 5.0),
                (12.4, 7.6),
                (11.0, 10.5),
            ]),
            Circle((8.0, 6.5), 1.5),
        ],
        Icon::Mount => vec![Closed(&[
            (1.5, 13.0),
            (6.0, 6.0),
            (9.0, 10.5),
            (11.0, 7.5),
            (14.5, 13.0),
        ])],
        Icon::Zone => vec![
            Line(&[(2.5, 5.5), (2.5, 3.5), (4.5, 3.5)]),
            Line(&[(11.5, 3.5), (13.5, 3.5), (13.5, 5.5)]),
            Line(&[(13.5, 10.5), (13.5, 12.5), (11.5, 12.5)]),
            Line(&[(4.5, 12.5), (2.5, 12.5), (2.5, 10.5)]),
            Line(&[(6.5, 3.5), (9.5, 3.5)]),
            Line(&[(6.5, 12.5), (9.5, 12.5)]),
        ],
        Icon::Route => vec![
            Circle((3.5, 12.5), 1.5),
            Circle((12.5, 3.5), 1.5),
            Line(&[
                (5.0, 12.5),
                (8.5, 12.5),
                (10.0, 11.7),
                (10.5, 10.5),
                (10.0, 9.3),
                (8.5, 8.5),
                (7.5, 8.5),
                (6.0, 7.7),
                (5.5, 6.5),
                (6.0, 5.3),
                (7.5, 4.5),
                (11.0, 4.5),
            ]),
        ],
        Icon::Block => vec![
            Closed(&[(3.0, 3.0), (13.0, 3.0), (13.0, 13.0), (3.0, 13.0)]),
            Line(&[(3.0, 8.0), (13.0, 8.0)]),
            Line(&[(8.0, 3.0), (8.0, 13.0)]),
        ],
        Icon::Part => vec![Closed(&[
            (3.0, 11.5),
            (8.0, 14.0),
            (13.0, 11.5),
            (13.0, 4.5),
            (8.0, 2.0),
            (3.0, 4.5),
        ])],
        Icon::Eye => vec![
            Closed(&[
                (1.5, 8.0),
                (3.5, 5.4),
                (5.8, 3.9),
                (8.0, 3.5),
                (10.2, 3.9),
                (12.5, 5.4),
                (14.5, 8.0),
                (12.5, 10.6),
                (10.2, 12.1),
                (8.0, 12.5),
                (5.8, 12.1),
                (3.5, 10.6),
            ]),
            Circle((8.0, 8.0), 2.0),
        ],
        Icon::Hide => vec![
            Closed(&[
                (2.0, 8.0),
                (3.8, 5.6),
                (5.9, 4.3),
                (8.0, 4.0),
                (10.1, 4.3),
                (12.2, 5.6),
                (14.0, 8.0),
                (12.2, 10.4),
                (10.1, 11.7),
                (8.0, 12.0),
                (5.9, 11.7),
                (3.8, 10.4),
            ]),
            Line(&[(3.0, 13.0), (13.0, 3.0)]),
        ],
        Icon::Bone => vec![
            Circle((3.5, 12.5), 1.6),
            Circle((12.5, 3.5), 1.6),
            Line(&[(4.7, 11.3), (11.3, 4.7)]),
        ],
        Icon::Play => vec![Fill(&[(5.0, 3.5), (12.0, 8.0), (5.0, 12.5)])],
        Icon::Pause => vec![
            Fill(&[(4.5, 3.5), (6.8, 3.5), (6.8, 12.5), (4.5, 12.5)]),
            Fill(&[(9.2, 3.5), (11.5, 3.5), (11.5, 12.5), (9.2, 12.5)]),
        ],
        Icon::X => vec![
            Line(&[(4.0, 4.0), (12.0, 12.0)]),
            Line(&[(12.0, 4.0), (4.0, 12.0)]),
        ],
        Icon::View => vec![
            Circle((8.0, 8.0), 5.5),
            Fill(&[
                (8.0, 2.5),
                (10.1, 2.9),
                (11.9, 4.1),
                (13.1, 5.9),
                (13.5, 8.0),
                (13.1, 10.1),
                (11.9, 11.9),
                (10.1, 13.1),
                (8.0, 13.5),
            ]),
        ],
        Icon::Light => vec![
            Circle((8.0, 7.0), 3.5),
            Line(&[(6.5, 12.0), (9.5, 12.0)]),
            Line(&[(7.0, 14.0), (9.0, 14.0)]),
        ],
        Icon::Swatch => vec![Fill(&[(3.0, 3.0), (13.0, 3.0), (13.0, 13.0), (3.0, 13.0)])],
        Icon::Search => vec![Circle((7.0, 7.0), 4.5), Line(&[(10.5, 10.5), (14.0, 14.0)])],
        Icon::Comment => vec![Closed(&[
            (2.5, 3.0),
            (13.5, 3.0),
            (13.5, 11.0),
            (7.0, 11.0),
            (4.0, 13.5),
            (4.0, 11.0),
            (2.5, 11.0),
        ])],
        Icon::Layers => vec![
            Closed(&[(8.0, 2.5), (14.0, 5.5), (8.0, 8.5), (2.0, 5.5)]),
            Line(&[(2.0, 8.5), (8.0, 11.5), (14.0, 8.5)]),
            Line(&[(2.0, 11.0), (8.0, 14.0), (14.0, 11.0)]),
        ],
        Icon::Plus => vec![
            Line(&[(8.0, 3.0), (8.0, 13.0)]),
            Line(&[(3.0, 8.0), (13.0, 8.0)]),
        ],
        Icon::FolderOpen
        | Icon::Cylinder
        | Icon::Magnet
        | Icon::Vertex
        | Icon::Edge
        | Icon::Face
        | Icon::Pencil
        | Icon::Check
        | Icon::Diamond => Vec::new(),
    }
}

/// Distance from `p` to segment `a`-`b`.
fn seg_dist(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (x, y) = (a.0 + t * dx - p.0, a.1 + t * dy - p.1);
    (x * x + y * y).sqrt()
}

fn inside(p: (f32, f32), poly: &[(f32, f32)]) -> bool {
    let mut c = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + n - 1) % n]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            c = !c;
        }
    }
    c
}

/// Coverage (0..1) of the icon at a point, from its distance field.
fn coverage(prims: &[Prim], p: (f32, f32), half_stroke: f32, aa: f32) -> f32 {
    let mut d = f32::MAX;
    let edges = |pts: &[(f32, f32)], closed: bool, d: &mut f32| {
        let n = pts.len();
        let m = if closed { n } else { n.saturating_sub(1) };
        for i in 0..m {
            *d = d.min(seg_dist(p, pts[i], pts[(i + 1) % n]) - half_stroke);
        }
    };
    for prim in prims {
        match prim {
            Prim::Line(pts) => edges(pts, false, &mut d),
            Prim::Closed(pts) => edges(pts, true, &mut d),
            Prim::Circle(c, r) => {
                let l = ((p.0 - c.0).powi(2) + (p.1 - c.1).powi(2)).sqrt();
                d = d.min((l - r).abs() - half_stroke);
            }
            Prim::Disc(c, r) => {
                let l = ((p.0 - c.0).powi(2) + (p.1 - c.1).powi(2)).sqrt();
                d = d.min(l - r);
            }
            Prim::Fill(pts) => {
                if inside(p, pts) {
                    d = d.min(-1.0);
                } else {
                    edges(pts, true, &mut d);
                }
            }
        }
    }
    (0.5 - d / aa).clamp(0.0, 1.0)
}

/// Every icon drawn once (white, alpha = coverage) at 3x for crisp scaling.
#[derive(Resource, Default)]
pub struct Icons(std::collections::HashMap<Icon, Handle<Image>>);

impl Icons {
    pub fn get(&mut self, images: &mut Assets<Image>, icon: Icon) -> Handle<Image> {
        self.0
            .entry(icon)
            .or_insert_with(|| images.add(lucide_icon(icon).unwrap_or_else(|| draw_icon(icon, 48))))
            .clone()
    }
}

fn lucide_icon(icon: Icon) -> Option<Image> {
    use Icon::*;
    // White Lucide SVGs from design/lucide-icons.js rasterized in this order.
    const GLYPHS: [Icon; 15] = [
        FolderOpen, View, Cylinder, Layers, Comment, Magnet, Grid, Vertex, Edge, Face, Cube,
        Pencil, Chevron, Check, Diamond,
    ];
    const SIZE: usize = 48;
    const ATLAS: &[u8] = include_bytes!("../assets/lucide-native-atlas.png");
    static ATLAS_IMAGE: std::sync::OnceLock<Option<Image>> = std::sync::OnceLock::new();
    let column = GLYPHS.iter().position(|glyph| *glyph == icon)?;
    let atlas = ATLAS_IMAGE
        .get_or_init(|| {
            Image::from_buffer(
                ATLAS,
                ImageType::Extension("png"),
                CompressedImageFormats::NONE,
                true,
                ImageSampler::Default,
                RenderAssetUsages::MAIN_WORLD,
            )
            .ok()
        })
        .as_ref()?;
    let width = atlas.width() as usize;
    if width != SIZE * GLYPHS.len() || atlas.height() as usize != SIZE {
        return None;
    }
    let data = atlas
        .data
        .as_ref()?
        .chunks_exact(4 * width)
        .flat_map(|row| {
            let start = column * SIZE * 4;
            row[start..start + SIZE * 4].iter().copied()
        })
        .collect();
    Some(icon_image(SIZE as u32, data))
}

fn draw_icon(icon: Icon, px: u32) -> Image {
    let prims = shapes(icon);
    let s = 16.0 / px as f32;
    let mut data = Vec::with_capacity((px * px * 4) as usize);
    for y in 0..px {
        for x in 0..px {
            let p = ((x as f32 + 0.5) * s, (y as f32 + 0.5) * s);
            let a = coverage(&prims, p, 0.8, s);
            data.extend_from_slice(&[255, 255, 255, (a * 255.0).round() as u8]);
        }
    }
    icon_image(px, data)
}

fn icon_image(px: u32, data: Vec<u8>) -> Image {
    let mut img = Image::new(
        bevy::render::render_resource::Extent3d {
            width: px,
            height: px,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = bevy::image::ImageSampler::linear();
    img
}

/// An icon node, `size` logical px, tinted (add an [`Ink`] for it to
/// follow its piece's state).
pub fn icon(
    icons: &mut Icons,
    images: &mut Assets<Image>,
    i: Icon,
    size: f32,
    tint: Color,
) -> impl Bundle {
    (
        ImageNode::new(icons.get(images, i)).with_color(tint),
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

// ---------- interactive pieces ----------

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

/// Colours for a piece in a state: (fill, border, main ink, meta ink).
fn look(ui: Ui, hover: bool) -> (Color, Color, Color, Color) {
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
pub fn section(
    c: &mut Commands,
    assets: &AssetServer,
    parent: Entity,
    title: &str,
    meta: Option<String>,
) -> Entity {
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
    c.spawn((text(assets, Type::Caption, title), ChildOf(row)));
    if let Some(m) = meta {
        c.spawn((text(assets, Type::Meta, m), ChildOf(row)));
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
pub fn badge(
    c: &mut Commands,
    assets: &AssetServer,
    parent: Entity,
    s: impl Into<String>,
) -> Entity {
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
    c.spawn((text(assets, Type::Meta, s), Ink::Meta, ChildOf(b)));
    b
}

/// A key hint ("1").
pub fn kbd(c: &mut Commands, assets: &AssetServer, parent: Entity, key: &str) -> Entity {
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
    c.spawn((text(assets, Type::Meta, key), Ink::Meta, ChildOf(k)));
    k
}

/// A label / value row (properties).
pub fn kv(c: &mut Commands, assets: &AssetServer, parent: Entity, k: &str, v: &str) -> Entity {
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
        text_in(assets, Type::Small, k, DIM),
        Node {
            width: Val::Px(90.0),
            flex_shrink: 0.0,
            ..default()
        },
        ChildOf(row),
    ));
    c.spawn((
        styled(assets, Type::Mono, v, Some(FG), true),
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

const SLIDER_KNOB: f32 = 14.0;
/// The accent at 70% over a panel.
const SLIDER_FILL: Color = hex(0x5a82c1);

#[derive(Component)]
struct SliderFill(Entity);

/// The design's pill slider: label and readout above a track that fills to
/// the handle. Returns the slider, which emits `ValueChange<f32>`, and the
/// readout, whose text the caller keeps.
pub fn slider(
    parent: &mut ChildSpawnerCommands,
    label: impl Bundle,
    readout: impl Bundle,
    value: f32,
    start: f32,
    end: f32,
) -> (Entity, Entity) {
    use bevy::ui_widgets::{Slider, SliderRange, SliderStep, SliderThumb, SliderValue, TrackClick};
    let mut ids = (Entity::PLACEHOLDER, Entity::PLACEHOLDER);
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            flex_shrink: 0.0,
            row_gap: Val::Px(6.0),
            padding: UiRect::vertical(Val::Px(3.0)),
            ..default()
        })
        .with_children(|column| {
            column
                .spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(label);
                    ids.1 = row.spawn(readout).id();
                });
            let mut track = column.spawn((
                Node {
                    height: Val::Px(SLIDER_KNOB),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(BG),
                Slider {
                    track_click: TrackClick::Snap,
                    ..default()
                },
                SliderValue(value),
                SliderRange::new(start, end),
                SliderStep(1.0),
                bevy::input_focus::tab_navigation::TabIndex(0),
            ));
            ids.0 = track.id();
            let slider = ids.0;
            track.with_children(|track| {
                track.spawn((
                    SliderFill(slider),
                    Node {
                        position_type: PositionType::Absolute,
                        height: percent(100),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(SLIDER_FILL),
                    Pickable::IGNORE,
                ));
                // The handle's travel stops one knob short of the track's end.
                track
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            right: Val::Px(SLIDER_KNOB),
                            height: percent(100),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|travel| {
                        travel.spawn((
                            SliderThumb,
                            SliderFill(slider),
                            Node {
                                position_type: PositionType::Absolute,
                                width: Val::Px(SLIDER_KNOB),
                                height: Val::Px(SLIDER_KNOB),
                                border: UiRect::all(Val::Px(3.0)),
                                border_radius: BorderRadius::MAX,
                                ..default()
                            },
                            BorderColor::all(SLIDER_FILL),
                            BackgroundColor(FG),
                        ));
                    });
            });
        });
    ids
}

fn paint_sliders(
    sliders: Query<(
        &bevy::ui_widgets::SliderValue,
        &bevy::ui_widgets::SliderRange,
        &ComputedNode,
    )>,
    mut parts: Query<(&SliderFill, Has<bevy::ui_widgets::SliderThumb>, &mut Node)>,
) {
    for (part, thumb, mut node) in &mut parts {
        let Ok((value, range, track)) = sliders.get(part.0) else {
            continue;
        };
        let at = range.thumb_position(value.0);
        let width = track.size().x * track.inverse_scale_factor();
        let (left, fill) = if thumb {
            (percent(at * 100.0), node.width)
        } else {
            let travel = (width - SLIDER_KNOB).max(0.0);
            (Val::Px(0.0), Val::Px(SLIDER_KNOB + at * travel))
        };
        if node.left != left || node.width != fill {
            node.left = left;
            node.width = fill;
        }
    }
}

pub fn ds_plugin(app: &mut App) {
    app.init_resource::<Icons>()
        .add_observer(focus_text_field_padding)
        .add_systems(
            PreStartup,
            load_plex.run_if(resource_exists::<Assets<Font>>),
        )
        .add_systems(
            Update,
            style_new_text_cursors.run_if(resource_exists::<bevy::feathers::theme::UiTheme>),
        )
        .add_systems(PostUpdate, (paint, paint_sliders));
}

/// The padding belongs to the same field as its editable content. A press
/// on a separate control inside the container still goes to that control.
fn focus_text_field_padding(
    mut request: On<bevy::input_focus::AcquireFocus>,
    frames: Query<&Children, With<bevy::feathers::controls::FeathersTextInputContainer>>,
    editors: Query<
        (),
        (
            With<bevy::text::EditableText>,
            Without<bevy::ui::InteractionDisabled>,
        ),
    >,
    mut focus: ResMut<bevy::input_focus::InputFocus>,
) {
    let target = request.original_event_target();
    if target == request.focused_entity
        && let Ok(children) = frames.get(target)
        && let Some(editor) = children.iter().find(|child| editors.contains(*child))
    {
        focus.set(editor, bevy::input_focus::FocusCause::Pressed);
        request.propagate(false);
    }
}

/// Feathers 0.20 updates cursor colors only when the theme changes, so an
/// input spawned later otherwise keeps its dark default cursor on our dark
/// field. Apply the same theme tokens to newly spawned inputs as well.
fn style_new_text_cursors(
    theme: Res<bevy::feathers::theme::UiTheme>,
    mut inputs: Query<(
        Ref<bevy::feathers::controls::FeathersTextInput>,
        &mut bevy::text::TextCursorStyle,
        &mut bevy::text::EditableText,
        Option<&bevy::feathers::theme::ThemeContext>,
    )>,
) {
    use bevy::feathers::{theme::SurfaceLevel, tokens};
    for (input, mut style, mut editor, context) in &mut inputs {
        if !input.is_added() && !style.is_added() && !editor.is_added() && !theme.is_changed() {
            continue;
        }
        let context = context.map_or(SurfaceLevel::Base, |c| c.0);
        style.color = theme.context_color(&tokens::TEXT_INPUT_CURSOR, context);
        style.selection_color = theme.context_color(&tokens::TEXT_INPUT_SELECTION, context);
        style.unfocused_selection_color =
            theme.context_color(&tokens::TEXT_INPUT_SELECTION_UNFOCUSED, context);
        // Feathers defaults to 0.3 em, a block over four pixels wide at the
        // regular field size. A 0.12 em insertion bar remains visible while
        // leaving adjacent glyphs readable.
        if editor.cursor_width != 0.12 {
            editor.cursor_width = 0.12;
        }
    }
}

#[cfg(test)]
mod cursor_tests {
    use super::*;
    use bevy::{
        feathers::{
            controls::FeathersTextInput,
            theme::{SurfaceLevel, UiTheme},
            tokens,
        },
        text::{EditableText, TextCursorStyle},
    };

    #[test]
    fn pressing_the_field_padding_focuses_the_editor() {
        use bevy::feathers::controls::FeathersTextInputContainer;
        use bevy::input_focus::{AcquireFocus, InputFocus};
        let mut app = App::new();
        app.init_resource::<InputFocus>()
            .add_observer(focus_text_field_padding);
        let window = app.world_mut().spawn_empty().id();
        let frame = app.world_mut().spawn(FeathersTextInputContainer).id();
        let editor = app
            .world_mut()
            .spawn((EditableText::default(), ChildOf(frame)))
            .id();
        app.world_mut().trigger(AcquireFocus {
            focused_entity: frame,
            window,
        });
        assert_eq!(app.world().resource::<InputFocus>().get(), Some(editor));
    }

    #[test]
    fn input_created_after_theme_gets_visible_themed_cursor() -> Result<(), &'static str> {
        let mut app = App::new();
        app.insert_resource(UiTheme(theme()))
            .add_systems(Update, style_new_text_cursors);
        app.update(); // The theme's initial change has already been observed.
        let input = app
            .world_mut()
            .spawn((
                FeathersTextInput,
                TextCursorStyle::default(),
                EditableText::default(),
            ))
            .id();
        app.update();
        let style = app
            .world()
            .get::<TextCursorStyle>(input)
            .ok_or("missing cursor style")?;
        let expected = app
            .world()
            .resource::<UiTheme>()
            .context_color(&tokens::TEXT_INPUT_CURSOR, SurfaceLevel::Base);
        assert_eq!(style.color, expected);
        assert_ne!(style.color, TextCursorStyle::default().color);
        let editor = app
            .world()
            .get::<EditableText>(input)
            .ok_or("missing editor")?;
        assert!((editor.cursor_width - 0.12).abs() < 1e-5);
        Ok(())
    }
}
