//! Focus rings: an entity with [`FocusRing`] shows an accent outline while it
//! or anything inside it has keyboard-visible focus.
use bevy::input_focus::{InputFocus, InputFocusVisible};
use bevy::platform::collections::HashSet;
use bevy::prelude::*;
use bevy::ui::UiSystems;

use crate::ACCENT;

/// Outline this entity while focus is on it or inside it.
#[derive(Component, Default, Clone, Copy)]
pub struct FocusRing;

/// The ring every [`FocusRing`] gets.
pub fn ring() -> Outline {
    Outline {
        color: ACCENT,
        width: Val::Px(2.0),
        offset: Val::Px(2.0),
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(PostUpdate, rings.in_set(UiSystems::Content));
}

fn rings(
    focus: Option<Res<InputFocus>>,
    visible: Option<Res<InputFocusVisible>>,
    marked: Query<Entity, With<FocusRing>>,
    parents: Query<&ChildOf>,
    mut commands: Commands,
) {
    let Some(focus) = focus else {
        return;
    };
    let shown = visible.as_ref().is_none_or(|v| v.0);
    if !focus.is_changed() && !visible.as_ref().is_some_and(|v| v.is_changed()) {
        return;
    }
    let mut on = HashSet::new();
    if let Some(focused) = focus.get()
        && shown
    {
        for entity in std::iter::once(focused).chain(parents.iter_ancestors(focused)) {
            if marked.contains(entity) {
                commands.entity(entity).insert(ring());
                on.insert(entity);
            }
        }
    }
    for entity in &marked {
        if !on.contains(&entity) {
            commands.entity(entity).remove::<Outline>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_around_the_focus_gets_a_ring() {
        let mut app = App::new();
        app.init_resource::<InputFocus>()
            .add_systems(Update, rings);
        let frame = app.world_mut().spawn(FocusRing).id();
        let other = app.world_mut().spawn(FocusRing).id();
        let field = app.world_mut().spawn(ChildOf(frame)).id();
        app.world_mut()
            .resource_mut::<InputFocus>()
            .set(field, bevy::input_focus::FocusCause::Pressed);
        app.update();
        assert!(app.world().get::<Outline>(frame).is_some());
        assert!(app.world().get::<Outline>(other).is_none());
        app.world_mut().resource_mut::<InputFocus>().clear();
        app.update();
        assert!(app.world().get::<Outline>(frame).is_none());
    }
}
