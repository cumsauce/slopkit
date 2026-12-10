//! `dialog`: a modal card over a dim backdrop. Title and close on top (or a
//! question in their place), pages down the left, the body, secondary
//! actions bottom left and the primary bottom right.
use bevy::prelude::*;
use bevy::ui_widgets::Button as Pressable;

use super::props::{self, DialogAction, DialogAsk};
use super::render::{
    Cx, Dropdown, DropdownList, ElementEvent, OnAction, Parts, Tip, Widget, Widgets,
};
use super::widgets::{column, dropdown_list};
use crate::{
    BAD, FG, FIELD, Face, Icon, Ink, Kind, LINE, PANEL, RADIUS, ROW_H, Ui, WARN, button, font_at,
    overlay_shadow, piece,
};

pub(crate) fn register(widgets: &mut Widgets) {
    widgets.register::<DialogWidget>();
}

/// A dialog's close action, which Escape sends.
#[derive(Component, Clone, Debug)]
pub struct DialogClose {
    pub root: Entity,
    pub action: String,
}

fn send(cx: &mut Cx, node: Entity, action: &str) {
    cx.commands.entity(node).insert((
        Pressable,
        OnAction {
            root: cx.root,
            action: action.to_owned(),
        },
    ));
}

/// A button of `kind` that sends `act`.
fn act_button(cx: &mut Cx, kind: Kind, act: &DialogAction) -> Entity {
    let node = cx.commands.spawn(button(kind, act.label.clone())).id();
    cx.commands.entity(node).insert(OnAction {
        root: cx.root,
        action: act.action.clone(),
    });
    node
}

fn grow(cx: &mut Cx) -> Entity {
    cx.commands
        .spawn(Node {
            flex_grow: 1.0,
            ..default()
        })
        .id()
}

/// The question bar that replaces the title row.
fn warning(cx: &mut Cx, ask: &DialogAsk) -> Entity {
    let text = cx
        .commands
        .spawn((
            Text::new(ask.text.clone()),
            font_at(Face::Regular, 12.0),
            TextColor(FG),
        ))
        .id();
    let words = cx
        .commands
        .spawn(Node {
            flex_grow: 1.0,
            min_width: Val::Px(0.0),
            ..default()
        })
        .add_child(text)
        .id();
    let cancel = act_button(cx, Kind::Button, &ask.cancel);
    // The dangerous choice: red text and a red ring, which painting leaves.
    let label = cx
        .commands
        .spawn((
            Text::new(ask.confirm.label.clone()),
            font_at(Face::Regular, 13.0),
            TextColor(BAD),
            Ink::Fixed,
            Pickable::IGNORE,
        ))
        .id();
    let confirm = cx
        .commands
        .spawn(piece(Kind::Button))
        .insert((
            Outline::new(Val::Px(1.0), Val::ZERO, BAD),
            Node {
                flex_direction: FlexDirection::Row,
                height: Val::Px(ROW_H),
                padding: UiRect::horizontal(Val::Px(12.0)),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Px(RADIUS)),
                ..default()
            },
        ))
        .add_child(label)
        .id();
    send(cx, confirm, &ask.confirm.action);
    cx.commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                column_gap: Val::Px(8.0),
                min_height: Val::Px(44.0),
                align_items: AlignItems::Center,
                border: UiRect::bottom(Val::Px(1.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(Color::srgb(0.23, 0.2, 0.15)),
            BorderColor::all(WARN),
        ))
        .add_children(&[words, cancel, confirm])
        .id()
}

/// The title row: the title and a close button.
fn header(cx: &mut Cx, title: &str, close: &str) -> Entity {
    let title = cx
        .commands
        .spawn((
            Text::new(title.to_owned()),
            font_at(Face::Regular, 13.0),
            TextColor(FG),
        ))
        .id();
    let x = cx.icon(Icon::X);
    let glyph = cx
        .commands
        .spawn((
            ImageNode::new(x),
            Node {
                width: Val::Px(16.0),
                height: Val::Px(16.0),
                ..default()
            },
            Ink::Icon,
            Pickable::IGNORE,
        ))
        .id();
    let shut = cx
        .commands
        .spawn(piece(Kind::IconButton))
        .insert((
            Tip("Close".into()),
            Node {
                width: Val::Px(27.0),
                height: Val::Px(27.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Px(RADIUS)),
                ..default()
            },
        ))
        .add_child(glyph)
        .id();
    send(cx, shut, close);
    cx.commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                padding: UiRect::new(Val::Px(16.0), Val::Px(8.0), Val::Px(8.0), Val::Px(8.0)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                border: UiRect::bottom(Val::Px(1.0)),
                min_height: Val::Px(44.0),
                flex_shrink: 0.0,
                ..default()
            },
            BorderColor::all(LINE),
        ))
        .add_children(&[title, shut])
        .id()
}

/// "More": a button opening the secondary actions upward.
fn more(cx: &mut Cx, items: &[DialogAction]) -> Entity {
    let list = dropdown_list(cx, 170.0);
    cx.commands
        .entity(list)
        .entry::<Node>()
        .and_modify(|mut n| {
            n.top = Val::Auto;
            n.bottom = Val::Percent(100.0);
            n.margin = UiRect::bottom(Val::Px(6.0));
        });
    cx.commands.entity(list).insert(GlobalZIndex(22));
    for item in items {
        let entry = act_button(cx, Kind::Row, item);
        cx.commands.entity(list).add_child(entry);
    }
    let chevron = cx.icon(Icon::Chevron);
    let arrow = cx
        .commands
        .spawn((
            ImageNode::new(chevron),
            Node {
                width: Val::Px(12.0),
                height: Val::Px(12.0),
                ..default()
            },
            Ink::Icon,
            Pickable::IGNORE,
        ))
        .id();
    let opener = cx
        .commands
        .spawn((button(Kind::Button, "More"), Dropdown { popup: list }))
        .add_child(arrow)
        .id();
    cx.commands
        .spawn(column(0.0))
        .add_children(&[opener, list])
        .id()
}

struct DialogWidget;
impl Widget for DialogWidget {
    type Props = props::Dialog;
    fn spawn(p: &props::Dialog, cx: &mut Cx) -> Parts {
        // Clicking outside closes, like the ×.
        let backdrop = cx
            .commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45)),
            ))
            .id();
        send(cx, backdrop, &p.close);
        let top = match &p.ask {
            Some(ask) => warning(cx, ask),
            None => header(cx, &p.title, &p.close),
        };
        let body = cx
            .commands
            .spawn((
                Node {
                    flex_grow: 1.0,
                    min_width: Val::Px(0.0),
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(14.0)),
                    overflow: Overflow::scroll_y(),
                    ..column(10.0)
                },
                ScrollPosition::default(),
                super::lists::Scrolls,
            ))
            .id();
        let mut middle = Vec::new();
        if !p.pages.is_empty() {
            let mut tabs = Vec::new();
            for page in &p.pages {
                let tab = act_button(
                    cx,
                    Kind::Row,
                    &DialogAction {
                        label: page.label.clone(),
                        action: page.action.clone(),
                    },
                );
                cx.commands
                    .entity(tab)
                    .insert(Ui::new(Kind::Row).on(page.on));
                tabs.push(tab);
            }
            middle.push(
                cx.commands
                    .spawn((
                        Node {
                            width: Val::Px(120.0),
                            flex_shrink: 0.0,
                            padding: UiRect::all(Val::Px(10.0)),
                            border: UiRect::right(Val::Px(1.0)),
                            ..column(2.0)
                        },
                        BorderColor::all(LINE),
                    ))
                    .add_children(&tabs)
                    .id(),
            );
        }
        middle.push(body);
        let middle = cx
            .commands
            .spawn(Node {
                flex_direction: FlexDirection::Row,
                flex_grow: 1.0,
                min_height: Val::Px(0.0),
                ..default()
            })
            .add_children(&middle)
            .id();
        let mut panel = vec![top, middle];
        if p.primary.is_some() || !p.secondary.is_empty() {
            let mut foot = Vec::new();
            match p.secondary.as_slice() {
                [] => {}
                [one] => foot.push(act_button(cx, Kind::Button, one)),
                many => foot.push(more(cx, many)),
            }
            foot.push(grow(cx));
            if let Some(primary) = &p.primary {
                foot.push(act_button(cx, Kind::Primary, primary));
            }
            panel.push(
                cx.commands
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
                            column_gap: Val::Px(8.0),
                            align_items: AlignItems::Center,
                            border: UiRect::top(Val::Px(1.0)),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BorderColor::all(LINE),
                    ))
                    .add_children(&foot)
                    .id(),
            );
        }
        let card = cx
            .commands
            .spawn((
                Node {
                    width: Val::Px(560.0),
                    height: Val::Px(440.0),
                    max_width: Val::Percent(100.0),
                    max_height: Val::Percent(100.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..column(0.0)
                },
                BackgroundColor(PANEL),
                BorderColor::all(FIELD),
                overlay_shadow(),
            ))
            .add_children(&panel)
            .id();
        let node = cx
            .commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    // The window's size: the host puts the root at its corner.
                    width: Val::Vw(100.0),
                    height: Val::Vh(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                GlobalZIndex(20),
                OverrideClip,
                Pickable::IGNORE,
                DialogClose {
                    root: cx.root,
                    action: p.close.clone(),
                },
            ))
            .add_children(&[backdrop, card])
            .id();
        Parts::container(node, body)
    }
}

/// Escape closes an open dialog, unless it closes a list in it first.
pub(crate) fn escape_dialogs(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    dialogs: Query<&DialogClose>,
    lists: Query<&Node, With<DropdownList>>,
    mut out: MessageWriter<ElementEvent>,
) {
    if !keys.is_some_and(|k| k.just_pressed(KeyCode::Escape)) {
        return;
    }
    if lists.iter().any(|n| n.display != Display::None) {
        return;
    }
    for close in &dialogs {
        out.write(ElementEvent::Action {
            root: close.root,
            action: close.action.clone(),
        });
    }
}
