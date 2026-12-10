//! A colour field on Bevy's headless widgets: a swatch button that opens red,
//! green and blue sliders under it. It sends `ValueChange<Color>` from the
//! [`ColorInput`] entity while a slider moves (`is_final: false`) and when it
//! is let go (`is_final: true`). Set [`ColorInput`] to change it from outside.
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, ValueChange, slider_self_update};

use crate::{FIELD, LINE, RADIUS, RAISE, Type, slider, text};

/// The colour a field shows.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct ColorInput(pub Color);

/// The swatch inside a [`ColorInput`].
#[derive(Component)]
struct Swatch;

/// The open slider panel of a [`ColorInput`].
#[derive(Component)]
struct Panel(Entity);

/// A slider for one channel (0 red, 1 green, 2 blue) of an input.
#[derive(Component, Clone, Copy)]
struct Channel {
    input: Entity,
    index: usize,
    readout: Entity,
}

/// A colour field filling its parent's width: spawn it, then observe
/// `ValueChange<Color>` on it.
/// The panel is a sibling of the button, so dragging a slider does not
/// press the button.
pub fn color_input(color: Color) -> impl Bundle {
    (
        ColorInput(color),
        Node {
            flex_grow: 1.0,
            min_height: Val::Px(26.0),
            ..default()
        },
        children![(
            SwatchButton,
            Button,
            Node {
                flex_grow: 1.0,
                padding: UiRect::all(Val::Px(3.0)),
                border_radius: BorderRadius::all(Val::Px(RADIUS)),
                ..default()
            },
            BackgroundColor(FIELD),
            children![(
                Swatch,
                Node {
                    flex_grow: 1.0,
                    border_radius: BorderRadius::all(Val::Px(RADIUS - 2.0)),
                    ..default()
                },
                BackgroundColor(color),
                Pickable::IGNORE,
            )],
        )],
    )
}

/// The button that opens a [`ColorInput`]'s sliders.
#[derive(Component)]
struct SwatchButton;

pub(crate) fn plugin(app: &mut App) {
    app.add_observer(toggle)
        .add_observer(channel_changed)
        .add_systems(Update, close_outside)
        .add_systems(PostUpdate, repaint);
}

/// Escape, or a press outside an open panel and its swatch, closes it.
fn close_outside(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    hovered: Option<Res<bevy::picking::hover::HoverMap>>,
    parents: Query<&ChildOf>,
    panels: Query<(Entity, &Panel)>,
    mut commands: Commands,
) {
    let escape = keys.is_some_and(|k| k.just_pressed(KeyCode::Escape));
    let pressed = mouse.is_some_and(|m| m.get_just_pressed().next().is_some());
    if (!escape && !pressed) || panels.is_empty() {
        return;
    }
    let under = crate::element::pressed_on(hovered.as_deref(), &parents);
    for (panel, owner) in &panels {
        // The input holds both the swatch and the panel.
        if escape || !under.contains(&owner.0) {
            commands.entity(panel).despawn();
        }
    }
}

fn channels(color: Color) -> [f32; 3] {
    let c = color.to_srgba();
    [c.red, c.green, c.blue].map(|v| (v.clamp(0.0, 1.0) * 255.0).round())
}

/// A press on the swatch opens the sliders, or closes them.
fn toggle(
    event: On<Activate>,
    buttons: Query<&ChildOf, With<SwatchButton>>,
    inputs: Query<&ColorInput>,
    panels: Query<(Entity, &Panel)>,
    mut commands: Commands,
) {
    let Ok(input) = buttons.get(event.entity).map(ChildOf::parent) else {
        return;
    };
    let Ok(value) = inputs.get(input) else {
        return;
    };
    if let Some((open, _)) = panels.iter().find(|(_, p)| p.0 == input) {
        commands.entity(open).despawn();
        return;
    }
    let values = channels(value.0);
    commands.entity(input).with_children(|parent| {
        parent
            .spawn((
                Panel(input),
                Node {
                    position_type: PositionType::Absolute,
                    // Under the swatch from its left edge, so it never opens
                    // past the left of a panel.
                    top: Val::Percent(100.0),
                    left: Val::Px(0.0),
                    margin: UiRect::top(Val::Px(4.0)),
                    width: Val::Px(200.0),
                    padding: UiRect::all(Val::Px(10.0)),
                    row_gap: Val::Px(6.0),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(RAISE),
                BorderColor::all(LINE),
                GlobalZIndex(20),
            ))
            .with_children(|panel| {
                for (index, name) in ["Red", "Green", "Blue"].into_iter().enumerate() {
                    let value = values[index];
                    let (track, readout) = slider(
                        panel,
                        text(Type::Small, name),
                        text(Type::Mono, format!("{value:.0}")),
                        value,
                        0.0,
                        255.0,
                    );
                    panel
                        .commands()
                        .entity(track)
                        .insert(Channel {
                            input,
                            index,
                            readout,
                        })
                        .observe(slider_self_update);
                }
            });
    });
}

fn channel_changed(
    change: On<ValueChange<f32>>,
    channels_q: Query<&Channel>,
    mut inputs: Query<&mut ColorInput>,
    mut texts: Query<&mut Text>,
    mut commands: Commands,
) {
    let Ok(channel) = channels_q.get(change.source) else {
        return;
    };
    let Ok(mut input) = inputs.get_mut(channel.input) else {
        return;
    };
    let mut values = channels(input.0);
    values[channel.index] = change.value.round();
    let [r, g, b] = values.map(|v| v / 255.0);
    let color = Color::srgba(r, g, b, input.0.alpha());
    input.0 = color;
    if let Ok(mut readout) = texts.get_mut(channel.readout) {
        readout.0 = format!("{:.0}", change.value);
    }
    commands.trigger(ValueChange {
        source: channel.input,
        value: color,
        is_final: change.is_final,
    });
}

/// The swatch shows the input's colour.
fn repaint(
    inputs: Query<(Entity, &ColorInput), Changed<ColorInput>>,
    descendants: Query<&Children>,
    mut swatches: Query<&mut BackgroundColor, With<Swatch>>,
) {
    for (entity, input) in &inputs {
        for child in descendants.iter_descendants(entity) {
            if let Ok(mut fill) = swatches.get_mut(child)
                && fill.0 != input.0
            {
                fill.0 = input.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ui_widgets::SliderValue;

    #[test]
    fn channels_round_trip() {
        let color = Color::srgb(1.0, 0.5, 0.0);
        assert_eq!(channels(color), [255.0, 128.0, 0.0]);
    }

    #[test]
    fn a_slider_change_updates_the_input_and_reports_the_colour() {
        let mut app = App::new();
        app.add_observer(channel_changed);
        let input = app
            .world_mut()
            .spawn(ColorInput(Color::srgb(0.0, 0.0, 0.0)))
            .id();
        let readout = app.world_mut().spawn(Text::new("0")).id();
        let track = app
            .world_mut()
            .spawn((
                Channel {
                    input,
                    index: 0,
                    readout,
                },
                SliderValue(0.0),
            ))
            .id();
        #[derive(Resource, Default)]
        struct Seen(Option<Color>);
        app.init_resource::<Seen>();
        app.add_observer(|c: On<ValueChange<Color>>, mut seen: ResMut<Seen>| {
            seen.0 = Some(c.value)
        });
        app.world_mut().trigger(ValueChange {
            source: track,
            value: 255.0_f32,
            is_final: true,
        });
        app.update();
        let expected = Color::srgb(1.0, 0.0, 0.0);
        assert_eq!(
            app.world().get::<ColorInput>(input).map(|c| c.0),
            Some(expected)
        );
        assert_eq!(app.world().resource::<Seen>().0, Some(expected));
    }
}
