//! The selection panel, every value of the selection typed in a pinned hint under the toolbar.
//!
//! It applies each value at once and takes up a selection changed while it is
//! open. It freezes the plot under it as the analysis hint does.

use crate::navigation::selection_entry::{Field, Scale};
use crate::shell::badge_entry::on_steps;
use crate::shell::*;
use argand_core::{FrequencyBand, SampleSpan, Selection};
use gpui_kit::Focusable as _;
use gpui_kit::base::actions::Confirm;
use gpui_kit::component::input::{Input, InputEvent, InputState};

/// The fields in the order they are laid out and kept, time's first.
const FIELDS: [Field; 6] = [
    Field::TimeStart,
    Field::TimeEnd,
    Field::TimeLength,
    Field::BandLow,
    Field::BandHigh,
    Field::BandWidth,
];

/// What the toolbar's segments select, in their order, as the time and band they keep.
pub(in crate::shell) const KINDS: [(&str, &str, [bool; 2]); 3] = [
    ("select-time", "Time", [true, false]),
    ("select-band", "Band", [false, true]),
    ("select-both", "Both", [true, true]),
];

/// Every value of the selection, for the axes the toolbar's segment selects.
pub(in crate::shell) struct SelectionPanel {
    shell: WeakEntity<Shell>,
    /// The document it was opened on, which alone it selects in.
    document: u64,
    scale: Scale,
    /// Each axis's values, kept while the axis is not selected.
    time: SampleSpan,
    band: FrequencyBand,
    /// Whether time and the band are selected.
    checked: [bool; 2],
    inputs: [Entity<InputState>; 6],
    /// The text each field was last given, which is not read again while it stands.
    shown: [String; 6],
    /// The text each field last refused, marked while it stands.
    refused: [Option<String>; 6],
    /// Set once it closed, so the fields leaving focus read nothing.
    closed: bool,
    /// Whether its first frame has put the keyboard in a field.
    placed: bool,
    _events: Vec<Subscription>,
}

impl SelectionPanel {
    fn new(
        shell: &Entity<Shell>,
        document: u64,
        scale: Scale,
        opened: Selection,
        (time, band): (SampleSpan, FrequencyBand),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let shown = texts(&scale, time, band);
        let inputs = shown
            .clone()
            .map(|text| cx.new(|cx| InputState::new(window, cx).default_value(text)));
        let mut events: Vec<Subscription> = FIELDS
            .iter()
            .zip(&inputs)
            .map(|(&field, input)| {
                cx.subscribe_in(input, window, move |dialog, _, event, window, cx| {
                    if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                        dialog.commit(field, window, cx);
                    }
                })
            })
            .collect();
        // The plot stays live, so a selection made there shows here, and another document closes the panel.
        events.push(cx.observe_in(shell, window, |panel, shell, window, cx| {
            panel.follow(&shell, window, cx)
        }));
        Self {
            shell: shell.downgrade(),
            document,
            scale,
            time,
            band,
            checked: [opened.time.is_some(), opened.band.is_some()],
            inputs,
            shown,
            refused: Default::default(),
            closed: false,
            placed: false,
            _events: events,
        }
    }

    fn slot(field: Field) -> usize {
        FIELDS.iter().position(|&each| each == field).unwrap_or(0)
    }

    /// Read a field whose text changed, show the result on the plot, or mark it.
    fn commit(&mut self, field: Field, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let slot = Self::slot(field);
        let text = self.inputs[slot].read(cx).value().to_string();
        if self.closed || text == self.shown[slot] {
            return true;
        }
        let read = match field.is_time() {
            true => self
                .scale
                .time(self.time, field, &text)
                .map(|time| self.time = time),
            false => self
                .scale
                .band(self.band, field, &text)
                .map(|band| self.band = band),
        };
        if read.is_none() {
            self.refused[slot] = Some(text);
            cx.notify();
            return false;
        }
        self.refused[slot] = None;
        // A value typed for an axis not selected selects it.
        self.checked[usize::from(!field.is_time())] = true;
        self.refresh(Some(slot), window, cx);
        self.apply(cx);
        true
    }

    /// Write every field from the values, except one still holding a refused text.
    ///
    /// The field `read` was just read, so it is written even while it holds the keyboard.
    fn refresh(&mut self, read: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let texts = texts(&self.scale, self.time, self.band);
        for (slot, text) in texts.into_iter().enumerate() {
            // A field leaving focus is read after the next one took it, which may already be typed in.
            let typing = read != Some(slot)
                && self.inputs[slot].focus_handle(cx).is_focused(window)
                && *self.inputs[slot].read(cx).value() != *self.shown[slot];
            if self.marked(slot, cx) || typing {
                continue;
            }
            if *self.inputs[slot].read(cx).value() != *text {
                self.inputs[slot].update(cx, |input, cx| input.set_value(text.clone(), window, cx));
            }
            self.shown[slot] = text;
        }
        cx.notify();
    }

    fn marked(&self, slot: usize, cx: &gpui_kit::App) -> bool {
        self.refused[slot]
            .as_deref()
            .is_some_and(|refused| *self.inputs[slot].read(cx).value() == *refused)
    }

    /// The selection the checked axes make.
    fn selection(&self) -> Selection {
        Selection {
            time: self.checked[0].then_some(self.time),
            band: self.checked[1].then_some(self.band),
        }
    }

    fn apply(&self, cx: &mut Context<Self>) {
        self.select(self.selection(), cx);
    }

    /// Take up the selection the shell holds where it is not the panel's own, closing on another document.
    fn follow(&mut self, shell: &Entity<Shell>, window: &mut Window, cx: &mut Context<Self>) {
        let shell = shell.read(cx);
        if self.closed {
            return;
        }
        if shell.file.as_ref().map(|file| file.id) != Some(self.document) {
            self.closed = true;
            let hint = shell.selection_hint.clone();
            cx.defer(move |cx| hint.update(cx, |hint, cx| hint.close(false, cx)));
            return;
        }
        let selected = Selection {
            time: shell.selection,
            band: shell.band,
        };
        let scale = shell.entry_scale();
        if selected == self.selection() && scale.is_none_or(|scale| scale == self.scale) {
            return;
        }
        self.scale = scale.unwrap_or(self.scale);
        self.checked = [selected.time.is_some(), selected.band.is_some()];
        self.time = selected.time.unwrap_or(self.time);
        self.band = selected.band.unwrap_or(self.band);
        self.refresh(None, window, cx);
    }

    /// Select in the document the panel was opened on, and nowhere else.
    fn select(&self, selection: Selection, cx: &mut Context<Self>) {
        let document = self.document;
        let _ = self.shell.update(cx, |shell, cx| {
            if shell.file.as_ref().is_some_and(|file| file.id == document) {
                shell.select(selection, cx);
            }
        });
    }

    /// Step the field holding the keyboard by its last digit, reading a changed text first.
    fn step(&mut self, steps: i64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(slot) = self
            .inputs
            .iter()
            .position(|input| input.focus_handle(cx).is_focused(window))
        else {
            return;
        };
        let field = FIELDS[slot];
        let step_text = (!field.is_time()).then(|| {
            self.scale.band_step_text(
                self.band,
                field,
                self.inputs[slot].read(cx).value().as_ref(),
            )
        });
        if !self.commit(field, window, cx) {
            return;
        }
        let text = self.shown[slot].clone();
        let stepped = match field.is_time() {
            true => self
                .scale
                .time_step(self.time, field, &text, steps)
                .map(|time| self.time = time),
            false => self
                .scale
                .band_step(
                    self.band,
                    field,
                    step_text.as_deref().unwrap_or(&text),
                    steps,
                )
                .map(|band| self.band = band),
        };
        if stepped.is_some() {
            self.refresh(Some(slot), window, cx);
            self.apply(cx);
        }
    }

    /// Read every changed field, answering whether all of them were usable.
    fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let mut usable = true;
        for field in FIELDS {
            usable &= self.commit(field, window, cx);
        }
        self.closed = usable;
        usable
    }

    /// Put the keyboard in the first field of the first selected axis, or of time with none.
    fn focus_first(&self, window: &mut Window, cx: &mut Context<Self>) {
        let axis = self
            .checked
            .iter()
            .position(|&checked| checked)
            .unwrap_or(0);
        self.focus_field(axis * 3, window, cx);
    }

    /// Move the keyboard `by` fields on from the one holding it, round the panel.
    fn traverse(&self, by: usize, window: &mut Window, cx: &mut Context<Self>) {
        let at = self
            .inputs
            .iter()
            .position(|input| input.focus_handle(cx).is_focused(window))
            .unwrap_or(FIELDS.len() - 1);
        self.focus_field((at + by) % FIELDS.len(), window, cx);
    }

    fn focus_field(&self, slot: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.inputs[slot].update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
    }

    /// The selection drawn with its fields around it and its dimension lines.
    fn drawing(&self, window: &Window, cx: &mut Context<Self>) -> gpui_kit::Div {
        let vertical = self
            .shell
            .upgrade()
            .is_some_and(|shell| shell.read(cx).session.orientation.vertical());
        let drawing = Drawing::new(vertical, self.endpoint_width(window, cx));
        let (left, top, width, height) = drawing.area;
        let ink = |checked: bool| match checked {
            true => cx.theme().foreground,
            false => cx.theme().muted_foreground.opacity(0.5),
        };
        let lines = [0, 1].map(|axis| {
            let (from, to) = drawing.lines[axis];
            (from, to, ink(self.checked[axis]))
        });
        let radius = (f32::from(cx.theme().radius) - RING).max(0.);
        let frames: Vec<_> = drawing
            .places
            .iter()
            .zip(drawing.tails)
            .enumerate()
            .map(|(slot, (&(x, y), tail))| {
                let rect = axes::Rect {
                    x: x + RING,
                    y: y - FIELD.1 / 2. + RING,
                    width: drawing.widths[slot] - 2. * RING,
                    height: FIELD.1 - 2. * RING,
                };
                let tail = tail.and_then(|tail| {
                    let base = tail.edge + tail.towards * TAIL_BASE;
                    axes::tail(tail.across, tail.edge, tail.side, tail.tip, base, radius)
                });
                (rect, tail, self.frame_colors(slot, window, cx))
            })
            .collect();
        div()
            .relative()
            .w(px(drawing.size.0))
            .h(px(drawing.size.1))
            .child(
                div()
                    .absolute()
                    .left(px(left))
                    .top(px(top))
                    .w(px(width))
                    .h(px(height))
                    .bg(cx.theme().blue_light.opacity(0.3)),
            )
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        for (from, to, color) in lines {
                            paint_dimension(bounds.origin, from, to, color, window);
                        }
                        // The frames cover the lines they stand on.
                        for (rect, tail, colors) in &frames {
                            axes::callout(
                                *rect,
                                radius,
                                tail.as_ref(),
                                bounds.origin,
                                *colors,
                                window,
                            );
                        }
                    },
                )
                .absolute()
                .size_full(),
            )
            .children(
                drawing
                    .places
                    .into_iter()
                    .enumerate()
                    .map(|(slot, place)| self.field(slot, place, drawing.widths[slot], cx)),
            )
            .child(self.unit(self.scale.mode.caption(), drawing.units[0], cx))
            .child(self.unit(self.scale.unit, drawing.units[1], cx))
    }

    /// Match the stock small Input's text and padding, including room for its caret.
    fn endpoint_width(&self, window: &Window, cx: &gpui_kit::App) -> f32 {
        let style = gpui_kit::TextStyle {
            font_family: cx.theme().font_family.clone(),
            ..Default::default()
        };
        self.shown[..2].iter().fold(FIELD.0, |width, text| {
            let line = window.text_system().shape_line(
                text.clone().into(),
                window.rem_size() * 0.875,
                &[style.to_run(text.len())],
                None,
            );
            width.max(f32::from(
                line.width.ceil() + gpui_kit::component::Size::Small.input_px() * 2. + px(2.),
            ))
        })
    }

    /// A unit caption in the rulers' muted type, centred on `(x, y)`.
    fn unit(
        &self,
        text: &'static str,
        (x, y): (f32, f32),
        cx: &mut Context<Self>,
    ) -> gpui_kit::Div {
        div()
            .absolute()
            .left(px(x - FIELD.0 / 2.))
            .top(px(y - FIELD.1 / 2.))
            .w(px(FIELD.0))
            .h(px(FIELD.1))
            .flex()
            .items_center()
            .justify_center()
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .child(text)
    }

    /// The fill and the frame of the field of `slot`, the input's own, in the danger colour while it is refused.
    fn frame_colors(
        &self,
        slot: usize,
        window: &Window,
        cx: &gpui_kit::App,
    ) -> [gpui_kit::Hsla; 2] {
        let frame = if self.marked(slot, cx) {
            cx.theme().danger
        } else if self.inputs[slot].focus_handle(cx).is_focused(window) {
            cx.theme().ring
        } else {
            cx.theme().input
        };
        // Laid over the panel's own surface, since the frame and its tail overlap and a translucent colour would show it twice.
        let sheet = crate::theme::sheet(cx);
        [
            sheet.blend(cx.theme().input_background()),
            sheet.blend(frame),
        ]
    }

    /// The field of `slot` with its left edge at `x`, centred on `y`.
    fn field(
        &self,
        slot: usize,
        (x, y): (f32, f32),
        width: f32,
        cx: &mut Context<Self>,
    ) -> gpui_kit::Div {
        // The drawing frames it, so that the frame and the tail are one shape.
        let input = Input::new(&self.inputs[slot])
            .small()
            .appearance(false)
            .w_full()
            .text_align(gpui_kit::TextAlign::Center)
            // An axis not selected shows the visible range muted, and a value typed there selects it.
            .when(!self.checked[slot / 3], |input| {
                input.text_color(cx.theme().muted_foreground)
            });
        div()
            .absolute()
            .left(px(x))
            .top(px(y - FIELD.1 / 2.))
            .w(px(width))
            .h(px(FIELD.1))
            .flex()
            .items_center()
            .child(input)
    }
}

/// The panel's surroundings, where Up and Down step the focused field.
const CONTEXT: &str = "SelectionPanel";

actions!(selection_panel, [NextField, PreviousField]);

pub(in crate::shell) fn init(cx: &mut gpui_kit::App) {
    crate::shell::badge_entry::step_keys(CONTEXT, cx);
    // Bound here rather than left to the window, whose Tab would walk out of the panel.
    cx.bind_keys([
        KeyBinding::new("tab", NextField, Some(CONTEXT)),
        KeyBinding::new("shift-tab", PreviousField, Some(CONTEXT)),
    ]);
}

/// A field's width and the height it is centred in.
const FIELD: (f32, f32) = (104., 24.);
/// The width of an edge field's tail where it leaves the field.
const TAIL_BASE: f32 = 8.;
/// The width of a field's frame.
const RING: f32 = axes::CALLOUT_RING;
/// The size of the selection drawn in the panel, as width and height.
const AREA: (f32, f32) = (220., 104.);
/// Room left of the area for the fields beside it.
const LEFT: f32 = FIELD.0 + FIELD_GAP + 12.;
/// How far a dimension line stands from the area.
const LINE_GAP: f32 = 24.;
/// Room between the area and the fields beside and under it.
const FIELD_GAP: f32 = 8.;

/// Where the panel draws the selection, its fields, their tails, the dimension lines and the units.
///
/// It sides the values as the plot's badges are sided: time's edges below
/// the selection and its length above, a band's edges left and its width
/// right, or with the plot turned, time's edges left and its length right, a
/// band's edges above and its width below.
#[derive(Debug, Clone, PartialEq)]
struct Drawing {
    /// The selection as left, top, width and height.
    area: (f32, f32, f32, f32),
    size: (f32, f32),
    /// Each field's left edge and the height it is centred on, in `FIELDS` order.
    places: [(f32, f32); 6],
    widths: [f32; 6],
    tails: [Option<TailPlace>; 6],
    /// The length's and the width's dimension lines.
    lines: [((f32, f32), (f32, f32)); 2],
    /// Where the time and the frequency units are centred.
    units: [(f32, f32); 2],
}

/// An edge field's tail as `axes::tail` takes it, with the way its base runs from the edge.
#[derive(Debug, Clone, Copy, PartialEq)]
struct TailPlace {
    across: bool,
    edge: f32,
    side: f32,
    tip: f32,
    towards: f32,
}

fn tail_place(across: bool, edge: f32, side: f32, tip: f32, towards: f32) -> Option<TailPlace> {
    Some(TailPlace {
        across,
        edge,
        side,
        tip,
        towards,
    })
}

impl Drawing {
    fn new(vertical: bool, endpoint: f32) -> Self {
        match vertical {
            false => Self::horizontal(endpoint),
            true => Self::vertical(endpoint),
        }
    }

    fn horizontal(endpoint: f32) -> Self {
        // Wide endpoints extend outwards below the area, leaving its edges and tails fixed.
        let left = LEFT.max(endpoint - FIELD.0);
        let (left, top) = (left, LINE_GAP + FIELD.1 - 4.);
        let (right, bottom) = (left + AREA.0, top + AREA.1);
        let above = top - LINE_GAP;
        // The width's line runs through its field, which stands clear right of the area.
        let beside = right + FIELD_GAP + FIELD.0 / 2.;
        let below = bottom + FIELD_GAP + FIELD.1 / 2.;
        let beside_area = left - FIELD_GAP - FIELD.0;
        let (under, past_left) = (bottom + FIELD_GAP + RING, left - FIELD_GAP - RING);
        Self {
            area: (left, top, AREA.0, AREA.1),
            size: (
                (right + FIELD_GAP + FIELD.0).max(right - FIELD.0 + endpoint),
                bottom + FIELD_GAP + FIELD.1,
            ),
            places: [
                // Start and end under the area's edges, the length on its line above.
                (left + FIELD.0 - endpoint, below),
                (right - FIELD.0, below),
                ((left + right - FIELD.0) / 2., above),
                // Low and high beside the area's bottom and top, the width on its line at the right.
                (beside_area, bottom - FIELD.1 / 2.),
                (beside_area, top + FIELD.1 / 2.),
                (beside - FIELD.0 / 2., (top + bottom) / 2.),
            ],
            widths: [endpoint, endpoint, FIELD.0, FIELD.0, FIELD.0, FIELD.0],
            tails: [
                tail_place(true, left + RING, under, bottom, 1.),
                tail_place(true, right - RING, under, bottom, -1.),
                None,
                tail_place(false, bottom - RING, past_left, left, -1.),
                tail_place(false, top + RING, past_left, left, 1.),
                None,
            ],
            lines: [
                ((left, above), (right, above)),
                ((beside, top), (beside, bottom)),
            ],
            // Each line names its unit where a ruler would, past its end.
            units: [
                (right + FIELD_GAP + 12., above),
                (beside, top - FIELD.1 / 2. - 4.),
            ],
        }
    }

    fn vertical(endpoint: f32) -> Self {
        let (left, top) = (LEFT + endpoint - FIELD.0, FIELD.1 + FIELD_GAP + 4.);
        let (right, bottom) = (left + AREA.0, top + AREA.1);
        // The length's line runs through its field, which stands clear right of the area.
        let beside = right + FIELD_GAP + FIELD.0 / 2.;
        let below = bottom + LINE_GAP;
        let beside_area = left - FIELD_GAP - endpoint;
        let above = top - FIELD_GAP - FIELD.1 / 2.;
        let (over, past_left) = (top - FIELD_GAP - RING, left - FIELD_GAP - RING);
        Self {
            area: (left, top, AREA.0, AREA.1),
            size: (right + FIELD_GAP + FIELD.0, below + FIELD.1 / 2. + 4.),
            places: [
                // Start and end beside the area's top and bottom, the length on its line at the right.
                (beside_area, top + FIELD.1 / 2.),
                (beside_area, bottom - FIELD.1 / 2.),
                (beside - FIELD.0 / 2., (top + bottom) / 2.),
                // Low and high over the area's left and right edges, the width on its line below.
                (left, above),
                (right - FIELD.0, above),
                ((left + right - FIELD.0) / 2., below),
            ],
            widths: [endpoint, endpoint, FIELD.0, FIELD.0, FIELD.0, FIELD.0],
            tails: [
                tail_place(false, top + RING, past_left, left, 1.),
                tail_place(false, bottom - RING, past_left, left, -1.),
                None,
                tail_place(true, left + RING, over, top, 1.),
                tail_place(true, right - RING, over, top, -1.),
                None,
            ],
            lines: [
                ((beside, top), (beside, bottom)),
                ((left, below), (right, below)),
            ],
            // Time's unit stands at the top, as on the turned plot's ruler, frequency's past the width's end.
            units: [
                (beside, top - FIELD.1 / 2. - 4.),
                (right + FIELD_GAP + 12., below),
            ],
        }
    }
}

impl Render for SelectionPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The popover takes the keyboard as it opens, so the field takes it after the first frame.
        if !self.placed {
            self.placed = true;
            let dialog = cx.entity();
            window.defer(cx, move |window, cx| {
                dialog.update(cx, |dialog, cx| dialog.focus_first(window, cx))
            });
        }
        let drawing = self.drawing(window, cx);
        // Enter keeps the values and closes the panel, but only once every changed field reads.
        let confirm = cx.listener(|panel: &mut Self, _: &Confirm, window, cx| {
            if panel.confirm(window, cx) {
                cx.propagate();
            }
        });
        on_steps(div().id("selection-panel"), Self::step, cx)
            .key_context(CONTEXT)
            .on_action(confirm)
            // Tab goes round the panel's own fields, which hold the keyboard while it is open.
            .on_action(
                cx.listener(|panel, _: &NextField, window, cx| panel.traverse(1, window, cx)),
            )
            .on_action(cx.listener(|panel, _: &PreviousField, window, cx| {
                panel.traverse(FIELDS.len() - 1, window, cx)
            }))
            // Ctrl+E again closes it as Enter does, once every changed field reads.
            .on_action(cx.listener(
                |panel, _: &crate::shell::editing_ui::EditSelection, window, cx| {
                    if !panel.confirm(window, cx) {
                        return;
                    }
                    let shell = panel.shell.clone();
                    window.defer(cx, move |window, cx| {
                        let _ =
                            shell.update(cx, |shell, cx| shell.toggle_selection_panel(window, cx));
                    });
                },
            ))
            .font_family(cx.theme().font_family.clone())
            .bg(crate::theme::sheet(cx))
            .text_color(cx.theme().popover_foreground)
            .border_1()
            .border_color(cx.theme().border)
            .shadow_md()
            .rounded(cx.theme().radius)
            .px_3()
            .py_2()
            .text_sm()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .h_6()
                    .flex()
                    .items_center()
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .child("Selection"),
            )
            .child(drawing)
    }
}

/// A dimension line from `from` to `to`, straight across or down, with an arrowhead at each end.
fn paint_dimension(
    origin: gpui_kit::Point<Pixels>,
    from: (f32, f32),
    to: (f32, f32),
    color: gpui_kit::Hsla,
    window: &mut Window,
) {
    const HEAD: f32 = 6.;
    const HALF: f32 = 3.;
    let at = |x: f32, y: f32| origin + gpui_kit::point(px(x), px(y));
    let across = from.1 == to.1;
    let line = match across {
        true => Bounds::new(at(from.0, from.1 - 0.5), size(px(to.0 - from.0), px(1.))),
        false => Bounds::new(at(from.0 - 0.5, from.1), size(px(1.), px(to.1 - from.1))),
    };
    window.paint_quad(gpui_kit::fill(line, color));
    for (tip, back) in [(from, HEAD), (to, -HEAD)] {
        let points = match across {
            true => [
                at(tip.0, tip.1),
                at(tip.0 + back, tip.1 - HALF),
                at(tip.0 + back, tip.1 + HALF),
            ],
            false => [
                at(tip.0, tip.1),
                at(tip.0 - HALF, tip.1 + back),
                at(tip.0 + HALF, tip.1 + back),
            ],
        };
        let mut path = gpui_kit::PathBuilder::fill();
        path.add_polygon(&points, true);
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }
}

/// The texts of every field, time's first.
fn texts(scale: &Scale, time: SampleSpan, band: FrequencyBand) -> [String; 6] {
    let [start, end, length] = scale.time_texts(time);
    let [low, high, width] = scale.band_texts(band);
    [start, end, length, low, high, width]
}

/// The panel for the shell's selection, or for the visible range where an axis is not selected.
pub(in crate::shell) fn selection_panel(
    owner: WeakEntity<Shell>,
    window: &mut Window,
    cx: &mut gpui_kit::App,
) -> gpui_kit::AnyView {
    let Some(shell) = owner.upgrade() else {
        return cx.new(|_| gpui_kit::Empty).into();
    };
    let read = shell.read(cx);
    let opened = Selection {
        time: read.selection,
        band: read.band,
    };
    let start = (
        read.file.as_ref().map(|file| file.id),
        read.entry_scale(),
        read.view,
        read.extents().map(|extents| extents.hertz),
    );
    let (Some(document), Some(scale), Some(view), Some((low, high))) = start else {
        return cx.new(|_| gpui_kit::Empty).into();
    };
    let (floor, ceiling) = scale.band;
    let visible_band = FrequencyBand::between(low.max(floor), high.min(ceiling));
    let visible_time = SampleSpan::between(view.start, view.start + view.len);
    let (Some(time), Some(band)) = (opened.time.or(visible_time), opened.band.or(visible_band))
    else {
        return cx.new(|_| gpui_kit::Empty).into();
    };
    cx.new(|cx| SelectionPanel::new(&shell, document, scale, opened, (time, band), window, cx))
        .into()
}

impl Shell {
    /// The axes the selection holds, time's and the band's.
    pub(in crate::shell) fn selection_kind(&self) -> [bool; 2] {
        [self.selection.is_some(), self.band.is_some()]
    }

    /// Close the selection panel, keeping the selection.
    pub(in crate::shell) fn close_selection_hint(&mut self, cx: &mut Context<Self>) {
        self.selection_hint
            .update(cx, |hint, cx| hint.close(false, cx));
    }

    /// Ctrl+E and Edit → Selection…, which open the panel or close it keeping the selection.
    pub(in crate::shell) fn toggle_selection_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.conversion_active() {
            return;
        }
        self.dismiss_application_menu(window, cx);
        if self.entry_scale().is_none() {
            return;
        }
        let hint = self.selection_hint.clone();
        if hint.read(cx).is_open() {
            hint.update(cx, |hint, cx| hint.close(false, cx));
            return;
        }
        // One pinned hint at a time, since each freezes the plot under a backdrop of its own.
        self.close_analysis_hint(cx);
        // With nothing selected the panel opens on time and band, both from the visible range.
        if self.selection_kind() == [false, false] {
            self.remember_opening();
            self.select_visible([true, true], cx);
        }
        // The panel reads the shell as it is built, so it waits until this update ends.
        window.defer(cx, move |window, cx| {
            hint.update(cx, |hint, cx| hint.open(window, cx));
        });
    }

    /// A segment chose what to select: the same kind toggles the panel, another one selects it and opens it.
    pub(in crate::shell) fn choose_selection_kind(
        &mut self,
        kind: [bool; 2],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if kind == self.selection_kind() {
            // The press on the title bar has just closed the panel, which is all it asked.
            if std::mem::take(&mut self.press_closed_selection) {
                return;
            }
            return self.toggle_selection_panel(window, cx);
        }
        if !self.selection_hint.read(cx).is_open() {
            self.remember_opening();
        }
        self.select_visible(kind, cx);
        if !self.selection_hint.read(cx).is_open() {
            self.toggle_selection_panel(window, cx);
        }
    }

    /// Keep the selection as it stands before the panel changes it, for Escape to restore.
    fn remember_opening(&mut self) {
        let current = Selection {
            time: self.selection,
            band: self.band,
        };
        self.selection_opening.get_or_insert(current);
    }

    /// Select `kind`, keeping an axis already selected and taking a missing one from the visible range.
    fn select_visible(&mut self, kind: [bool; 2], cx: &mut Context<Self>) {
        let Some(view) = self.view else { return };
        let visible_time = argand_core::SampleSpan::between(view.start, view.start + view.len);
        let visible_band = self.extents().and_then(|extents| {
            let (low, high) = extents.hertz;
            argand_core::FrequencyBand::between(low, high)
        });
        let selection = Selection {
            time: kind[0].then(|| self.selection.or(visible_time)).flatten(),
            band: kind[1].then(|| self.band.or(visible_band)).flatten(),
        };
        self.select(selection, cx);
    }

    /// What the panel opening and closing means for the selection.
    pub(in crate::shell) fn selection_hint_changed(
        &mut self,
        _: Entity<hints::PinnedHint>,
        event: &hints::Pinned,
        cx: &mut Context<Self>,
    ) {
        match *event {
            hints::Pinned::Opened => {
                self.hold_frequency_unit(FrequencyEdit::Selection, None);
                self.suppress_external_tooltips();
                // A single edit surface owns the common-unit transaction.
                self.close_about(cx);
                for panel in [
                    hints::Panel::File,
                    hints::Panel::Reference,
                    hints::Panel::Analysis,
                ] {
                    self.information_hint(panel)
                        .update(cx, |hint, cx| hint.close(false, cx));
                }
                // The panel freezes the plot as the analysis hint does.
                self.interrupt_plot(cx);
                self.remember_opening();
            }
            hints::Pinned::Closed { revert } => {
                let opening = self.selection_opening.take();
                if let (true, Some(opening)) = (revert, opening) {
                    self.select(opening, cx);
                }
                if let Some(hold) = self.frequency_hold_for(FrequencyEdit::Selection) {
                    self.release_frequency_unit(hold, cx);
                }
            }
        }
        cx.notify();
    }

    #[cfg(test)]
    pub(in crate::shell) fn is_selection_panel_input_focused(
        &self,
        window: &Window,
        cx: &gpui_kit::App,
    ) -> bool {
        let Some(panel) = self
            .selection_hint
            .read(cx)
            .view()
            .and_then(|view| view.downcast::<SelectionPanel>().ok())
        else {
            return false;
        };
        let panel = panel.read(cx);
        let axis = panel
            .checked
            .iter()
            .position(|&checked| checked)
            .unwrap_or(0);
        panel.inputs[axis * 3]
            .read(cx)
            .focus_handle(cx)
            .is_focused(window)
    }
}

#[cfg(test)]
#[path = "selection_panel_test.rs"]
mod tests;
