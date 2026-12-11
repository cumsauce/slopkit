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
    /// A fold arrow before the title: open (body shown) when true, closed
    /// (body hidden) when false, no arrow when missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fold: Option<bool>,
    /// Sent when the heading of a folding section is clicked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
}
kind!(Section, "section");

/// Children side by side.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Row {}
kind!(Row, "row");

/// Children stacked top to bottom, close together.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Column {}
kind!(Column, "column");

/// A row of tools on a floating panel, or a column with `vertical`. Tools
/// are named by their tooltips; a strip has no label.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Strip {
    /// A column of tools rather than a row.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub vertical: bool,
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
    /// A tab of a tab bar; `on` marks the open tab.
    Tab,
}

/// A button that sends its `action`. With `menu`, it opens its children
/// (menu buttons, usually) below it instead, and a choice among them closes
/// the menu. The Mac key symbols ⌘ and ⇧ in its label and shortcut are
/// drawn as icons.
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
    /// Faint key text at the right end ("⇧⌘E"), as a menu entry shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcut: Option<String>,
    /// A check mark at the right end when true: the selected entry of a
    /// menu. None when false or missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked: Option<bool>,
    /// What the button is named on hover; an icon button's label if missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tip: Option<String>,
}
kind!(Button, "button");

/// A tool button: an icon, named on hover, lit when `on`, or with no icon
/// its label as text. Its children, if any, are its flyout, shown under it,
/// or to its right with `beside` (a tool in a column).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Tool {
    /// A kit icon name ([`crate::Icon::named`]) or an image the host named
    /// in [`crate::element::ImageIcons`]; empty shows the label instead.
    #[serde(default)]
    pub icon: String,
    pub label: String,
    pub action: String,
    #[serde(default)]
    pub on: bool,
    /// Marks a tool that opens a flyout (a small corner triangle).
    #[serde(default)]
    pub menu: bool,
    /// Its flyout opens to its right rather than under it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub beside: bool,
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
    /// What the setting does, on hover.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tip: Option<String>,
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
    /// Lines of a taller box under the label, full width, that wraps the
    /// text (words of a voice line, a card); a short field beside the label
    /// when missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lines: Option<u32>,
    /// What the setting does, on hover.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tip: Option<String>,
}
kind!(Text, "text");

/// A labelled on / off switch.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Toggle {
    pub label: String,
    pub bind: String,
    #[serde(default)]
    pub value: bool,
    /// What the setting does, on hover.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tip: Option<String>,
}
kind!(Toggle, "toggle");

/// A labelled choice among `options`, picked from a list under it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Choice {
    pub label: String,
    pub bind: String,
    pub value: String,
    #[serde(deserialize_with = "list")]
    pub options: Vec<String>,
    /// What each option shows, in the same order; the options themselves
    /// where missing.
    #[serde(
        default,
        deserialize_with = "some_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub labels: Option<Vec<String>>,
    /// What the setting does, on hover.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tip: Option<String>,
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
    #[serde(deserialize_with = "list")]
    pub value: Vec<f64>,
    /// A short name per box ("U", "V"); coloured X, Y, Z, W if missing.
    #[serde(
        default,
        deserialize_with = "some_list",
        skip_serializing_if = "Option::is_none"
    )]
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

/// A rule between groups: horizontal, or with `vertical` a line between
/// the items of a row.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Divider {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub vertical: bool,
}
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

/// How strongly a label reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LabelTone {
    /// Main text.
    Fg,
    /// Secondary text.
    #[default]
    Dim,
    /// Tertiary text: counts, hints.
    Faint,
    /// A problem.
    Bad,
    /// The accent colour.
    Accent,
}

/// How large a label is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LabelSize {
    /// 11 px.
    Small,
    /// 12 px.
    #[default]
    Body,
    /// 16 px semibold.
    Title,
    /// 12 px monospace: a value that changes in place (a timecode) and must
    /// not shift.
    Mono,
}

fn yes() -> bool {
    true
}

/// Plain text, with an optional icon before it. The Mac key symbols ⌘ and
/// ⇧ in it are drawn as icons (such a line does not wrap).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Label {
    pub text: String,
    #[serde(default)]
    pub tone: LabelTone,
    #[serde(default)]
    pub size: LabelSize,
    /// Wraps at its container's width (default); else one clipped line.
    #[serde(default = "yes")]
    pub wrap: bool,
    /// A kit icon name ([`crate::Icon::named`]) or an image the host named
    /// in [`crate::element::ImageIcons`], drawn before the text in its tone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The icon's size in px; 16 if missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_size: Option<f32>,
}
kind!(Label, "label");

impl Default for Label {
    fn default() -> Self {
        Label {
            text: String::new(),
            tone: LabelTone::default(),
            size: LabelSize::default(),
            wrap: true,
            icon: None,
            icon_size: None,
        }
    }
}

/// Empty space that grows to fill a row, pushing what follows to its end.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Spacer {}
kind!(Spacer, "spacer");

/// A bordered, scrolling box of rows (`item`s, its children), with an add
/// and a remove button under it when `add` is given.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct List {
    /// Shown when there are no rows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub empty: Option<String>,
    /// The rows scroll past this height (px); none grows with them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_height: Option<f64>,
    /// The action of the + button in a bar under the rows; no bar if missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add: Option<String>,
    /// The action of the − button beside +; drawn disabled if missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remove: Option<String>,
    /// Rows dragged onto the space around the rows drop here: this names
    /// the target in the `Drop` event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drop: Option<String>,
    /// Drawn in a bordered box (default); false sets the rows straight in
    /// the panel, with no border or background.
    #[serde(default = "yes")]
    pub frame: bool,
}
kind!(List, "list");

impl Default for List {
    fn default() -> Self {
        List {
            empty: None,
            max_height: None,
            add: None,
            remove: None,
            drop: None,
            frame: true,
        }
    }
}

/// One selectable row of a list or tree. Set `key` for its identity.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Item {
    pub label: String,
    /// Sent when the row is clicked.
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub selected: bool,
    /// Faint text at the right end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<String>,
    /// A kit icon name ([`crate::Icon::named`]) or an image the host named
    /// in [`crate::element::ImageIcons`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The indent level, 12 px each.
    #[serde(default)]
    pub depth: f64,
    /// A fold arrow: open (pointing down) when true, closed when false, no
    /// arrow when missing. Rows in a tree without one are indented by its
    /// width, so icons line up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fold: Option<bool>,
    /// Sent when the fold arrow is clicked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fold_action: Option<String>,
    /// A checkbox before the label, ticked when true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check: Option<bool>,
    /// Sent when the checkbox is clicked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check_action: Option<String>,
    /// A small icon button at the right end (a visibility eye, say).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_icon: Option<String>,
    /// Sent when the end button is clicked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_action: Option<String>,
    /// The end button's name, shown on hover.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_label: Option<String>,
    /// The label drawn faint (a hidden object, say).
    #[serde(default)]
    pub faint: bool,
    /// A thin line in the left margin tying a member to its folder.
    #[serde(default)]
    pub guide: bool,
    /// The row can be dragged; this is its payload in the `Drop` event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drag: Option<String>,
    /// Rows dragged onto this one drop here: this names the target in the
    /// `Drop` event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drop: Option<String>,
    /// A row of a tree: without a fold arrow it keeps the arrow's 20 px
    /// gutter even at depth 0, so rows line up with or without arrows.
    /// (Rows with a fold, a depth or a guide are tree rows anyway.)
    #[serde(default)]
    pub tree: bool,
}
kind!(Item, "item");

/// A person's round badge: initials on a colour picked by `seed`, ringed
/// in the accent when `on` (being followed, say).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Avatar {
    /// Shown upper-cased: one or two letters.
    pub initials: String,
    /// Sent when the avatar is clicked; not a button if missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Ringed in the accent colour.
    #[serde(default)]
    pub on: bool,
    /// Picks the avatar's colour from a fixed palette of five (`seed % 5`),
    /// so one person keeps one colour. A whole number.
    #[serde(default, deserialize_with = "whole")]
    pub seed: u32,
    /// The person's name, shown on hover.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}
kind!(Avatar, "avatar");

/// A whole number that may arrive as a float (Luau has only floats),
/// wrapped into `u32`.
fn whole<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
    let n = f64::deserialize(d)?;
    if !n.is_finite() || n.fract() != 0.0 {
        return Err(serde::de::Error::custom(format!(
            "expected a whole number, found {n}"
        )));
    }
    Ok(n.rem_euclid(4_294_967_296.0) as u32)
}

/// A list, or an empty table: Luau has one table type, so an empty list
/// arrives as an empty object.
fn list<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Vec<T>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Listed<T> {
        List(Vec<T>),
        Empty(std::collections::BTreeMap<String, serde::de::IgnoredAny>),
    }
    match Listed::deserialize(d)? {
        Listed::List(list) => Ok(list),
        Listed::Empty(map) if map.is_empty() => Ok(Vec::new()),
        Listed::Empty(_) => Err(serde::de::Error::custom("expected a list")),
    }
}

/// [`list`] for a list that may be missing.
fn some_list<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<Vec<T>>, D::Error> {
    list(d).map(Some)
}

/// A button of a dialog: what it says and the action it sends.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct DialogAction {
    pub label: String,
    pub action: String,
}

/// A page of a dialog, listed down its left side.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct DialogPage {
    pub label: String,
    pub action: String,
    /// The open page.
    #[serde(default)]
    pub on: bool,
}

/// A question that takes the place of a dialog's title row until answered.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct DialogAsk {
    pub text: String,
    pub cancel: DialogAction,
    /// Drawn as a dangerous choice.
    pub confirm: DialogAction,
}

/// A modal card centred over a dim backdrop; its children are its body.
/// Clicking the backdrop, the × or pressing Escape sends `close`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Dialog {
    pub title: String,
    pub close: String,
    /// Page buttons down the left; none leaves the body the whole width.
    #[serde(
        default,
        deserialize_with = "list",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub pages: Vec<DialogPage>,
    /// The main button, bottom right.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary: Option<DialogAction>,
    /// Buttons bottom left; more than one go in a "More" menu.
    #[serde(
        default,
        deserialize_with = "list",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub secondary: Vec<DialogAction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask: Option<DialogAsk>,
}
kind!(Dialog, "dialog");
