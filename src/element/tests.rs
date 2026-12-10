use super::*;
use bevy::ecs::message::Messages;
use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::Activate;
use serde_json::json;

fn app() -> App {
    let mut app = App::new();
    app.init_resource::<InputFocus>()
        .add_message::<ElementEvent>()
        .add_observer(on_activate)
        .add_systems(Update, (edits, draw).chain());
    register_builtin(&mut app);
    app
}

fn number(bind: &str, value: f64) -> Element {
    Element::of(props::Number {
        label: bind.into(),
        bind: bind.into(),
        value,
        ..default()
    })
}

fn popover(children: Vec<Element>) -> Element {
    Element::of(props::Popover {
        title: Some("Town".into()),
        icon: None,
    })
    .children(children)
}

/// The drawn element of each identity.
fn drawn(app: &mut App) -> std::collections::BTreeMap<String, Entity> {
    let world = app.world_mut();
    let mut q = world.query::<(Entity, &Rendered)>();
    q.iter(world)
        .map(|(e, r)| (format!("{}/{}", r.kind, r.id), e))
        .collect()
}

fn events(app: &mut App) -> Vec<ElementEvent> {
    app.world_mut()
        .resource_mut::<Messages<ElementEvent>>()
        .drain()
        .collect()
}

#[test]
fn a_description_is_plain_json() {
    let tree = gallery();
    let text = serde_json::to_string(&tree).expect("serializes");
    let back: Element = serde_json::from_str(&text).expect("parses");
    assert_eq!(back, tree);
    // Properties sit beside `type`; unknown ones are ignored by the kind.
    let element: Element = serde_json::from_value(json!({
        "type": "number", "label": "Spacing", "bind": "spacing", "value": 24,
        "from_a_newer_host": true,
    }))
    .expect("parses");
    let p: props::Number = element.props().expect("typed props");
    assert_eq!(p.value, 24.0);
}

#[test]
fn bad_props_name_the_element() {
    let element: Element =
        serde_json::from_value(json!({"type": "number", "bind": "spacing", "value": "x"}))
            .expect("parses");
    let problem = element
        .props::<props::Number>()
        .expect_err("value must be a number");
    assert!(problem.starts_with("number \"bind:spacing\""), "{problem}");
}

#[test]
fn identity_is_key_then_bind_then_action_then_position() {
    assert_eq!(number("a", 1.0).key("k").identity(3), "key:k");
    assert_eq!(number("a", 1.0).identity(3), "bind:a");
    let run = Element::of(props::Button {
        label: "Run".into(),
        action: "run".into(),
        ..default()
    });
    assert_eq!(run.identity(3), "action:run");
    assert_eq!(Element::of(props::Row {}).identity(3), "at:3");
}

#[test]
fn every_builtin_kind_draws_and_has_a_schema() {
    let mut app = app();
    let widgets = app.world().resource::<Widgets>();
    let schemas = widgets.schemas();
    for kind in [
        "popover", "section", "row", "strip", "button", "tool", "number", "text", "toggle",
        "choice", "note", "hint",
    ] {
        assert!(schemas.contains_key(kind), "no schema for {kind}");
    }
    let root = app.world_mut().spawn(ElementRoot(gallery())).id();
    app.update();
    let world = app.world_mut();
    assert_eq!(world.query::<&ElementError>().iter(world).count(), 0);
    let count = |e: &Element| -> usize {
        fn all(e: &Element) -> usize {
            1 + e.children.iter().map(all).sum::<usize>()
        }
        all(e)
    };
    assert_eq!(
        world.query::<&Rendered>().iter(world).count(),
        count(&gallery())
    );
    assert_eq!(world.get::<Children>(root).map(|c| c.len()), Some(1));
}

#[test]
fn an_unknown_kind_shows_its_problem_in_place() {
    let mut app = app();
    let tree = popover(vec![Element {
        kind: "dial".into(),
        ..default()
    }]);
    app.world_mut().spawn(ElementRoot(tree));
    app.update();
    let world = app.world_mut();
    assert_eq!(world.query::<&ElementError>().iter(world).count(), 1);
}

#[test]
fn an_equal_tree_draws_nothing_and_a_change_touches_only_its_element() {
    let mut app = app();
    let tree = popover(vec![number("a", 1.0), number("b", 2.0)]);
    let root = app.world_mut().spawn(ElementRoot(tree.clone())).id();
    app.update();
    let before = drawn(&mut app);
    app.world_mut().entity_mut(root).insert(ElementRoot(tree));
    app.update();
    assert_eq!(drawn(&mut app), before);

    let changed = popover(vec![number("a", 1.0), number("b", 5.0)]);
    app.world_mut()
        .entity_mut(root)
        .insert(ElementRoot(changed));
    app.update();
    let after = drawn(&mut app);
    assert_eq!(after["popover/at:0"], before["popover/at:0"]);
    assert_eq!(after["number/bind:a"], before["number/bind:a"]);
    assert_ne!(after["number/bind:b"], before["number/bind:b"]);
}

#[test]
fn siblings_keep_their_entities_when_one_before_them_goes() {
    let mut app = app();
    let root = app
        .world_mut()
        .spawn(ElementRoot(popover(vec![
            number("a", 1.0),
            number("b", 2.0),
            number("c", 3.0),
        ])))
        .id();
    app.update();
    let before = drawn(&mut app);
    app.world_mut()
        .entity_mut(root)
        .insert(ElementRoot(popover(vec![
            number("a", 1.0),
            number("c", 3.0),
        ])));
    app.update();
    let after = drawn(&mut app);
    assert!(!after.contains_key("number/bind:b"));
    assert_eq!(after["number/bind:c"], before["number/bind:c"]);
    // And the order under the popover's body follows the tree.
    let world = app.world();
    let body = world
        .get::<Rendered>(after["popover/at:0"])
        .and_then(|r| r.parts.slot)
        .expect("a body");
    let order: Vec<Entity> = world
        .get::<Children>(body)
        .map(|c| c.to_vec())
        .unwrap_or_default();
    assert_eq!(order, vec![after["number/bind:a"], after["number/bind:c"]]);
}

#[test]
fn a_field_being_typed_in_keeps_its_text_and_focus() {
    let mut app = app();
    let root = app
        .world_mut()
        .spawn(ElementRoot(popover(vec![number("spacing", 24.0)])))
        .id();
    app.update();
    let field = drawn(&mut app)["number/bind:spacing"];
    let editor = app
        .world()
        .get::<Rendered>(field)
        .map(|r| r.parts.extra[1])
        .expect("an editor");
    app.world_mut()
        .resource_mut::<InputFocus>()
        .set(editor, bevy::input_focus::FocusCause::Pressed);
    // Typing "30" sends it; the host echoes the value back.
    app.world_mut()
        .entity_mut(editor)
        .insert(EditableText::new("30"));
    app.update();
    assert_eq!(
        events(&mut app),
        vec![ElementEvent::Change {
            root,
            bind: "spacing".into(),
            value: json!(30),
        }]
    );
    app.world_mut()
        .entity_mut(root)
        .insert(ElementRoot(popover(vec![number("spacing", 30.0)])));
    app.update();
    assert_eq!(drawn(&mut app)["number/bind:spacing"], field);
    assert!(app.world().get_entity(editor).is_ok());
}

#[test]
fn invalid_numbers_are_not_sent() {
    let mut app = app();
    let bounded = Element::of(props::Number {
        label: "Lanes".into(),
        bind: "lanes".into(),
        value: 2.0,
        min: Some(1.0),
        max: Some(8.0),
        unit: None,
        ..default()
    });
    app.world_mut().spawn(ElementRoot(popover(vec![bounded])));
    app.update();
    let field = drawn(&mut app)["number/bind:lanes"];
    let editor = app
        .world()
        .get::<Rendered>(field)
        .map(|r| r.parts.extra[1])
        .expect("an editor");
    app.world_mut()
        .resource_mut::<InputFocus>()
        .set(editor, bevy::input_focus::FocusCause::Pressed);
    for typed in ["", "x", "0", "9"] {
        app.world_mut()
            .entity_mut(editor)
            .insert(EditableText::new(typed));
        app.update();
        assert_eq!(events(&mut app), vec![], "{typed:?}");
    }
}

#[test]
fn buttons_send_actions_and_toggles_send_values() {
    let mut app = app();
    let root = app
        .world_mut()
        .spawn(ElementRoot(popover(vec![
            Element::of(props::Button {
                label: "Run".into(),
                action: "run".into(),
                variant: ButtonVariant::Primary,
            }),
            Element::of(props::Toggle {
                label: "Sidewalks".into(),
                bind: "sidewalks".into(),
                value: true,
            }),
        ])))
        .id();
    app.update();
    let world = app.world_mut();
    let run = world
        .query::<(Entity, &OnAction)>()
        .iter(world)
        .map(|(e, _)| e)
        .next()
        .expect("a button");
    let toggle = world
        .query::<(Entity, &OnPress)>()
        .iter(world)
        .map(|(e, _)| e)
        .next()
        .expect("a toggle");
    world.trigger(Activate { entity: run });
    world.trigger(Activate { entity: toggle });
    assert_eq!(
        events(&mut app),
        vec![
            ElementEvent::Action {
                root,
                action: "run".into()
            },
            ElementEvent::Change {
                root,
                bind: "sidewalks".into(),
                value: json!(false)
            },
        ]
    );
}

#[test]
fn icons_are_found_by_name() {
    use crate::Icon;
    assert_eq!(Icon::named("house"), Some(Icon::House));
    assert_eq!(Icon::named("chevron_right"), Some(Icon::ChevronRight));
    assert_eq!(Icon::named("Circle-Plus"), Some(Icon::CirclePlus));
    assert_eq!(Icon::named("nope"), None);
}

#[test]
fn an_enter_field_sends_when_the_focus_leaves_not_while_typing() {
    let mut app = app();
    app.add_systems(Update, commits);
    let field = Element::of(props::Number {
        label: "Floors".into(),
        bind: "entity.facade.floors".into(),
        value: 2.0,
        commit: props::Commit::Enter,
        ..default()
    });
    let root = app
        .world_mut()
        .spawn(ElementRoot(popover(vec![field])))
        .id();
    app.update();
    let drawn_field = drawn(&mut app)["number/bind:entity.facade.floors"];
    let editor = app
        .world()
        .get::<Rendered>(drawn_field)
        .map(|r| r.parts.extra[1])
        .expect("an editor");
    app.world_mut()
        .resource_mut::<InputFocus>()
        .set(editor, bevy::input_focus::FocusCause::Pressed);
    app.update();
    app.world_mut()
        .entity_mut(editor)
        .insert(EditableText::new("3"));
    app.update();
    assert_eq!(events(&mut app), vec![], "typing sends nothing");
    app.world_mut().resource_mut::<InputFocus>().clear();
    app.update();
    assert_eq!(
        events(&mut app),
        vec![ElementEvent::Change {
            root,
            bind: "entity.facade.floors".into(),
            value: json!(3),
        }]
    );
}

#[test]
fn a_tools_children_are_its_flyout() {
    let mut app = app();
    let tool = Element::of(props::Tool {
        icon: "house".into(),
        label: "Town".into(),
        action: "open:town".into(),
        menu: true,
        ..default()
    })
    .child(popover(vec![number("spacing", 24.0)]));
    app.world_mut().spawn(ElementRoot(tool));
    app.update();
    let found = drawn(&mut app);
    let world = app.world();
    let slot = world
        .get::<Rendered>(found["tool/action:open:town"])
        .and_then(|r| r.parts.slot)
        .expect("a flyout slot");
    assert_eq!(
        world.get::<Children>(slot).map(|c| c.to_vec()),
        Some(vec![found["popover/at:0"]])
    );
    let button = world
        .get::<Rendered>(found["tool/action:open:town"])
        .map(|r| r.parts.extra[0])
        .expect("a button");
    assert_eq!(world.get::<Tip>(button), Some(&Tip("Town".into())));
}
