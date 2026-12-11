//! The window's design system (from `design/workbench-concept.html`): every
//! pane builds its UI from these tokens and components, so the window reads
//! as one tool.
//!
//! - **Tokens**: the colours ([`BG`], [`PANEL`], [`RAISE`], [`LINE`], [`FG`],
//!   [`DIM`], [`FAINT`], [`ACCENT`], ...), type sizes ([`Type`]), spacing
//!   ([`GAP`], [`PAD`]) and radii.
//! - **Text**: [`text`] with a [`Type`] (body, small, caption = small
//!   uppercase heading, mono, title).
//! - **Icons**: [`Icon`], drawn once into anti-aliased white images
//!   ([`Icons`]) and tinted where used: the concept's line icons.
//! - **Interactive pieces** ([`Ui`] kinds): tabs (mode buttons, segments),
//!   rows (tree and list rows), chips (HUD), buttons and primary buttons, icon
//!   buttons. Each carries [`Ui`] (kind + on / disabled) and `Hovered`;
//!   [`paint`] restyles the background, border and its [`Ink`] children from
//!   that state, so selection and hover look the same everywhere. Clicks go
//!   through ordinary `PointerClick` observers on the entity.
//! - **Controls** on Bevy's headless widgets: [`text_field`] (with
//!   [`TextFieldFrame`]) or [`text_box`], [`button`], [`icon_button`],
//!   [`slider`], [`color_input`] and [`FocusRing`].
//! - **Described UI** ([`element`]): an [`element::Element`] tree of plain
//!   data, drawn from these pieces and redrawn where it changes; its buttons
//!   and fields report [`element::ElementEvent`]s.
//!
//! Add [`SlopkitPlugin`] once. Nothing here depends on Feathers.

mod color_input;
pub mod element;
mod focus;
mod icons;
mod pieces;
mod slider;
mod text;
mod text_field;
mod tokens;

pub use color_input::{ColorInput, color_input};
pub use focus::{FocusRing, ring};
pub use icons::*;
pub use pieces::*;
pub use slider::*;
pub use text::*;
pub use text_field::{TextField, TextFieldFrame, text_box, text_box_parts, text_field, text_frame};
pub use tokens::*;

use bevy::prelude::*;

/// Everything the kit needs: icons, fonts, painting of [`Ui`] pieces and
/// sliders, text fields and colour inputs, and Bevy's tab navigation and
/// pointer cursors (which Feathers used to add).
pub struct SlopkitPlugin;

impl Plugin for SlopkitPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<bevy::input_focus::tab_navigation::TabNavigationPlugin>() {
            app.add_plugins(bevy::input_focus::tab_navigation::TabNavigationPlugin);
        }
        if !app.is_plugin_added::<bevy::picking::cursor::CursorIconPlugin>() {
            app.add_plugins(bevy::picking::cursor::CursorIconPlugin);
        }
        app.init_resource::<Icons>()
            .add_observer(text_field::focus_padding)
            .add_systems(
                PreStartup,
                (
                    load_plex.run_if(resource_exists::<Assets<Font>>),
                    load_fixed_icons.run_if(resource_exists::<Assets<Image>>),
                ),
            )
            .add_systems(
                Update,
                (text_field::style_cursors, text_field::hover_frames),
            )
            .add_systems(PostUpdate, (paint, paint_sliders));
        app.init_resource::<element::Widgets>()
            .init_resource::<element::ImageIcons>()
            .add_message::<element::ElementEvent>()
            .add_observer(element::on_activate)
            .add_observer(element::slid)
            .add_observer(element::colored)
            .add_observer(element::drag_over)
            .add_observer(element::drag_off)
            .add_observer(element::dropped)
            .add_systems(
                Update,
                (
                    element::edits,
                    element::commits,
                    element::escape_dialogs.before(element::close_dropdowns),
                    element::close_dropdowns,
                    element::scroll_areas,
                ),
            )
            .add_systems(
                PostUpdate,
                (
                    element::draw.before(paint),
                    element::show_empty.after(element::draw),
                    (element::place_timeline_parts, element::measure_timelines)
                        .chain()
                        .after(element::draw)
                        .before(bevy::ui::UiSystems::Layout),
                ),
            );
        element::register_builtin(app);
        color_input::plugin(app);
        focus::plugin(app);
    }
}
