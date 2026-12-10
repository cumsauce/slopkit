//! The typed properties of the built-in kinds. Each is the schema of its
//! kind (`schemars`); unknown properties are ignored, missing optional ones
//! take their defaults.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

/// The properties of one kind.
pub trait Props: Serialize + DeserializeOwned + JsonSchema + Send + Sync + 'static {
    /// The `type` name of the kind.
    const KIND: &'static str;
}

macro_rules! kind {
    ($t:ty, $name:literal) => {
        impl Props for $t {
            const KIND: &'static str = $name;
        }
    };
}

/// A floating card: a tool's settings, a flyout of subtools. The host
/// places it; its children are its body.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Popover {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// A kit icon name ([`crate::Icon::named`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}
kind!(Popover, "popover");

/// A titled group in a panel (Inspector, World).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Section {
    pub title: String,
    /// Short text at the heading's right: a count, a unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<String>,
}
kind!(Section, "section");

/// Children side by side.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Row {}
kind!(Row, "row");

/// A named column of tools.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Strip {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}
kind!(Strip, "strip");

/// How a button reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ButtonVariant {
    /// An ordinary raised button.
    #[default]
    Button,
    /// The one main action.
    Primary,
    /// A left-aligned entry in a popover or menu.
    Menu,
}

/// A button that sends its `action`. With `menu`, it opens its children
/// (menu buttons, usually) below it instead, and a choice among them closes
/// the menu.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Button {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub variant: ButtonVariant,
    /// A kit icon name ([`crate::Icon::named`]); with no label, an icon button.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Drawn pressed: a mode or a panel that is open.
    #[serde(default)]
    pub on: bool,
    #[serde(default)]
    pub menu: bool,
}
kind!(Button, "button");

/// A tool button: an icon, named on hover, lit when `on`. Its children, if
/// any, are its flyout, shown to its right.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Tool {
    /// A kit icon name ([`crate::Icon::named`]) or an image the host named
    /// in [`crate::element::ImageIcons`].
    pub icon: String,
    pub label: String,
    pub action: String,
    #[serde(default)]
    pub on: bool,
    /// Marks a tool that opens a flyout (a small corner triangle).
    #[serde(default)]
    pub menu: bool,
}
kind!(Tool, "tool");

/// When a field reports what was typed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Commit {
    /// Each valid value as it is typed: settings.
    #[default]
    Typing,
    /// On Enter or when the field loses focus: edits that are undone one by one.
    Enter,
}

/// A labelled number box; edits send numbers to `bind`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Number {
    pub label: String,
    pub bind: String,
    pub value: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    /// Shown after the label: "m", "°".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default)]
    pub commit: Commit,
}
kind!(Number, "number");

/// A labelled text box; edits send text to `bind`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Text {
    pub label: String,
    pub bind: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub commit: Commit,
}
kind!(Text, "text");

/// A labelled on / off switch.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Toggle {
    pub label: String,
    pub bind: String,
    #[serde(default)]
    pub value: bool,
}
kind!(Toggle, "toggle");

/// A labelled choice among `options`, picked from a list under it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Choice {
    pub label: String,
    pub bind: String,
    pub value: String,
    pub options: Vec<String>,
    /// What each option shows, in the same order; the options themselves
    /// where missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<String>>,
}
kind!(Choice, "choice");

/// A labelled slider. Dragging sends each value as a preview, and the last
/// one, when let go, as the change.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Slider {
    pub label: String,
    pub bind: String,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    /// The step values snap to; 1 if missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,
    /// What the value reads as ("Noon", "45°"); the number if missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub readout: Option<String>,
}
kind!(Slider, "slider");

/// A labelled colour: a swatch that opens red, green and blue sliders.
/// Values are sRGB, 0 to 1. Dragging previews; letting go changes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Color {
    pub label: String,
    pub bind: String,
    pub value: [f32; 3],
}
kind!(Color, "color");

/// A label over a row of number boxes, one per value (X, Y, Z by default).
/// Each box sends its own number to `<bind>.<index>`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Vector {
    pub label: String,
    pub bind: String,
    pub value: Vec<f64>,
    /// A short name per box ("U", "V"); coloured X, Y, Z, W if missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    /// Values are shown multiplied by this and sent divided by it (57.2958
    /// shows radians as degrees).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub factor: Option<f64>,
    #[serde(default)]
    pub commit: Commit,
}
kind!(Vector, "vector");

/// A horizontal rule between groups.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Divider {}
kind!(Divider, "divider");

/// A muted line of explanation.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Note {
    pub text: String,
}
kind!(Note, "note");

/// A short instruction in a bubble, as a mode's tools show.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Hint {
    pub text: String,
}
kind!(Hint, "hint");
