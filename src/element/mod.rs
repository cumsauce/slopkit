//! UI described as plain data: an [`Element`] tree that slopkit draws with
//! its own components (`render`). Rust builds UI by producing elements; a
//! script can build the same tree, since an element is only a `type`, an
//! optional `key`, its properties and its children.
//!
//! Rules that keep descriptions growable:
//! - **Semantic, not styled.** An element says what it is (a number field, a
//!   section), never pixels or colours; the look comes from the kit's tokens
//!   and, where needed, a fixed `variant`.
//! - **Events are data.** A button names an `action`, a field a `bind`; a
//!   click or an edit arrives as an [`ElementEvent`] for the host to map onto
//!   its own commands. Descriptions stay comparable and safe to rebuild.
//! - **Open set of kinds.** Each kind is a [`Widget`] with typed props
//!   ([`props`]); the kit registers its own and an app adds more with
//!   [`AppWidgets::register_widget`]. Unknown properties are ignored, so an
//!   older host still draws a newer description.
//! - **Stable identity.** Siblings are matched by `key`, else `bind`, else
//!   `action`, else position, so a field keeps its focus and typed text when
//!   other elements come and go.

mod button;
mod dialog;
mod lists;
#[cfg(feature = "lua")]
pub mod lua;
mod people;
pub mod props;
mod render;
mod text;
mod timeline;
mod widgets;

pub use dialog::DialogClose;
pub(crate) use dialog::escape_dialogs;
pub use lists::{DragPayload, DropTarget, ListEmpty, Scrolls};
pub(crate) use lists::{drag_off, drag_over, dropped, scroll_areas, show_empty};
pub use people::{AVATAR_COLORS, avatar_color};
pub use props::{ButtonVariant, Commit, LabelSize, LabelTone, Props};
pub use render::*;
pub use timeline::{Clip, ClipState, ClipVariant, Lane, Timeline};
pub(crate) use timeline::{measure_timelines, place_timeline_parts};

/// Registers the kit's own kinds (popover, section, row, strip, button,
/// tool, number, text, toggle, choice, slider, color, vector, divider, note,
/// hint, label, spacer, list, item, dialog, avatar, timeline, lane, clip).
pub(crate) fn register_builtin(app: &mut bevy::prelude::App) {
    let mut widgets = app.world_mut().get_resource_or_init::<Widgets>();
    widgets::register(&mut widgets);
}

impl Widgets {
    /// The kit's own kinds, without an app: for documentation and checks.
    pub fn builtin() -> Self {
        let mut widgets = Self::default();
        widgets::register(&mut widgets);
        widgets
    }
}

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// One node of a described UI.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Element {
    /// The widget kind: `"popover"`, `"number"`, ...
    #[serde(rename = "type")]
    pub kind: String,
    /// Identity among siblings, when `bind` and `action` do not give one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Element>,
    /// The kind's properties, read through its typed [`Props`].
    #[serde(flatten)]
    pub props: Map<String, Value>,
}

impl Element {
    /// An element of a kind from its typed properties.
    pub fn of<P: Props>(props: P) -> Self {
        let props = match serde_json::to_value(props) {
            Ok(Value::Object(map)) => map,
            _ => Map::new(),
        };
        Element {
            kind: P::KIND.to_owned(),
            key: None,
            children: Vec::new(),
            props,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn child(mut self, child: Element) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = Element>) -> Self {
        self.children.extend(children);
        self
    }

    /// Who this element is among its siblings at `index`.
    pub fn identity(&self, index: usize) -> String {
        if let Some(key) = &self.key {
            return format!("key:{key}");
        }
        for name in ["bind", "action"] {
            if let Some(Value::String(v)) = self.props.get(name) {
                return format!("{name}:{v}");
            }
        }
        format!("at:{index}")
    }

    /// The typed properties, or what is wrong with them.
    pub fn props<P: Props>(&self) -> Result<P, String> {
        serde_json::from_value(Value::Object(self.props.clone()))
            .map_err(|e| format!("{} \"{}\": {e}", self.kind, self.identity(0)))
    }
}

/// Every built-in kind once, for galleries and checks against the design.
pub fn gallery() -> Element {
    Element::of(props::Popover {
        title: Some("Town".into()),
        icon: Some("house".into()),
    })
    .children([
        Element::of(props::Button {
            label: "Avenue".into(),
            action: "avenue".into(),
            variant: ButtonVariant::Menu,
            ..Default::default()
        }),
        Element::of(props::Button {
            label: "Grid".into(),
            action: "grid".into(),
            variant: ButtonVariant::Menu,
            shortcut: Some("⇧⌘G".into()),
            checked: Some(true),
            ..Default::default()
        }),
        Element::of(props::Row::default()).children([
            Element::of(props::Button {
                label: "World".into(),
                action: "tab:world".into(),
                variant: ButtonVariant::Tab,
                on: true,
                ..Default::default()
            }),
            Element::of(props::Button {
                label: "Assets".into(),
                action: "tab:assets".into(),
                variant: ButtonVariant::Tab,
                ..Default::default()
            }),
            Element::of(props::Spacer {}),
            Element::of(props::Avatar {
                initials: "AL".into(),
                action: Some("follow:ada".into()),
                on: true,
                seed: 3,
                label: Some("Ada Lovelace".into()),
            }),
        ]),
        Element::of(props::Number {
            label: "Spacing (m)".into(),
            bind: "spacing".into(),
            value: 24.0,
            min: Some(4.0),
            max: None,
            unit: None,
            ..Default::default()
        }),
        Element::of(props::Text {
            label: "Name".into(),
            bind: "name".into(),
            value: "Old town".into(),
            ..Default::default()
        }),
        Element::of(props::Text {
            label: "Notes".into(),
            bind: "notes".into(),
            value: "Houses face the avenue; the old town keeps its crooked lanes.".into(),
            lines: Some(3),
            ..Default::default()
        }),
        Element::of(props::Toggle {
            label: "Sidewalks".into(),
            bind: "sidewalks".into(),
            value: true,
            tip: None,
        }),
        Element::of(props::Choice {
            label: "Style".into(),
            bind: "style".into(),
            value: "grid".into(),
            options: vec!["grid".into(), "organic".into()],
            labels: None,
            tip: None,
        }),
        Element::of(props::Slider {
            label: "Rotation".into(),
            bind: "rotation".into(),
            value: 30.0,
            min: -180.0,
            max: 180.0,
            step: None,
            readout: Some("+30° from noon".into()),
        }),
        Element::of(props::Color {
            label: "Color".into(),
            bind: "color".into(),
            value: [0.3, 0.5, 0.9],
        }),
        Element::of(props::Section {
            title: "Lots".into(),
            meta: Some("12".into()),
            ..Default::default()
        })
        .child(Element::of(props::Note {
            text: "Lots follow the blocks.".into(),
        })),
        Element::of(props::Section {
            title: "Timing".into(),
            meta: Some("folds".into()),
            fold: Some(true),
            action: Some("fold:timing".into()),
        })
        .child(Element::of(props::Label {
            text: "00:00:07.48".into(),
            tone: props::LabelTone::Fg,
            size: props::LabelSize::Mono,
            ..Default::default()
        })),
        Element::of(props::Row::default()).child(
            Element::of(props::Button {
                label: "File".into(),
                action: "file".into(),
                variant: ButtonVariant::Menu,
                menu: true,
                ..Default::default()
            })
            .children([
                Element::of(props::Button {
                    label: "Save".into(),
                    action: "save".into(),
                    variant: ButtonVariant::Menu,
                    shortcut: Some("⌘S".into()),
                    ..Default::default()
                }),
                Element::of(props::Button {
                    label: "Render".into(),
                    action: "render".into(),
                    variant: ButtonVariant::Menu,
                    shortcut: Some("⌘R".into()),
                    ..Default::default()
                }),
            ]),
        ),
        Element::of(props::Row::default()).children([
            Element::of(props::Tool {
                icon: "route".into(),
                label: "Road".into(),
                action: "road".into(),
                on: true,
                menu: true,
                ..Default::default()
            })
            .child(Element::of(props::Popover {
                title: Some("Road".into()),
                icon: None,
            })),
            Element::of(props::Tool {
                icon: "house".into(),
                label: "Houses".into(),
                action: "houses".into(),
                ..Default::default()
            }),
        ]),
        Element::of(props::Vector {
            label: "Position".into(),
            bind: "position".into(),
            value: vec![1.0, 0.0, -2.5],
            ..Default::default()
        }),
        Element::of(props::Divider::default()),
        Element::of(props::Hint {
            text: "Click, or drag from start to end".into(),
        }),
        Element::of(props::Button {
            label: "Run".into(),
            action: "run".into(),
            variant: ButtonVariant::Primary,
            ..Default::default()
        }),
        Element::of(props::Row::default()).children([
            Element::of(props::Label {
                text: "Lots".into(),
                tone: props::LabelTone::Fg,
                size: props::LabelSize::Title,
                wrap: false,
                icon: Some("house".into()),
                icon_size: Some(18.0),
            }),
            Element::of(props::Spacer {}),
            Element::of(props::Label {
                text: "3 of 12".into(),
                ..Default::default()
            }),
        ]),
        Element::of(props::Label {
            text: "Press ⌘ K to search".into(),
            tone: props::LabelTone::Faint,
            ..Default::default()
        }),
        Element::of(props::List {
            frame: false,
            ..Default::default()
        })
        .children([
            Element::of(props::Item {
                label: "Map".into(),
                action: "select:map".into(),
                icon: Some("folder_open".into()),
                fold: Some(true),
                ..Default::default()
            })
            .key("o:map"),
            Element::of(props::Item {
                label: "Sun".into(),
                action: "select:sun".into(),
                icon: Some("sun".into()),
                tree: true,
                ..Default::default()
            })
            .key("o:sun"),
        ]),
        Element::of(props::List {
            empty: Some("No groups".into()),
            max_height: Some(190.0),
            add: Some("add".into()),
            remove: None,
            drop: Some("group:".into()),
            frame: true,
        })
        .children([
            Element::of(props::Item {
                label: "Houses".into(),
                action: "select_group:houses".into(),
                icon: Some("folder_open".into()),
                fold: Some(true),
                fold_action: Some("fold:g:houses".into()),
                drop: Some("group:houses".into()),
                ..Default::default()
            })
            .key("g:houses"),
            Element::of(props::Item {
                label: "Terrace".into(),
                action: "select:terrace".into(),
                selected: true,
                icon: Some("part".into()),
                depth: 1.0,
                guide: true,
                end_icon: Some("eye".into()),
                end_action: Some("visible:terrace".into()),
                end_label: Some("Hide Terrace".into()),
                drag: Some("terrace".into()),
                drop: Some("group:houses".into()),
                ..Default::default()
            })
            .key("e:terrace"),
            Element::of(props::Item {
                label: "Roads".into(),
                action: "pick:roads".into(),
                meta: Some("city".into()),
                check: Some(true),
                check_action: Some("use:roads".into()),
                faint: true,
                ..Default::default()
            })
            .key("roads"),
        ]),
        Element::of(Timeline {
            frames: 600.0,
            fps: 60.0,
            frame: 150.0,
            bind: Some("playhead".into()),
            ..Default::default()
        })
        .key("timeline")
        .children([
            Element::of(Lane {
                label: "Clips".into(),
                action: Some("lane:clips".into()),
                selected: true,
                ..Default::default()
            })
            .key("lane:clips")
            .children([
                Element::of(Clip {
                    start: 0.0,
                    end: Some(260.0),
                    label: "opening".into(),
                    action: Some("clip:opening".into()),
                    selected: true,
                    ..Default::default()
                }),
                Element::of(Clip {
                    start: 260.0,
                    end: Some(600.0),
                    label: "finish".into(),
                    state: Some(ClipState::Pending),
                    action: Some("clip:finish".into()),
                    ..Default::default()
                }),
            ]),
            Element::of(Lane {
                label: "Keys".into(),
                action: Some("lane:keys".into()),
                ..Default::default()
            })
            .key("lane:keys")
            .children([
                Element::of(Clip {
                    start: 180.0,
                    end: Some(300.0),
                    edges: true,
                    drag: Some("span".into()),
                    action: Some("span".into()),
                    ..Default::default()
                }),
                Element::of(Clip {
                    variant: ClipVariant::Key,
                    start: 220.0,
                    drag: Some("key".into()),
                    action: Some("key".into()),
                    ..Default::default()
                }),
            ]),
            Element::of(Lane {
                label: "Events".into(),
                ..Default::default()
            })
            .key("lane:events")
            .children([90.0, 140.0, 150.0, 330.0, 420.0].map(|f| {
                Element::of(Clip {
                    variant: ClipVariant::Tick,
                    start: f,
                    ..Default::default()
                })
            })),
            Element::of(Lane {
                label: "Speed".into(),
                ..Default::default()
            })
            .key("lane:speed")
            .child(Element::of(Clip {
                variant: ClipVariant::Graph,
                start: 0.0,
                end: Some(600.0),
                points: [
                    0.0, 4.0, 8.5, 10.0, 11.0, 10.5, 9.0, 8.0, 7.5, 8.0, 9.5, 10.5, 6.0,
                ]
                .iter()
                .enumerate()
                .map(|(i, &v)| [i as f64 * 50.0, v])
                .collect(),
                min: Some(0.0),
                ..Default::default()
            })),
        ]),
        Element::of(props::Dialog {
            title: "Settings".into(),
            close: "close".into(),
            pages: vec![
                props::DialogPage {
                    label: "Project".into(),
                    action: "page:project".into(),
                    on: true,
                },
                props::DialogPage {
                    label: "Plugins".into(),
                    action: "page:plugins".into(),
                    on: false,
                },
            ],
            primary: Some(props::DialogAction {
                label: "Done".into(),
                action: "close".into(),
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
            ask: None,
        })
        .child(Element::of(props::Label {
            text: "Settings of this map.".into(),
            ..Default::default()
        })),
    ])
}

#[cfg(test)]
mod tests;
