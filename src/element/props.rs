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

/// A button that sends its `action`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Button {
    pub label: String,
    pub action: String,
    #[serde(default)]
    pub variant: ButtonVariant,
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

/// A labelled choice among `options`; a click moves to the next one.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Choice {
    pub label: String,
    pub bind: String,
    pub value: String,
    pub options: Vec<String>,
}
kind!(Choice, "choice");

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
