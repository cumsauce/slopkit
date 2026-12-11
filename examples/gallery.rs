//! Draws [`slopkit::element::gallery`] in a window, to see the kit's own kinds
//! as Bevy draws them. With `--shot <path>` it saves a screenshot and quits.
//!
//!     cargo run --example gallery --features window
//!     cargo run --example gallery --features window -- --shot gallery.png
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use slopkit::{
    BG, SlopkitPlugin,
    element::{ElementRoot, gallery},
};

#[derive(Resource)]
struct Shot(Option<String>, u32);

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let shot = args
        .iter()
        .position(|a| a == "--shot")
        .and_then(|i| args.get(i + 1).cloned());
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "slopkit gallery".into(),
                resolution: (1500, 1400).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(SlopkitPlugin)
        .insert_resource(ClearColor(BG))
        .insert_resource(Shot(shot, 0))
        .add_systems(Startup, setup)
        .add_systems(Update, take_shot)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    let tree = gallery();
    // The timeline again at a working width beside the gallery, where it is squeezed.
    let timeline = tree
        .children
        .iter()
        .find(|e| e.kind == "timeline")
        .cloned()
        .unwrap_or_default();
    commands.spawn((
        Node {
            column_gap: Val::Px(20.0),
            margin: UiRect::all(Val::Px(20.0)),
            align_items: AlignItems::FlexStart,
            ..default()
        },
        children![
            (
                Node {
                    width: Val::Px(480.0),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                children![ElementRoot(tree)]
            ),
            (
                Node {
                    width: Val::Px(940.0),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                BackgroundColor(slopkit::OVERLAY),
                children![ElementRoot(timeline)]
            ),
        ],
    ));
}

/// Waits for fonts and icons to load, then saves the window and quits.
fn take_shot(mut commands: Commands, mut shot: ResMut<Shot>, mut exit: MessageWriter<AppExit>) {
    let Some(path) = shot.0.clone() else { return };
    shot.1 += 1;
    if shot.1 == 90 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
    if shot.1 == 120 {
        exit.write(AppExit::Success);
    }
}
