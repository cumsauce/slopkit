//! The `button` kind: raised, primary, menu entry or tab, with key symbols
//! drawn as icons, an optional shortcut and check mark at its right end,
//! and, with `menu`, a list of its children under it.
use bevy::prelude::*;
use bevy::ui_widgets::Button as Pressable;

use super::props::{self, ButtonVariant};
use super::render::{Cx, Dropdown, OnAction, Parts, Tip, Widget, Widgets};
use super::text::{Look, key_text};
use super::widgets::{column, dropdown_list};
use crate::{FAINT, FG, Face, GAP, Icon, Ink, Kind, RADIUS, Ui, piece};

pub(super) fn register(widgets: &mut Widgets) {
    widgets.register::<ButtonWidget>();
}

struct ButtonWidget;
impl Widget for ButtonWidget {
    type Props = props::Button;
    fn spawn(p: &props::Button, cx: &mut Cx) -> Parts {
        let icon_only = p.label.is_empty() && p.icon.is_some();
        let kind = match p.variant {
            // A chip keeps its look with only an icon in it.
            ButtonVariant::Chip => Kind::ViewportChip,
            _ if icon_only => Kind::IconButton,
            ButtonVariant::Button => Kind::Button,
            ButtonVariant::Primary => Kind::Primary,
            ButtonVariant::Menu => Kind::Row,
            ButtonVariant::Tab => Kind::Tab,
        };
        let node = cx
            .commands
            .spawn((piece(kind), Pressable))
            .insert(Ui::new(kind).on(p.on))
            .id();
        let mut inside = Vec::new();
        if let Some(name) = &p.icon {
            let image = cx.icon_named(name);
            inside.push(
                cx.commands
                    .spawn((
                        ImageNode::new(image),
                        Node {
                            width: Val::Px(16.0),
                            height: Val::Px(16.0),
                            ..default()
                        },
                        Ink::Icon,
                        Pickable::IGNORE,
                    ))
                    .id(),
            );
        }
        // Named on hover: the tip, or an icon button's label; never blank.
        let tip = p
            .tip
            .clone()
            .or_else(|| icon_only.then(|| p.label.clone()))
            .filter(|tip| !tip.is_empty());
        if let Some(tip) = tip {
            cx.commands.entity(node).insert(Tip(tip));
        }
        if !p.label.is_empty() {
            let look = Look {
                ink: Some(Ink::Main),
                ..Look::new(Face::Regular, 13.0, FG)
            };
            inside.push(key_text(cx, &p.label, look));
        }
        if let Some(end) = end(p, cx) {
            inside.push(end);
        }
        cx.commands.entity(node).add_children(&inside);
        if p.variant == ButtonVariant::Menu {
            cx.commands.entity(node).insert(Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Center,
                column_gap: Val::Px(GAP),
                min_height: Val::Px(28.0),
                padding: UiRect::horizontal(Val::Px(8.0)),
                border_radius: BorderRadius::all(Val::Px(RADIUS)),
                ..default()
            });
        } else if !icon_only {
            cx.commands
                .entity(node)
                .entry::<Node>()
                .and_modify(|mut n| n.justify_content = JustifyContent::Center);
        }
        if !p.menu {
            cx.commands.entity(node).insert(OnAction {
                root: cx.root,
                action: p.action.clone(),
            });
            return Parts::leaf(node);
        }
        // An icon that opens a menu says so with a chevron after it.
        if p.icon.is_some() {
            let chevron = chevron(cx);
            cx.commands.entity(node).add_child(chevron);
        }
        // A menu: the children, in a list under the button.
        let list = dropdown_list(cx, 0.0);
        cx.commands.entity(node).insert(Dropdown { popup: list });
        let anchor = cx
            .commands
            .spawn(column(0.0))
            .add_children(&[node, list])
            .id();
        Parts {
            extra: vec![node],
            ..Parts::container(anchor, list)
        }
    }

    fn update(p: &props::Button, old: &props::Button, parts: &Parts, cx: &mut Cx) -> bool {
        // Pressing in or out is the common change.
        if (props::Button {
            on: p.on,
            ..old.clone()
        }) != *p
            || p.menu
        {
            return false;
        }
        let on = p.on;
        cx.commands
            .entity(parts.node)
            .entry::<Ui>()
            .and_modify(move |mut ui| ui.on = on);
        true
    }
}

/// A menu's chevron, 12 px.
fn chevron(cx: &mut Cx) -> Entity {
    let image = cx.icon(Icon::Chevron);
    cx.commands
        .spawn((
            ImageNode::new(image),
            Node {
                width: Val::Px(12.0),
                height: Val::Px(12.0),
                flex_shrink: 0.0,
                ..default()
            },
            Ink::Icon,
            Pickable::IGNORE,
        ))
        .id()
}

/// The check mark and the faint shortcut at a button's right end, as a
/// menu entry shows them; none when it has neither.
fn end(p: &props::Button, cx: &mut Cx) -> Option<Entity> {
    let shortcut = p.shortcut.as_deref().filter(|s| !s.is_empty());
    let checked = p.checked == Some(true);
    if shortcut.is_none() && !checked {
        return None;
    }
    let mut parts = Vec::new();
    if checked {
        let image = cx.icon(Icon::Check);
        parts.push(
            cx.commands
                .spawn((
                    ImageNode::new(image),
                    Node {
                        width: Val::Px(14.0),
                        height: Val::Px(14.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Ink::Icon,
                    Pickable::IGNORE,
                ))
                .id(),
        );
    }
    if let Some(keys) = shortcut {
        let look = Look {
            ink: Some(Ink::Meta),
            ..Look::new(Face::Regular, 11.0, FAINT)
        };
        parts.push(key_text(cx, keys, look));
    }
    Some(
        cx.commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(GAP),
                    margin: UiRect::left(Val::Auto),
                    padding: UiRect::left(Val::Px(GAP)),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_children(&parts)
            .id(),
    )
}
