//! Key symbols, button ends, avatars, frameless lists and tree rows.
use super::*;
use crate::element::text::{Run, runs};
use crate::{Icon, Ink};

#[test]
fn key_symbols_split_into_icons() {
    assert_eq!(
        runs("⇧⌘E"),
        [
            Run::Key(Icon::Shift),
            Run::Key(Icon::Command),
            Run::Words("E".into())
        ]
    );
    // Spaces beside a key stay, as non-breaking spaces.
    assert_eq!(
        runs("Save ⌘ S"),
        [
            Run::Words("Save\u{a0}".into()),
            Run::Key(Icon::Command),
            Run::Words("\u{a0}S".into()),
        ]
    );
    // A line without keys is left as it is.
    assert_eq!(runs("Save as"), [Run::Words("Save as".into())]);
}

#[test]
fn a_menu_entry_draws_its_shortcut_keys_and_check() {
    let mut app = app();
    let entry = |checked| {
        Element::of(props::Button {
            label: "Export ⌘".into(),
            action: "export".into(),
            variant: ButtonVariant::Menu,
            shortcut: Some("⇧⌘E".into()),
            checked,
            ..default()
        })
    };
    let root = app.world_mut().spawn(ElementRoot(entry(Some(true)))).id();
    app.update();
    let inks = |app: &mut App| {
        let world = app.world_mut();
        let mut q = world.query_filtered::<&Ink, With<ImageNode>>();
        let all: Vec<Ink> = q.iter(world).copied().collect();
        let count = |ink| all.iter().filter(|i| **i == ink).count();
        (count(Ink::Main), count(Ink::Meta), count(Ink::Icon))
    };
    // ⌘ in the label, ⇧⌘ in the faint shortcut, and the check mark.
    assert_eq!(inks(&mut app), (1, 2, 1));
    app.world_mut()
        .entity_mut(root)
        .insert(ElementRoot(entry(None)));
    app.update();
    assert_eq!(inks(&mut app), (1, 2, 0));
    let world = app.world_mut();
    let texts: Vec<String> = world
        .query::<&Text>()
        .iter(world)
        .map(|t| t.0.clone())
        .collect();
    assert!(texts.contains(&"Export\u{a0}".to_owned()), "{texts:?}");
    assert!(texts.contains(&"E".to_owned()), "{texts:?}");
}

#[test]
fn a_tab_button_is_a_tab_piece_lit_when_on() {
    let mut app = app();
    app.world_mut()
        .spawn(ElementRoot(Element::of(props::Button {
            label: "World".into(),
            action: "tab:world".into(),
            variant: ButtonVariant::Tab,
            on: true,
            ..default()
        })));
    app.update();
    let tab = sender(&mut app, "tab:world");
    let ui = app.world().get::<crate::Ui>(tab).copied().expect("a piece");
    assert_eq!((ui.kind, ui.on), (crate::Kind::Tab, true));
}

#[test]
fn an_avatar_takes_its_colour_from_its_seed() {
    assert_eq!(avatar_color(7), Color::srgb(0.30, 0.52, 0.46));
    assert_eq!(avatar_color(5), AVATAR_COLORS[0]);
    // A Luau seed arrives as a float.
    let element: Element = serde_json::from_value(json!({
        "type": "avatar", "initials": "al", "seed": 8.0, "action": "follow:ada",
        "on": true, "label": "Ada Lovelace",
    }))
    .expect("parses");
    let p: props::Avatar = element.props().expect("typed props");
    assert_eq!(p.seed, 8);
    let mut app = app();
    let root = app.world_mut().spawn(ElementRoot(element)).id();
    app.update();
    let avatar = sender(&mut app, "follow:ada");
    let world = app.world();
    assert_eq!(
        world.get::<BackgroundColor>(avatar).map(|b| b.0),
        Some(AVATAR_COLORS[3])
    );
    assert_eq!(
        world.get::<Tip>(avatar).map(|t| t.0.as_str()),
        Some("Ada Lovelace")
    );
    let world = app.world_mut();
    let texts: Vec<String> = world
        .query::<&Text>()
        .iter(world)
        .map(|t| t.0.clone())
        .collect();
    assert_eq!(texts, ["AL"]);
    world.trigger(Activate { entity: avatar });
    assert_eq!(
        events(&mut app),
        [ElementEvent::Action {
            root,
            action: "follow:ada".into()
        }]
    );
    let half: Result<props::Avatar, _> = serde_json::from_value(json!({
        "initials": "a", "seed": 1.5,
    }));
    assert!(half.is_err());
}

#[test]
fn a_list_without_frame_has_no_border_or_background() {
    let mut app = app();
    let list = |frame| ElementRoot(Element::of(props::List { frame, ..default() }));
    let root = app.world_mut().spawn(list(true)).id();
    app.update();
    let look = |app: &mut App| {
        let node = drawn(app)["list/at:0"];
        let world = app.world();
        (
            world.get::<Node>(node).map(|n| n.border),
            world.get::<BackgroundColor>(node).map(|b| b.0),
        )
    };
    assert_eq!(
        look(&mut app),
        (Some(UiRect::all(Val::Px(1.0))), Some(crate::OVERLAY))
    );
    app.world_mut().entity_mut(root).insert(list(false));
    app.update();
    let (border, background) = look(&mut app);
    assert_eq!(border, Some(UiRect::ZERO));
    assert!(background.is_none_or(|c| c.alpha() == 0.0));
    // Missing, `frame` is true.
    let p: props::List = serde_json::from_value(json!({})).expect("parses");
    assert!(p.frame);
}

#[test]
fn a_tree_row_keeps_the_arrow_gutter() {
    let mut app = app();
    let row = |key: &str, depth: f64, tree: bool, fold: Option<bool>| {
        Element::of(props::Item {
            label: key.into(),
            action: key.into(),
            depth,
            tree,
            fold,
            ..default()
        })
    };
    app.world_mut()
        .spawn(ElementRoot(Element::of(props::List::default()).children([
            row("plain", 0.0, false, None),
            row("tree", 0.0, true, None),
            row("folder", 0.0, true, Some(true)),
            row("member", 1.0, true, None),
            row("deep", 1.0, false, None),
        ])));
    app.update();
    let left = |app: &mut App, action: &str| {
        let row = sender(app, action);
        app.world().get::<Node>(row).map(|n| n.padding.left)
    };
    for (action, px) in [
        ("plain", 6.0),
        ("tree", 20.0),
        ("folder", 0.0),
        ("member", 32.0),
        ("deep", 32.0),
    ] {
        assert_eq!(left(&mut app, action), Some(Val::Px(px)), "{action}");
    }
}

#[test]
fn an_empty_luau_table_reads_as_an_empty_list() {
    let dialog: props::Dialog = serde_json::from_value(json!({
        "title": "Settings", "close": "close", "pages": {}, "secondary": {}
    }))
    .expect("an empty object is an empty list");
    assert!(dialog.pages.is_empty() && dialog.secondary.is_empty());
    let choice: props::Choice = serde_json::from_value(json!({
        "label": "L", "bind": "b", "value": "", "options": {}, "labels": {}
    }))
    .expect("choice");
    assert!(choice.options.is_empty());
    assert_eq!(choice.labels, Some(Vec::new()));
    assert!(
        serde_json::from_value::<props::Choice>(json!({
            "label": "L", "bind": "b", "value": "", "options": { "a": 1 }
        }))
        .is_err()
    );
}
