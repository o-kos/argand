//! Time navigation gestures, actions and physical cursor readout.

use super::pan_trace;
use crate::navigation::{self, View};
use crate::shell::*;

actions!(
    navigation,
    [
        ToggleGrid,
        ToggleScaleUi,
        ToggleOrientation,
        ClockRuler,
        SecondsRuler,
        SamplesRuler,
        RelativeTime,
        AbsoluteTime,
        BasebandFrequency,
        PhysicalFrequency,
        ToggleTimeOrigin,
        ToggleFrequencyMode,
        SystemTheme,
        LightTheme,
        DarkTheme,
        ZoomIn,
        ZoomOut,
        FitCapture,
        PanLeft,
        PanRight,
        PanFarLeft,
        PanFarRight,
        GoStart,
        GoEnd,
        FrequencyZoomIn,
        FrequencyZoomOut,
        FitFrequency,
        PanUp,
        PanDown,
        PanFarUp,
        PanFarDown,
        ClearSelection
    ]
);

pub(in crate::shell) fn init(cx: &mut gpui_kit::App) {
    cx.bind_keys([
        command::binding("ctrl-g", ToggleGrid, Some("Plot")),
        command::binding("ctrl-u", ToggleScaleUi, Some("Plot")),
        command::binding("ctrl-t", ToggleOrientation, Some("Plot")),
        command::binding("ctrl-shift-t", ToggleTimeOrigin, Some("Plot")),
        command::binding("ctrl-shift-f", ToggleFrequencyMode, Some("Plot")),
        KeyBinding::new("ctrl-+", ZoomIn, Some("Plot")),
        KeyBinding::new("ctrl--", ZoomOut, Some("Plot")),
        command::binding("ctrl-0", FitCapture, Some("Plot")),
        KeyBinding::new("left", PanLeft, Some("Plot && Horizontal")),
        KeyBinding::new("right", PanRight, Some("Plot && Horizontal")),
        KeyBinding::new("ctrl-left", PanFarLeft, Some("Plot && Horizontal")),
        KeyBinding::new("ctrl-right", PanFarRight, Some("Plot && Horizontal")),
        KeyBinding::new("up", PanLeft, Some("Plot && Vertical")),
        KeyBinding::new("down", PanRight, Some("Plot && Vertical")),
        KeyBinding::new("ctrl-up", PanFarLeft, Some("Plot && Vertical")),
        KeyBinding::new("ctrl-down", PanFarRight, Some("Plot && Vertical")),
        KeyBinding::new("left", PanDown, Some("Plot && Vertical")),
        KeyBinding::new("right", PanUp, Some("Plot && Vertical")),
        KeyBinding::new("ctrl-left", PanFarDown, Some("Plot && Vertical")),
        KeyBinding::new("ctrl-right", PanFarUp, Some("Plot && Vertical")),
        KeyBinding::new("home", GoStart, Some("Plot")),
        KeyBinding::new("end", GoEnd, Some("Plot")),
        KeyBinding::new("ctrl-shift-+", FrequencyZoomIn, Some("Plot")),
        KeyBinding::new("ctrl-shift--", FrequencyZoomOut, Some("Plot")),
        command::binding("ctrl-shift-0", FitFrequency, Some("Plot")),
        KeyBinding::new("up", PanUp, Some("Plot && Horizontal")),
        KeyBinding::new("down", PanDown, Some("Plot && Horizontal")),
        KeyBinding::new("ctrl-up", PanFarUp, Some("Plot && Horizontal")),
        KeyBinding::new("ctrl-down", PanFarDown, Some("Plot && Horizontal")),
        KeyBinding::new("escape", ClearSelection, Some("Plot")),
    ]);
}

pub(in crate::shell) fn plot_shortcut(
    key: &str,
    modifiers: gpui_kit::Modifiers,
    physical_shift: bool,
) -> Option<Box<dyn gpui_kit::Action>> {
    if !modifiers.control || modifiers.alt || modifiers.platform {
        return None;
    }
    match (key, modifiers.shift || physical_shift) {
        ("+" | "=" | "add", false) => Some(Box::new(ZoomIn)),
        ("-" | "_" | "subtract", false) => Some(Box::new(ZoomOut)),
        ("+" | "=" | "add", true) => Some(Box::new(FrequencyZoomIn)),
        ("-" | "_" | "subtract", true) => Some(Box::new(FrequencyZoomOut)),
        ("0" | ")", true) => Some(Box::new(FitFrequency)),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(in crate::shell) struct PlotGeometry {
    pub orientation: crate::navigation::orientation::Mode,
    pub scale: f32,
    pub time_ruler: Bounds<Pixels>,
    pub unit_hints: [Option<axes::UnitHint>; 2],
    pub zoom_zones: [Option<axes::Rect>; 2],
    pub time_scheme: Option<argand_core::axis::TickScheme>,
    pub frequency_scheme: Option<argand_core::axis::TickScheme>,
    pub spectrum: Bounds<Pixels>,
    pub minimap: Bounds<Pixels>,
    pub minimap_columns: usize,
    pub navigation: Bounds<Pixels>,
    pub frequency_ruler: Bounds<Pixels>,
}

#[derive(Debug, PartialEq)]
enum Scroll {
    FrequencyPan(f64),
    FrequencyZoom { factor: f64, anchor: f64 },
    Pan(f64),
    Zoom { factor: f64, anchor: f64 },
}

impl PlotGeometry {
    pub(in crate::shell) fn reference_corner(self) -> Bounds<Pixels> {
        let bottom = if self.orientation.vertical() {
            self.frequency_ruler
        } else {
            self.time_ruler
        };
        let right = if self.orientation.vertical() {
            self.time_ruler
        } else {
            self.frequency_ruler
        };
        Bounds::new(
            point(right.left(), bottom.top()),
            size(right.size.width, bottom.size.height),
        )
    }

    pub fn cursor(
        self,
        pointer: Option<gpui_kit::Point<Pixels>>,
        dragging: bool,
        viewport: Option<(View, u64)>,
        _frequency_zoomed: bool,
    ) -> gpui_kit::CursorStyle {
        if dragging {
            return gpui_kit::CursorStyle::ClosedHand;
        }
        let Some(position) = pointer else {
            return gpui_kit::CursorStyle::Arrow;
        };
        if self.controls_at(position) {
            return gpui_kit::CursorStyle::Arrow;
        }
        if self.spectrum.contains(&position) {
            return gpui_kit::CursorStyle::Crosshair;
        }
        if self.ruler_cursor(position).is_some() {
            return gpui_kit::CursorStyle::Arrow;
        }
        let selected = self.minimap.contains(&position)
            && viewport.is_some_and(|(view, total)| {
                let fraction = self.minimap_fraction(position);
                let (left, right) = crate::minimap::viewport(view, total, self.minimap_columns);
                (left..=right).contains(&fraction)
            });
        let can_pan = viewport.is_some_and(|(view, total)| view.len < total);
        if can_pan && selected {
            gpui_kit::CursorStyle::OpenHand
        } else {
            gpui_kit::CursorStyle::Arrow
        }
    }

    /// The screen-axis cursor retained by a new ruler selection.
    fn ruler_cursor(self, position: gpui_kit::Point<Pixels>) -> Option<gpui_kit::CursorStyle> {
        let (horizontal_ruler, vertical_ruler) = if self.orientation.vertical() {
            (self.frequency_ruler, self.time_ruler)
        } else {
            (self.time_ruler, self.frequency_ruler)
        };
        if horizontal_ruler.contains(&position) {
            Some(gpui_kit::CursorStyle::ResizeLeftRight)
        } else if vertical_ruler.contains(&position) {
            Some(gpui_kit::CursorStyle::ResizeUpDown)
        } else {
            None
        }
    }

    /// The cursor a time selection or a held Space calls for, ahead of the ordinary one.
    pub fn selection_cursor(
        self,
        pointer: Option<gpui_kit::Point<Pixels>>,
        panning: bool,
        selecting: Option<gpui_kit::CursorStyle>,
        space: bool,
    ) -> Option<gpui_kit::CursorStyle> {
        if panning {
            return None;
        }
        if let Some(cursor) = selecting {
            return Some(cursor);
        }
        let position = pointer?;
        if !self.spectrum.contains(&position) && self.ruler_cursor(position).is_some() {
            return Some(gpui_kit::CursorStyle::Arrow);
        }
        (space
            && self.spectrum.contains(&position)
            && !self.controls_at(position))
        .then_some(gpui_kit::CursorStyle::OpenHand)
    }

    /// Whether a left press here starts a time selection rather than a pan.
    pub(in crate::shell) fn selects_at(self, position: gpui_kit::Point<Pixels>) -> bool {
        self.spectrum.contains(&position) && !self.controls_at(position)
    }

    fn unit_at(self, position: gpui_kit::Point<Pixels>) -> bool {
        self.unit_hints
            .iter()
            .flatten()
            .any(|hint| rect_contains(hint.bounds, position))
    }

    pub(in crate::shell) fn controls_at(self, position: gpui_kit::Point<Pixels>) -> bool {
        self.unit_at(position)
            || self
                .zoom_zones
                .iter()
                .flatten()
                .any(|zone| rect_contains(*zone, position))
    }

    /// Whether the pointer sits on a corner scale button, wherever it is.
    /// Guides and gestures keep off these squares.
    pub fn over_scale_buttons(self, pointer: Option<gpui_kit::Point<Pixels>>) -> bool {
        pointer.is_some_and(|position| {
            self.zoom_zones
                .iter()
                .flatten()
                .any(|zone| rect_contains(*zone, position))
        })
    }

    pub fn time_length(self) -> f32 {
        f32::from(
            self.orientation
                .axes(self.spectrum.size.width, self.spectrum.size.height)
                .0,
        )
    }

    pub fn frequency_length(self) -> f32 {
        f32::from(
            self.orientation
                .axes(self.spectrum.size.width, self.spectrum.size.height)
                .1,
        )
    }

    pub(in crate::shell) fn fractions(self, position: gpui_kit::Point<Pixels>) -> (f64, f64) {
        self.orientation.fractions(
            f32::from(position.x - self.spectrum.left()) as f64
                / f32::from(self.spectrum.size.width) as f64,
            f32::from(position.y - self.spectrum.top()) as f64
                / f32::from(self.spectrum.size.height) as f64,
        )
    }

    pub(in crate::shell) fn minimap_fraction(self, position: gpui_kit::Point<Pixels>) -> f64 {
        let delta = position - self.minimap.origin;
        f32::from(self.orientation.axes(delta.x, delta.y).0) as f64
            / f32::from(
                self.orientation
                    .axes(self.minimap.size.width, self.minimap.size.height)
                    .0,
            ) as f64
    }

    fn scroll(
        self,
        position: gpui_kit::Point<Pixels>,
        delta: gpui_kit::Point<Pixels>,
        modifiers: gpui_kit::Modifiers,
    ) -> Scroll {
        // Linux backends turn Shift+wheel into a horizontal scroll delta.
        let distance = if f32::from(delta.x).abs() > f32::from(delta.y).abs() {
            delta.x
        } else {
            delta.y
        };
        let distance = f64::from(f32::from(distance));
        let width = self.time_length() as f64;
        let frequency_ruler = self.frequency_ruler.contains(&position);
        if frequency_ruler || (modifiers.shift && !self.time_ruler.contains(&position)) {
            let height = self.frequency_length() as f64;
            return if modifiers.control {
                Scroll::FrequencyZoom {
                    factor: 2.0_f64.powf(-distance / 160.0),
                    anchor: (1. - self.fractions(position).1).clamp(0., 1.),
                }
            } else {
                Scroll::FrequencyPan(distance / height)
            };
        }
        if !modifiers.control {
            return Scroll::Pan(-distance / width);
        }
        Scroll::Zoom {
            factor: 2.0_f64.powf(-distance / 160.0),
            anchor: self.fractions(position).0.clamp(0., 1.),
        }
    }

    fn drag_axes(self, position: gpui_kit::Point<Pixels>) -> (bool, bool) {
        if self.controls_at(position) {
            return (false, false);
        }
        let frequency_ruler = self.frequency_ruler.contains(&position);
        (
            self.navigation.contains(&position) && !frequency_ruler,
            self.spectrum.contains(&position) || frequency_ruler,
        )
    }
}

/// A selection being dragged out from the boundary it was pressed at, or reshaped or moved.
#[derive(Clone, Copy)]
pub(in crate::shell) struct Selecting {
    /// The sample the drag started at, unless it selects a band alone.
    pub(in crate::shell) anchor: Option<u64>,
    /// The frequency in hertz the drag started at, when it selects a band or a rectangle.
    pub(in crate::shell) anchor_hz: Option<f64>,
    pub(in crate::shell) origin: gpui_kit::Point<Pixels>,
    /// Set once the pointer has gone far enough for this to be a drag and not a click.
    pub(in crate::shell) moved: bool,
    /// The time span kept while only a band edge moves.
    pub(in crate::shell) keep_time: Option<argand_core::SampleSpan>,
    /// The band kept while only a time edge moves.
    pub(in crate::shell) keep_band: Option<argand_core::FrequencyBand>,
    /// Whether the time follows the minimap, which spans the whole capture.
    pub(in crate::shell) minimap: bool,
    /// Whether a click that never became a drag clears the selection.
    pub(in crate::shell) clears: bool,
    /// The selection as it was when a drag inside it began to move it whole.
    pub(in crate::shell) moving: Option<argand_core::Selection>,
    /// The cursor the gesture keeps while it lasts.
    pub(in crate::shell) cursor: gpui_kit::CursorStyle,
}

impl Selecting {
    /// A new selection from the press at `origin`.
    fn fresh(
        origin: gpui_kit::Point<Pixels>,
        anchor: Option<u64>,
        anchor_hz: Option<f64>,
        cursor: gpui_kit::CursorStyle,
    ) -> Self {
        Self {
            anchor,
            anchor_hz,
            origin,
            moved: false,
            keep_time: None,
            keep_band: None,
            minimap: false,
            clears: true,
            moving: None,
            cursor,
        }
    }
}

/// The physical frequency at `fraction` down from the top of the visible band `hertz`.
pub(in crate::shell) fn hertz(hertz: (f64, f64), fraction: f64) -> f64 {
    hertz.1 - fraction * (hertz.1 - hertz.0)
}

/// How far a press may wander, in logical pixels, and still be a click.
const CLICK_SLOP: f32 = 3.;

#[derive(Debug, Clone, Copy)]
pub(in crate::shell) struct Pan {
    anchor: PanAnchor<View>,
    width: f32,
    minimap: bool,
}

#[derive(Debug, Clone, Copy)]
pub(in crate::shell) struct PanAnchor<V> {
    position: gpui_kit::Point<Pixels>,
    view: V,
    latest: (gpui_kit::Point<Pixels>, V),
}

impl<V: Copy> PanAnchor<V> {
    fn new(position: gpui_kit::Point<Pixels>, view: V) -> Self {
        Self {
            position,
            view,
            latest: (position, view),
        }
    }

    fn rebase(&mut self) {
        (self.position, self.view) = self.latest;
    }
}

impl Shell {
    pub(in crate::shell) fn reset_view(&mut self) {
        let Some(total) = self.sample_count() else {
            return;
        };
        self.view = Some(View::full(total));
        self.frequency = crate::navigation::frequency::View::default();
        self.frequency_scheme = None;
        self.time_scheme = None;
        self.tick_pan = None;
        if let Some(opening) = &mut self.hint_opening {
            opening.view = self.view;
            opening.frequency = self.frequency;
        }
    }

    pub(in crate::shell) fn bound_view(&mut self, cx: &mut gpui_kit::App) {
        if let Some(plot) = self.plot_entity() {
            plot.update(cx, |plot, cx| plot.cancel_drags("explicit_bounds", cx));
        }
        self.rebound_view();
    }

    /// Remeasuring labels may change geometry without changing either view.
    pub(in crate::shell) fn bound_view_for_layout(&mut self, cx: &mut gpui_kit::App) {
        if self.rebound_view()
            && let Some(plot) = self.plot_entity()
        {
            plot.update(cx, |plot, cx| {
                plot.cancel_drags("layout_bounds_changed", cx)
            });
        }
    }

    fn rebound_view(&mut self) -> bool {
        let old = (self.view, self.frequency);
        let bounded = self.frequency.zoom(1., 0.5, self.frequency_cells());
        if bounded != self.frequency {
            self.frequency = bounded;
            self.frequency_scheme = None;
        }
        if let Some(total) = self.sample_count()
            && let Some(view) = self.view
        {
            let bounded = view.bounded(total, self.settings.fft_size, self.view_columns());
            if bounded.len != view.len {
                self.time_scheme = None;
                self.tick_pan = None;
            }
            self.view = Some(bounded);
        }
        old != (self.view, self.frequency)
    }

    fn view_columns(&self) -> usize {
        self.plot.map_or(1, |plot| plot.width)
    }

    pub(in crate::shell) fn sample_count(&self) -> Option<u64> {
        Some(self.file.as_ref()?.state.document.meta()?.len_samples)
    }

    /// Whether a view the plot asked for lies within the open capture.
    fn within_capture(&self, view: View) -> bool {
        self.sample_count()
            .is_some_and(|total| view.len > 0 && view.start.saturating_add(view.len) <= total)
    }

    fn navigate(&mut self, view: View, cx: &mut Context<Self>) {
        if self.set_time_view(view) {
            self.ask_for_a_picture();
            cx.notify();
        }
    }

    fn set_time_view(&mut self, view: View) -> bool {
        if self.view == Some(view) {
            return false;
        }
        if self.view.is_none_or(|old| old.len != view.len) {
            self.time_scheme = None;
        }
        self.tick_pan = None;
        self.view = Some(view);
        if let Some(opening) = &mut self.hint_opening {
            opening.view = Some(view);
        }
        tracing::debug!(start = view.start, len = view.len, "time view requested");
        true
    }

    fn zoom(&mut self, factor: f64, anchor: f64, cx: &mut Context<Self>) {
        if let Some(view) = self.view
            && let Some(total) = self.sample_count()
        {
            self.navigate(
                view.zoom(
                    factor,
                    anchor,
                    total,
                    self.settings.fft_size,
                    self.view_columns(),
                ),
                cx,
            );
        }
    }

    fn hold_time_scheme(&mut self, window: &Window, cx: &gpui_kit::App) {
        if self.time_scheme.is_none() {
            self.time_scheme = self.measure_time_scheme(window, cx);
        }
    }

    fn pan_ticks(&mut self, divisions: i64, window: &Window, cx: &mut Context<Self>) {
        let Some(view) = self.view else { return };
        let Some(meta) = self
            .file
            .as_ref()
            .and_then(|file| file.state.document.meta())
        else {
            return;
        };
        let total = meta.len_samples;
        let rate = meta.sample_rate;
        self.hold_time_scheme(window, cx);
        let Some(scheme) = self.time_scheme else {
            return;
        };
        let mode = if self.absolute_start().is_some() {
            crate::navigation::time_ruler::Mode::Clock
        } else {
            self.session.time_ruler
        };
        let step = mode.sample_step(scheme.step, rate);
        let mut pan = self
            .tick_pan
            .take()
            .filter(|pan| pan.view == view && pan.step == step)
            .unwrap_or_else(|| navigation::TickPan::new(view, step));
        pan.advance(divisions, total);
        self.navigate(pan.view, cx);
        self.tick_pan = Some(pan);
    }

    fn pan_by(&mut self, fraction: f64, window: &Window, cx: &mut Context<Self>) {
        self.hold_time_scheme(window, cx);
        if let Some(view) = self.view
            && let Some(total) = self.sample_count()
        {
            self.navigate(view.pan(fraction, total), cx);
        }
    }

    /// Act on what the plot asked for, accepting only views within this capture.
    pub(in crate::shell) fn apply_plot_intent(
        &mut self,
        _: &gpui_kit::Entity<crate::shell::plot::plot_view::PlotView>,
        intent: &crate::shell::plot::plot_view::PlotIntent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::shell::plot::plot_view::{FrequencyIntent, PlotIntent, TimeIntent};
        match *intent {
            PlotIntent::Layout {
                plot,
                time_length_changed,
                frequency_length_changed,
            } => {
                if time_length_changed {
                    self.time_scheme = None;
                    self.tick_pan = None;
                }
                if frequency_length_changed {
                    self.frequency_scheme = None;
                }
                if self.plot != Some(plot) {
                    self.resize(plot, cx);
                }
                cx.notify();
            }
            PlotIntent::FrequencyEditing { input, unit } => {
                let owner = FrequencyEdit::Badge(input);
                if let Some(unit) = unit {
                    self.hold_frequency_unit(owner, Some(unit));
                } else if let Some(hold) = self.frequency_hold_for(owner) {
                    self.release_frequency_unit(hold, cx);
                }
                cx.notify();
            }
            PlotIntent::Select(selection) => self.select(selection.unwrap_or_default(), cx),
            PlotIntent::Pointer => {
                if self.conversion_active() {
                    return;
                }
                if !self.ready_status_dismissed && self.cursor_readout(cx).is_some() {
                    self.dismiss_ready_status(cx);
                }
                cx.notify();
            }
            PlotIntent::GestureStarted { time, frequency } => {
                if frequency {
                    self.hold_frequency_scheme(cx);
                }
                if time {
                    self.hold_time_scheme(window, cx);
                }
            }
            PlotIntent::Time(TimeIntent::Zoom { factor, anchor }) => self.zoom(factor, anchor, cx),
            PlotIntent::Time(TimeIntent::Pan(fraction)) => self.pan_by(fraction, window, cx),
            PlotIntent::Time(TimeIntent::Ticks(divisions)) => self.pan_ticks(divisions, window, cx),
            PlotIntent::Time(TimeIntent::Fit) => {
                if let Some(total) = self.sample_count() {
                    self.navigate(View::full(total), cx);
                }
            }
            PlotIntent::Time(TimeIntent::Show(view)) => {
                if self.within_capture(view) {
                    self.navigate(view, cx);
                }
            }
            PlotIntent::Frequency(FrequencyIntent::Zoom { factor, anchor }) => {
                self.zoom_frequency(factor, anchor, cx)
            }
            PlotIntent::Frequency(FrequencyIntent::Pan(fraction)) => {
                self.pan_frequency(fraction, cx)
            }
            PlotIntent::Frequency(FrequencyIntent::Ticks(divisions)) => {
                self.frequency_ticks(divisions, cx)
            }
            PlotIntent::Frequency(FrequencyIntent::Fit) => {
                self.navigate_frequency(crate::navigation::frequency::View::default(), cx)
            }
            PlotIntent::Drag {
                time,
                frequency,
                input_id,
            } => {
                let before = (self.view, self.frequency);
                let mut changed = false;
                if let Some(view) = frequency {
                    changed |= self.set_frequency_view(view);
                }
                if let Some(view) = time.filter(|view| self.within_capture(*view)) {
                    changed |= self.set_time_view(view);
                }
                if changed {
                    self.ask_for_a_picture();
                }
                pan_trace::accepted(
                    input_id,
                    (time, frequency),
                    before,
                    (self.view, self.frequency),
                );
                cx.notify();
            }
        }
    }

    /// What a selection's values are written and read against, as its badges show them.
    pub(in crate::shell) fn entry_scale(
        &self,
    ) -> Option<crate::navigation::selection_entry::Scale> {
        let meta = self.file.as_ref()?.state.document.meta()?;
        let view = self.view?;
        let extents = self.extents()?;
        let (low, high) = extents.displayed_hertz();
        let frequency_unit = self.frequency_unit();
        let (unit, divisor) = (frequency_unit.symbol(), frequency_unit.divisor());
        let plot = self.plot;
        let columns = plot.map_or(1, |plot| plot.width.max(1));
        let rows = plot.map_or(1, |plot| plot.height.max(1));
        Some(crate::navigation::selection_entry::Scale {
            mode: self.session.time_ruler,
            start: self.absolute_start(),
            rate: meta.sample_rate,
            total: meta.len_samples,
            seconds_per_pixel: view.len as f64 / meta.sample_rate / columns as f64,
            unit,
            divisor,
            decimals: argand_core::frequency::FrequencyFormat::resolution(
                frequency_unit,
                (high - low) / rows as f64,
            )
            .decimals(),
            band: self.capture_band()?,
            frequency_offset: self.frequency_offset(),
        })
    }

    pub(in crate::shell) fn cursor_readout(
        &self,
        cx: &gpui_kit::App,
    ) -> Option<(String, Option<String>)> {
        if self.conversion_active() {
            return None;
        }
        let (pointer, geometry) = self.plot_view()?.read(cx).hover()?;
        // The corner scale buttons are controls, not a place on the plot.
        if !geometry.navigation.contains(&pointer) || geometry.over_scale_buttons(Some(pointer)) {
            return None;
        }
        let mut extents = self.extents()?;
        if geometry.minimap.contains(&pointer) {
            let meta = self.file.as_ref()?.state.document.meta()?;
            extents.seconds = (0., meta.duration_seconds());
            extents.time.view = View {
                start: 0,
                len: meta.len_samples,
            };
        }
        let (x, y) = geometry.fractions(pointer);
        let readout = axes::Readout::from_fractions(
            (x, y),
            extents,
            (
                (geometry.time_length() * geometry.scale) as f64,
                (geometry.frequency_length() * geometry.scale) as f64,
            ),
        );
        if !geometry.spectrum.contains(&pointer) {
            return Some((readout.time, None));
        }
        let level = self
            .file
            .as_ref()?
            .state
            .document
            .analysis()
            .and_then(|analysis| navigation::level_in_view(&analysis.db, extents.picture(), x, y))
            .or_else(|| {
                self.backdrop
                    .as_ref()
                    .and_then(|backdrop| backdrop.level_at(extents.picture(), x, y))
            })
            .map_or_else(
                || "—".into(),
                |db| crate::numbers::text(&format!("{db:.1} dBFS")),
            );
        Some((
            format!("{} · {}", readout.frequency, readout.time),
            Some(level),
        ))
    }

    fn frequency_cells(&self) -> usize {
        let Some(meta) = self
            .file
            .as_ref()
            .and_then(|file| file.state.document.meta())
        else {
            return 1;
        };
        let bins = if meta.is_iq() {
            self.settings.fft_size
        } else {
            self.settings.fft_size / 2 + 1
        };
        crate::navigation::frequency::cells(meta.frequency_span(), bins)
    }

    fn navigate_frequency(
        &mut self,
        view: crate::navigation::frequency::View,
        cx: &mut Context<Self>,
    ) {
        if self.set_frequency_view(view) {
            self.ask_for_a_picture();
            cx.notify();
        }
    }

    fn set_frequency_view(&mut self, view: crate::navigation::frequency::View) -> bool {
        if self.frequency == view {
            return false;
        }
        if self.frequency.span != view.span {
            self.frequency_scheme = None;
        }
        self.frequency = view;
        if let Some(opening) = &mut self.hint_opening {
            opening.frequency = view;
        }
        tracing::debug!(
            start = view.start,
            span = view.span,
            "frequency view requested"
        );
        true
    }

    fn zoom_frequency(&mut self, factor: f64, anchor: f64, cx: &mut Context<Self>) {
        if self.extents().is_some() {
            self.navigate_frequency(
                self.frequency.zoom(factor, anchor, self.frequency_cells()),
                cx,
            );
        }
    }

    fn hold_frequency_scheme(&mut self, cx: &gpui_kit::App) {
        if self.frequency_scheme.is_none() {
            self.frequency_scheme = self
                .plot_view()
                .and_then(|plot| plot.read(cx).geometry)
                .and_then(|geometry| geometry.frequency_scheme);
        }
    }

    fn pan_frequency(&mut self, fraction: f64, cx: &mut Context<Self>) {
        self.hold_frequency_scheme(cx);
        self.navigate_frequency(self.frequency.pan(fraction), cx);
    }

    fn frequency_ticks(&mut self, divisions: f64, cx: &mut Context<Self>) {
        self.hold_frequency_scheme(cx);
        if let Some(scheme) = self.frequency_scheme
            && let Some(extents) = self.extents()
        {
            self.pan_frequency(
                divisions * scheme.step / (extents.hertz.1 - extents.hertz.0),
                cx,
            );
        }
    }

    /// The view commands that change the session; navigation belongs to the plot.
    pub(in crate::shell) fn view_commands(
        &self,
        content: gpui_kit::Stateful<gpui_kit::Div>,
        cx: &mut Context<Self>,
    ) -> gpui_kit::Stateful<gpui_kit::Div> {
        content
            .on_action(command::listener(
                cx,
                |shell, _: &ToggleOrientation, window, cx| {
                    shell.toggle_orientation(window, cx);
                },
            ))
            .on_action(command::listener(cx, |shell, _: &ToggleGrid, _, cx| {
                shell.session.show_grid = !shell.session.show_grid;
                shell.save();
                cx.notify();
            }))
            .on_action(command::listener(cx, |shell, _: &ToggleScaleUi, _, cx| {
                shell.session.show_scale_ui = !shell.session.show_scale_ui;
                shell.save();
                cx.notify();
            }))
            .on_action(command::listener(cx, |shell, _: &RelativeTime, _, cx| {
                shell.set_time_origin(crate::navigation::time_ruler::Origin::Relative, cx)
            }))
            .on_action(command::listener(cx, |shell, _: &AbsoluteTime, _, cx| {
                shell.set_time_origin(crate::navigation::time_ruler::Origin::Absolute, cx)
            }))
            .on_action(command::listener(
                cx,
                |shell, _: &BasebandFrequency, _, cx| {
                    shell.set_frequency_mode(
                        crate::navigation::time_ruler::FrequencyMode::Baseband,
                        cx,
                    )
                },
            ))
            .on_action(command::listener(
                cx,
                |shell, _: &PhysicalFrequency, _, cx| {
                    shell.set_frequency_mode(
                        crate::navigation::time_ruler::FrequencyMode::Physical,
                        cx,
                    )
                },
            ))
            .on_action(command::listener(
                cx,
                |shell, _: &ToggleTimeOrigin, _, cx| {
                    let next = if shell.absolute_start().is_some() {
                        crate::navigation::time_ruler::Origin::Relative
                    } else {
                        crate::navigation::time_ruler::Origin::Absolute
                    };
                    shell.set_time_origin(next, cx);
                },
            ))
            .on_action(command::listener(
                cx,
                |shell, _: &ToggleFrequencyMode, _, cx| {
                    let next = if shell.effective_frequency_mode()
                        == crate::navigation::time_ruler::FrequencyMode::Physical
                    {
                        crate::navigation::time_ruler::FrequencyMode::Baseband
                    } else {
                        crate::navigation::time_ruler::FrequencyMode::Physical
                    };
                    shell.set_frequency_mode(next, cx);
                },
            ))
            .on_action(command::listener(cx, |shell, _: &ClockRuler, _, cx| {
                shell.set_time_ruler(crate::navigation::time_ruler::Mode::Clock, cx)
            }))
            .on_action(command::listener(cx, |shell, _: &SecondsRuler, _, cx| {
                shell.set_time_ruler(crate::navigation::time_ruler::Mode::Seconds, cx)
            }))
            .on_action(command::listener(cx, |shell, _: &SamplesRuler, _, cx| {
                shell.set_time_ruler(crate::navigation::time_ruler::Mode::Samples, cx)
            }))
            .on_action(command::listener(
                cx,
                |shell, _: &SystemTheme, window, cx| shell.set_theme(Theme::System, window, cx),
            ))
            .on_action(command::listener(
                cx,
                |shell, _: &LightTheme, window, cx| shell.set_theme(Theme::Light, window, cx),
            ))
            .on_action(command::listener(cx, |shell, _: &DarkTheme, window, cx| {
                shell.set_theme(Theme::Dark, window, cx)
            }))
    }

    /// The interface theme the session chose, or the configuration's while it chose none.
    pub(in crate::shell) fn theme(&self) -> Theme {
        self.session.theme.unwrap_or(self.config.theme)
    }

    /// Remembers a theme chosen in the menu and repaints every window with it.
    fn set_theme(&mut self, theme: Theme, window: &mut Window, cx: &mut Context<Self>) {
        if self.session.theme == Some(theme) {
            return;
        }
        self.session.theme = Some(theme);
        self.save();
        sync_theme(theme, window, cx);
        cx.notify();
    }

    pub(in crate::shell) fn set_time_origin(
        &mut self,
        origin: crate::navigation::time_ruler::Origin,
        cx: &mut Context<Self>,
    ) {
        if origin == crate::navigation::time_ruler::Origin::Absolute
            && self
                .editing()
                .and_then(|editing| editing.recording_start())
                .is_none()
        {
            return;
        }
        if self.session.time_origin == origin {
            return;
        }
        self.session.time_origin = origin;
        self.presentation_changed(cx);
    }

    pub(in crate::shell) fn set_frequency_mode(
        &mut self,
        mode: crate::navigation::time_ruler::FrequencyMode,
        cx: &mut Context<Self>,
    ) {
        if mode == crate::navigation::time_ruler::FrequencyMode::Physical
            && !self.has_frequency_reference()
        {
            return;
        }
        if self.session.frequency_mode == mode {
            return;
        }
        self.session.frequency_mode = mode;
        self.presentation_changed(cx);
    }

    fn presentation_changed(&mut self, cx: &mut Context<Self>) {
        self.time_scheme = None;
        self.frequency_scheme = None;
        self.tick_pan = None;
        if let Some(plot) = self.plot_entity() {
            plot.update(cx, |plot, cx| plot.reset_gutter(cx));
        }
        self.save();
        cx.notify();
    }

    pub(in crate::shell) fn set_time_ruler(
        &mut self,
        mode: crate::navigation::time_ruler::Mode,
        cx: &mut Context<Self>,
    ) {
        if self.session.time_ruler == mode {
            return;
        }
        self.session.time_ruler = mode;
        self.time_scheme = None;
        self.tick_pan = None;
        if self.session.orientation.vertical()
            && let Some(plot) = self.plot_entity()
        {
            plot.update(cx, |plot, cx| plot.reset_gutter(cx));
        }
        self.save();
        cx.notify();
    }

    pub(in crate::shell) fn toggle_orientation(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.session.orientation = self.session.orientation.toggled();
        self.time_scheme = None;
        self.frequency_scheme = None;
        self.tick_pan = None;
        if let Some(plot) = self.plot_entity() {
            plot.update(cx, |plot, cx| plot.reorient(cx));
        }
        self.upload(window, cx);
        self.upload_pending = false;
        self.orient_backdrop(window, cx);
        self.save();
        cx.notify();
    }
}

impl Shell {
    /// Take a selection a gesture made, its band clamped to the capture's.
    pub(in crate::shell) fn select(
        &mut self,
        selection: argand_core::Selection,
        cx: &mut Context<Self>,
    ) {
        if self.conversion_active() {
            return;
        }
        let band = selection.band.map(|band| {
            let (low, high) = self.capture_band().unwrap_or((band.low(), band.high()));
            let (low, high) = (band.low().max(low), band.high().min(high));
            // Clamped edges that cross mean no overlap, which `between` would read as reversed.
            (low < high)
                .then(|| argand_core::FrequencyBand::between(low, high))
                .flatten()
        });
        // A band wholly beyond the capture selects nothing, not the band's time span alone.
        let (time, band) = match band {
            Some(None) => (None, None),
            band => (selection.time, band.flatten()),
        };
        if (self.selection, self.band) != (time, band) {
            self.selection = time;
            self.band = band;
            cx.notify();
        }
    }

    pub(in crate::shell) fn absolute_start(&self) -> Option<argand_core::RecordingTime> {
        (self.session.time_origin == crate::navigation::time_ruler::Origin::Absolute)
            .then(|| self.editing()?.recording_start())
            .flatten()
    }

    pub(in crate::shell) fn has_frequency_reference(&self) -> bool {
        self.editing().is_some_and(|editing| editing.reference() != 0.)
    }

    pub(in crate::shell) fn effective_frequency_mode(
        &self,
    ) -> crate::navigation::time_ruler::FrequencyMode {
        if self.has_frequency_reference() {
            self.session.frequency_mode
        } else {
            crate::navigation::time_ruler::FrequencyMode::Baseband
        }
    }

    pub(in crate::shell) fn frequency_offset(&self) -> f64 {
        let Some(editing) = self.editing() else {
            return 0.;
        };
        let reference = match self.effective_frequency_mode() {
            crate::navigation::time_ruler::FrequencyMode::Baseband => 0.,
            crate::navigation::time_ruler::FrequencyMode::Physical => editing.reference(),
        };
        reference - editing.file().meta.center_freq
    }

    /// The capture's band in physical hertz, around its reference when complex and above it when real.
    pub(in crate::shell) fn capture_band(&self) -> Option<(f64, f64)> {
        let meta = self.file.as_ref()?.state.document.meta()?;
        let nyquist = meta.sample_rate / 2.0;
        let reference = meta.center_freq;
        Some(if meta.is_iq() {
            (reference - nyquist, reference + nyquist)
        } else {
            (reference, reference + nyquist)
        })
    }

    /// The time span alone, which edit commands act on, and none while a band is selected.
    pub(in crate::shell) fn time_selection(&self) -> Option<argand_core::SampleSpan> {
        self.selection.filter(|_| self.band.is_none())
    }
}

impl crate::shell::plot::plot_view::PlotView {
    /// Continue from the last requested view, rather than a possibly older
    /// rendered snapshot, when label measurement changes an axis's scale.
    pub(in crate::shell) fn remeasure_pan(&mut self, old: PlotGeometry, new: PlotGeometry) {
        tracing::trace!(
            target: "argand::pan_trace",
            old_lengths = ?(old.time_length(), old.frequency_length()),
            new_lengths = ?(new.time_length(), new.frequency_length()),
            "pan remeasure"
        );
        pan_trace::state(self, "before_remeasure", 0);
        if old.time_length() != new.time_length()
            && let Some(pan) = &mut self.pan
        {
            pan.anchor.rebase();
            pan.width = new.time_length();
        }
        if old.frequency_length() != new.frequency_length()
            && let Some(pan) = &mut self.frequency_pan
        {
            pan.rebase();
        }
        pan_trace::state(self, "after_remeasure", 0);
    }

    pub(in crate::shell) fn wheel(
        &mut self,
        event: &gpui_kit::ScrollEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::shell::plot::plot_view::{FrequencyIntent, PlotIntent, TimeIntent};
        // The held pan owns navigation until its driving button is released.
        if self.panning() {
            pan_trace::state(self, "wheel_ignored_held_pan", 0);
            cx.stop_propagation();
            return;
        }
        let Some(geometry) = self.geometry else {
            return;
        };
        if !(geometry.navigation.contains(&event.position)
            || geometry.frequency_ruler.contains(&event.position))
            || geometry.controls_at(event.position)
        {
            return;
        }
        if geometry.minimap.contains(&event.position) {
            return;
        }
        pan_trace::state(self, "wheel_cancel", 0);
        self.pan = None;
        self.frequency_pan = None;
        let delta = event.delta.pixel_delta(px(40.));
        self.view_intent(
            match geometry.scroll(event.position, delta, event.modifiers) {
                Scroll::FrequencyPan(fraction) => {
                    PlotIntent::Frequency(FrequencyIntent::Pan(fraction))
                }
                Scroll::FrequencyZoom { factor, anchor } => {
                    PlotIntent::Frequency(FrequencyIntent::Zoom { factor, anchor })
                }
                Scroll::Pan(fraction) => PlotIntent::Time(TimeIntent::Pan(fraction)),
                Scroll::Zoom { factor, anchor } => {
                    PlotIntent::Time(TimeIntent::Zoom { factor, anchor })
                }
            },
            cx,
        );
        cx.stop_propagation();
    }

    /// Start the gesture a press asks for, which is decided here once.
    ///
    /// Space and the middle button pan. Left presses select or reshape on the
    /// spectrum and rulers, with the chosen axes retained until release.
    pub(in crate::shell) fn press(
        &mut self,
        event: &gpui_kit::MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input_id = pan_trace::input(self, "down", event.position, Some(event.button));
        let Some(geometry) = self.geometry else {
            return;
        };
        let Some(snapshot) = &self.snapshot else {
            return;
        };
        if !(geometry.navigation.contains(&event.position)
            || geometry.frequency_ruler.contains(&event.position))
            || geometry.controls_at(event.position)
        {
            return;
        }
        window.focus(&self.focus, cx);
        self.pan = None;
        self.frequency_pan = None;
        self.selecting = None;
        // A badge takes its own left presses, a double click turning it into an input.
        if event.button == MouseButton::Left
            && !self.space
            && let Some(field) = self.badge_at(event.position)
        {
            if event.click_count >= 2 {
                self.open_entry(field, window, cx);
            }
            cx.notify();
            return;
        }
        let on_spectrum = geometry.selects_at(event.position);
        let on_frequency = geometry.frequency_ruler.contains(&event.position);
        let on_time = geometry.time_ruler.contains(&event.position);
        let grabbed = (event.button == MouseButton::Left && !self.space)
            .then(|| self.grab_selection(event, geometry))
            .flatten();
        if let Some(selecting) = grabbed {
            self.selecting = Some(selecting);
            if selecting.moved {
                self.select_to(event.position, cx);
            }
            cx.notify();
            return;
        }
        if event.button == MouseButton::Left
            && !self.space
            && event.modifiers.alt
            && (on_spectrum || on_frequency || on_time)
        {
            cx.notify();
            return;
        }
        if event.button == MouseButton::Left
            && !self.space
            && (on_spectrum || on_frequency || on_time)
        {
            let (time, frequency) = geometry.fractions(event.position);
            let view = snapshot.extents.time.view;
            self.selecting = Some(Selecting::fresh(
                event.position,
                (on_time || (on_spectrum && event.modifiers.shift == event.modifiers.control))
                    .then(|| view.boundary(time)),
                (on_frequency
                    || (on_spectrum && (event.modifiers.shift || event.modifiers.control)))
                    .then(|| hertz(snapshot.extents.hertz, frequency)),
                if on_spectrum {
                    gpui_kit::CursorStyle::Crosshair
                } else {
                    geometry
                        .ruler_cursor(event.position)
                        .unwrap_or(gpui_kit::CursorStyle::Crosshair)
                },
            ));
            cx.notify();
            return;
        }
        self.pan_button = event.button;
        let view = snapshot.extents.time.view;
        let total = snapshot.extents.time.total;
        let frequency_view = snapshot.frequency;
        let (time, frequency) = geometry.drag_axes(event.position);
        let frequency = frequency && frequency_view.span < 1.;
        let time = time && view.len < total;
        if frequency {
            self.frequency_pan = Some(PanAnchor::new(event.position, frequency_view));
        }
        if time || frequency {
            cx.emit(crate::shell::plot::plot_view::PlotIntent::GestureStarted { time, frequency });
        }
        if time {
            let minimap = geometry.minimap.contains(&event.position);
            if !minimap || self.minimap_press(event, geometry, view, total, cx) {
                self.pan = Some(Pan {
                    anchor: PanAnchor::new(event.position, view),
                    width: geometry.time_length(),
                    minimap,
                });
            }
        }
        pan_trace::state(self, "after_down", input_id);
        cx.notify();
    }

    fn minimap_press(
        &mut self,
        event: &gpui_kit::MouseDownEvent,
        geometry: PlotGeometry,
        view: View,
        total: u64,
        cx: &mut Context<Self>,
    ) -> bool {
        use crate::shell::plot::plot_view::{PlotIntent, TimeIntent};
        let fraction = geometry.minimap_fraction(event.position);
        let viewport = crate::minimap::viewport(view, total, geometry.minimap_columns);
        match crate::minimap::click(
            fraction,
            viewport,
            event.modifiers.control,
            event.click_count,
        ) {
            crate::minimap::Click::Grab => return true,
            crate::minimap::Click::Step(divisions) => {
                cx.emit(PlotIntent::Time(TimeIntent::Ticks(divisions)))
            }
            crate::minimap::Click::Center => cx.emit(PlotIntent::Time(TimeIntent::Show(
                crate::minimap::center(view, fraction, total),
            ))),
        }
        false
    }

    pub(in crate::shell) fn plot_pointer(
        &self,
        position: gpui_kit::Point<Pixels>,
    ) -> Option<gpui_kit::Point<Pixels>> {
        self.geometry
            .filter(|geometry| {
                geometry.navigation.contains(&position)
                    || geometry.frequency_ruler.contains(&position)
            })
            .map(|_| position)
    }

    /// Take up a pointer that came to rest over the plot without a move.
    pub(in crate::shell) fn pick_up_pointer(&mut self, window: &Window, cx: &mut Context<Self>) {
        let in_window = self
            .snapshot
            .as_ref()
            .is_some_and(|snapshot| snapshot.pointer_in_window);
        if !in_window || self.pointer.is_some() || self.dragging() {
            return;
        }
        self.set_pointer(self.plot_pointer(window.mouse_position()), cx);
        cx.notify();
    }

    fn set_pointer(&mut self, pointer: Option<gpui_kit::Point<Pixels>>, cx: &mut Context<Self>) {
        if self.pointer != pointer {
            self.pointer = pointer;
            cx.emit(crate::shell::plot::plot_view::PlotIntent::Pointer);
        }
    }

    pub(in crate::shell) fn pointer_moved(
        &mut self,
        event: &gpui_kit::MouseMoveEvent,
        cx: &mut Context<Self>,
    ) {
        let input_id = if self.panning()
            || event.pressed_button == Some(MouseButton::Middle)
            || (self.space && event.pressed_button == Some(MouseButton::Left))
        {
            pan_trace::input(self, "move", event.position, event.pressed_button)
        } else {
            0
        };
        let pointer = self.plot_pointer(event.position);
        if !self.dragging() && self.pointer == pointer {
            return;
        }
        self.set_pointer(pointer, cx);
        self.extend_selection(event, cx);
        let held = event.pressed_button == Some(self.pan_button);
        let mut frequency = None;
        if let Some(mut pan) = self.frequency_pan {
            if held && let Some(geometry) = self.geometry {
                let fraction =
                    geometry.fractions(event.position).1 - geometry.fractions(pan.position).1;
                let next = pan.view.pan(fraction);
                pan.latest = (event.position, next);
                // Discard overshoot at a capture bound so reversing responds immediately.
                if next.start == 0. || next.start == 1. - next.span {
                    pan.rebase();
                }
                self.frequency_pan = Some(pan);
                frequency = Some(next);
            } else if !held {
                self.frequency_pan = None;
            }
        }
        let mut time = None;
        if let Some(mut pan) = self.pan
            && let Some(snapshot) = &self.snapshot
        {
            if held {
                let total = snapshot.extents.time.total;
                let delta = pan.anchor.position - event.position;
                let fraction =
                    f32::from(snapshot.extents.orientation.axes(delta.x, delta.y).0) / pan.width;
                let fraction = if pan.minimap {
                    -f64::from(fraction) * total as f64 / pan.anchor.view.len.max(1) as f64
                } else {
                    f64::from(fraction)
                };
                let next = pan.anchor.view.pan(fraction, total);
                pan.anchor.latest = (event.position, next);
                // Rounded boundary views can still contain accumulated inward motion.
                let shift = fraction * pan.anchor.view.len as f64;
                let clamped = shift < -(pan.anchor.view.start as f64)
                    || shift > (total - pan.anchor.view.len - pan.anchor.view.start) as f64;
                if !pan.minimap && clamped {
                    pan.anchor.rebase();
                }
                self.pan = Some(pan);
                time = Some(next);
            } else {
                self.pan = None;
            }
        }
        if time.is_some() || frequency.is_some() {
            pan_trace::computed(input_id, time, frequency);
            cx.emit(crate::shell::plot::plot_view::PlotIntent::Drag {
                time,
                frequency,
                input_id,
            });
        }
        if input_id != 0 {
            pan_trace::state(self, "after_move", input_id);
        }
        cx.notify();
    }

    /// Carry a time selection to the pointer, once it has gone beyond a click.
    fn extend_selection(&mut self, event: &gpui_kit::MouseMoveEvent, cx: &mut Context<Self>) {
        if self.selecting.is_none() {
            return;
        }
        if !event.dragging() {
            self.selecting = None;
            return;
        }
        self.select_to(event.position, cx);
    }

    /// Report the selection from its anchor to `position`, unless the press is still a click.
    fn select_to(&mut self, position: gpui_kit::Point<Pixels>, cx: &mut Context<Self>) {
        let Some(mut selecting) = self.selecting else {
            return;
        };
        let (Some(geometry), Some(snapshot)) = (self.geometry, &self.snapshot) else {
            return;
        };
        let delta = position - selecting.origin;
        selecting.moved |= f32::from(delta.x).hypot(f32::from(delta.y)) >= CLICK_SLOP;
        self.selecting = Some(selecting);
        if !selecting.moved {
            return;
        }
        if let Some(from) = selecting.moving {
            let moved = self.moved_selection(from, selecting.origin, position);
            cx.emit(crate::shell::plot::plot_view::PlotIntent::Select(moved));
            return;
        }
        let (time, frequency) = geometry.fractions(position);
        let boundary = match selecting.minimap {
            true => View::full(snapshot.extents.time.total)
                .boundary(geometry.minimap_fraction(position)),
            false => snapshot.extents.time.view.boundary(time),
        };
        let span = selecting
            .anchor
            .map(|anchor| argand_core::SampleSpan::between(anchor, boundary));
        let band = selecting.anchor_hz.map(|anchor| {
            // A band edge stops at the capture's band rather than leave it and lose the selection.
            let at = hertz(snapshot.extents.hertz, frequency);
            let at = snapshot
                .capture_band
                .map_or(at, |(floor, ceiling)| at.clamp(floor, ceiling));
            argand_core::FrequencyBand::between(anchor, at)
        });
        // Each axis the gesture selects must have some extent, or nothing is selected.
        let selection = match (span, band) {
            (Some(None), _) | (_, Some(None)) => None,
            (time, band) => Some(argand_core::Selection {
                time: time.flatten().or(selecting.keep_time),
                band: band.flatten().or(selecting.keep_band),
            }),
        };
        // An edge laid on its partner leaves the selection as it last was.
        if selection.is_some() || selecting.clears {
            cx.emit(crate::shell::plot::plot_view::PlotIntent::Select(selection));
        }
    }

    pub(in crate::shell) fn finish_drags(
        &mut self,
        event: &gpui_kit::MouseUpEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input_id = pan_trace::input(self, "up", event.position, Some(event.button));
        if event.button == MouseButton::Left && self.selecting.is_some() {
            // The release can lie beyond the last move, so it settles the far end
            self.select_to(event.position, cx);
            if self
                .selecting
                .take()
                .is_some_and(|selecting| !selecting.moved && selecting.clears)
            {
                cx.emit(crate::shell::plot::plot_view::PlotIntent::Select(None));
            }
            cx.notify();
        }
        if self.panning() && event.button == self.pan_button {
            self.pan = None;
            self.frequency_pan = None;
            cx.notify();
        }
        pan_trace::state(self, "after_up", input_id);
    }

    fn track_time_menu(
        &mut self,
        menu: &gpui_kit::Entity<PopupMenu>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.end_gestures(cx);
        // The paste point outlives the menu, whose action arrives after its dismissal.
        self.paste_point = None;
        self.open_menu = Some(menu.downgrade());
        self.menu_dismiss = Some(cx.subscribe_in(menu, window, Self::time_menu_dismissed));
    }

    fn time_menu_dismissed(
        &mut self,
        menu: &gpui_kit::Entity<PopupMenu>,
        _: &gpui_kit::DismissEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .open_menu
            .as_ref()
            .is_some_and(|open| open.entity_id() == menu.entity_id())
        {
            self.open_menu = None;
            self.set_pointer(self.plot_pointer(window.mouse_position()), cx);
            cx.notify();
        }
    }

    /// The edit commands under a right click on the spectrum, Paste here going before the clicked sample.
    pub(in crate::shell) fn spectrum_context_menu(
        &self,
        snapshot: &crate::shell::plot::plot_view::PlotSnapshot,
        cx: &mut Context<Self>,
    ) -> Option<gpui_kit::AnyElement> {
        use gpui_kit::component::menu::ContextMenuExt;
        let geometry = self.geometry?;
        let panel = self.panel_bounds?;
        let focus = self.focus.clone();
        let owner = cx.entity().downgrade();
        let commands = snapshot.commands;
        let view = snapshot.extents.time.view;
        Some(
            div()
                .id("spectrum-context")
                .absolute()
                .left(geometry.spectrum.left() - panel.left())
                .top(geometry.spectrum.top() - panel.top())
                .w(geometry.spectrum.size.width)
                .h(geometry.spectrum.size.height)
                .context_menu(move |menu, window, cx| {
                    let popup = cx.entity();
                    let at = window.mouse_position();
                    let _ = owner.update(cx, |plot, cx| {
                        plot.track_spectrum_menu(&popup, at, view, window, cx);
                    });
                    edit_items(menu.action_context(focus.clone()), focus.clone(), commands)
                })
                .into_any_element(),
        )
    }

    fn track_spectrum_menu(
        &mut self,
        menu: &gpui_kit::Entity<PopupMenu>,
        at: gpui_kit::Point<Pixels>,
        view: View,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.track_time_menu(menu, window, cx);
        self.paste_point = self
            .geometry
            .map(|geometry| view.boundary(geometry.fractions(at).0));
        cx.notify();
    }

    pub(in crate::shell) fn frequency_context_menu(
        &self,
        snapshot: &crate::shell::plot::plot_view::PlotSnapshot,
        cx: &mut Context<Self>,
    ) -> Option<gpui_kit::AnyElement> {
        use gpui_kit::component::menu::ContextMenuExt;
        let geometry = self.geometry?;
        let panel = self.panel_bounds?;
        let ruler = geometry.frequency_ruler;
        let owner = cx.entity().downgrade();
        let focus = self.focus.clone();
        let commands = snapshot.commands;
        let physical =
            snapshot.frequency_mode == crate::navigation::time_ruler::FrequencyMode::Physical;
        Some(
            div()
                .id("frequency-scale-context")
                .absolute()
                .left(ruler.left() - panel.left())
                .top(ruler.top() - panel.top())
                .w(ruler.size.width)
                .h(ruler.size.height)
                .children(self.unit_hint(1, ruler.origin, cx))
                .context_menu(move |menu, window, cx| {
                    let popup = cx.entity();
                    let _ = owner.update(cx, |plot, cx| plot.track_time_menu(&popup, window, cx));
                    frequency_scale_items(
                        menu.action_context(focus.clone()),
                        focus.clone(),
                        physical,
                        commands,
                    )
                })
                .into_any_element(),
        )
    }

    pub(in crate::shell) fn time_context_menu(
        &self,
        snapshot: &crate::shell::plot::plot_view::PlotSnapshot,
        cx: &mut Context<Self>,
    ) -> Option<gpui_kit::AnyElement> {
        use gpui_kit::component::menu::ContextMenuExt;
        let geometry = self.geometry?;
        let panel = self.panel_bounds?;
        let focus = self.focus.clone();
        let owner = cx.entity().downgrade();
        let mode = snapshot.extents.time.mode;
        let absolute = snapshot.extents.time.start.is_some();
        let commands = snapshot.commands;
        Some(
            div()
                .id("time-scale-context")
                .absolute()
                .left(geometry.time_ruler.left() - panel.left())
                .top(geometry.time_ruler.top() - panel.top())
                .w(geometry.time_ruler.size.width)
                .h(geometry.time_ruler.size.height)
                .children(self.unit_hint(0, geometry.time_ruler.origin, cx))
                .context_menu(move |menu, window, cx| {
                    let popup = cx.entity();
                    let _ = owner.update(cx, |plot, cx| plot.track_time_menu(&popup, window, cx));
                    time_scale_items(
                        time_origin_items(
                            menu.action_context(focus.clone()),
                            focus.clone(),
                            absolute,
                            commands,
                        ),
                        focus.clone(),
                        mode,
                        commands,
                    )
                })
                .into_any_element(),
        )
    }
}

fn rect_contains(rect: axes::Rect, position: gpui_kit::Point<Pixels>) -> bool {
    Bounds::new(
        point(px(rect.x), px(rect.y)),
        gpui_kit::size(px(rect.width), px(rect.height)),
    )
    .contains(&position)
}

fn edit_items(
    menu: gpui_kit::component::menu::PopupMenu,
    focus: FocusHandle,
    commands: command::Availability,
) -> gpui_kit::component::menu::PopupMenu {
    use super::super::app_menu_ui::command_row;
    use crate::shell::editing_ui::{
        CopySelection, CutSelection, DeleteSelection, PasteClipboard, PasteHere, SuppressBand,
    };
    menu.item(command_row(
        "Cut",
        CutSelection,
        false,
        focus.clone(),
        Some("Plot"),
        commands,
    ))
    .item(command_row(
        "Copy",
        CopySelection,
        false,
        focus.clone(),
        Some("Plot"),
        commands,
    ))
    .item(command_row(
        "Paste here",
        PasteHere,
        false,
        focus.clone(),
        Some("Plot"),
        commands,
    ))
    .item(command_row(
        "Replace selection",
        PasteClipboard,
        false,
        focus.clone(),
        Some("Plot"),
        commands,
    ))
    .item(PopupMenuItem::separator())
    .item(command_row(
        "Delete",
        DeleteSelection,
        false,
        focus.clone(),
        Some("Plot"),
        commands,
    ))
    .item(PopupMenuItem::separator())
    .item(command_row(
        "Suppress band",
        SuppressBand,
        false,
        focus,
        Some("Plot"),
        commands,
    ))
}

pub(in crate::shell) fn time_origin_items(
    menu: gpui_kit::component::menu::PopupMenu,
    focus: FocusHandle,
    absolute: bool,
    commands: command::Availability,
) -> gpui_kit::component::menu::PopupMenu {
    let toggle_enabled = commands.is_enabled::<ToggleTimeOrigin>();
    menu.item(super::super::app_menu_ui::command_row_with_shortcut(
        "Relative",
        RelativeTime,
        !absolute,
        focus.clone(),
        Some("Plot"),
        commands,
        (absolute && toggle_enabled && commands.is_enabled::<RelativeTime>())
            .then(|| Box::new(ToggleTimeOrigin) as Box<dyn Action>),
    ))
    .item(super::super::app_menu_ui::command_row_with_shortcut(
        if commands.is_enabled::<AbsoluteTime>() {
            "Absolute UTC"
        } else {
            "Absolute UTC (recording start is not set)"
        },
        AbsoluteTime,
        absolute,
        focus,
        Some("Plot"),
        commands,
        (!absolute && toggle_enabled && commands.is_enabled::<AbsoluteTime>())
            .then(|| Box::new(ToggleTimeOrigin) as Box<dyn Action>),
    ))
    .item(PopupMenuItem::separator())
}

pub(in crate::shell) fn frequency_scale_items(
    menu: gpui_kit::component::menu::PopupMenu,
    focus: FocusHandle,
    physical: bool,
    commands: command::Availability,
) -> gpui_kit::component::menu::PopupMenu {
    let toggle_enabled = commands.is_enabled::<ToggleFrequencyMode>();
    menu.item(super::super::app_menu_ui::command_row_with_shortcut(
        "Relative",
        BasebandFrequency,
        !physical,
        focus.clone(),
        Some("Plot"),
        commands,
        (physical && toggle_enabled && commands.is_enabled::<BasebandFrequency>())
            .then(|| Box::new(ToggleFrequencyMode) as Box<dyn Action>),
    ))
    .item(super::super::app_menu_ui::command_row_with_shortcut(
        "Absolute RF",
        PhysicalFrequency,
        physical,
        focus,
        Some("Plot"),
        commands,
        (!physical && toggle_enabled && commands.is_enabled::<PhysicalFrequency>())
            .then(|| Box::new(ToggleFrequencyMode) as Box<dyn Action>),
    ))
}

fn time_scale_items(
    menu: gpui_kit::component::menu::PopupMenu,
    focus: FocusHandle,
    mode: crate::navigation::time_ruler::Mode,
    commands: command::Availability,
) -> gpui_kit::component::menu::PopupMenu {
    use crate::navigation::time_ruler::Mode;
    menu.item(super::super::app_menu_ui::command_row(
        "Hours, minutes, seconds (hms)",
        ClockRuler,
        mode == Mode::Clock,
        focus.clone(),
        Some("Plot"),
        commands,
    ))
    .item(super::super::app_menu_ui::command_row(
        "Seconds",
        SecondsRuler,
        mode == Mode::Seconds,
        focus.clone(),
        Some("Plot"),
        commands,
    ))
    .item(super::super::app_menu_ui::command_row(
        "Sample numbers",
        SamplesRuler,
        mode == Mode::Samples,
        focus,
        Some("Plot"),
        commands,
    ))
}

#[cfg(test)]
#[path = "navigation_ui_test.rs"]
mod tests;
