//! Text pieces shared by the kinds: lines in which the Mac key symbols are
//! drawn as icons (the kit's faces lack ⌘ and ⇧), and named icons.
use bevy::prelude::*;

use super::render::Cx;
use crate::{Face, Icon, Ink, font_at};

/// The icon a key symbol is drawn as, if it is one.
pub(super) fn key_icon(c: char) -> Option<Icon> {
    match c {
        '⌘' => Some(Icon::Command),
        '⇧' => Some(Icon::Shift),
        _ => None,
    }
}

/// A stretch of a line: words, or a key drawn as an icon.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Run {
    Words(String),
    Key(Icon),
}

/// `text` split into words and key icons. In a line with keys, spaces
/// become non-breaking, as spaces beside an icon would otherwise be trimmed.
pub(super) fn runs(text: &str) -> Vec<Run> {
    if !text.chars().any(|c| key_icon(c).is_some()) {
        return vec![Run::Words(text.to_owned())];
    }
    let mut out = Vec::new();
    let mut words = String::new();
    for c in text.chars() {
        match key_icon(c) {
            Some(icon) => {
                if !words.is_empty() {
                    out.push(Run::Words(std::mem::take(&mut words)));
                }
                out.push(Run::Key(icon));
            }
            None => words.push(if c == ' ' { '\u{a0}' } else { c }),
        }
    }
    if !words.is_empty() {
        out.push(Run::Words(words));
    }
    out
}

/// How a line of text reads.
#[derive(Clone, Copy, Debug)]
pub(super) struct Look {
    pub face: Face,
    pub px: f32,
    pub color: Color,
    /// Inside a piece, the ink that recolours it with the piece's state.
    pub ink: Option<Ink>,
    /// Wraps at its container's width (only a line without keys can).
    pub wrap: bool,
}

impl Look {
    pub fn new(face: Face, px: f32, color: Color) -> Self {
        Look {
            face,
            px,
            color,
            ink: None,
            wrap: false,
        }
    }
}

/// A line of text with ⌘ and ⇧ drawn as icons, at the text's size and
/// colour: one text node when there are no keys, else a row of runs.
pub(super) fn key_text(cx: &mut Cx, text: &str, look: Look) -> Entity {
    let runs = runs(text);
    if let [Run::Words(words)] = runs.as_slice() {
        return words_node(cx, words, look);
    }
    let parts: Vec<Entity> = runs
        .iter()
        .map(|run| match run {
            Run::Words(words) => words_node(
                cx,
                words,
                Look {
                    wrap: false,
                    ..look
                },
            ),
            Run::Key(key) => {
                let image = cx.icon(*key);
                let icon = cx
                    .commands
                    .spawn((
                        ImageNode::new(image).with_color(look.color),
                        Node {
                            width: Val::Px(look.px),
                            height: Val::Px(look.px),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .id();
                if let Some(ink) = look.ink {
                    cx.commands.entity(icon).insert(ink);
                }
                icon
            }
        })
        .collect();
    cx.commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&parts)
        .id()
}

fn words_node(cx: &mut Cx, words: &str, look: Look) -> Entity {
    let node = cx
        .commands
        .spawn((
            Text::new(words.to_owned()),
            font_at(look.face, look.px),
            TextColor(look.color),
            if look.wrap {
                TextLayout::default()
            } else {
                TextLayout::no_wrap()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(ink) = look.ink {
        cx.commands.entity(node).insert(ink);
    }
    node
}

/// A kit icon, or an image the host named (drawn as is, a little larger).
/// A kit icon takes `tint`, else its piece's ink.
pub(super) fn icon(cx: &mut Cx, name: &str, size: f32, tint: Option<Color>) -> Entity {
    let kit = Icon::named(name).is_some();
    let image = cx.icon_named(name);
    let size = if kit { size } else { size + 4.0 };
    let (image, ink) = match (kit, tint) {
        (true, Some(color)) => (ImageNode::new(image).with_color(color), None),
        (true, None) => (ImageNode::new(image), Some(Ink::Icon)),
        (false, _) => (ImageNode::new(image), Some(Ink::Fixed)),
    };
    let node = cx
        .commands
        .spawn((
            image,
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(ink) = ink {
        cx.commands.entity(node).insert(ink);
    }
    node
}
