//! Time: `timeline` (a ruler, lanes and a playhead), `lane` (a labelled row
//! of clips) and `clip` (one thing on a lane: a span, a key, a tick or a
//! graph), as the HTML kit draws them (`web/kit/kit.js`).
//!
//! Places along a lane are percentages of the timeline's `extent`, so
//! nothing has to be measured to lay clips out; a lane or clip drawn on its
//! own takes 1 px a frame. A clip does not know its timeline when it is
//! spawned, so [`place_timeline_parts`] sets those places once the tree is
//! in the world, and [`measure_timelines`] draws what depends on pixels
//! (the ruler's ticks, a graph's line). The host adds both systems.
use bevy::math::Rot2;
use bevy::picking::events::{
    PointerDrag, PointerDragEnd, PointerDragStart, PointerEnter, PointerLeave, PointerPress,
    PointerRelease,
};
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, ComputedUiRenderTargetInfo, UiGlobalTransform, UiScale, UiTransform};
use bevy::ui_widgets::Button as Pressable;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::props::Props;
use super::render::{Cx, ElementEvent, OnAction, Parts, Tip, Widget, Widgets};
use crate::{ACCENT, ACCENT_SOFT, DIM, FAINT, FG, Face, LINE, PANEL, font_at};

pub(super) fn register(widgets: &mut Widgets) {
    widgets.register::<TimelineWidget>();
    widgets.register::<LaneWidget>();
    widgets.register::<ClipWidget>();
}

// ---------- props ----------

fn sixty() -> f64 {
    60.0
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// A ruler and lanes over time, with a playhead. Its children are lanes.
/// It fills its parent's width; `extent` frames fit across it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Timeline {
    /// The length, in frames. The playhead stays within it.
    #[serde(default)]
    pub frames: f64,
    /// Frames per second, for the ruler's times (m:ss); 60 when missing.
    #[serde(default = "sixty")]
    pub fps: f64,
    /// Where the playhead stands, in frames; none is drawn when negative.
    #[serde(default)]
    pub frame: f64,
    /// The playhead's value: dragging on the ruler or an empty part of a
    /// lane sends the frame (a whole number) as a preview while dragged and
    /// as a change when let go. Without it the playhead cannot be moved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bind: Option<String>,
    /// How many frames fit across the timeline's width; `frames` when
    /// missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extent: Option<f64>,
}

impl Props for Timeline {
    const KIND: &'static str = "timeline";
}

/// A row of a timeline: a label at the left and its clips (its children)
/// along time. Drawn on its own, it is a bare row of clips at 1 px a frame.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Lane {
    /// The name at the lane's left.
    #[serde(default)]
    pub label: String,
    /// A kit icon name ([`crate::Icon::named`]) before the label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Drawn as the selected lane: its label lit.
    #[serde(default, skip_serializing_if = "is_false")]
    pub selected: bool,
    /// Sent when its label is clicked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
}

impl Props for Lane {
    const KIND: &'static str = "lane";
}

/// How a clip is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ClipVariant {
    /// A pill from `start` to `end` with a label. A value that holds over a
    /// range (who leads, a gear) is a span with the value as its label.
    #[default]
    Span,
    /// A diamond at `start`: a keyframe.
    Key,
    /// A thin mark at `start`: a point in data, such as an event.
    Tick,
    /// Numbers over time from `start` to `end`: a line through `points`.
    Graph,
}

/// How sure a clip's place is. Missing means known.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ClipState {
    /// A length guessed (from words, say): drawn fainter.
    Estimate,
    /// Waits on something not yet known, drawn at a guess: outlined only.
    Pending,
    /// From results that are out of date: dimmed.
    Stale,
}

/// One thing on a lane, drawn by its `variant`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Clip {
    #[serde(default)]
    pub variant: ClipVariant,
    /// Where it starts (or stands, for a key or tick), in frames.
    #[serde(default)]
    pub start: f64,
    /// Where a span or graph ends, in frames.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<f64>,
    /// A span's text, clipped to its length.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// What it is named on hover.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tip: Option<String>,
    /// How sure its place is; missing for known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<ClipState>,
    /// Drawn selected: outlined in the accent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub selected: bool,
    /// Sent when it is pressed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The bind that gets `{start, end}` (whole frames) while it is dragged
    /// along its lane (a preview) and when it is let go (a change). Without
    /// it the clip stays put.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drag: Option<String>,
    /// A span's ends can be dragged to change `start` or `end` (with `drag`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub edges: bool,
    /// The frame it hangs off, drawn as a thin link to its start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<f64>,
    /// A graph's points, `[frame, value]`, in frame order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<[f64; 2]>,
    /// The value at a graph's bottom; the points' lowest when missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    /// The value at a graph's top; the points' highest when missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
}

impl Props for Clip {
    const KIND: &'static str = "clip";
}

// ---------- sizes ----------

/// The width of the lane labels' column.
const LABEL_W: f32 = 112.0;
const RULER_H: f32 = 26.0;
const LANE_H: f32 = 30.0;
/// A graph's drawing height.
const GRAPH_H: f32 = 20.0;
/// Ruler steps, in seconds; the smallest that leaves about 64 px a label.
const STEPS: [f64; 10] = [1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0, 120.0, 300.0, 600.0];
/// The shortest a span is trimmed to, in frames.
const MIN_SPAN: f64 = 6.0;

// ---------- components ----------

/// A drawn timeline: what scrubbing and its clips need to know.
#[derive(Component, Clone, Debug)]
pub struct TimelineView {
    root: Entity,
    bind: Option<String>,
    frames: f64,
    extent: f64,
    /// The ruler's track, which spans the same frames as every lane.
    track: Entity,
}

/// The playhead being dragged, and the frame last sent.
#[derive(Component, Clone, Debug, Default)]
struct Scrub {
    active: bool,
    last: Option<i64>,
}

/// A ruler track whose ticks depend on its width.
#[derive(Component, Clone, Debug)]
pub(crate) struct RulerTicks {
    extent: f64,
    fps: f64,
    seen: f32,
}

/// A lane's row; drawn without its bottom line outside a timeline.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct LaneRow;

/// A lane's label; hidden outside a timeline.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct LaneLabel;

/// The part of a lane that holds its clips, spanning the timeline's
/// frames.
#[derive(Component, Clone, Copy, Debug)]
pub struct LaneClips;

/// A clip's node: an overlay over its lane that its parts are placed in.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct ClipRoot;

/// A node placed along its lane: `from` a frame, `len` frames long.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(crate) struct FramePlace {
    from: f64,
    len: Option<f64>,
    /// Centred on `from` by this many px (an anchor's dot).
    shift: f32,
}

/// Which part of a clip a press took hold of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Grip {
    Body,
    Left,
    Right,
}

/// A part of a clip that can be pressed or dragged.
#[derive(Component, Clone, Copy, Debug)]
struct ClipGrip {
    clip: Entity,
    grip: Grip,
}

/// What a clip sends, where it is, and a drag under way.
#[derive(Component, Clone, Debug)]
struct ClipDrag {
    root: Entity,
    action: Option<String>,
    bind: Option<String>,
    variant: ClipVariant,
    start: f64,
    end: Option<f64>,
    anchor: Option<f64>,
    /// The placed parts, in the order of [`places`].
    parts: Vec<Entity>,
    /// Where it was when the drag began, and by what.
    origin: Option<(f64, Option<f64>, Grip)>,
    last: Option<(f64, Option<f64>)>,
}

/// A clip's body outlined on hover (unless selected).
#[derive(Component, Clone, Copy, Debug)]
struct HoverOutline;

/// A graph's line, drawn at its measured width: points as (fraction of
/// the width, px from the top).
#[derive(Component, Clone, Debug)]
pub(crate) struct GraphDraw {
    points: Vec<[f32; 2]>,
    line: Color,
    dot: Color,
    base: Color,
    seen: f32,
}

// ---------- helpers ----------

fn extent_of(p: &Timeline) -> f64 {
    p.extent.filter(|e| *e > 0.0).unwrap_or(p.frames).max(1.0)
}

fn fps_of(p: &Timeline) -> f64 {
    if p.fps > 0.0 { p.fps } else { 60.0 }
}

fn percent(frames: f64, extent: f64) -> Val {
    Val::Percent((frames / extent.max(1e-9) * 100.0) as f32)
}

/// A frame count as JSON: whole numbers as integers.
fn number(v: f64) -> Value {
    if v.fract() == 0.0 && v.abs() < 9e15 {
        Value::from(v as i64)
    } else {
        Value::from(v)
    }
}

fn span_value(start: f64, end: Option<f64>) -> Value {
    let mut map = serde_json::Map::new();
    map.insert("start".into(), number(start));
    if let Some(end) = end {
        map.insert("end".into(), number(end));
    }
    Value::Object(map)
}

fn ui_scale(scale: &Option<Res<UiScale>>) -> f32 {
    scale.as_ref().map_or(1.0, |s| s.0).max(1e-3)
}

/// Half as strong, for stale clips.
fn fade(c: Color, stale: bool) -> Color {
    if stale {
        let a = c.alpha();
        c.with_alpha(a * 0.5)
    } else {
        c
    }
}

/// The places of a clip's parts: its body, then its anchor's link and dot.
fn places(
    variant: ClipVariant,
    start: f64,
    end: Option<f64>,
    anchor: Option<f64>,
) -> Vec<FramePlace> {
    let len = match variant {
        ClipVariant::Span | ClipVariant::Graph => Some((end.unwrap_or(start) - start).max(0.0)),
        ClipVariant::Key | ClipVariant::Tick => None,
    };
    let mut out = vec![FramePlace {
        from: start,
        len,
        shift: 0.0,
    }];
    if let Some(anchor) = anchor {
        out.push(FramePlace {
            from: anchor.min(start),
            len: Some((start - anchor).abs()),
            shift: 0.0,
        });
        out.push(FramePlace {
            from: anchor,
            len: None,
            shift: -3.0,
        });
    }
    out
}

/// The frame under a window position, on a timeline's track (negative to
/// the track's left).
fn frame_at(view: &TimelineView, position: Vec2, areas: &Areas, scale: f32) -> Option<f64> {
    let (node, transform, target) = areas.get(view.track).ok()?;
    let n = node.normalize_point(*transform, position * target.scale_factor() / scale)?;
    Some(f64::from(n.x + 0.5) * view.extent)
}

/// Logical px a frame along the lane holding `clip`, and the last frame a
/// clip may start at.
fn scale_along(
    clip: Entity,
    lanes: &Query<&ComputedNode, With<LaneClips>>,
    views: &Query<&TimelineView>,
    parents: &Query<&ChildOf>,
) -> (f64, f64) {
    let mut width = None;
    for e in parents.iter_ancestors(clip) {
        if width.is_none()
            && let Ok(node) = lanes.get(e)
        {
            width = Some(f64::from(node.size().x * node.inverse_scale_factor()));
        }
        if let Ok(view) = views.get(e) {
            let ppf = width.map_or(1.0, |w| w / view.extent).max(1e-3);
            return (ppf, (view.frames - 1.0).max(0.0));
        }
    }
    (1.0, f64::INFINITY)
}

// ---------- timeline ----------

struct TimelineWidget;
impl Widget for TimelineWidget {
    type Props = Timeline;
    fn spawn(p: &Timeline, cx: &mut Cx) -> Parts {
        let extent = extent_of(p);
        let track = cx
            .commands
            .spawn((
                Node {
                    flex_grow: 1.0,
                    min_width: Val::Px(0.0),
                    height: Val::Percent(100.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                RulerTicks {
                    extent,
                    fps: fps_of(p),
                    seen: -1.0,
                },
            ))
            .id();
        let gutter = cx
            .commands
            .spawn((
                Node {
                    width: Val::Px(LABEL_W),
                    flex_shrink: 0.0,
                    border: UiRect::right(Val::Px(1.0)),
                    ..default()
                },
                BorderColor::all(LINE),
            ))
            .id();
        let ruler = cx
            .commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    height: Val::Px(RULER_H),
                    flex_shrink: 0.0,
                    border: UiRect::bottom(Val::Px(1.0)),
                    ..default()
                },
                BorderColor::all(LINE),
            ))
            .add_children(&[gutter, track])
            .id();
        let lanes = cx
            .commands
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.0,
                ..default()
            })
            .id();
        // The playhead's head: a square turned on its corner, its top half
        // cut off by the overlay, leaving a triangle pointing down.
        let head = cx
            .commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(-4.5),
                    top: Val::Px(-6.0),
                    width: Val::Px(10.0),
                    height: Val::Px(10.0),
                    ..default()
                },
                UiTransform::from_rotation(Rot2::degrees(45.0)),
                BackgroundColor(FG),
                Pickable::IGNORE,
            ))
            .id();
        let playhead = cx
            .commands
            .spawn((
                playhead_node(p.frame, extent),
                BackgroundColor(FG),
                Pickable::IGNORE,
            ))
            .add_child(head)
            .id();
        let overlay = cx
            .commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(LABEL_W),
                    right: Val::Px(0.0),
                    top: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_child(playhead)
            .id();
        let node = cx
            .commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    width: Val::Percent(100.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                TimelineView {
                    root: cx.root,
                    bind: p.bind.clone(),
                    frames: p.frames,
                    extent,
                    track,
                },
                Scrub::default(),
            ))
            .add_children(&[ruler, lanes, overlay])
            .observe(scrub_press)
            .observe(scrub_drag)
            .observe(scrub_drag_end)
            .observe(scrub_release)
            .id();
        Parts {
            extra: vec![playhead],
            ..Parts::container(node, lanes)
        }
    }

    fn update(p: &Timeline, old: &Timeline, parts: &Parts, cx: &mut Cx) -> bool {
        // Moving the playhead is the common change; it only moves the line.
        if (Timeline {
            frame: p.frame,
            ..old.clone()
        }) != *p
        {
            return false;
        }
        let Some(&playhead) = parts.extra.first() else {
            return false;
        };
        let next = playhead_node(p.frame, extent_of(p));
        cx.commands
            .entity(playhead)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.left = next.left;
                n.display = next.display;
            });
        true
    }
}

fn playhead_node(frame: f64, extent: f64) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent(frame.max(0.0), extent),
        top: Val::Px(0.0),
        bottom: Val::Px(0.0),
        width: Val::Px(1.0),
        display: if frame < 0.0 {
            Display::None
        } else {
            Display::Flex
        },
        ..default()
    }
}

type Areas<'w, 's> = Query<
    'w,
    's,
    (
        &'static ComputedNode,
        &'static UiGlobalTransform,
        &'static ComputedUiRenderTargetInfo,
    ),
>;

/// A press on the ruler or an empty part of a lane moves the playhead
/// there (presses on clips stop at the clip; on a label, it is left of the
/// track and ignored).
fn scrub_press(
    mut press: On<PointerPress>,
    mut timelines: Query<(&TimelineView, &mut Scrub)>,
    areas: Areas<'_, '_>,
    scale: Option<Res<UiScale>>,
    mut out: MessageWriter<ElementEvent>,
) {
    if press.button != PointerButton::Primary {
        return;
    }
    let Ok((view, mut scrub)) = timelines.get_mut(press.entity) else {
        return;
    };
    let Some(bind) = view.bind.clone() else {
        return;
    };
    let Some(f) = frame_at(view, press.pointer.position, &areas, ui_scale(&scale)) else {
        return;
    };
    if f < 0.0 {
        return;
    }
    press.propagate(false);
    let v = f.round().clamp(0.0, (view.frames - 1.0).max(0.0)) as i64;
    scrub.active = true;
    scrub.last = Some(v);
    out.write(ElementEvent::Preview {
        root: view.root,
        bind,
        value: Value::from(v),
    });
}

fn scrub_drag(
    mut drag: On<PointerDrag>,
    mut timelines: Query<(&TimelineView, &mut Scrub)>,
    areas: Areas<'_, '_>,
    scale: Option<Res<UiScale>>,
    mut out: MessageWriter<ElementEvent>,
) {
    let Ok((view, mut scrub)) = timelines.get_mut(drag.entity) else {
        return;
    };
    if !scrub.active {
        return;
    }
    let Some(bind) = view.bind.clone() else {
        return;
    };
    let Some(f) = frame_at(view, drag.pointer.position, &areas, ui_scale(&scale)) else {
        return;
    };
    drag.propagate(false);
    let v = f.round().clamp(0.0, (view.frames - 1.0).max(0.0)) as i64;
    if scrub.last == Some(v) {
        return;
    }
    scrub.last = Some(v);
    out.write(ElementEvent::Preview {
        root: view.root,
        bind,
        value: Value::from(v),
    });
}

/// Letting go sends the last frame as a change (once, whichever of the
/// release and the drag's end comes first).
fn scrub_finish(
    entity: Entity,
    timelines: &mut Query<(&TimelineView, &mut Scrub)>,
    out: &mut MessageWriter<ElementEvent>,
) {
    let Ok((view, mut scrub)) = timelines.get_mut(entity) else {
        return;
    };
    if !scrub.active {
        return;
    }
    scrub.active = false;
    if let (Some(v), Some(bind)) = (scrub.last.take(), view.bind.clone()) {
        out.write(ElementEvent::Change {
            root: view.root,
            bind,
            value: Value::from(v),
        });
    }
}

fn scrub_drag_end(
    end: On<PointerDragEnd>,
    mut timelines: Query<(&TimelineView, &mut Scrub)>,
    mut out: MessageWriter<ElementEvent>,
) {
    scrub_finish(end.entity, &mut timelines, &mut out);
}

fn scrub_release(
    release: On<PointerRelease>,
    mut timelines: Query<(&TimelineView, &mut Scrub)>,
    mut out: MessageWriter<ElementEvent>,
) {
    scrub_finish(release.entity, &mut timelines, &mut out);
}

// ---------- lane ----------

struct LaneWidget;
impl Widget for LaneWidget {
    type Props = Lane;
    fn spawn(p: &Lane, cx: &mut Cx) -> Parts {
        let text = cx
            .commands
            .spawn((
                Text::new(p.label.clone()),
                font_at(Face::Regular, 11.0),
                TextColor(if p.selected { FG } else { DIM }),
                TextLayout::no_wrap(),
                Node {
                    min_width: Val::Px(0.0),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let mut inside = Vec::new();
        if let Some(name) = &p.icon {
            inside.push(super::text::icon(cx, name, 14.0, Some(FAINT)));
        }
        inside.push(text);
        let label = cx
            .commands
            .spawn((
                LaneLabel,
                Node {
                    width: Val::Px(LABEL_W),
                    flex_shrink: 0.0,
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.0),
                    padding: UiRect::horizontal(Val::Px(10.0)),
                    border: UiRect::right(Val::Px(1.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BorderColor::all(LINE),
                BackgroundColor(if p.selected { ACCENT_SOFT } else { Color::NONE }),
            ))
            .add_children(&inside)
            .id();
        if let Some(action) = &p.action {
            cx.commands.entity(label).insert((
                Pressable,
                OnAction {
                    root: cx.root,
                    action: action.clone(),
                },
            ));
        }
        let clips = cx
            .commands
            .spawn((
                LaneClips,
                Node {
                    flex_grow: 1.0,
                    min_width: Val::Px(0.0),
                    height: Val::Percent(100.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .id();
        let row = cx
            .commands
            .spawn((
                LaneRow,
                Node {
                    flex_direction: FlexDirection::Row,
                    width: Val::Percent(100.0),
                    height: Val::Px(LANE_H),
                    flex_shrink: 0.0,
                    border: UiRect::bottom(Val::Px(1.0)),
                    ..default()
                },
                BorderColor::all(LINE),
            ))
            .add_children(&[label, clips])
            .id();
        Parts {
            extra: vec![label, text],
            ..Parts::container(row, clips)
        }
    }

    fn update(p: &Lane, old: &Lane, parts: &Parts, cx: &mut Cx) -> bool {
        // Selecting is the common change; it keeps the clips as they are.
        if (Lane {
            selected: p.selected,
            ..old.clone()
        }) != *p
        {
            return false;
        }
        let [label, text] = parts.extra[..] else {
            return false;
        };
        cx.commands
            .entity(label)
            .insert(BackgroundColor(if p.selected {
                ACCENT_SOFT
            } else {
                Color::NONE
            }));
        cx.commands
            .entity(text)
            .insert(TextColor(if p.selected { FG } else { DIM }));
        true
    }
}

// ---------- clip ----------

struct ClipWidget;
impl Widget for ClipWidget {
    type Props = Clip;
    fn spawn(p: &Clip, cx: &mut Cx) -> Parts {
        let stale = p.state == Some(ClipState::Stale);
        let pending = p.state == Some(ClipState::Pending);
        let root = cx
            .commands
            .spawn((
                ClipRoot,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    top: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let place = places(p.variant, p.start, p.end, p.anchor);
        let mut parts = Vec::new();
        let body = match p.variant {
            ClipVariant::Span => span(p, cx, root),
            ClipVariant::Key | ClipVariant::Tick => mark(p, cx, root),
            ClipVariant::Graph => graph(p, cx, root),
        };
        cx.commands.entity(body).insert(place[0]);
        parts.push(body);
        let mut children = Vec::new();
        if p.anchor.is_some() {
            let color = fade(if pending { ACCENT } else { FAINT }, stale);
            let link = cx
                .commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(LANE_H / 2.0 - 0.5),
                        height: Val::Px(1.0),
                        ..default()
                    },
                    BackgroundColor(color),
                    Pickable::IGNORE,
                    place[1],
                ))
                .id();
            let dot = cx
                .commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(LANE_H / 2.0 - 3.0),
                        width: Val::Px(6.0),
                        height: Val::Px(6.0),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(color),
                    Pickable::IGNORE,
                    place[2],
                ))
                .id();
            parts.push(link);
            parts.push(dot);
            children.push(link);
            children.push(dot);
        }
        children.push(body);
        cx.commands
            .entity(root)
            .add_children(&children)
            .insert(ClipDrag {
                root: cx.root,
                action: p.action.clone(),
                bind: p.drag.clone(),
                variant: p.variant,
                start: p.start,
                end: p.end,
                anchor: p.anchor,
                parts: parts.clone(),
                origin: None,
                last: None,
            });
        Parts {
            extra: parts,
            ..Parts::leaf(root)
        }
    }

    fn update(p: &Clip, old: &Clip, parts: &Parts, cx: &mut Cx) -> bool {
        // Moving is the common change (a drag the host keeps), and must not
        // respawn the clip being dragged. A graph's line depends on its
        // length, so it is drawn anew.
        if p.variant == ClipVariant::Graph
            || (Clip {
                start: p.start,
                end: p.end,
                ..old.clone()
            }) != *p
        {
            return false;
        }
        let place = places(p.variant, p.start, p.end, p.anchor);
        if place.len() != parts.extra.len() {
            return false;
        }
        for (entity, at) in parts.extra.iter().zip(place) {
            cx.commands.entity(*entity).insert(at);
        }
        let (start, end) = (p.start, p.end);
        cx.commands
            .entity(parts.node)
            .entry::<ClipDrag>()
            .and_modify(move |mut c| {
                c.start = start;
                c.end = end;
            });
        true
    }
}

/// The outline a clip's body shows when selected (else none, until
/// hovered).
fn outline(selected: bool) -> Outline {
    if selected {
        Outline::new(Val::Px(2.0), Val::Px(1.0), ACCENT)
    } else {
        Outline::new(Val::Px(1.0), Val::Px(1.0), Color::NONE)
    }
}

/// Makes `body` the part of clip `root` that is pressed and dragged.
fn grip(p: &Clip, cx: &mut Cx, body: Entity, root: Entity) {
    cx.commands
        .entity(body)
        .insert(ClipGrip {
            clip: root,
            grip: Grip::Body,
        })
        .observe(grip_press)
        .observe(grip_drag_start)
        .observe(grip_drag)
        .observe(grip_drag_end);
    if let Some(tip) = &p.tip {
        cx.commands.entity(body).insert(Tip(tip.clone()));
    }
}

/// Hover outlines for a body that draws one.
fn hover(p: &Clip, cx: &mut Cx, body: Entity) {
    cx.commands.entity(body).insert(outline(p.selected));
    if !p.selected {
        cx.commands
            .entity(body)
            .insert(HoverOutline)
            .observe(hover_on)
            .observe(hover_off);
    }
}

/// A span: a pill from start to end, 3 px short of its end, with its label.
fn span(p: &Clip, cx: &mut Cx, root: Entity) -> Entity {
    let stale = p.state == Some(ClipState::Stale);
    let (fill, border, text, radius) = match p.state {
        Some(ClipState::Pending) => (Color::NONE, DIM, DIM, BorderRadius::all(Val::Px(5.0))),
        Some(ClipState::Estimate) => (
            ACCENT_SOFT.with_alpha(0.6),
            Color::srgba(1.0, 1.0, 1.0, 0.1),
            FG,
            // A guessed end: square, as the HTML kit's dashed end.
            BorderRadius::px(5.0, 0.0, 0.0, 5.0),
        ),
        Some(ClipState::Stale) => (ACCENT_SOFT, DIM, FG, BorderRadius::all(Val::Px(5.0))),
        None => (
            ACCENT_SOFT,
            Color::srgba(1.0, 1.0, 1.0, 0.1),
            FG,
            BorderRadius::all(Val::Px(5.0)),
        ),
    };
    let words = cx
        .commands
        .spawn((
            Text::new(p.label.clone()),
            font_at(Face::Regular, 11.0),
            TextColor(fade(text, stale)),
            TextLayout::no_wrap(),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let pill = cx
        .commands
        .spawn((
            Node {
                flex_grow: 1.0,
                min_width: Val::Px(0.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(Val::Px(6.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: radius,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(fade(fill, stale)),
            BorderColor::all(fade(border, stale)),
        ))
        .add_child(words)
        .id();
    if p.state == Some(ClipState::Estimate) {
        cx.commands.entity(pill).insert(BorderColor {
            right: fade(DIM, stale),
            ..BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.1))
        });
    }
    grip(p, cx, pill, root);
    hover(p, cx, pill);
    if p.edges && p.end.is_some() {
        for (grip, left) in [(Grip::Left, true), (Grip::Right, false)] {
            let edge = cx
                .commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(0.0),
                        bottom: Val::Px(0.0),
                        width: Val::Px(6.0),
                        left: if left { Val::Px(0.0) } else { Val::Auto },
                        right: if left { Val::Auto } else { Val::Px(0.0) },
                        ..default()
                    },
                    ClipGrip { clip: root, grip },
                ))
                .observe(grip_drag_start)
                .observe(grip_drag)
                .observe(grip_drag_end)
                .id();
            cx.commands.entity(pill).add_child(edge);
        }
    }
    // The placed node: the pill inside, short of the end by 3 px, and
    // inset from the lane's top and bottom.
    cx.commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                min_width: Val::Px(5.0),
                flex_direction: FlexDirection::Row,
                padding: UiRect::new(Val::Px(0.0), Val::Px(3.0), Val::Px(4.0), Val::Px(4.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(pill)
        .id()
}

/// A key (a diamond) or a tick (a thin bar) at start.
fn mark(p: &Clip, cx: &mut Cx, root: Entity) -> Entity {
    let stale = p.state == Some(ClipState::Stale);
    let pending = p.state == Some(ClipState::Pending);
    let shape = if p.variant == ClipVariant::Key {
        let fill = match (pending, p.selected) {
            (true, _) => Color::NONE,
            (false, true) => FG,
            (false, false) => ACCENT,
        };
        cx.commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(-6.0),
                    top: Val::Px(LANE_H / 2.0 - 6.0),
                    width: Val::Px(12.0),
                    height: Val::Px(12.0),
                    border: UiRect::all(Val::Px(if pending { 1.0 } else { 2.0 })),
                    ..default()
                },
                UiTransform::from_rotation(Rot2::degrees(45.0)),
                BackgroundColor(fade(fill, stale)),
                BorderColor::all(fade(if pending { DIM } else { PANEL }, stale)),
                ZIndex(1),
            ))
            .id()
    } else {
        let fill = match (pending, p.selected) {
            (true, _) => Color::NONE,
            (false, true) => FG,
            (false, false) => DIM,
        };
        cx.commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(-1.0),
                    top: Val::Px(6.0),
                    bottom: Val::Px(6.0),
                    width: Val::Px(3.0),
                    border: UiRect::all(Val::Px(if pending { 1.0 } else { 0.0 })),
                    border_radius: BorderRadius::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(fade(fill, stale)),
                BorderColor::all(fade(DIM, stale)),
            ))
            .id()
    };
    grip(p, cx, shape, root);
    hover(p, cx, shape);
    cx.commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                width: Val::Px(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(shape)
        .id()
}

/// A graph: its line is drawn by [`measure_timelines`] once its width is
/// known.
fn graph(p: &Clip, cx: &mut Cx, root: Entity) -> Entity {
    let stale = p.state == Some(ClipState::Stale);
    let values: Vec<f64> = p.points.iter().map(|q| q[1]).collect();
    let lo = p
        .min
        .unwrap_or_else(|| values.iter().copied().fold(f64::INFINITY, f64::min));
    let hi = p
        .max
        .unwrap_or_else(|| values.iter().copied().fold(f64::NEG_INFINITY, f64::max));
    let range = if hi - lo != 0.0 && (hi - lo).is_finite() {
        hi - lo
    } else {
        1.0
    };
    let len = p.end.unwrap_or(p.start) - p.start;
    let h = f64::from(GRAPH_H);
    let points = p
        .points
        .iter()
        .map(|[f, v]| {
            let x = if len > 0.0 { (f - p.start) / len } else { 0.0 };
            let y = h - (v - lo) / range * h;
            [x as f32, (if y.is_finite() { y } else { h }) as f32]
        })
        .collect();
    let (line, dot) = if p.selected {
        (ACCENT, ACCENT)
    } else {
        (DIM.with_alpha(0.6), DIM.with_alpha(0.8))
    };
    let body = cx
        .commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(5.0),
                height: Val::Px(GRAPH_H),
                min_width: Val::Px(2.0),
                ..default()
            },
            GraphDraw {
                points,
                line: fade(line, stale),
                dot: fade(dot, stale),
                base: fade(LINE, stale),
                seen: -1.0,
            },
        ))
        .id();
    grip(p, cx, body, root);
    body
}

fn hover_on(enter: On<PointerEnter>, mut outlines: Query<&mut Outline, With<HoverOutline>>) {
    if let Ok(mut outline) = outlines.get_mut(enter.entity) {
        outline.color = DIM;
    }
}

fn hover_off(leave: On<PointerLeave>, mut outlines: Query<&mut Outline, With<HoverOutline>>) {
    if let Ok(mut outline) = outlines.get_mut(leave.entity) {
        outline.color = Color::NONE;
    }
}

/// A press on a clip sends its action, and never reaches the timeline.
fn grip_press(
    mut press: On<PointerPress>,
    grips: Query<&ClipGrip>,
    clips: Query<&ClipDrag>,
    mut out: MessageWriter<ElementEvent>,
) {
    let Ok(grip) = grips.get(press.entity) else {
        return;
    };
    press.propagate(false);
    if press.button != PointerButton::Primary {
        return;
    }
    if let Ok(clip) = clips.get(grip.clip)
        && let Some(action) = &clip.action
    {
        out.write(ElementEvent::Action {
            root: clip.root,
            action: action.clone(),
        });
    }
}

fn grip_drag_start(
    mut start: On<PointerDragStart>,
    grips: Query<&ClipGrip>,
    mut clips: Query<&mut ClipDrag>,
) {
    let Ok(grip) = grips.get(start.entity) else {
        return;
    };
    start.propagate(false);
    if start.button != PointerButton::Primary {
        return;
    }
    let Ok(mut clip) = clips.get_mut(grip.clip) else {
        return;
    };
    if clip.bind.is_none() {
        return;
    }
    clip.origin = Some((clip.start, clip.end, grip.grip));
    clip.last = None;
}

/// Where a clip is dragged `d` frames from where it was, by `grip`; whole
/// frames, starting within `0..=max`.
fn moved(s0: f64, e0: Option<f64>, grip: Grip, d: f64, max: f64) -> (f64, Option<f64>) {
    match (grip, e0) {
        (Grip::Left, Some(e0)) => (((s0 + d).min(e0 - MIN_SPAN)).round().max(0.0), Some(e0)),
        (Grip::Right, Some(e0)) => (s0, Some((e0 + d).max(s0 + MIN_SPAN).round())),
        _ => {
            let start = (s0 + d).round().clamp(0.0, max.max(0.0));
            (start, e0.map(|e| start + (e - s0)))
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn grip_drag(
    mut drag: On<PointerDrag>,
    grips: Query<&ClipGrip>,
    mut clips: Query<&mut ClipDrag>,
    lanes: Query<&ComputedNode, With<LaneClips>>,
    views: Query<&TimelineView>,
    parents: Query<&ChildOf>,
    scale: Option<Res<UiScale>>,
    mut commands: Commands,
    mut out: MessageWriter<ElementEvent>,
) {
    let Ok(grip) = grips.get(drag.entity) else {
        return;
    };
    drag.propagate(false);
    let Ok(mut clip) = clips.get_mut(grip.clip) else {
        return;
    };
    let (Some((s0, e0, by)), Some(bind)) = (clip.origin, clip.bind.clone()) else {
        return;
    };
    let (ppf, max) = scale_along(grip.clip, &lanes, &views, &parents);
    let d = (f64::from(drag.distance.x / ui_scale(&scale)) / ppf).round();
    let (start, end) = moved(s0, e0, by, d, max);
    if clip.last == Some((start, end)) {
        return;
    }
    clip.last = Some((start, end));
    // Shown where it is dragged now; the host may redraw it there too.
    for (entity, at) in clip
        .parts
        .iter()
        .zip(places(clip.variant, start, end, clip.anchor))
    {
        commands.entity(*entity).insert(at);
    }
    out.write(ElementEvent::Preview {
        root: clip.root,
        bind,
        value: span_value(start, end),
    });
}

fn grip_drag_end(
    mut end: On<PointerDragEnd>,
    grips: Query<&ClipGrip>,
    mut clips: Query<&mut ClipDrag>,
    mut out: MessageWriter<ElementEvent>,
) {
    let Ok(grip) = grips.get(end.entity) else {
        return;
    };
    end.propagate(false);
    let Ok(mut clip) = clips.get_mut(grip.clip) else {
        return;
    };
    clip.origin = None;
    if let (Some((start, stop)), Some(bind)) = (clip.last.take(), clip.bind.clone()) {
        out.write(ElementEvent::Change {
            root: clip.root,
            bind,
            value: span_value(start, stop),
        });
    }
}

// ---------- systems ----------

/// Places clips along their lanes, as percentages of their timeline's
/// extent (1 px a frame outside a timeline), and draws a lane or clip on its
/// own as a bare row. Run it after [`super::draw`], before UI layout.
#[allow(clippy::type_complexity)]
pub(crate) fn place_timeline_parts(
    mut placed: Query<
        (
            Entity,
            &mut Node,
            Option<&FramePlace>,
            Has<ClipRoot>,
            Has<LaneLabel>,
            Has<LaneRow>,
        ),
        Or<(
            Changed<FramePlace>,
            Added<ClipRoot>,
            Added<LaneLabel>,
            Added<LaneRow>,
        )>,
    >,
    views: Query<&TimelineView>,
    lanes: Query<(), With<LaneClips>>,
    parents: Query<&ChildOf>,
) {
    for (entity, mut node, place, clip_root, lane_label, lane_row) in &mut placed {
        let extent = parents
            .iter_ancestors(entity)
            .find_map(|e| views.get(e).ok())
            .map(|v| v.extent);
        if let Some(at) = place {
            let shift = Val::Px(at.shift);
            match extent {
                Some(extent) => {
                    node.left = percent(at.from, extent);
                    if let Some(len) = at.len {
                        node.width = percent(len, extent);
                    }
                }
                None => {
                    node.left = Val::Px(at.from as f32);
                    if let Some(len) = at.len {
                        node.width = Val::Px(len as f32);
                    }
                }
            }
            node.margin.left = shift;
        }
        if clip_root && !parents.iter_ancestors(entity).any(|e| lanes.contains(e)) {
            // A clip on its own: a row of its own height.
            node.position_type = PositionType::Relative;
            node.width = Val::Percent(100.0);
            node.height = Val::Px(LANE_H);
        }
        if extent.is_none() {
            if lane_label {
                node.display = Display::None;
            }
            if lane_row {
                node.border = UiRect::ZERO;
            }
        }
    }
}

/// Draws what depends on measured widths: a ruler's ticks and times, and a
/// graph's line. Redraws only when a width changes.
pub(crate) fn measure_timelines(
    mut commands: Commands,
    mut rulers: Query<(Entity, &ComputedNode, &mut RulerTicks), Changed<ComputedNode>>,
    mut graphs: Query<(Entity, &ComputedNode, &mut GraphDraw), Changed<ComputedNode>>,
) {
    for (entity, node, mut ruler) in &mut rulers {
        let width = node.size().x * node.inverse_scale_factor();
        if (width - ruler.seen).abs() < 0.5 {
            continue;
        }
        ruler.seen = width;
        commands.entity(entity).despawn_related::<Children>();
        if width <= 0.0 || ruler.fps <= 0.0 || ruler.extent <= 0.0 {
            continue;
        }
        let ppf = f64::from(width) / ruler.extent;
        let step = STEPS
            .iter()
            .copied()
            .find(|s| s * ppf * ruler.fps >= 64.0)
            .unwrap_or(600.0);
        for k in 0..4000u32 {
            let s = f64::from(k) * step / 2.0;
            let frame = s * ruler.fps;
            if frame > ruler.extent {
                break;
            }
            let major = k % 2 == 0;
            let tick = commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(frame, ruler.extent),
                        bottom: Val::Px(0.0),
                        width: Val::Px(1.0),
                        height: Val::Px(if major { 10.0 } else { 6.0 }),
                        ..default()
                    },
                    BackgroundColor(if major { FAINT } else { LINE }),
                    Pickable::IGNORE,
                    ChildOf(entity),
                ))
                .id();
            if major {
                let whole = s.floor() as i64;
                commands.spawn((
                    Text::new(format!("{}:{:02}", whole / 60, whole % 60)),
                    font_at(Face::Mono, 10.0),
                    TextColor(FAINT),
                    TextLayout::no_wrap(),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(4.0),
                        bottom: Val::Px(9.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                    ChildOf(tick),
                ));
            }
        }
    }
    for (entity, node, mut graph) in &mut graphs {
        let width = node.size().x * node.inverse_scale_factor();
        if (width - graph.seen).abs() < 0.5 {
            continue;
        }
        graph.seen = width;
        commands.entity(entity).despawn_related::<Children>();
        // A faint line at the low value.
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                top: Val::Px(GRAPH_H - 0.5),
                height: Val::Px(1.0),
                ..default()
            },
            BackgroundColor(graph.base),
            Pickable::IGNORE,
            ChildOf(entity),
        ));
        let points: Vec<Vec2> = graph
            .points
            .iter()
            .map(|[x, y]| Vec2::new(x * width, *y))
            .collect();
        // Bevy UI has no lines: each segment is a 1 px bar turned about
        // its centre.
        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let d = b - a;
            let len = d.length();
            if len < 0.01 {
                continue;
            }
            let mid = (a + b) / 2.0;
            commands.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(mid.x - len / 2.0),
                    top: Val::Px(mid.y - 0.5),
                    width: Val::Px(len),
                    height: Val::Px(1.0),
                    ..default()
                },
                UiTransform::from_rotation(Rot2::radians(d.y.atan2(d.x))),
                BackgroundColor(graph.line),
                Pickable::IGNORE,
                ChildOf(entity),
            ));
        }
        // A dot on each point, when they have room.
        if !points.is_empty() && width / points.len() as f32 >= 8.0 {
            for q in &points {
                commands.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(q.x - 1.5),
                        top: Val::Px(q.y - 1.5),
                        width: Val::Px(3.0),
                        height: Val::Px(3.0),
                        border_radius: BorderRadius::all(Val::Px(1.5)),
                        ..default()
                    },
                    BackgroundColor(graph.dot),
                    Pickable::IGNORE,
                    ChildOf(entity),
                ));
            }
        }
    }
}
