//! The type scale, styled text and the embedded IBM Plex faces.
use bevy::prelude::*;

#[allow(unused_imports)]
use crate::*;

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
pub fn text(ty: Type, s: impl Into<String>) -> impl Bundle {
    styled(ty, s, None, false)
}

/// [`text`] in another colour.
pub fn text_in(ty: Type, s: impl Into<String>, color: Color) -> impl Bundle {
    styled(ty, s, Some(color), false)
}

/// [`text_wrap`] in another colour.
pub fn text_wrap_in(ty: Type, s: impl Into<String>, color: Color) -> impl Bundle {
    styled(ty, s, Some(color), true)
}

/// Wrapping text (comments, hints).
pub fn text_wrap(ty: Type, s: impl Into<String>) -> impl Bundle {
    styled(ty, s, None, true)
}

/// A `TextFont` in a face at a size, for text outside the [`Type`] scale.
pub fn font_at(face: Face, px: f32) -> TextFont {
    TextFont {
        font: self::face(face).into(),
        font_size: FontSize::Px(px),
        ..default()
    }
}

pub(crate) fn styled(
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
            font: self::face(face).into(),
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

/// The kit's faces (IBM Plex), by [`Face`]: fixed handles, filled when the
/// plugin starts, so a handle taken at any time is the right one.
pub(crate) const PLEX: [Handle<Font>; 4] = [
    bevy::asset::uuid_handle!("5c8a3f52-7e0b-4d3c-9f21-6a1d2b7e4c01"),
    bevy::asset::uuid_handle!("5c8a3f52-7e0b-4d3c-9f21-6a1d2b7e4c02"),
    bevy::asset::uuid_handle!("5c8a3f52-7e0b-4d3c-9f21-6a1d2b7e4c03"),
    bevy::asset::uuid_handle!("5c8a3f52-7e0b-4d3c-9f21-6a1d2b7e4c04"),
];

/// The handle for a face, without an asset server.
pub fn face(face: Face) -> Handle<Font> {
    PLEX[face as usize].clone()
}

pub(crate) fn load_plex(mut fonts: ResMut<Assets<Font>>) {
    let files: [&'static [u8]; 4] = [
        include_bytes!("../assets/IBMPlexSans-Regular.ttf"),
        include_bytes!("../assets/IBMPlexSans-Medium.ttf"),
        include_bytes!("../assets/IBMPlexSans-SemiBold.ttf"),
        include_bytes!("../assets/IBMPlexMono-Regular.ttf"),
    ];
    for (handle, bytes) in PLEX.iter().zip(files) {
        let _ = fonts.insert(handle, Font::from_bytes(bytes.to_vec()));
    }
}
