//! Drawing [`Element`] trees: a registry of [`Widget`]s by kind, and a
//! reconciler that touches only what changed between two trees.
use std::collections::{BTreeMap, HashMap};

use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::Activate;
use serde_json::{Map, Value};

use super::{Element, Props, props::Commit};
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
    /// A slider or colour is being dragged: a value to show, not yet to
    /// keep. A `Change` follows when it is let go.
    Preview {
        root: Entity,
        bind: String,
        value: Value,
    },
    /// An `item` with `drag` was dropped on an element with `drop` (an
    /// `item`, or a `list` for the space around its rows). `root` is the
    /// target's root.
    Drop {
        root: Entity,
        drag: String,
        drop: String,
    },
}

/// A described UI drawn under this entity, which should hold nothing else.
/// Replace it to redraw: an equal tree draws nothing, and a changed one
/// touches only the elements that changed.
#[derive(Component, Clone, Debug, Default, PartialEq)]
#[require(Node = root_node())]
pub struct ElementRoot(pub Element);

/// A root stacks its tree and stretches it to its own width, so a section
/// fills the panel it is put in.
fn root_node() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        ..default()
    }
}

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

/// Images a host names for use as icons (`icon = "houses/terrace.svg"`),
/// beside the kit's own icons. Fill it before drawing.
#[derive(Resource, Default)]
pub struct ImageIcons(pub HashMap<String, Handle<Image>>);

/// The name a hovered piece shows: a tool's label. Hosts draw it.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Tip(pub String);

/// What a widget draws with.
pub struct Cx<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    /// The entity holding the [`ElementRoot`]; events name it.
    pub root: Entity,
    /// The focused entity, which an update must not disturb.
    pub focus: Option<Entity>,
    icons: Option<&'a mut Icons>,
    images: Option<&'a mut Assets<Image>>,
    named: Option<&'a ImageIcons>,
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

    /// An icon by name: a kit icon, else an image the host named, else the
    /// generic part.
    pub fn icon_named(&mut self, name: &str) -> Handle<Image> {
        if let Some(icon) = Icon::named(name) {
            return self.icon(icon);
        }
        match self.named.and_then(|n| n.0.get(name)) {
            Some(image) => image.clone(),
            None => self.icon(Icon::Part),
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
    check: fn(&Element) -> Result<(), String>,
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
                check: |element| element.props::<W::Props>().map(|_| ()),
            },
        );
    }

    /// The kinds, by name.
    pub fn kinds(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.0.keys().copied()
    }

    /// What is wrong with a tree, each problem with its path (`popover > number[1]`): a kind
    /// that is not registered, a property the kind does not have, one of the wrong type.
    /// Empty when the tree can be drawn exactly as written.
    pub fn check(&self, element: &Element) -> Vec<String> {
        let mut problems = Vec::new();
        self.check_at(element, &element.kind, &mut problems);
        problems
    }

    fn check_at(&self, element: &Element, path: &str, problems: &mut Vec<String>) {
        match self.0.get(element.kind.as_str()) {
            None => problems.push(format!("{path}: no kind \"{}\"", element.kind)),
            Some(registered) => {
                let schema = (registered.schema)();
                let known = schema.get("properties").and_then(Value::as_object);
                for name in element.props.keys() {
                    if known.is_some_and(|known| !known.contains_key(name)) {
                        problems.push(format!("{path}: {} has no property \"{name}\"", element.kind));
                    }
                }
                if let Err(error) = (registered.check)(element) {
                    problems.push(format!("{path}: {error}"));
                }
            }
        }
        for (i, child) in element.children.iter().enumerate() {
            self.check_at(child, &format!("{path} > {}[{i}]", child.kind), problems);
        }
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
    named: Option<Res<ImageIcons>>,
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
            named: named.as_deref(),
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
    pub commit: Commit,
    /// A number is shown multiplied by this, and sent divided by it
    /// (degrees shown for radians kept).
    pub factor: f64,
}

/// A button that opens or closes a list under it (`popup`).
#[derive(Component, Clone, Debug)]
pub struct Dropdown {
    pub popup: Entity,
}

/// The list a [`Dropdown`] opens.
#[derive(Component, Clone, Debug)]
pub struct DropdownList;

pub(crate) fn on_activate(
    event: On<Activate>,
    actions: Query<&OnAction>,
    presses: Query<&OnPress>,
    dropdowns: Query<&Dropdown>,
    lists: Query<(), With<DropdownList>>,
    parents: Query<&ChildOf>,
    mut nodes: Query<&mut Node, With<DropdownList>>,
    mut out: MessageWriter<ElementEvent>,
) {
    if let Ok(dropdown) = dropdowns.get(event.entity) {
        if let Ok(mut node) = nodes.get_mut(dropdown.popup) {
            node.display = match node.display {
                Display::None => Display::Flex,
                _ => Display::None,
            };
        }
        return;
    }
    // A choice in an open list closes it.
    if actions.contains(event.entity) || presses.contains(event.entity) {
        let list = parents
            .iter_ancestors(event.entity)
            .find(|e| lists.contains(*e));
        if let Some(mut node) = list.and_then(|l| nodes.get_mut(l).ok()) {
            node.display = Display::None;
        }
    }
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

/// The value a field holds, if it is valid.
fn value_of(edit: &OnEdit, text: &EditableText) -> Option<Value> {
    let typed = text.value().to_string();
    match edit.number {
        None => Some(Value::String(typed)),
        Some((min, max)) => {
            let shown = parse_number(&typed, min, max)?.as_f64()?;
            let factor = if edit.factor == 0.0 { 1.0 } else { edit.factor };
            if factor == 1.0 {
                return parse_number(&typed, min, max);
            }
            Some(Value::from(shown / factor))
        }
    }
}

/// Typing in a focused field marks it while its value is not valid, and
/// sends each valid value of a [`Commit::Typing`] field.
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
        let value = value_of(edit, text);
        if let Ok(mut border) = frames.get_mut(edit.frame) {
            border.set_if_neq(BorderColor::all(if value.is_some() {
                Color::NONE
            } else {
                BAD
            }));
        }
        if let (Some(value), Commit::Typing) = (value, edit.commit) {
            out.write(ElementEvent::Change {
                root: edit.root,
                bind: edit.bind.clone(),
                value,
            });
        }
    }
}

/// A [`Commit::Enter`] field sends its value on Enter, or when the focus
/// leaves it, if the value is valid.
pub(crate) fn commits(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    focus: Option<Res<InputFocus>>,
    fields: Query<(&OnEdit, &EditableText)>,
    mut before: Local<Option<Entity>>,
    mut out: MessageWriter<ElementEvent>,
) {
    let now = focus.as_ref().and_then(|f| f.get());
    let left = before.filter(|b| Some(*b) != now);
    *before = now.filter(|f| fields.contains(*f));
    let enter = keys.is_some_and(|k| k.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]));
    for target in left.into_iter().chain(now.filter(|_| enter)) {
        let Ok((edit, text)) = fields.get(target) else {
            continue;
        };
        if edit.commit != Commit::Enter {
            continue;
        }
        if let Some(value) = value_of(edit, text) {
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
        return format!("{}", v as i64);
    }
    // Six significant digits: a value kept as an f32 (0.1) reads as typed,
    // not as 0.10000000149.
    let digits = (5 - v.abs().log10().floor() as i32).clamp(0, 12) as usize;
    let text = format!("{v:.digits$}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    text.to_owned()
}

/// Escape, or a press anywhere but on an open list or its button, closes
/// the list; so opening one closes the others.
pub(crate) fn close_dropdowns(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    hovered: Option<Res<bevy::picking::hover::HoverMap>>,
    parents: Query<&ChildOf>,
    openers: Query<(Entity, &Dropdown)>,
    mut lists: Query<(Entity, &mut Node), With<DropdownList>>,
) {
    let escape = keys.is_some_and(|k| k.just_pressed(KeyCode::Escape));
    let pressed = mouse.is_some_and(|m| m.get_just_pressed().next().is_some());
    if !escape && !pressed {
        return;
    }
    let under = pressed_on(hovered.as_deref(), &parents);
    for (list, mut node) in &mut lists {
        if node.display == Display::None {
            continue;
        }
        let opener = openers
            .iter()
            .find(|(_, d)| d.popup == list)
            .map(|(e, _)| e);
        let inside = under.contains(&list) || opener.is_some_and(|o| under.contains(&o));
        if escape || !inside {
            node.display = Display::None;
        }
    }
}

/// Every entity under the pointer, with its ancestors.
pub(crate) fn pressed_on(
    hovered: Option<&bevy::picking::hover::HoverMap>,
    parents: &Query<&ChildOf>,
) -> std::collections::HashSet<Entity> {
    let mut under = std::collections::HashSet::new();
    for hits in hovered.into_iter().flat_map(|h| h.values()) {
        for hit in hits.keys() {
            under.insert(*hit);
            under.extend(parents.iter_ancestors(*hit));
        }
    }
    under
}

/// A slider that sends its value to `bind`.
#[derive(Component, Clone, Debug)]
pub struct OnSlide {
    pub root: Entity,
    pub bind: String,
    pub step: f64,
    /// Its readout, which shows the number until the host says otherwise.
    pub readout: Entity,
    pub numeric: bool,
}

pub(crate) fn slid(
    change: On<bevy::ui_widgets::ValueChange<f32>>,
    sliders: Query<&OnSlide>,
    mut texts: Query<&mut Text>,
    mut commands: Commands,
    mut out: MessageWriter<ElementEvent>,
) {
    let Ok(slide) = sliders.get(change.source) else {
        return;
    };
    let step = if slide.step > 0.0 { slide.step } else { 1.0 };
    let value = (f64::from(change.value) / step).round() * step;
    commands
        .entity(change.source)
        .insert(bevy::ui_widgets::SliderValue(value as f32));
    if slide.numeric
        && let Ok(mut text) = texts.get_mut(slide.readout)
    {
        text.0 = show_number(value);
    }
    let (root, bind, value) = (slide.root, slide.bind.clone(), Value::from(value));
    out.write(if change.is_final {
        ElementEvent::Change { root, bind, value }
    } else {
        ElementEvent::Preview { root, bind, value }
    });
}

/// A colour field that sends its value to `bind`.
#[derive(Component, Clone, Debug)]
pub struct OnColor {
    pub root: Entity,
    pub bind: String,
}

pub(crate) fn colored(
    change: On<bevy::ui_widgets::ValueChange<Color>>,
    fields: Query<&OnColor>,
    mut commands: Commands,
    mut out: MessageWriter<ElementEvent>,
) {
    let Ok(field) = fields.get(change.source) else {
        return;
    };
    // Colours here are opaque; the alpha slider has no meaning.
    let color = change.value.with_alpha(1.0);
    commands
        .entity(change.source)
        .insert(crate::ColorInput(color));
    let c = color.to_srgba();
    let value = Value::from(
        [c.red, c.green, c.blue]
            .map(|v| (f64::from(v.clamp(0.0, 1.0)) * 1000.0).round() / 1000.0)
            .to_vec(),
    );
    let (root, bind) = (field.root, field.bind.clone());
    out.write(if change.is_final {
        ElementEvent::Change { root, bind, value }
    } else {
        ElementEvent::Preview { root, bind, value }
    });
}
