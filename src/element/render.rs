//! Drawing [`Element`] trees: a registry of [`Widget`]s by kind, and a
//! reconciler that touches only what changed between two trees.
use std::collections::{BTreeMap, HashMap};

use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::Activate;
use serde_json::{Map, Value};

use super::{Element, Props};
use crate::{BAD, Icon, Icons};

/// What the host hears from a described UI. `root` is the entity holding the
/// [`ElementRoot`], so a host can tell its UIs apart.
#[derive(Message, Clone, Debug, PartialEq)]
pub enum ElementEvent {
    /// A button or tool was pressed.
    Action { root: Entity, action: String },
    /// A field, toggle or choice has a new valid value.
    Change {
        root: Entity,
        bind: String,
        value: Value,
    },
}

/// A described UI drawn under this entity, which should hold nothing else.
/// Replace it to redraw: an equal tree draws nothing, and a changed one
/// touches only the elements that changed.
#[derive(Component, Clone, Debug, Default, PartialEq)]
#[require(Node)]
pub struct ElementRoot(pub Element);

/// The tree last drawn under a root.
#[derive(Component)]
pub(crate) struct Drawn(Element);

/// The entities a widget made: its `node`, the `slot` its children go in
/// (none for a leaf, which takes no children; the slot holds nothing else)
/// and any parts the widget wants back when it updates.
#[derive(Clone, Debug, PartialEq)]
pub struct Parts {
    pub node: Entity,
    pub slot: Option<Entity>,
    pub extra: Vec<Entity>,
}

impl Parts {
    /// A widget without children.
    pub fn leaf(node: Entity) -> Self {
        Parts {
            node,
            slot: None,
            extra: Vec::new(),
        }
    }

    /// A widget whose children go in `slot`.
    pub fn container(node: Entity, slot: Entity) -> Self {
        Parts {
            node,
            slot: Some(slot),
            extra: Vec::new(),
        }
    }
}

/// A drawn element: what it was drawn from, to compare with the next tree.
#[derive(Component, Clone, Debug)]
pub struct Rendered {
    pub kind: String,
    pub id: String,
    props: Map<String, Value>,
    pub parts: Parts,
}

/// Marks an element that could not be drawn (unknown kind, bad props); it
/// shows the problem in its place instead.
#[derive(Component)]
pub struct ElementError;

/// What a widget draws with.
pub struct Cx<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    /// The entity holding the [`ElementRoot`]; events name it.
    pub root: Entity,
    /// The focused entity, which an update must not disturb.
    pub focus: Option<Entity>,
    icons: Option<&'a mut Icons>,
    images: Option<&'a mut Assets<Image>>,
}

impl Cx<'_, '_, '_> {
    /// The image of a kit icon (an empty handle where there are no images,
    /// as in tests).
    pub fn icon(&mut self, icon: Icon) -> Handle<Image> {
        match (&mut self.icons, &mut self.images) {
            (Some(icons), Some(images)) => icons.get(images, icon),
            _ => Handle::default(),
        }
    }
}

/// One kind of element.
pub trait Widget: Send + Sync + 'static {
    type Props: Props;

    /// Spawns the element (unparented; the reconciler places it).
    fn spawn(props: &Self::Props, cx: &mut Cx) -> Parts;

    /// Changes a drawn element to `props` in place. Returning false (the
    /// default) has it drawn anew, which is right for small widgets.
    fn update(_props: &Self::Props, _old: &Self::Props, _parts: &Parts, _cx: &mut Cx) -> bool {
        false
    }
}

type SpawnFn = fn(&Element, &mut Cx) -> Result<Parts, String>;
type UpdateFn = fn(&Element, &Map<String, Value>, &Parts, &mut Cx) -> Result<bool, String>;

struct Registered {
    spawn: SpawnFn,
    update: UpdateFn,
    schema: fn() -> schemars::Schema,
}

/// The kinds that can be drawn. The kit registers its own; add more with
/// [`AppWidgets::register_widget`].
#[derive(Resource, Default)]
pub struct Widgets(HashMap<&'static str, Registered>);

impl Widgets {
    pub fn register<W: Widget>(&mut self) {
        self.0.insert(
            W::Props::KIND,
            Registered {
                spawn: |element, cx| Ok(W::spawn(&element.props::<W::Props>()?, cx)),
                update: |element, old, parts, cx| {
                    let new = element.props::<W::Props>()?;
                    let old: W::Props = serde_json::from_value(Value::Object(old.clone()))
                        .map_err(|e| e.to_string())?;
                    Ok(W::update(&new, &old, parts, cx))
                },
                schema: || schemars::schema_for!(W::Props),
            },
        );
    }

    /// The kinds, by name.
    pub fn kinds(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.0.keys().copied()
    }

    /// Each kind's JSON Schema, for documentation and validation.
    pub fn schemas(&self) -> BTreeMap<&'static str, schemars::Schema> {
        self.0.iter().map(|(k, r)| (*k, (r.schema)())).collect()
    }
}

/// Registering widgets on an app.
pub trait AppWidgets {
    fn register_widget<W: Widget>(&mut self) -> &mut Self;
}

impl AppWidgets for App {
    fn register_widget<W: Widget>(&mut self) -> &mut Self {
        self.world_mut()
            .get_resource_or_init::<Widgets>()
            .register::<W>();
        self
    }
}

/// Draws roots whose tree changed.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(
    mut commands: Commands,
    roots: Query<(Entity, &ElementRoot, Option<&Drawn>), Changed<ElementRoot>>,
    rendered: Query<&Rendered>,
    children: Query<&Children>,
    widgets: Res<Widgets>,
    focus: Option<Res<InputFocus>>,
    mut icons: Option<ResMut<Icons>>,
    mut images: Option<ResMut<Assets<Image>>>,
) {
    for (root, ElementRoot(tree), drawn) in &roots {
        if drawn.is_some_and(|d| &d.0 == tree) {
            continue;
        }
        let mut cx = Cx {
            commands: &mut commands,
            root,
            focus: focus.as_ref().and_then(|f| f.get()),
            icons: icons.as_deref_mut(),
            images: images.as_deref_mut(),
        };
        let old = drawn_children(root, &children, &rendered);
        reconcile(
            &mut cx,
            &widgets,
            &rendered,
            &children,
            root,
            &old,
            std::slice::from_ref(tree),
        );
        commands.entity(root).insert(Drawn(tree.clone()));
    }
}

fn drawn_children(
    slot: Entity,
    children: &Query<&Children>,
    rendered: &Query<&Rendered>,
) -> Vec<Entity> {
    children
        .get(slot)
        .map(|c| c.iter().filter(|e| rendered.contains(*e)).collect())
        .unwrap_or_default()
}

/// Makes the drawn children of `slot` match `new`, keeping every element
/// whose kind and identity are unchanged.
fn reconcile(
    cx: &mut Cx,
    widgets: &Widgets,
    rendered: &Query<&Rendered>,
    children: &Query<&Children>,
    slot: Entity,
    old: &[Entity],
    new: &[Element],
) {
    let mut by_id: HashMap<(String, String), Entity> = old
        .iter()
        .filter_map(|e| {
            let r = rendered.get(*e).ok()?;
            Some(((r.kind.clone(), r.id.clone()), *e))
        })
        .collect();
    let mut order = Vec::with_capacity(new.len());
    for (index, element) in new.iter().enumerate() {
        let id = element.identity(index);
        let kept = by_id
            .remove(&(element.kind.clone(), id.clone()))
            .and_then(|e| rendered.get(e).ok().map(|r| (e, r.clone())));
        let (parts, reused) = match kept {
            Some((_, drawn)) if drawn.props == element.props => (drawn.parts, true),
            Some((entity, drawn)) => {
                let updated = widgets
                    .0
                    .get(element.kind.as_str())
                    .map(|w| (w.update)(element, &drawn.props, &drawn.parts, cx));
                if let Some(Ok(true)) = updated {
                    cx.commands.entity(entity).insert(Rendered {
                        props: element.props.clone(),
                        ..drawn.clone()
                    });
                    (drawn.parts, true)
                } else {
                    cx.commands.entity(entity).despawn();
                    (spawn(cx, widgets, element, id), false)
                }
            }
            None => (spawn(cx, widgets, element, id), false),
        };
        match parts.slot {
            Some(slot) => {
                let old = if reused {
                    drawn_children(slot, children, rendered)
                } else {
                    Vec::new()
                };
                reconcile(
                    cx,
                    widgets,
                    rendered,
                    children,
                    slot,
                    &old,
                    &element.children,
                );
            }
            None if !element.children.is_empty() => {
                warn!(
                    "{} takes no children; {} ignored",
                    element.kind,
                    element.children.len()
                );
            }
            None => {}
        }
        order.push(parts.node);
    }
    for (_, gone) in by_id {
        cx.commands.entity(gone).despawn();
    }
    cx.commands.entity(slot).replace_children(&order);
}

fn spawn(cx: &mut Cx, widgets: &Widgets, element: &Element, id: String) -> Parts {
    let made = match widgets.0.get(element.kind.as_str()) {
        Some(w) => (w.spawn)(element, cx),
        None => Err(format!("no widget \"{}\"", element.kind)),
    };
    let parts = made.unwrap_or_else(|problem| {
        warn!("{problem}");
        let node = cx
            .commands
            .spawn((
                ElementError,
                crate::text_wrap_in(crate::Type::Meta, problem, BAD),
            ))
            .id();
        Parts::leaf(node)
    });
    cx.commands.entity(parts.node).insert(Rendered {
        kind: element.kind.clone(),
        id,
        props: element.props.clone(),
        parts: parts.clone(),
    });
    parts
}

/// A button that sends an action.
#[derive(Component, Clone, Debug)]
pub struct OnAction {
    pub root: Entity,
    pub action: String,
}

/// A button that sets a value (toggles, choices).
#[derive(Component, Clone, Debug)]
pub struct OnPress {
    pub root: Entity,
    pub bind: String,
    pub value: Value,
}

/// An editor whose typing sets a value.
#[derive(Component, Clone, Debug)]
pub struct OnEdit {
    pub root: Entity,
    pub bind: String,
    /// Numbers only, within these bounds.
    pub number: Option<(Option<f64>, Option<f64>)>,
    /// The frame that shows an invalid value.
    pub frame: Entity,
}

pub(crate) fn on_activate(
    event: On<Activate>,
    actions: Query<&OnAction>,
    presses: Query<&OnPress>,
    mut out: MessageWriter<ElementEvent>,
) {
    if let Ok(a) = actions.get(event.entity) {
        out.write(ElementEvent::Action {
            root: a.root,
            action: a.action.clone(),
        });
    } else if let Ok(p) = presses.get(event.entity) {
        out.write(ElementEvent::Change {
            root: p.root,
            bind: p.bind.clone(),
            value: p.value.clone(),
        });
    }
}

/// Typing in a focused field sends its value when it is valid, and marks
/// the field while it is not.
pub(crate) fn edits(
    fields: Query<(Entity, &OnEdit, &EditableText), Changed<EditableText>>,
    focus: Option<Res<InputFocus>>,
    mut frames: Query<&mut BorderColor>,
    mut out: MessageWriter<ElementEvent>,
) {
    let focused = focus.as_ref().and_then(|f| f.get());
    for (entity, edit, text) in &fields {
        // Values set by a redraw are not edits.
        if focused != Some(entity) {
            continue;
        }
        let typed = text.value().to_string();
        let value = match edit.number {
            None => Some(Value::String(typed)),
            Some((min, max)) => parse_number(&typed, min, max),
        };
        if let Ok(mut border) = frames.get_mut(edit.frame) {
            border.set_if_neq(BorderColor::all(if value.is_some() {
                Color::NONE
            } else {
                BAD
            }));
        }
        if let Some(value) = value {
            out.write(ElementEvent::Change {
                root: edit.root,
                bind: edit.bind.clone(),
                value,
            });
        }
    }
}

/// A number typed into a field: whole numbers stay integers.
pub fn parse_number(typed: &str, min: Option<f64>, max: Option<f64>) -> Option<Value> {
    let v: f64 = typed.trim().parse().ok().filter(|v: &f64| v.is_finite())?;
    if min.is_some_and(|m| v < m) || max.is_some_and(|m| v > m) {
        return None;
    }
    Some(if v.fract() == 0.0 && v.abs() < 9e15 {
        Value::from(v as i64)
    } else {
        Value::from(v)
    })
}

/// A number as a field shows it.
pub fn show_number(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 9e15 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}
