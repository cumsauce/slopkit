//! People: the `avatar` kind, a person's round badge of initials.
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button as Pressable;

use super::props;
use super::render::{Cx, OnAction, Parts, Tip, Widget, Widgets};
use crate::{ACCENT, FG, Face, font_at};

pub(super) fn register(widgets: &mut Widgets) {
    widgets.register::<AvatarWidget>();
}

/// The colours an avatar is picked from.
pub const AVATAR_COLORS: [Color; 5] = [
    Color::srgb(0.36, 0.43, 0.67),
    Color::srgb(0.48, 0.37, 0.56),
    Color::srgb(0.30, 0.52, 0.46),
    Color::srgb(0.62, 0.43, 0.33),
    Color::srgb(0.43, 0.45, 0.32),
];

/// The colour of an avatar with `seed`.
pub fn avatar_color(seed: u32) -> Color {
    AVATAR_COLORS[seed as usize % AVATAR_COLORS.len()]
}

/// The avatar's side, px: a rounded square, as Mapper's title bar had.
const SIZE: f32 = 30.0;

struct AvatarWidget;
impl Widget for AvatarWidget {
    type Props = props::Avatar;
    fn spawn(p: &props::Avatar, cx: &mut Cx) -> Parts {
        let initials = cx
            .commands
            .spawn((
                Text::new(p.initials.to_uppercase()),
                font_at(Face::Regular, 12.0),
                TextColor(FG),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ))
            .id();
        let node = cx
            .commands
            .spawn((
                Node {
                    width: Val::Px(SIZE),
                    height: Val::Px(SIZE),
                    flex_shrink: 0.0,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(avatar_color(p.seed)),
                BorderColor::all(if p.on { ACCENT } else { Color::NONE }),
            ))
            .add_child(initials)
            .id();
        if let Some(label) = &p.label {
            cx.commands.entity(node).insert(Tip(label.clone()));
        }
        if let Some(action) = &p.action {
            cx.commands.entity(node).insert((
                Pressable,
                Hovered::default(),
                OnAction {
                    root: cx.root,
                    action: action.clone(),
                },
            ));
        }
        Parts::leaf(node)
    }
}
