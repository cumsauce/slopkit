//! The design's pill slider on Bevy's headless `Slider`.
use bevy::prelude::*;

#[allow(unused_imports)]
use crate::*;

pub(crate) const SLIDER_KNOB: f32 = 14.0;
/// The accent at 70% over a panel.
pub(crate) const SLIDER_FILL: Color = hex(0x5a82c1);

#[derive(Component)]
pub(crate) struct SliderFill(Entity);

/// The design's pill slider: label and readout above a track that fills to
/// the handle. Returns the slider, which emits `ValueChange<f32>`, and the
/// readout, whose text the caller keeps.
pub fn slider(
    parent: &mut ChildSpawnerCommands,
    label: impl Bundle,
    readout: impl Bundle,
    value: f32,
    start: f32,
    end: f32,
) -> (Entity, Entity) {
    use bevy::ui_widgets::{Slider, SliderRange, SliderStep, SliderThumb, SliderValue, TrackClick};
    let mut ids = (Entity::PLACEHOLDER, Entity::PLACEHOLDER);
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            flex_shrink: 0.0,
            row_gap: Val::Px(6.0),
            padding: UiRect::vertical(Val::Px(3.0)),
            ..default()
        })
        .with_children(|column| {
            column
                .spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(label);
                    ids.1 = row.spawn(readout).id();
                });
            let mut track = column.spawn((
                Node {
                    height: Val::Px(SLIDER_KNOB),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(BG),
                Slider {
                    track_click: TrackClick::Snap,
                    ..default()
                },
                SliderValue(value),
                SliderRange::new(start, end),
                SliderStep(1.0),
                bevy::input_focus::tab_navigation::TabIndex(0),
            ));
            ids.0 = track.id();
            let slider = ids.0;
            track.with_children(|track| {
                track.spawn((
                    SliderFill(slider),
                    Node {
                        position_type: PositionType::Absolute,
                        height: percent(100),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(SLIDER_FILL),
                    Pickable::IGNORE,
                ));
                // The handle's travel stops one knob short of the track's end.
                track
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            right: Val::Px(SLIDER_KNOB),
                            height: percent(100),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|travel| {
                        travel.spawn((
                            SliderThumb,
                            SliderFill(slider),
                            Node {
                                position_type: PositionType::Absolute,
                                width: Val::Px(SLIDER_KNOB),
                                height: Val::Px(SLIDER_KNOB),
                                border: UiRect::all(Val::Px(3.0)),
                                border_radius: BorderRadius::MAX,
                                ..default()
                            },
                            BorderColor::all(SLIDER_FILL),
                            BackgroundColor(FG),
                        ));
                    });
            });
        });
    ids
}

pub(crate) fn paint_sliders(
    sliders: Query<(
        &bevy::ui_widgets::SliderValue,
        &bevy::ui_widgets::SliderRange,
        &ComputedNode,
    )>,
    mut parts: Query<(&SliderFill, Has<bevy::ui_widgets::SliderThumb>, &mut Node)>,
) {
    for (part, thumb, mut node) in &mut parts {
        let Ok((value, range, track)) = sliders.get(part.0) else {
            continue;
        };
        let at = range.thumb_position(value.0);
        let width = track.size().x * track.inverse_scale_factor();
        let (left, fill) = if thumb {
            (percent(at * 100.0), node.width)
        } else {
            let travel = (width - SLIDER_KNOB).max(0.0);
            (Val::Px(0.0), Val::Px(SLIDER_KNOB + at * travel))
        };
        if node.left != left || node.width != fill {
            node.left = left;
            node.width = fill;
        }
    }
}
