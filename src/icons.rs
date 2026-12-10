//! Line icons, drawn once into white images and tinted where used.
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
    render::render_resource::TextureFormat,
};

#[allow(unused_imports)]
use crate::*;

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

impl Icon {
    /// Every icon, in declaration order.
    pub const ALL: [Icon; 45] = [
        Icon::Grid,
        Icon::Chevron,
        Icon::ChevronRight,
        Icon::Cube,
        Icon::House,
        Icon::Pin,
        Icon::Mount,
        Icon::Zone,
        Icon::Route,
        Icon::Block,
        Icon::Part,
        Icon::Eye,
        Icon::Hide,
        Icon::Bone,
        Icon::Play,
        Icon::Pause,
        Icon::X,
        Icon::View,
        Icon::Light,
        Icon::Swatch,
        Icon::Search,
        Icon::Comment,
        Icon::Layers,
        Icon::Plus,
        Icon::FolderOpen,
        Icon::Cylinder,
        Icon::Magnet,
        Icon::Vertex,
        Icon::Edge,
        Icon::Face,
        Icon::Pencil,
        Icon::Check,
        Icon::Diamond,
        Icon::Command,
        Icon::Shift,
        Icon::Move,
        Icon::CirclePlus,
        Icon::Contrast,
        Icon::Wedge,
        Icon::Sphere,
        Icon::Cone,
        Icon::Sun,
        Icon::Square,
        Icon::CircleDot,
        Icon::Corner,
    ];

    /// The icon named `name` ("house", "chevron_right"), case and `_` / `-`
    /// ignored, for icons given by name in descriptions.
    pub fn named(name: &str) -> Option<Icon> {
        let wanted: String = name
            .chars()
            .filter(|c| *c != '_' && *c != '-')
            .flat_map(char::to_lowercase)
            .collect();
        Icon::ALL
            .into_iter()
            .find(|icon| format!("{icon:?}").to_lowercase() == wanted)
    }
}

/// Stroke primitives in the 16-unit icon box.
pub(crate) enum Prim {
    Line(&'static [(f32, f32)]),
    Closed(&'static [(f32, f32)]),
    Circle((f32, f32), f32),
    Disc((f32, f32), f32),
    Fill(&'static [(f32, f32)]),
}

pub(crate) fn shapes(i: Icon) -> Vec<Prim> {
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
pub(crate) fn seg_dist(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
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

pub(crate) fn inside(p: (f32, f32), poly: &[(f32, f32)]) -> bool {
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
pub(crate) fn coverage(prims: &[Prim], p: (f32, f32), half_stroke: f32, aa: f32) -> f32 {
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

/// Icons with fixed image handles, for code with no [`Icons`] at hand.
pub(crate) const FIXED: [(Icon, Handle<Image>); 3] = [
    (
        Icon::X,
        bevy::asset::uuid_handle!("5c8a3f52-7e0b-4d3c-9f21-6a1d2b7e4d01"),
    ),
    (
        Icon::Chevron,
        bevy::asset::uuid_handle!("5c8a3f52-7e0b-4d3c-9f21-6a1d2b7e4d02"),
    ),
    (
        Icon::ChevronRight,
        bevy::asset::uuid_handle!("5c8a3f52-7e0b-4d3c-9f21-6a1d2b7e4d03"),
    ),
];

/// The image of `X`, `Chevron` or `ChevronRight` by a fixed handle (any
/// other icon goes through [`Icons::get`]).
pub fn fixed_icon(icon: Icon) -> Option<Handle<Image>> {
    FIXED
        .iter()
        .find(|(i, _)| *i == icon)
        .map(|(_, h)| h.clone())
}

pub(crate) fn load_fixed_icons(mut images: ResMut<Assets<Image>>, mut icons: ResMut<Icons>) {
    for (icon, handle) in FIXED {
        let image = lucide_icon(icon).unwrap_or_else(|| draw_icon(icon, 48));
        let _ = images.insert(&handle, image);
        icons.0.insert(icon, handle);
    }
}

impl Icons {
    pub fn get(&mut self, images: &mut Assets<Image>, icon: Icon) -> Handle<Image> {
        self.0
            .entry(icon)
            .or_insert_with(|| images.add(lucide_icon(icon).unwrap_or_else(|| draw_icon(icon, 48))))
            .clone()
    }
}

pub(crate) fn lucide_icon(icon: Icon) -> Option<Image> {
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

pub(crate) fn draw_icon(icon: Icon, px: u32) -> Image {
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

pub(crate) fn icon_image(px: u32, data: Vec<u8>) -> Image {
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
