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
        .add_observer(slid)
        .add_observer(colored)
        .add_observer(drag_over)
        .add_observer(drag_off)
        .add_observer(dropped)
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
    assert_eq!(Element::of(props::Row::default()).identity(3), "at:3");
}

#[test]
fn every_builtin_kind_draws_and_has_a_schema() {
    let mut app = app();
    let widgets = app.world().resource::<Widgets>();
    let schemas = widgets.schemas();
    for kind in [
        "popover", "section", "row", "strip", "button", "tool", "number", "text", "toggle",
        "choice", "note", "hint", "label", "spacer", "list", "item", "dialog", "avatar",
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
                ..default()
            }),
            Element::of(props::Toggle {
                label: "Sidewalks".into(),
                bind: "sidewalks".into(),
                value: true,
                tip: None,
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

#[test]
fn a_choice_opens_its_options_and_a_pick_sends_it_and_closes() {
    let mut app = app();
    let root = app
        .world_mut()
        .spawn(ElementRoot(Element::of(props::Choice {
            label: "Rendering".into(),
            bind: "rendering".into(),
            value: "lookup".into(),
            options: vec!["lookup".into(), "raymarched".into()],
            labels: Some(vec!["Lookup".into(), "Ray marched".into()]),
            tip: None,
        })))
        .id();
    app.update();
    let world = app.world_mut();
    let (opener, list) = world
        .query::<(Entity, &Dropdown)>()
        .iter(world)
        .map(|(e, d)| (e, d.popup))
        .next()
        .expect("a dropdown");
    let shown = |world: &mut World| world.get::<Node>(list).map(|n| n.display);
    assert_eq!(shown(world), Some(Display::None));
    world.trigger(Activate { entity: opener });
    assert_eq!(shown(world), Some(Display::Flex));
    let options: Vec<(Entity, serde_json::Value)> = world
        .query::<(Entity, &OnPress)>()
        .iter(world)
        .map(|(e, p)| (e, p.value.clone()))
        .collect();
    assert_eq!(options.len(), 2);
    let marched = options
        .iter()
        .find(|(_, v)| v == "raymarched")
        .expect("an option")
        .0;
    world.trigger(Activate { entity: marched });
    assert_eq!(shown(world), Some(Display::None));
    assert_eq!(
        events(&mut app),
        vec![ElementEvent::Change {
            root,
            bind: "rendering".into(),
            value: json!("raymarched"),
        }]
    );
}

#[test]
fn a_menu_button_opens_its_children() {
    let mut app = app();
    app.world_mut().spawn(ElementRoot(
        Element::of(props::Button {
            label: "Add atmosphere".into(),
            menu: true,
            ..default()
        })
        .child(Element::of(props::Button {
            label: "Mars".into(),
            action: "mars".into(),
            variant: ButtonVariant::Menu,
            ..default()
        })),
    ));
    app.update();
    let world = app.world_mut();
    let list = world
        .query::<&Dropdown>()
        .iter(world)
        .map(|d| d.popup)
        .next()
        .expect("a dropdown");
    let entries: Vec<Entity> = world
        .query::<(Entity, &OnAction)>()
        .iter(world)
        .map(|(e, _)| e)
        .collect();
    assert_eq!(entries.len(), 1, "the menu button itself sends nothing");
    let parent = world.get::<ChildOf>(entries[0]).map(ChildOf::parent);
    assert_eq!(parent, Some(list), "its children are in the list");
}

#[test]
fn sliders_and_colors_preview_while_dragged_and_change_when_let_go() {
    use bevy::ui_widgets::ValueChange;
    let mut app = app();
    let root = app
        .world_mut()
        .spawn(ElementRoot(popover(vec![
            Element::of(props::Slider {
                label: "Rotation".into(),
                bind: "sun.rotation".into(),
                value: 0.0,
                min: -180.0,
                max: 180.0,
                step: Some(5.0),
                readout: None,
            }),
            Element::of(props::Color {
                label: "Clear".into(),
                bind: "clear".into(),
                value: [0.0, 0.0, 0.0],
            }),
        ])))
        .id();
    app.update();
    let world = app.world_mut();
    let (track, readout) = world
        .query::<(Entity, &OnSlide)>()
        .iter(world)
        .map(|(e, s)| (e, s.readout))
        .next()
        .expect("a slider");
    let color = world
        .query::<(Entity, &OnColor)>()
        .iter(world)
        .map(|(e, _)| e)
        .next()
        .expect("a color");
    world.trigger(ValueChange {
        source: track,
        value: 42.0_f32,
        is_final: false,
    });
    world.trigger(ValueChange {
        source: track,
        value: 42.0_f32,
        is_final: true,
    });
    world.trigger(ValueChange {
        source: color,
        value: Color::srgb(1.0, 0.0, 0.0),
        is_final: true,
    });
    world.flush();
    assert_eq!(
        world.get::<Text>(readout).map(|t| t.0.clone()),
        Some("40".into()),
        "snapped to the step, shown as the number"
    );
    assert_eq!(
        events(&mut app),
        vec![
            ElementEvent::Preview {
                root,
                bind: "sun.rotation".into(),
                value: json!(40.0),
            },
            ElementEvent::Change {
                root,
                bind: "sun.rotation".into(),
                value: json!(40.0),
            },
            ElementEvent::Change {
                root,
                bind: "clear".into(),
                value: json!([1.0, 0.0, 0.0]),
            },
        ]
    );
}

#[test]
fn numbers_read_as_typed() {
    assert_eq!(show_number(0.1_f32 as f64), "0.1");
    assert_eq!(show_number(13.3_f32 as f64), "13.3");
    assert_eq!(show_number(0.028_f32 as f64), "0.028");
    assert_eq!(show_number(6360.0), "6360");
    assert_eq!(show_number(-0.5), "-0.5");
}

#[test]
fn a_vector_box_sends_its_own_value_through_the_factor() {
    let mut app = app();
    let root = app
        .world_mut()
        .spawn(ElementRoot(Element::of(props::Vector {
            label: "Rotation".into(),
            bind: "rotation".into(),
            value: vec![0.0, std::f64::consts::FRAC_PI_2, 0.0],
            factor: Some(180.0 / std::f64::consts::PI),
            ..default()
        })))
        .id();
    app.update();
    let world = app.world_mut();
    let editors: Vec<(Entity, String)> = world
        .query::<(Entity, &OnEdit)>()
        .iter(world)
        .map(|(e, o)| (e, o.bind.clone()))
        .collect();
    let (y, _) = editors
        .iter()
        .find(|(_, b)| b == "rotation.1")
        .expect("a Y box")
        .clone();
    assert_eq!(
        world.get::<EditableText>(y).map(|t| t.value().to_string()),
        Some("90".into())
    );
    world
        .resource_mut::<InputFocus>()
        .set(y, bevy::input_focus::FocusCause::Pressed);
    world.entity_mut(y).insert(EditableText::new("180"));
    app.update();
    let sent = events(&mut app);
    let ElementEvent::Change {
        root: r,
        bind,
        value,
    } = &sent[0]
    else {
        panic!("{sent:?}");
    };
    assert_eq!((*r, bind.as_str()), (root, "rotation.1"));
    assert!((value.as_f64().unwrap_or_default() - std::f64::consts::PI).abs() < 1e-9);
}

fn item(key: &str, drag: Option<&str>, drop: Option<&str>) -> Element {
    Element::of(props::Item {
        label: key.into(),
        action: format!("select:{key}"),
        drag: drag.map(Into::into),
        drop: drop.map(Into::into),
        ..default()
    })
    .key(key)
}

/// The entity holding the [`OnAction`] that sends `action`.
fn sender(app: &mut App, action: &str) -> Entity {
    let world = app.world_mut();
    world
        .query::<(Entity, &OnAction)>()
        .iter(world)
        .find(|(_, a)| a.action == action)
        .map(|(e, _)| e)
        .unwrap_or_else(|| panic!("nothing sends {action}"))
}

#[test]
fn a_label_wraps_and_reads_dim_unless_told() {
    let element: Element =
        serde_json::from_value(json!({"type": "label", "text": "Hello"})).expect("parses");
    let p: props::Label = element.props().expect("typed props");
    assert!(p.wrap);
    assert_eq!(p.tone, props::LabelTone::Dim);
    assert_eq!(p.size, props::LabelSize::Body);
    assert_eq!(
        p,
        props::Label {
            text: "Hello".into(),
            ..default()
        }
    );
}

#[test]
fn an_item_depth_from_luau_may_be_a_whole_float() {
    // Luau numbers arrive as floats.
    let element: Element = serde_json::from_value(
        json!({"type": "item", "label": "Terrace", "action": "a", "depth": 2.0}),
    )
    .expect("parses");
    let p: props::Item = element.props().expect("typed props");
    assert_eq!(p.depth, 2.0);
}

#[test]
fn an_item_sends_its_row_fold_check_and_end_actions() {
    let mut app = app();
    let root = app
        .world_mut()
        .spawn(ElementRoot(Element::of(props::List::default()).child(
            Element::of(props::Item {
                label: "Terrace".into(),
                action: "select".into(),
                fold: Some(false),
                fold_action: Some("fold".into()),
                check: Some(true),
                check_action: Some("check".into()),
                end_icon: Some("eye".into()),
                end_action: Some("hide".into()),
                end_label: Some("Hide Terrace".into()),
                ..default()
            }),
        )))
        .id();
    app.update();
    for action in ["select", "fold", "check", "hide"] {
        let entity = sender(&mut app, action);
        app.world_mut().trigger(Activate { entity });
    }
    let sent: Vec<String> = events(&mut app)
        .into_iter()
        .map(|e| match e {
            ElementEvent::Action { root: r, action } if r == root => action,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(sent, ["select", "fold", "check", "hide"]);
}

#[test]
fn selecting_an_item_keeps_its_row() {
    let mut app = app();
    let list = |selected: bool| {
        Element::of(props::List::default()).child(Element::of(props::Item {
            label: "Terrace".into(),
            action: "select".into(),
            selected,
            ..default()
        }))
    };
    let root = app.world_mut().spawn(ElementRoot(list(false))).id();
    app.update();
    let before = drawn(&mut app);
    app.world_mut()
        .entity_mut(root)
        .insert(ElementRoot(list(true)));
    app.update();
    assert_eq!(drawn(&mut app), before);
    let row = before["item/action:select"];
    assert_eq!(app.world().get::<crate::Ui>(row).map(|u| u.on), Some(true));
}

#[test]
fn a_list_shows_its_empty_line_only_without_rows() {
    let mut app = app();
    app.add_systems(Update, show_empty.after(draw));
    let list = |rows: Vec<Element>| {
        Element::of(props::List {
            empty: Some("No plugins".into()),
            add: Some("add".into()),
            ..default()
        })
        .children(rows)
    };
    let root = app.world_mut().spawn(ElementRoot(list(vec![]))).id();
    app.update();
    let shown = |app: &mut App| {
        let world = app.world_mut();
        world
            .query_filtered::<&Node, With<ListEmpty>>()
            .iter(world)
            .map(|n| n.display != Display::None)
            .next()
            .expect("an empty line")
    };
    assert!(shown(&mut app));
    app.world_mut()
        .entity_mut(root)
        .insert(ElementRoot(list(vec![item("a", None, None)])));
    app.update();
    assert!(!shown(&mut app));
    // The + sends; with no `remove`, − is drawn but sends nothing.
    sender(&mut app, "add");
    let world = app.world_mut();
    let disabled = world
        .query::<&crate::Ui>()
        .iter(world)
        .filter(|u| u.disabled)
        .count();
    assert_eq!(disabled, 1);
}

#[test]
fn dropping_a_row_names_its_payload_and_the_target() {
    use bevy::camera::NormalizedRenderTarget;
    use bevy::picking::backend::HitData;
    use bevy::picking::events::{Pointer, PointerDragDrop};
    use bevy::picking::pointer::{Location, PointerButton, PointerId};

    let mut app = app();
    let root = app
        .world_mut()
        .spawn(ElementRoot(
            Element::of(props::List {
                drop: Some("group:".into()),
                ..default()
            })
            .children([
                item("a", Some("a"), Some("group:x")),
                item("b", Some("b"), None),
            ]),
        ))
        .id();
    app.update();
    let rows: std::collections::HashMap<String, Entity> = {
        let world = app.world_mut();
        world
            .query::<(Entity, &DragPayload)>()
            .iter(world)
            .map(|(e, p)| (p.0.clone(), e))
            .collect()
    };
    let drop = |app: &mut App, dropped: Entity, on: Entity| {
        let camera = app.world_mut().spawn_empty().id();
        let location = Location {
            target: NormalizedRenderTarget::None {
                width: 100,
                height: 100,
            },
            position: Vec2::ZERO,
        };
        app.world_mut().trigger(PointerDragDrop {
            entity: on,
            pointer: Pointer::new(PointerId::Mouse, location),
            button: PointerButton::Primary,
            dropped,
            hit: HitData::new(camera, 0.0, None, None),
        });
    };
    // Onto a row without `drop`: the list around it takes it.
    drop(&mut app, rows["a"], rows["b"]);
    // Onto a row with `drop`: that row takes it, not the list too.
    drop(&mut app, rows["b"], rows["a"]);
    // Onto itself: nothing.
    drop(&mut app, rows["a"], rows["a"]);
    assert_eq!(
        events(&mut app),
        vec![
            ElementEvent::Drop {
                root,
                drag: "a".into(),
                drop: "group:".into()
            },
            ElementEvent::Drop {
                root,
                drag: "b".into(),
                drop: "group:x".into()
            },
        ]
    );
}

#[test]
fn a_dialog_sends_close_from_its_backdrop_and_escape() {
    let mut app = app();
    app.init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, escape_dialogs);
    let root = app
        .world_mut()
        .spawn(ElementRoot(
            Element::of(props::Dialog {
                title: "Settings".into(),
                close: "close".into(),
                primary: Some(props::DialogAction {
                    label: "Done".into(),
                    action: "done".into(),
                }),
                secondary: vec![
                    props::DialogAction {
                        label: "Export".into(),
                        action: "export".into(),
                    },
                    props::DialogAction {
                        label: "Reset".into(),
                        action: "reset".into(),
                    },
                ],
                ..default()
            })
            .child(number("a", 1.0)),
        ))
        .id();
    app.update();
    // Two secondaries go in a More menu.
    let world = app.world_mut();
    let list = world
        .query::<&Dropdown>()
        .iter(world)
        .map(|d| d.popup)
        .next()
        .expect("a More menu");
    let export = sender(&mut app, "export");
    assert_eq!(
        app.world().get::<ChildOf>(export).map(ChildOf::parent),
        Some(list)
    );
    // The backdrop and the × both close.
    let closers: Vec<Entity> = {
        let world = app.world_mut();
        world
            .query::<(Entity, &OnAction)>()
            .iter(world)
            .filter(|(_, a)| a.action == "close")
            .map(|(e, _)| e)
            .collect()
    };
    assert_eq!(closers.len(), 2);
    events(&mut app);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    assert_eq!(
        events(&mut app),
        vec![ElementEvent::Action {
            root,
            action: "close".into()
        }]
    );
}

mod text;
