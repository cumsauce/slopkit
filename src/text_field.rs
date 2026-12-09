//! Text fields on Bevy's headless `TextInput`: [`text_field`] is the editable
//! text, optionally inside a [`TextFieldFrame`] (the field's box, which may
//! also hold icons). The kit colours the cursor and selection, and a press on
//! a frame's padding focuses its text.
use bevy::input_focus::{AcquireFocus, FocusCause, InputFocus, tab_navigation::TabIndex};
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle};
use bevy::ui::InteractionDisabled;
use bevy::ui_widgets::TextInput;

use crate::{ACCENT, DIM};

/// Editable text styled by the kit.
#[derive(Component, Default, Clone, Copy)]
pub struct TextField;

/// The box around a [`TextField`]; pressing its padding focuses the field.
#[derive(Component, Default, Clone, Copy)]
pub struct TextFieldFrame;

/// The parts of an editable field: add `EditableText`, `TextFont`,
/// `TextColor` and a `Node` beside it.
pub fn text_field() -> impl Bundle {
    (TextField, TextInput, TabIndex(0), TextCursorStyle::default())
}

/// The padding belongs to the same field as its editable content. A press
/// on a separate control inside the frame still goes to that control.
pub(crate) fn focus_padding(
    mut request: On<AcquireFocus>,
    frames: Query<&Children, With<TextFieldFrame>>,
    editors: Query<(), (With<EditableText>, Without<InteractionDisabled>)>,
    mut focus: ResMut<InputFocus>,
) {
    let target = request.original_event_target();
    if target == request.focused_entity
        && let Ok(children) = frames.get(target)
        && let Some(editor) = children.iter().find(|child| editors.contains(*child))
    {
        focus.set(editor, FocusCause::Pressed);
        request.propagate(false);
    }
}

/// The kit's cursor: a thin accent bar and an accent selection.
pub(crate) fn style_cursors(
    mut fields: Query<(&mut TextCursorStyle, &mut EditableText), Added<TextField>>,
) {
    for (mut style, mut editor) in &mut fields {
        style.color = ACCENT;
        style.selection_color = ACCENT.with_alpha(0.35);
        style.unfocused_selection_color = DIM.with_alpha(0.25);
        // 0.12 em: a visible insertion bar that leaves neighbouring glyphs
        // readable (Bevy's default is a wide block).
        editor.cursor_width = 0.12;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pressing_the_frame_padding_focuses_the_editor() {
        let mut app = App::new();
        app.init_resource::<InputFocus>().add_observer(focus_padding);
        let window = app.world_mut().spawn_empty().id();
        let frame = app.world_mut().spawn(TextFieldFrame).id();
        let editor = app
            .world_mut()
            .spawn((EditableText::default(), ChildOf(frame)))
            .id();
        app.world_mut().trigger(AcquireFocus {
            focused_entity: frame,
            window,
        });
        assert_eq!(app.world().resource::<InputFocus>().get(), Some(editor));
    }

    #[test]
    fn a_new_field_gets_the_kit_cursor() -> Result<(), &'static str> {
        let mut app = App::new();
        app.add_systems(Update, style_cursors);
        let input = app
            .world_mut()
            .spawn((TextField, TextCursorStyle::default(), EditableText::default()))
            .id();
        app.update();
        let style = app.world().get::<TextCursorStyle>(input).ok_or("no style")?;
        assert_eq!(style.color, ACCENT);
        let editor = app.world().get::<EditableText>(input).ok_or("no editor")?;
        assert!((editor.cursor_width - 0.12).abs() < 1e-5);
        Ok(())
    }
}
