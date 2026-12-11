//! Text, spacing and lists: `label`, `spacer`, `list` and its `item` rows,
//! with dragging rows onto drop targets and wheel scrolling of scroll areas.
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::picking::events::{PointerDragDrop, PointerDragEnter, PointerDragLeave};
use bevy::prelude::*;
use bevy::ui_widgets::Button as Pressable;

use super::props::{self, LabelSize, LabelTone};
use super::render::{Cx, ElementEvent, OnAction, Parts, Tip, Widget, Widgets};
use super::text::{Look, icon, key_text};
use super::widgets::column;
use crate::{
    ACCENT, BAD, DIM, FAINT, FG, FIELD, Face, Icon, Ink, Kind, ON_ACCENT, OVERLAY, RADIUS, Ui,
    font_at, piece,
};

pub(crate) fn register(widgets: &mut Widgets) {
    widgets.register::<LabelWidget>();
    widgets.register::<SpacerWidget>();
    widgets.register::<ListWidget>();
    widgets.register::<ItemWidget>();
}

/// Text in the kit's face at `px`.
fn words(cx: &mut Cx, text: &str, face: Face, px: f32, color: Color) -> Entity {
    cx.commands
        .spawn((
            Text::new(text.to_owned()),
            font_at(face, px),
            TextColor(color),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id()
}

/// A square icon-sized button sending `action`, named on hover.
fn icon_button(cx: &mut Cx, kind: Kind, name: &str, label: &str, action: Option<&str>) -> Entity {
    let glyph = icon(cx, name, 16.0, None);
    let button = cx
        .commands
        .spawn(piece(kind))
        .insert((
            Ui::new(kind),
            Tip(label.to_owned()),
            Node {
                width: Val::Px(27.0),
                height: Val::Px(27.0),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Px(RADIUS)),
                ..default()
            },
        ))
        .add_child(glyph)
        .id();
    if let Some(action) = action {
        cx.commands.entity(button).insert((
            Pressable,
            OnAction {
                root: cx.root,
                action: action.to_owned(),
            },
        ));
    }
    button
}

struct LabelWidget;
impl Widget for LabelWidget {
    type Props = props::Label;
    fn spawn(p: &props::Label, cx: &mut Cx) -> Parts {
        let (face, px) = match p.size {
            LabelSize::Small => (Face::Regular, 11.0),
            LabelSize::Body => (Face::Regular, 12.0),
            LabelSize::Title => (Face::SemiBold, 16.0),
            LabelSize::Mono => (Face::Mono, 12.0),
        };
        let color = match p.tone {
            LabelTone::Fg => FG,
            LabelTone::Dim => DIM,
            LabelTone::Faint => FAINT,
            LabelTone::Bad => BAD,
            LabelTone::Accent => ACCENT,
        };
        let text = key_text(
            cx,
            &p.text,
            Look {
                wrap: p.wrap,
                ..Look::new(face, px, color)
            },
        );
        if !p.wrap {
            cx.commands.entity(text).insert(Node {
                min_width: Val::Px(0.0),
                overflow: Overflow::clip_x(),
                ..default()
            });
        }
        let Some(name) = &p.icon else {
            return Parts::leaf(text);
        };
        let glyph = icon(cx, name, p.icon_size.unwrap_or(16.0), Some(color));
        let node = cx
            .commands
            .spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                min_width: Val::Px(0.0),
                ..default()
            })
            .add_children(&[glyph, text])
            .id();
        Parts::leaf(node)
    }
}

struct SpacerWidget;
impl Widget for SpacerWidget {
    type Props = props::Spacer;
    fn spawn(_: &props::Spacer, cx: &mut Cx) -> Parts {
        Parts::leaf(
            cx.commands
                .spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                })
                .id(),
        )
    }
}

/// A list's "nothing here" line, shown while `rows` holds no rows.
#[derive(Component, Clone, Debug)]
pub struct ListEmpty {
    pub rows: Entity,
}

/// A node the mouse wheel scrolls (the innermost one under the pointer
/// that has more to show).
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Scrolls;

struct ListWidget;
impl Widget for ListWidget {
    type Props = props::List;
    fn spawn(p: &props::List, cx: &mut Cx) -> Parts {
        let rows = cx.commands.spawn(column(0.0)).id();
        let mut inside = Vec::new();
        if let Some(empty) = &p.empty {
            let text = cx
                .commands
                .spawn((
                    Text::new(empty.clone()),
                    font_at(Face::Regular, 12.0),
                    TextColor(DIM),
                ))
                .id();
            let note = cx
                .commands
                .spawn((
                    ListEmpty { rows },
                    Node {
                        // Shown once it is known that there are no rows.
                        display: Display::None,
                        padding: UiRect::all(Val::Px(12.0)),
                        ..default()
                    },
                ))
                .add_child(text)
                .id();
            inside.push(note);
        }
        inside.push(rows);
        let scroller = cx
            .commands
            .spawn((
                Node {
                    max_height: p.max_height.map_or(Val::Auto, |h| Val::Px(h as f32)),
                    overflow: Overflow::scroll_y(),
                    ..column(0.0)
                },
                ScrollPosition::default(),
                Scrolls,
            ))
            .add_children(&inside)
            .id();
        let mut parts = vec![scroller];
        if let Some(add) = &p.add {
            let plus = icon_button(cx, Kind::Button, "plus", "Add", Some(add.as_str()));
            // There is no minus icon, so a dash is drawn as text.
            let dash = cx
                .commands
                .spawn((
                    Text::new("−"),
                    font_at(Face::Regular, 14.0),
                    TextColor(FG),
                    Ink::Main,
                    Pickable::IGNORE,
                ))
                .id();
            let minus = cx
                .commands
                .spawn(piece(Kind::Button))
                .insert((
                    Ui {
                        disabled: p.remove.is_none(),
                        ..Ui::new(Kind::Button)
                    },
                    Tip("Remove".into()),
                    Node {
                        width: Val::Px(27.0),
                        height: Val::Px(27.0),
                        flex_shrink: 0.0,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(Val::Px(RADIUS)),
                        ..default()
                    },
                ))
                .add_child(dash)
                .id();
            if let Some(remove) = &p.remove {
                cx.commands.entity(minus).insert((
                    Pressable,
                    OnAction {
                        root: cx.root,
                        action: remove.clone(),
                    },
                ));
            }
            parts.push(
                cx.commands
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(4.0),
                            padding: UiRect::all(Val::Px(4.0)),
                            border: UiRect::top(Val::Px(1.0)),
                            ..default()
                        },
                        BorderColor::all(FIELD),
                    ))
                    .add_children(&[plus, minus])
                    .id(),
            );
        }
        let node = cx
            .commands
            .spawn(Node {
                overflow: Overflow::clip(),
                flex_shrink: 0.0,
                ..column(0.0)
            })
            .add_children(&parts)
            .id();
        if p.frame {
            cx.commands
                .entity(node)
                .insert((BorderColor::all(FIELD), BackgroundColor(OVERLAY)));
            cx.commands
                .entity(node)
                .entry::<Node>()
                .and_modify(|mut n| {
                    n.border = UiRect::all(Val::Px(1.0));
                    n.border_radius = BorderRadius::all(Val::Px(6.0));
                });
        }
        if let Some(drop) = &p.drop {
            drop_target(cx, node, drop);
        }
        Parts {
            extra: vec![scroller],
            ..Parts::container(node, rows)
        }
    }
}

struct ItemWidget;
impl Widget for ItemWidget {
    type Props = props::Item;
    fn spawn(p: &props::Item, cx: &mut Cx) -> Parts {
        let depth = p.depth.max(0.0) as f32;
        // Fold arrows hang in the margin, so in a tree the icons at one
        // level line up with or without one. A plain list row has neither.
        let tree = p.tree || p.fold.is_some() || depth > 0.0 || p.guide;
        let left = match (tree, p.fold.is_some()) {
            (false, _) => 6.0,
            (true, true) => depth * 12.0,
            (true, false) => depth * 12.0 + 20.0,
        };
        let row = cx
            .commands
            .spawn(piece(Kind::Row))
            .insert((
                Ui::new(Kind::Row).on(p.selected),
                Pressable,
                OnAction {
                    root: cx.root,
                    action: p.action.clone(),
                },
                Node {
                    flex_direction: FlexDirection::Row,
                    height: Val::Px(30.0),
                    flex_shrink: 0.0,
                    width: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    padding: UiRect::new(Val::Px(left), Val::Px(2.0), Val::ZERO, Val::ZERO),
                    column_gap: Val::Px(6.0),
                    border_radius: BorderRadius::all(Val::Px(RADIUS)),
                    ..default()
                },
            ))
            .id();
        let mut inside = Vec::new();
        if p.guide {
            inside.push(
                cx.commands
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(7.0),
                            top: Val::Px(-8.0),
                            bottom: Val::Px(0.0),
                            width: Val::Px(1.0),
                            ..default()
                        },
                        BackgroundColor(FAINT.with_alpha(0.5)),
                        Pickable::IGNORE,
                    ))
                    .id(),
            );
        }
        if let Some(open) = p.fold {
            let arrow = cx.icon(if open {
                Icon::Chevron
            } else {
                Icon::ChevronRight
            });
            let arrow = cx
                .commands
                .spawn((
                    ImageNode::new(arrow),
                    Node {
                        width: Val::Px(14.0),
                        height: Val::Px(14.0),
                        ..default()
                    },
                    Ink::Icon,
                    Pickable::IGNORE,
                ))
                .id();
            let fold = cx
                .commands
                .spawn(Node {
                    width: Val::Px(14.0),
                    flex_shrink: 0.0,
                    ..default()
                })
                .add_child(arrow)
                .id();
            if let Some(action) = &p.fold_action {
                cx.commands.entity(fold).insert((
                    Pressable,
                    Tip(if open { "Collapse" } else { "Expand" }.into()),
                    OnAction {
                        root: cx.root,
                        action: action.clone(),
                    },
                ));
            } else {
                cx.commands.entity(fold).insert(Pickable::IGNORE);
            }
            inside.push(fold);
        }
        if let Some(on) = p.check {
            inside.push(checkbox(cx, on, p.check_action.as_deref()));
        }
        if let Some(name) = &p.icon {
            inside.push(icon(cx, name, 16.0, None));
        }
        let label = words(
            cx,
            &p.label,
            Face::Regular,
            13.0,
            if p.faint { FAINT } else { FG },
        );
        cx.commands.entity(label).insert(Node {
            flex_grow: 1.0,
            flex_basis: Val::Px(0.0),
            min_width: Val::Px(0.0),
            overflow: Overflow::clip_x(),
            ..default()
        });
        inside.push(label);
        if let Some(meta) = &p.meta {
            let meta = words(cx, meta, Face::Regular, 11.0, FAINT);
            cx.commands.entity(meta).insert(Ink::Meta);
            inside.push(meta);
        }
        if let Some(name) = &p.end_icon {
            let label = p.end_label.clone().unwrap_or_default();
            inside.push(icon_button(
                cx,
                Kind::IconButton,
                name,
                &label,
                p.end_action.as_deref(),
            ));
        }
        cx.commands.entity(row).add_children(&inside);
        if let Some(payload) = &p.drag {
            cx.commands.entity(row).insert(DragPayload(payload.clone()));
        }
        if let Some(drop) = &p.drop {
            drop_target(cx, row, drop);
        }
        Parts::leaf(row)
    }

    fn update(p: &props::Item, old: &props::Item, parts: &Parts, cx: &mut Cx) -> bool {
        // Selecting is the common change; anything else redraws the row.
        if (props::Item {
            selected: p.selected,
            ..old.clone()
        }) != *p
        {
            return false;
        }
        let on = p.selected;
        cx.commands
            .entity(parts.node)
            .entry::<Ui>()
            .and_modify(move |mut ui| ui.on = on);
        true
    }
}

/// A 16 px checkbox, ticked when `on`, sending `action` when clicked.
fn checkbox(cx: &mut Cx, on: bool, action: Option<&str>) -> Entity {
    let node = cx
        .commands
        .spawn((
            Node {
                width: Val::Px(16.0),
                height: Val::Px(16.0),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(3.0)),
                ..default()
            },
            BackgroundColor(if on { ACCENT } else { FIELD }),
            BorderColor::all(if on { ACCENT } else { FAINT }),
        ))
        .id();
    if on {
        let check = cx.icon(Icon::Check);
        let tick = cx
            .commands
            .spawn((
                ImageNode::new(check).with_color(ON_ACCENT),
                Node {
                    width: Val::Px(12.0),
                    height: Val::Px(12.0),
                    ..default()
                },
                Ink::Fixed,
                Pickable::IGNORE,
            ))
            .id();
        cx.commands.entity(node).add_child(tick);
    }
    match action {
        Some(action) => {
            cx.commands.entity(node).insert((
                Pressable,
                OnAction {
                    root: cx.root,
                    action: action.to_owned(),
                },
            ));
        }
        None => {
            cx.commands.entity(node).insert(Pickable::IGNORE);
        }
    }
    node
}

/// A row that can be dragged, and its payload.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct DragPayload(pub String);

/// Where dragged rows can be dropped, and the name it gives them.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct DropTarget {
    pub root: Entity,
    pub name: String,
}

fn drop_target(cx: &mut Cx, node: Entity, name: &str) {
    cx.commands.entity(node).insert(DropTarget {
        root: cx.root,
        name: name.to_owned(),
    });
}

/// The dragged row's payload: the press may have begun on a part of it.
fn payload_of(
    dragged: Entity,
    payloads: &Query<&DragPayload>,
    parents: &Query<&ChildOf>,
) -> Option<(Entity, String)> {
    std::iter::once(dragged)
        .chain(parents.iter_ancestors(dragged))
        .find_map(|e| payloads.get(e).ok().map(|p| (e, p.0.clone())))
}

/// The target a pointer over `entity` drops on: it, or the nearest that
/// holds it (a row that takes no drops hands them to its list).
fn target_of(
    entity: Entity,
    targets: &Query<&DropTarget>,
    parents: &Query<&ChildOf>,
) -> Option<Entity> {
    std::iter::once(entity)
        .chain(parents.iter_ancestors(entity))
        .find(|e| targets.contains(*e))
}

/// A target lights up while a row is dragged over it (not over itself).
/// These observers watch every entity and find the target themselves, so
/// they are added once for the app.
pub(crate) fn drag_over(
    mut over: On<PointerDragEnter>,
    payloads: Query<&DragPayload>,
    targets: Query<&DropTarget>,
    parents: Query<&ChildOf>,
    mut commands: Commands,
) {
    let Some(target) = target_of(over.entity, &targets, &parents) else {
        return;
    };
    over.propagate(false);
    if payload_of(over.dragged, &payloads, &parents).is_some_and(|(row, _)| row != target) {
        commands
            .entity(target)
            .insert(Outline::new(Val::Px(1.0), Val::Px(-1.0), ACCENT));
    }
}

pub(crate) fn drag_off(
    mut off: On<PointerDragLeave>,
    targets: Query<&DropTarget>,
    parents: Query<&ChildOf>,
    mut commands: Commands,
) {
    let Some(target) = target_of(off.entity, &targets, &parents) else {
        return;
    };
    off.propagate(false);
    commands.entity(target).remove::<Outline>();
}

/// A row dropped on a target (not on itself) is reported as a
/// [`ElementEvent::Drop`].
pub(crate) fn dropped(
    mut drop: On<PointerDragDrop>,
    payloads: Query<&DragPayload>,
    targets: Query<&DropTarget>,
    parents: Query<&ChildOf>,
    mut commands: Commands,
    mut out: MessageWriter<ElementEvent>,
) {
    let Some(target) = target_of(drop.entity, &targets, &parents) else {
        return;
    };
    drop.propagate(false);
    commands.entity(target).remove::<Outline>();
    let (Some((row, payload)), Ok(at)) = (
        payload_of(drop.dropped, &payloads, &parents),
        targets.get(target),
    ) else {
        return;
    };
    if row == target {
        return;
    }
    out.write(ElementEvent::Drop {
        root: at.root,
        drag: payload,
        drop: at.name.clone(),
    });
}

/// Shows a list's empty line while it has no rows.
pub(crate) fn show_empty(mut notes: Query<(&ListEmpty, &mut Node)>, children: Query<&Children>) {
    for (note, mut node) in &mut notes {
        let empty = children.get(note.rows).ok().is_none_or(|c| c.is_empty());
        let display = if empty { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
}

/// The mouse wheel scrolls the innermost [`Scrolls`] node under the pointer
/// that has more to show.
pub(crate) fn scroll_areas(
    wheel: Option<Res<AccumulatedMouseScroll>>,
    hovered: Option<Res<bevy::picking::hover::HoverMap>>,
    parents: Query<&ChildOf>,
    mut areas: Query<(&mut ScrollPosition, &ComputedNode), With<Scrolls>>,
) {
    let Some(wheel) = wheel else {
        return;
    };
    if wheel.delta.y == 0.0 {
        return;
    }
    let step = match wheel.unit {
        MouseScrollUnit::Line => 30.0,
        MouseScrollUnit::Pixel => 1.0,
    };
    let mut done = Vec::new();
    for hits in hovered.as_deref().into_iter().flat_map(|h| h.values()) {
        for hit in hits.keys() {
            let area = std::iter::once(*hit)
                .chain(parents.iter_ancestors(*hit))
                .find(|e| {
                    areas
                        .get(*e)
                        .is_ok_and(|(_, node)| node.content_size.y > node.size.y + 0.5)
                });
            let Some(area) = area.filter(|a| !done.contains(a)) else {
                continue;
            };
            done.push(area);
            if let Ok((mut position, node)) = areas.get_mut(area) {
                let end = (node.content_size.y - node.size.y).max(0.0) * node.inverse_scale_factor;
                position.y = (position.y - wheel.delta.y * step).clamp(0.0, end);
            }
        }
    }
}
