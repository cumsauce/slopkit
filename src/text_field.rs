//! Text fields on Bevy's headless `TextInput`: [`text_field`] is the editable
//! text, optionally inside a [`TextFieldFrame`] (the field's box, which may
//! also hold icons). The kit colours the cursor and selection, and a press on
//! a frame's padding focuses its text.
use bevy::input_focus::{AcquireFocus, FocusCause, InputFocus, tab_navigation::TabIndex};
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle};
use bevy::ui::InteractionDisabled;
use bevy::ui_widgets::TextInput;

use crate::{ACCENT, DIM, FG, FIELD, Face, face};

/// Editable text styled by the kit.
#[derive(Component, Default, Clone, Copy)]
pub struct TextField;

/// The box around a [`TextField`]; pressing its padding focuses the field.
#[derive(Component, Default, Clone, Copy)]
pub struct TextFieldFrame;

/// The parts of an editable field: add `EditableText`, `TextFont`,
/// `TextColor` and a `Node` beside it.
pub fn text_field() -> impl Bundle {
    (
        TextField,
        TextInput,
        TabIndex(0),
        TextCursorStyle::default(),
    )
}

/// A field's frame: the [`TextFieldFrame`] marker, a [`crate::FocusRing`]
/// and the FIELD fill, lighter under the pointer ([`hover_frames`]). Add a
/// `Node` (and border) for the app's shape.
pub fn text_frame() -> impl Bundle {
    (
        TextFieldFrame,
        crate::FocusRing,
        BackgroundColor(FIELD),
        bevy::picking::hover::Hovered::default(),
    )
}

/// A field's fill under the pointer.
pub const FIELD_HOVER: Color = crate::tokens::hex(0x4b4f5a);

/// Lights a field's frame while the pointer is over it.
pub fn hover_frames(
    mut frames: Query<
        (&bevy::picking::hover::Hovered, &mut BackgroundColor),
        (With<TextFieldFrame>, Changed<bevy::picking::hover::Hovered>),
    >,
) {
    for (hovered, mut fill) in &mut frames {
        fill.0 = if hovered.0 { FIELD_HOVER } else { FIELD };
    }
}

/// A ready text box: a [`TextFieldFrame`] (24 px tall, FIELD fill, focus
/// ring) holding one editable [`text_field`] in 13 px Plex. Returns the
/// frame; its only child is the editor. Insert a `Node` on the frame to
/// resize it.
pub fn text_box<'a>(commands: &'a mut Commands) -> EntityCommands<'a> {
    let (frame, _) = text_box_parts(commands, "");
    commands.entity(frame)
}

/// A [`text_box`] holding `text`, as its frame and its editor.
pub fn text_box_parts(commands: &mut Commands, text: impl Into<String>) -> (Entity, Entity) {
    let editor = commands
        .spawn((
            text_field(),
            EditableText::new(text.into()),
            Node {
                flex_grow: 1.0,
                ..default()
            },
            TextLayout::no_wrap(),
            TextFont {
                font: face(Face::Regular).into(),
                font_size: bevy::text::FontSize::Px(13.0),
                ..default()
            },
            TextColor(FG),
            bevy::picking::cursor::EntityCursor::System(bevy::window::SystemCursorIcon::Text),
        ))
        .id();
    let frame = commands
        .spawn((
            text_frame(),
            Node {
                height: Val::Px(24.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(Val::Px(3.0)),
                flex_grow: 1.0,
                border_radius: BorderRadius::all(Val::Px(4.0)),
                column_gap: Val::Px(4.0),
                ..default()
            },
        ))
        .add_child(editor)
        .id();
    (frame, editor)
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
        app.init_resource::<InputFocus>()
            .add_observer(focus_padding);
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
            .spawn((
                TextField,
                TextCursorStyle::default(),
                EditableText::default(),
            ))
            .id();
        app.update();
        let style = app
            .world()
            .get::<TextCursorStyle>(input)
            .ok_or("no style")?;
        assert_eq!(style.color, ACCENT);
        let editor = app.world().get::<EditableText>(input).ok_or("no editor")?;
        assert!((editor.cursor_width - 0.12).abs() < 1e-5);
        Ok(())
    }
}
