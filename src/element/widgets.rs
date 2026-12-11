//! The kit's own kinds, drawn with its pieces and tokens. Sizes follow the
//! shared design (`design/` `.plugin-flyout`, `.plugin-field`, ...).
use bevy::prelude::*;
use bevy::ui_widgets::Button as Pressable;
use serde_json::Value;

use super::props;
use super::render::{
    Cx, Dropdown, DropdownList, OnAction, OnColor, OnEdit, OnPress, OnSlide, Parts, Tip, Widget,
    Widgets, show_number,
};
use crate::{
    DIM, FG, FIELD, Face, GAP, Icon, Ink, Kind, OVERLAY, OVERLAY_RADIUS, PANEL, RADIUS, RAISE,
    Type, Ui, button, font_at, overlay_shadow, piece, text_box_parts, text_in, text_wrap_in,
};

pub(crate) fn register(widgets: &mut Widgets) {
    widgets.register::<PopoverWidget>();
    widgets.register::<SectionWidget>();
    widgets.register::<RowWidget>();
    widgets.register::<ColumnWidget>();
    widgets.register::<StripWidget>();
    super::button::register(widgets);
    widgets.register::<ToolWidget>();
    widgets.register::<NumberWidget>();
    widgets.register::<TextWidget>();
    widgets.register::<ToggleWidget>();
    widgets.register::<ChoiceWidget>();
    widgets.register::<SliderWidget>();
    widgets.register::<ColorWidget>();
    widgets.register::<DividerWidget>();
    widgets.register::<VectorWidget>();
    widgets.register::<NoteWidget>();
    widgets.register::<HintWidget>();
    super::lists::register(widgets);
    super::dialog::register(widgets);
    super::people::register(widgets);
    super::timeline::register(widgets);
}

/// A row with `gap` between its children.
pub(super) fn row(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        column_gap: Val::Px(gap),
        ..default()
    }
}

pub(super) fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(gap),
        ..default()
    }
}

/// A label on the left and a control on the right, as `.plugin-field`.
fn field_row(cx: &mut Cx, label: &str, control: Entity, tip: Option<&str>) -> Entity {
    let label = cx
        .commands
        .spawn((text_in(Type::Meta, label, DIM), Node::default()))
        .id();
    let row = cx
        .commands
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: Val::Px(GAP),
            ..default()
        })
        .add_children(&[label, control])
        .id();
    if let Some(tip) = tip.filter(|t| !t.is_empty()) {
        cx.commands
            .entity(row)
            .insert((Tip(tip.into()), bevy::picking::hover::Hovered::default()));
    }
    row
}

/// The 96 px box of a field: its frame and editor.
fn field_box(cx: &mut Cx, value: String, edit: impl FnOnce(Entity) -> OnEdit) -> [Entity; 2] {
    let (frame, editor) = text_box_parts(cx.commands, value);
    cx.commands.entity(frame).insert((
        Node {
            width: Val::Px(96.0),
            height: Val::Px(24.0),
            align_items: AlignItems::Center,
            padding: UiRect::horizontal(Val::Px(4.0)),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(4.0)),
            flex_shrink: 0.0,
            ..default()
        },
        BorderColor::all(Color::NONE),
    ));
    cx.commands.entity(editor).insert(edit(frame));
    [frame, editor]
}

/// A small raised button showing a value, which sets another when pressed.
fn value_button(cx: &mut Cx, shown: String, on: bool, press: OnPress) -> Entity {
    let b = cx.commands.spawn((button(Kind::Button, shown), press)).id();
    cx.commands.entity(b).insert((
        Ui::new(Kind::Button).on(on),
        Node {
            min_width: Val::Px(96.0),
            height: Val::Px(24.0),
            padding: UiRect::horizontal(Val::Px(8.0)),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::Px(4.0)),
            flex_shrink: 0.0,
            ..default()
        },
    ));
    b
}

struct PopoverWidget;
impl Widget for PopoverWidget {
    type Props = props::Popover;
    fn spawn(p: &props::Popover, cx: &mut Cx) -> Parts {
        let body = cx.commands.spawn(column(4.0)).id();
        let node = cx
            .commands
            .spawn((
                Node {
                    min_width: Val::Px(220.0),
                    padding: UiRect::all(Val::Px(10.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..column(8.0)
                },
                BackgroundColor(PANEL),
                overlay_shadow(),
            ))
            .id();
        let mut top = Vec::new();
        if p.title.is_some() || p.icon.is_some() {
            let mut title = Vec::new();
            if let Some(icon) = &p.icon {
                let image = cx.icon_named(icon);
                title.push(
                    cx.commands
                        .spawn((
                            ImageNode::new(image).with_color(FG),
                            Node {
                                width: Val::Px(16.0),
                                height: Val::Px(16.0),
                                flex_shrink: 0.0,
                                ..default()
                            },
                        ))
                        .id(),
                );
            }
            if let Some(text) = &p.title {
                title.push(
                    cx.commands
                        .spawn((
                            Text::new(text.clone()),
                            font_at(Face::SemiBold, 13.0),
                            TextColor(FG),
                        ))
                        .id(),
                );
            }
            top.push(
                cx.commands
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        ..default()
                    })
                    .add_children(&title)
                    .id(),
            );
        }
        top.push(body);
        cx.commands.entity(node).add_children(&top);
        Parts::container(node, body)
    }
}

struct SectionWidget;
impl Widget for SectionWidget {
    type Props = props::Section;
    fn spawn(p: &props::Section, cx: &mut Cx) -> Parts {
        // A long title (an object's name) wraps inside the panel, breaking
        // within a word when it has to, rather than running past its edge.
        let mut heading = vec![
            cx.commands
                .spawn(text_wrap_in(Type::Caption, &p.title, crate::FAINT))
                .insert((
                    TextLayout {
                        linebreak: LineBreak::WordOrCharacter,
                        ..default()
                    },
                    // It takes the row's free width (beside any meta) and
                    // wraps within it; shrunk to fit, it would wrap at
                    // every letter.
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        min_width: Val::Px(0.0),
                        ..default()
                    },
                ))
                .id(),
        ];
        if let Some(meta) = &p.meta {
            heading.push(
                cx.commands
                    .spawn(text_in(Type::Meta, meta, crate::FAINT))
                    .id(),
            );
        }
        // A folding section: an arrow before the title, and the whole
        // heading a button that sends `action`.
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
                        width: Val::Px(12.0),
                        height: Val::Px(12.0),
                        flex_shrink: 0.0,
                        margin: UiRect::right(Val::Px(4.0)),
                        ..default()
                    },
                    Ink::Meta,
                    Pickable::IGNORE,
                ))
                .id();
            heading.insert(0, arrow);
        }
        let heading = cx
            .commands
            .spawn(Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .add_children(&heading)
            .id();
        if let (Some(open), Some(action)) = (p.fold, &p.action) {
            cx.commands.entity(heading).insert((
                Pressable,
                Tip(if open { "Collapse" } else { "Expand" }.into()),
                OnAction {
                    root: cx.root,
                    action: action.clone(),
                },
            ));
        }
        let mut body = column(6.0);
        if p.fold == Some(false) {
            body.display = Display::None;
        }
        let body = cx.commands.spawn(body).id();
        let node = cx
            .commands
            .spawn(column(6.0))
            .add_children(&[heading, body])
            .id();
        Parts::container(node, body)
    }
}

struct RowWidget;
impl Widget for RowWidget {
    type Props = props::Row;
    fn spawn(_: &props::Row, cx: &mut Cx) -> Parts {
        let node = cx
            .commands
            .spawn(Node {
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                row_gap: Val::Px(6.0),
                ..default()
            })
            .id();
        Parts::container(node, node)
    }
}

struct ColumnWidget;
impl Widget for ColumnWidget {
    type Props = props::Column;
    fn spawn(_: &props::Column, cx: &mut Cx) -> Parts {
        let node = cx
            .commands
            .spawn(Node {
                align_items: AlignItems::Center,
                ..column(4.0)
            })
            .id();
        Parts::container(node, node)
    }
}

struct StripWidget;
impl Widget for StripWidget {
    type Props = props::Strip;
    fn spawn(p: &props::Strip, cx: &mut Cx) -> Parts {
        // A row (or column) of tools on its own floating panel; each tool is
        // named by its tooltip.
        let node = cx
            .commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    min_height: Val::Px(40.0),
                    min_width: Val::Px(40.0),
                    padding: UiRect::all(Val::Px(4.0)),
                    border_radius: BorderRadius::all(Val::Px(OVERLAY_RADIUS)),
                    ..if p.vertical { column(2.0) } else { row(2.0) }
                },
                BackgroundColor(OVERLAY),
                overlay_shadow(),
            ))
            .id();
        Parts::container(node, node)
    }
}

/// The tallest a dropdown list grows before it scrolls, px.
const DROPDOWN_HEIGHT: f32 = 320.0;

/// A list that opens under its anchor (closed at first), above the rest. It
/// is not cut by the panel it sits in, and scrolls when long.
pub(super) fn dropdown_list(cx: &mut Cx, min_width: f32) -> Entity {
    cx.commands
        .spawn((
            DropdownList,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                top: Val::Percent(100.0),
                left: Val::Px(0.0),
                margin: UiRect::top(Val::Px(4.0)),
                min_width: Val::Px(min_width.max(156.0)),
                // A long list (a material library) scrolls.
                max_height: Val::Px(DROPDOWN_HEIGHT),
                overflow: Overflow::scroll_y(),
                padding: UiRect::all(Val::Px(4.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..column(0.0)
            },
            BackgroundColor(RAISE),
            BorderColor::all(FIELD),
            overlay_shadow(),
            // Above every panel, and not cut by the one that holds it.
            GlobalZIndex(20),
            OverrideClip,
            ScrollPosition::default(),
            super::lists::Scrolls,
        ))
        .id()
}

struct ToolWidget;
impl Widget for ToolWidget {
    type Props = props::Tool;
    fn spawn(p: &props::Tool, cx: &mut Cx) -> Parts {
        // Its icon, or with none its label as text.
        let text = p.icon.is_empty();
        let icon = if text {
            let look = super::text::Look {
                ink: Some(Ink::Main),
                ..super::text::Look::new(crate::Face::Regular, 13.0, crate::FG)
            };
            super::text::key_text(cx, &p.label, look)
        } else {
            let image = cx.icon_named(&p.icon);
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
                .id()
        };
        let button = cx
            .commands
            .spawn((
                piece(Kind::IconButton),
                Pressable,
                OnAction {
                    root: cx.root,
                    action: p.action.clone(),
                },
            ))
            .insert((
                Ui::new(Kind::IconButton).on(p.on),
                Node {
                    width: if text { Val::Auto } else { Val::Px(32.0) },
                    min_width: Val::Px(32.0),
                    padding: UiRect::horizontal(Val::Px(if text { 12.0 } else { 0.0 })),
                    height: Val::Px(32.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(Val::Px(RADIUS)),
                    ..default()
                },
            ))
            .add_child(icon)
            .id();
        // Named on hover, unless it shows its name already.
        if !text && !p.label.is_empty() {
            cx.commands.entity(button).insert(Tip(p.label.clone()));
        }
        let mut parts = vec![button];
        if p.menu {
            let corner = cx.icon(Icon::Corner);
            parts.push(
                cx.commands
                    .spawn((
                        ImageNode::new(corner).with_color(DIM),
                        Node {
                            position_type: PositionType::Absolute,
                            right: Val::Px(0.0),
                            bottom: Val::Px(0.0),
                            width: Val::Px(8.0),
                            height: Val::Px(8.0),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .id(),
            );
        }
        // The flyout: the tool's children, to its right or under it.
        // The flyout: the tool's children, under it or to its right.
        let (left, top) = if p.beside {
            (Val::Px(42.0), Val::Px(0.0))
        } else {
            (Val::Px(0.0), Val::Px(38.0))
        };
        let slot = cx
            .commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left,
                    top,
                    ..default()
                },
                GlobalZIndex(10),
                OverrideClip,
            ))
            .id();
        parts.push(slot);
        let node = cx.commands.spawn(Node::default()).add_children(&parts).id();
        Parts {
            extra: vec![button],
            ..Parts::container(node, slot)
        }
    }

    fn update(p: &props::Tool, old: &props::Tool, parts: &Parts, cx: &mut Cx) -> bool {
        // Lighting a tool is the common change; anything else redraws it.
        if (props::Tool {
            on: p.on,
            ..old.clone()
        }) != *p
        {
            return false;
        }
        let on = p.on;
        if let Some(button) = parts.extra.first() {
            cx.commands
                .entity(*button)
                .entry::<Ui>()
                .and_modify(move |mut ui| ui.on = on);
        }
        true
    }
}

struct NumberWidget;
impl Widget for NumberWidget {
    type Props = props::Number;
    fn spawn(p: &props::Number, cx: &mut Cx) -> Parts {
        let root = cx.root;
        let (bind, bounds, commit) = (p.bind.clone(), (p.min, p.max), p.commit);
        let field = field_box(cx, show_number(p.value), |frame| OnEdit {
            root,
            bind,
            number: Some(bounds),
            frame,
            commit,
            factor: 1.0,
        });
        let label = match &p.unit {
            Some(unit) => format!("{} ({unit})", p.label),
            None => p.label.clone(),
        };
        let node = field_row(cx, &label, field[0], p.tip.as_deref());
        Parts {
            extra: field.to_vec(),
            ..Parts::leaf(node)
        }
    }

    fn update(p: &props::Number, old: &props::Number, parts: &Parts, cx: &mut Cx) -> bool {
        // While its box is being typed in, a field keeps what is typed.
        editing(parts, cx)
            && props::Number {
                value: p.value,
                ..old.clone()
            } == *p
    }
}

struct TextWidget;
impl Widget for TextWidget {
    type Props = props::Text;
    fn spawn(p: &props::Text, cx: &mut Cx) -> Parts {
        let root = cx.root;
        let (bind, commit) = (p.bind.clone(), p.commit);
        let field = field_box(cx, p.value.clone(), |frame| OnEdit {
            root,
            bind,
            number: None,
            frame,
            commit,
            factor: 1.0,
        });
        let node = match p.lines {
            // A taller box under the label, full width, wrapping its text.
            Some(lines) => {
                let [frame, editor] = field;
                cx.commands.entity(frame).insert(Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(lines.max(1) as f32 * 18.0 + 8.0),
                    align_items: AlignItems::FlexStart,
                    padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..default()
                });
                cx.commands.entity(editor).insert(TextLayout {
                    linebreak: LineBreak::WordBoundary,
                    ..default()
                });
                let label = cx
                    .commands
                    .spawn((text_in(Type::Meta, &p.label, DIM), Node::default()))
                    .id();
                cx.commands
                    .spawn(column(4.0))
                    .add_children(&[label, frame])
                    .id()
            }
            None => field_row(cx, &p.label, field[0], p.tip.as_deref()),
        };
        Parts {
            extra: field.to_vec(),
            ..Parts::leaf(node)
        }
    }

    fn update(p: &props::Text, old: &props::Text, parts: &Parts, cx: &mut Cx) -> bool {
        editing(parts, cx)
            && props::Text {
                value: p.value.clone(),
                ..old.clone()
            } == *p
    }
}

/// Whether the focus is in this field's box (`extra` is its frame and
/// editor).
fn editing(parts: &Parts, cx: &Cx) -> bool {
    cx.focus.is_some_and(|focus| parts.extra.contains(&focus))
}

struct ToggleWidget;
impl Widget for ToggleWidget {
    type Props = props::Toggle;
    fn spawn(p: &props::Toggle, cx: &mut Cx) -> Parts {
        let press = OnPress {
            root: cx.root,
            bind: p.bind.clone(),
            value: Value::Bool(!p.value),
        };
        let b = value_button(
            cx,
            if p.value { "On" } else { "Off" }.into(),
            p.value,
            press,
        );
        let node = field_row(cx, &p.label, b, p.tip.as_deref());
        Parts::leaf(node)
    }
}

struct ChoiceWidget;
impl Widget for ChoiceWidget {
    type Props = props::Choice;
    fn spawn(p: &props::Choice, cx: &mut Cx) -> Parts {
        let label_of = |i: usize| {
            p.labels
                .as_ref()
                .and_then(|l| l.get(i))
                .unwrap_or(&p.options[i])
                .clone()
        };
        let shown = p
            .options
            .iter()
            .position(|o| *o == p.value)
            .map_or_else(|| p.value.clone(), label_of);
        let list = dropdown_list(cx, 96.0);
        let check = cx.icon(Icon::Check);
        for (i, option) in p.options.iter().enumerate() {
            let entry = cx
                .commands
                .spawn((
                    button(Kind::Row, label_of(i)),
                    OnPress {
                        root: cx.root,
                        bind: p.bind.clone(),
                        value: Value::String(option.clone()),
                    },
                ))
                .id();
            if *option == p.value {
                let mark = cx
                    .commands
                    .spawn((
                        ImageNode::new(check.clone()),
                        Node {
                            width: Val::Px(14.0),
                            height: Val::Px(14.0),
                            margin: UiRect::left(Val::Auto),
                            ..default()
                        },
                        Ink::Icon,
                        Pickable::IGNORE,
                    ))
                    .id();
                cx.commands.entity(entry).add_child(mark);
            }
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
                    margin: UiRect::left(Val::Auto),
                    ..default()
                },
                Ink::Icon,
                Pickable::IGNORE,
            ))
            .id();
        let b = cx
            .commands
            .spawn((button(Kind::Button, shown), Dropdown { popup: list }))
            .add_child(arrow)
            .insert(Node {
                min_width: Val::Px(96.0),
                height: Val::Px(24.0),
                padding: UiRect::horizontal(Val::Px(8.0)),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Px(4.0)),
                flex_shrink: 0.0,
                ..default()
            })
            .id();
        let anchor = cx
            .commands
            .spawn(Node::default())
            .add_children(&[b, list])
            .id();
        Parts::leaf(field_row(cx, &p.label, anchor, p.tip.as_deref()))
    }
}

struct SliderWidget;
impl Widget for SliderWidget {
    type Props = props::Slider;
    fn spawn(p: &props::Slider, cx: &mut Cx) -> Parts {
        let shown = p.readout.clone().unwrap_or_else(|| show_number(p.value));
        let mut ids = (Entity::PLACEHOLDER, Entity::PLACEHOLDER);
        let node = cx.commands.spawn(column(0.0)).id();
        cx.commands.entity(node).with_children(|parent| {
            ids = crate::slider(
                parent,
                text_in(Type::Meta, &p.label, FG),
                text_in(Type::Meta, shown, DIM),
                p.value as f32,
                p.min as f32,
                p.max as f32,
            );
        });
        let (track, readout) = ids;
        let step = p.step.unwrap_or(1.0);
        cx.commands.entity(track).insert((
            bevy::ui_widgets::SliderStep(step as f32),
            OnSlide {
                root: cx.root,
                bind: p.bind.clone(),
                step,
                readout,
                numeric: p.readout.is_none(),
            },
        ));
        Parts {
            extra: vec![track, readout],
            ..Parts::leaf(node)
        }
    }

    fn update(p: &props::Slider, old: &props::Slider, parts: &Parts, cx: &mut Cx) -> bool {
        // A drag moves the value and its readout: kept in place, so the
        // drag goes on.
        if (props::Slider {
            value: p.value,
            readout: p.readout.clone(),
            ..old.clone()
        }) != *p
            || p.readout.is_some() != old.readout.is_some()
        {
            return false;
        }
        let [track, readout] = [parts.extra[0], parts.extra[1]];
        let value = p.value as f32;
        cx.commands
            .entity(track)
            .insert(bevy::ui_widgets::SliderValue(value));
        let shown = p.readout.clone().unwrap_or_else(|| show_number(p.value));
        cx.commands
            .entity(readout)
            .entry::<Text>()
            .and_modify(move |mut t| {
                if t.0 != shown {
                    t.0 = shown;
                }
            });
        true
    }
}

struct ColorWidget;
impl Widget for ColorWidget {
    type Props = props::Color;
    fn spawn(p: &props::Color, cx: &mut Cx) -> Parts {
        let [r, g, b] = p.value;
        let input = cx
            .commands
            .spawn((
                crate::color_input(Color::srgb(r, g, b)),
                OnColor {
                    root: cx.root,
                    bind: p.bind.clone(),
                },
            ))
            .id();
        cx.commands
            .entity(input)
            .entry::<Node>()
            .and_modify(|mut n| {
                // As wide as the other fields' boxes.
                n.width = Val::Px(96.0);
                n.flex_grow = 0.0;
                n.flex_shrink = 0.0;
            });
        let node = field_row(cx, &p.label, input, None);
        Parts {
            extra: vec![input],
            ..Parts::leaf(node)
        }
    }

    fn update(p: &props::Color, old: &props::Color, parts: &Parts, cx: &mut Cx) -> bool {
        // A new colour is set in place, so open sliders stay open.
        if (props::Color {
            value: p.value,
            ..old.clone()
        }) != *p
        {
            return false;
        }
        let [r, g, b] = p.value;
        let color = Color::srgb(r, g, b);
        cx.commands
            .entity(parts.extra[0])
            .entry::<crate::ColorInput>()
            .and_modify(move |mut c| {
                if c.0 != color {
                    c.0 = color;
                }
            });
        true
    }
}

struct VectorWidget;
impl Widget for VectorWidget {
    type Props = props::Vector;
    fn spawn(p: &props::Vector, cx: &mut Cx) -> Parts {
        const AXES: [(&str, Color); 4] = [
            ("X", Color::srgb(0.9, 0.55, 0.54)),
            ("Y", Color::srgb(0.55, 0.8, 0.61)),
            ("Z", Color::srgb(0.55, 0.71, 0.94)),
            ("W", DIM),
        ];
        let factor = p.factor.unwrap_or(1.0);
        let mut boxes = Vec::new();
        let mut extra = Vec::new();
        for (i, value) in p.value.iter().enumerate() {
            let (name, color) = match &p.labels {
                Some(labels) => (labels.get(i).map_or("", String::as_str), DIM),
                None => AXES.get(i).copied().unwrap_or(("", DIM)),
            };
            let (frame, editor) = text_box_parts(cx.commands, show_number(value * factor));
            cx.commands.entity(editor).insert(OnEdit {
                root: cx.root,
                bind: format!("{}.{i}", p.bind),
                number: Some((p.min, p.max)),
                frame,
                commit: p.commit,
                factor,
            });
            cx.commands.entity(frame).insert((
                Node {
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.0),
                    min_width: Val::Px(0.0),
                    height: Val::Px(24.0),
                    align_items: AlignItems::Center,
                    padding: UiRect::horizontal(Val::Px(5.0)),
                    column_gap: Val::Px(4.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..default()
                },
                BorderColor::all(Color::NONE),
            ));
            if !name.is_empty() {
                let letter = cx
                    .commands
                    .spawn((text_in(Type::Meta, name, color), Pickable::IGNORE))
                    .id();
                cx.commands.entity(frame).insert_children(0, &[letter]);
            }
            boxes.push(frame);
            extra.extend([frame, editor]);
        }
        let row = cx
            .commands
            .spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(5.0),
                ..default()
            })
            .add_children(&boxes)
            .id();
        let label = cx.commands.spawn(text_in(Type::Meta, &p.label, DIM)).id();
        let node = cx
            .commands
            .spawn(column(4.0))
            .add_children(&[label, row])
            .id();
        Parts {
            extra,
            ..Parts::leaf(node)
        }
    }

    fn update(p: &props::Vector, old: &props::Vector, parts: &Parts, cx: &mut Cx) -> bool {
        // While one of its boxes is typed in, it keeps what is typed.
        editing(parts, cx)
            && props::Vector {
                value: p.value.clone(),
                ..old.clone()
            } == *p
    }
}

struct DividerWidget;
impl Widget for DividerWidget {
    type Props = props::Divider;
    fn spawn(p: &props::Divider, cx: &mut Cx) -> Parts {
        let line = cx.commands.spawn(crate::divider(p.vertical)).id();
        if p.vertical {
            // A row seldom has a set height, so 100% of it is nothing:
            // stretch to the row instead.
            cx.commands
                .entity(line)
                .entry::<Node>()
                .and_modify(|mut n| {
                    n.height = Val::Auto;
                    n.min_height = Val::Px(16.0);
                    n.align_self = AlignSelf::Stretch;
                    n.margin = UiRect::vertical(Val::Px(4.0));
                });
        }
        Parts::leaf(line)
    }
}

struct NoteWidget;
impl Widget for NoteWidget {
    type Props = props::Note;
    fn spawn(p: &props::Note, cx: &mut Cx) -> Parts {
        Parts::leaf(
            cx.commands
                .spawn(text_wrap_in(Type::Meta, &p.text, DIM))
                .id(),
        )
    }
}

struct HintWidget;
impl Widget for HintWidget {
    type Props = props::Hint;
    fn spawn(p: &props::Hint, cx: &mut Cx) -> Parts {
        let text = cx
            .commands
            .spawn(text_wrap_in(Type::Meta, &p.text, DIM))
            .id();
        let node = cx
            .commands
            .spawn((
                Node {
                    max_width: Val::Px(150.0),
                    padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(PANEL),
            ))
            .add_child(text)
            .id();
        Parts::leaf(node)
    }
}
