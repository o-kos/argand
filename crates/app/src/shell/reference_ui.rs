//! Recording metadata and scale presentation in the shared corner panel.

use super::numeric_editor::{self, NumericEditor};
use super::plot::navigation_ui::PlotGeometry;
use super::settings_ui::StatusPanel;
use super::*;
use crate::navigation::time_ruler::{FrequencyMode, Mode, Origin as TimeOrigin};
use gpui_kit::base::Disableable;
use gpui_kit::base::actions::Confirm;
use gpui_kit::component::date_picker::{DatePicker, DatePickerEvent, DatePickerState, DateTime};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::radio::Radio;
use gpui_kit::component::time_field::{HourCycle, TimePrecision};
use gpui_kit::{AnyElement, AnyView};
use gpui_kit::{App, Focusable};

pub(super) struct State {
    pub hint: Entity<hints::PinnedHint>,
    editor: Option<Entity<Editor>>,
    _subscription: Subscription,
}

impl State {
    pub fn new(window: &mut Window, cx: &mut Context<Shell>) -> Self {
        let owner = cx.entity().downgrade();
        let hint = cx.new(|cx| {
            hints::PinnedHint::new(move |window, cx| panel(owner.clone(), window, cx), cx)
        });
        let subscription = cx.subscribe_in(&hint, window, |shell, hint, event, window, cx| {
            match event {
                hints::Pinned::Opened => {
                    shell.reference.editor = hint
                        .read(cx)
                        .view()
                        .and_then(|view| view.downcast::<Editor>().ok());
                }
                hints::Pinned::Closed { revert } => {
                    if hint.read(cx).is_open() {
                        return;
                    }
                    let hold = shell
                        .frequency_hold_for(FrequencyEdit::Information(hints::Panel::Reference));
                    if !finish_editor(shell.reference.editor.take(), *revert, hold, window, cx)
                        && let Some(hold) = hold
                    {
                        shell.release_frequency_unit(hold, cx);
                    }
                }
            }
            shell.information_panel_changed(hints::Panel::Reference, *event, cx);
        });
        Self {
            hint,
            editor: None,
            _subscription: subscription,
        }
    }
}

fn finish_editor(
    editor: Option<Entity<Editor>>,
    revert: bool,
    hold: Option<FrequencyHold>,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> bool {
    let Some(editor) = editor.filter(|_| !revert) else {
        return false;
    };
    // Release Shell's event borrow before committing with the original document guard.
    window.defer(cx, move |window, cx| {
        let owner = editor.read(cx).owner.clone();
        editor.update(cx, |editor, cx| {
            if !editor.confirmed {
                editor.commit(window, cx);
            }
        });
        if let Some(hold) = hold {
            let _ = owner.update(cx, |shell, cx| shell.release_frequency_unit(hold, cx));
        }
    });
    true
}

struct Editor {
    owner: WeakEntity<Shell>,
    document: u64,
    opened: f64,
    opened_start: Option<argand_core::RecordingTime>,
    start_input: Entity<DatePickerState>,
    start_refused: bool,
    number: Entity<NumericEditor>,
    input: Entity<InputState>,
    refused: bool,
    placed: bool,
    confirmed: bool,
    _subscriptions: Vec<Subscription>,
}

fn recording_start_picker(
    opened_start: Option<argand_core::RecordingTime>,
    window: &mut Window,
    cx: &mut gpui_kit::App,
) -> Entity<DatePickerState> {
    cx.new(|cx| {
        let mut state = DatePickerState::new(window, cx)
            .time_precision(TimePrecision::Second)
            .hour_cycle(HourCycle::H23)
            .date_format("%Y-%m-%d %H:%M:%S");
        // The standard picker presents seconds, while the document keeps its
        // exact origin until an actual user Change event occurs.
        let value = DateTime::Single(
            opened_start.and_then(|start| start.format(9).trim_end_matches('Z').parse().ok()),
        );
        state.set_date_time(value, window, cx);
        state
    })
}

fn panel(owner: WeakEntity<Shell>, window: &mut Window, cx: &mut gpui_kit::App) -> AnyView {
    let (document, opened, opened_start, unit) = owner
        .upgrade()
        .and_then(|owner| {
            let shell = owner.read(cx);
            Some((
                shell.file.as_ref()?.id,
                shell.editing()?.reference(),
                shell.editing()?.recording_start(),
                shell.frequency_unit(),
            ))
        })
        .unwrap_or((0, 0., None, argand_core::frequency::FrequencyUnit::Hz));
    cx.new(|cx| {
        let number = cx.new(|cx| {
            NumericEditor::frequency(
                opened,
                unit,
                numeric_editor::Config {
                    unit: "Hz",
                    integer: true,
                    step: 1.,
                    minimum: 0.,
                    maximum: f64::from(u32::MAX),
                    minimum_inclusive: true,
                    down: "reference-down",
                    up: "reference-up",
                },
                window,
                cx,
            )
        });
        let input = number.read(cx).input.clone();
        let changed = cx.subscribe_in(
            &number,
            window,
            |editor: &mut Editor, _, event: &numeric_editor::Changed, window, cx| {
                if event.committed {
                    editor.commit(window, cx);
                }
                cx.notify();
            },
        );
        let start_input = recording_start_picker(opened_start, window, cx);
        let start_changed = cx.subscribe_in(
            &start_input,
            window,
            |editor: &mut Editor, _, event: &DatePickerEvent, window, cx| {
                let DatePickerEvent::Change(value) = event;
                let start = match value.start() {
                    Some(value) => {
                        let Some(start) = argand_core::RecordingTime::parse(
                            &value.strftime("%Y-%m-%dT%H:%M:%SZ").to_string(),
                        ) else {
                            editor.start_refused = true;
                            cx.notify();
                            return;
                        };
                        Some(start)
                    }
                    None => None,
                };
                editor.commit_start(start, window, cx);
            },
        );
        let entered = cx.subscribe_in(
            &input,
            window,
            |_: &mut Editor, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    let editor = cx.entity().downgrade();
                    window.defer(cx, move |window, cx| {
                        let _ = editor.update(cx, |editor, cx| editor.confirm(window, cx));
                    });
                }
            },
        );
        let mut subscriptions = vec![changed, start_changed, entered];
        if let Some(owner) = owner.upgrade() {
            subscriptions.push(cx.observe(&owner, |_, _, cx| cx.notify()));
        }
        Editor {
            owner,
            document,
            opened,
            opened_start,
            start_input,
            start_refused: false,
            number,
            input,
            refused: false,
            placed: false,
            confirmed: false,
            _subscriptions: subscriptions,
        }
    })
    .into()
}

impl Editor {
    fn is_current(&self, shell: &Shell) -> bool {
        shell.is_reference_editable()
            && shell
                .file
                .as_ref()
                .is_some_and(|file| file.id == self.document)
            && shell
                .editing()
                .is_some_and(|editing| editing.reference() == self.opened)
    }

    fn commit_start(
        &mut self,
        start: Option<argand_core::RecordingTime>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let accepted = self
            .owner
            .update(cx, |shell, cx| {
                if !self.is_current(shell)
                    || shell
                        .editing()
                        .and_then(|editing| editing.recording_start())
                        != self.opened_start
                {
                    return false;
                }
                shell.set_recording_start(start, window, cx);
                true
            })
            .unwrap_or(false);
        self.start_refused = !accepted;
        if accepted {
            self.opened_start = start;
        }
        cx.notify();
        accepted
    }

    fn frequency_controls(
        &self,
        physical: bool,
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let absolute_available = self.owner.upgrade().is_some_and(|owner| {
            owner
                .read(cx)
                .command_availability()
                .is_enabled::<super::plot::navigation_ui::PhysicalFrequency>()
        });
        row(
            "Scale",
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(self.radio(
                    ("frequency-relative", "Relative", !physical, false),
                    Choice::Frequency(FrequencyMode::Baseband),
                    cx,
                ))
                .child(
                    div()
                        .min_w(scale_absolute_width(window, cx))
                        .flex()
                        .items_center()
                        .child(self.radio(
                            (
                                "frequency-absolute",
                                "Absolute RF",
                                physical,
                                !absolute_available,
                            ),
                            Choice::Frequency(FrequencyMode::Physical),
                            cx,
                        )),
                ),
            cx,
        )
    }

    fn time_controls(
        &self,
        state: (bool, Mode, bool),
        window: &Window,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let (absolute, format, has_start) = state;
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(row(
                "Scale",
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(self.radio(
                        ("time-relative", "Relative", !absolute, false),
                        Choice::Time(TimeOrigin::Relative),
                        cx,
                    ))
                    .child(
                        div()
                            .min_w(scale_absolute_width(window, cx))
                            .flex()
                            .items_center()
                            .child(self.radio(
                                ("time-absolute", "Absolute UTC", absolute, !has_start),
                                Choice::Time(TimeOrigin::Absolute),
                                cx,
                            )),
                    ),
                cx,
            ))
            .child(row(
                "Format",
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(self.radio(
                        ("time-clock", "hms", format == Mode::Clock, absolute),
                        Choice::Format(Mode::Clock),
                        cx,
                    ))
                    .child(self.radio(
                        ("time-seconds", "Seconds", format == Mode::Seconds, absolute),
                        Choice::Format(Mode::Seconds),
                        cx,
                    ))
                    .child(self.radio(
                        ("time-samples", "Samples", format == Mode::Samples, absolute),
                        Choice::Format(Mode::Samples),
                        cx,
                    )),
                cx,
            ))
    }

    fn radio(
        &self,
        config: (&'static str, &'static str, bool, bool),
        choice: Choice,
        _cx: &Context<Self>,
    ) -> Radio {
        let (id, label, checked, disabled) = config;
        let owner = self.owner.clone();
        Radio::new(id)
            .label(label)
            .checked(checked)
            .disabled(disabled)
            .small()
            .on_change(move |_, _, cx| {
                let _ = owner.update(cx, |shell, cx| match choice {
                    Choice::Time(origin) => shell.set_time_origin(origin, cx),
                    Choice::Frequency(mode) => shell.set_frequency_mode(mode, cx),
                    Choice::Format(mode) => shell.set_time_ruler(mode, cx),
                });
            })
    }

    fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.start_refused || !self.commit(window, cx) {
            return;
        }
        self.confirmed = true;
        let owner = self.owner.clone();
        window.defer(cx, move |_, cx| {
            let _ = owner.update(cx, |shell, cx| {
                shell
                    .reference
                    .hint
                    .update(cx, |hint, cx| hint.close(false, cx));
            });
        });
    }

    fn commit(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(value) = self.number.read(cx).value_hz(cx) else {
            self.refused = true;
            cx.notify();
            return false;
        };
        let accepted = self
            .owner
            .update(cx, |shell, cx| {
                if !self.is_current(shell) {
                    return false;
                }
                shell.set_reference(value, window, cx);
                true
            })
            .unwrap_or(false);
        self.refused = !accepted;
        if accepted {
            self.opened = value;
            self.number
                .update(cx, |number, cx| number.set_hz(value, window, cx));
        }
        cx.notify();
        accepted
    }
}

fn metadata_text_width(text: &str, window: &Window, cx: &gpui_kit::App) -> Pixels {
    let style = gpui_kit::TextStyle {
        font_family: cx.theme().font_family.clone(),
        ..Default::default()
    };
    window
        .text_system()
        .shape_line(
            text.to_owned().into(),
            window.rem_size() * 0.875,
            &[style.to_run(text.len())],
            None,
        )
        .width
        .ceil()
}

fn scale_absolute_width(window: &Window, cx: &gpui_kit::App) -> Pixels {
    let rem = window.rem_size();
    metadata_text_width("Absolute RF", window, cx).max(metadata_text_width(
        "Absolute UTC",
        window,
        cx,
    )) + rem * 1.5
}

fn start_input_width(window: &Window, cx: &gpui_kit::App) -> Pixels {
    let rem = window.rem_size();
    // Reserve full DatePicker horizontal padding, gap and clear/calendar button chrome.
    metadata_text_width("0000-00-00 00:00:00", window, cx).max(metadata_text_width(
        "8888-88-88 23:59:59",
        window,
        cx,
    )) + rem * 4.
}

fn metadata_width(window: &Window, cx: &gpui_kit::App) -> Pixels {
    let rem = window.rem_size();
    // Three standard radios with their label gaps, plus the two group gaps.
    let formats = metadata_text_width("hmsSecondsSamples", window, cx) + rem * 6.;
    let scale =
        metadata_text_width("Relative", window, cx) + scale_absolute_width(window, cx) + rem * 2.5;
    let timestamp = start_input_width(window, cx);
    (rem * 8. + formats.max(scale).max(timestamp))
        .min((window.viewport_size().width - rem * 3.).max(px(0.)))
}

fn section_title(text: &'static str, cx: &gpui_kit::App) -> impl IntoElement {
    div()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::NORMAL)
        .text_color(cx.theme().muted_foreground)
        .child(text)
}

fn row(label: &'static str, value: impl IntoElement, cx: &gpui_kit::App) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_3()
        .w_full()
        .min_h_7()
        .child(
            div()
                .w_20()
                .flex_shrink_0()
                .text_color(cx.theme().muted_foreground)
                .child(label),
        )
        .child(div().flex_1().min_w_0().flex().justify_end().child(value))
}

#[derive(Clone, Copy)]
enum Choice {
    Time(TimeOrigin),
    Frequency(FrequencyMode),
    Format(Mode),
}

impl Editor {
    fn scale_state(&self, cx: &gpui_kit::App) -> (bool, bool, bool, Mode, bool) {
        self.owner
            .upgrade()
            .map(|owner| {
                let shell = owner.read(cx);
                (
                    self.is_current(shell),
                    shell.effective_frequency_mode() == FrequencyMode::Physical,
                    shell.absolute_start().is_some(),
                    shell.session.time_ruler,
                    shell
                        .editing()
                        .and_then(|editing| editing.recording_start())
                        .is_some(),
                )
            })
            .unwrap_or((false, true, false, Mode::Clock, false))
    }
}

impl Editor {
    fn start_control(
        &self,
        editable: bool,
        window: &Window,
        cx: &gpui_kit::App,
    ) -> impl IntoElement {
        let start_focused = self
            .start_input
            .read(cx)
            .focus_handle(cx)
            .contains_focused(window, cx);
        div()
            .border_b_1()
            .map(|line| settings_ui::editor::mark(line, start_focused, cx))
            .id("recording-start-input")
            .map(gpui_kit::TestSupportExt::test_support)
            .w(start_input_width(window, cx))
            .child(
                DatePicker::new(&self.start_input)
                    .appearance(false)
                    .cleanable(true)
                    .small()
                    .w_full()
                    .disabled(!editable),
            )
    }
}

impl Editor {
    fn reference_error(&self, editable: bool, cx: &gpui_kit::App) -> impl IntoElement {
        div().text_color(cx.theme().danger).child(if !editable {
            "Reference editing is unavailable".to_owned()
        } else {
            format!(
                "Enter a frequency from 0 to {}",
                crate::numbers::text(
                    &argand_core::frequency::FrequencyFormat::exact(
                        self.owner
                            .upgrade()
                            .map_or(argand_core::frequency::FrequencyUnit::Hz, |owner| {
                                owner.read(cx).frequency_unit()
                            }),
                        f64::from(u32::MAX)
                    )
                    .with_unit(f64::from(u32::MAX))
                )
            )
        })
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (editable, physical, absolute, format, has_start) = self.scale_state(cx);
        if let Some(owner) = self.owner.upgrade() {
            let unit = owner.read(cx).frequency_unit();
            self.number.update(cx, |number, cx| {
                number.sync_frequency_unit(unit, window, cx)
            });
        }
        let valid = self.number.read(cx).value_hz(cx);
        self.number
            .update(cx, |number, cx| number.set_disabled(!editable, cx));
        if !self.placed {
            self.placed = true;
            let input = self.input.clone();
            window.defer(cx, move |window, cx| {
                input.update(cx, |input, cx| {
                    input.focus(window, cx);
                    input.select_all(window, cx);
                })
            });
        }
        div()
            .id("reference-editor")
            .map(gpui_kit::TestSupportExt::test_support)
            .key_context("ReferenceEditor")
            .on_action(cx.listener(|editor, _: &Confirm, window, cx| {
                editor.confirm(window, cx);
                cx.stop_propagation();
            }))
            .w(metadata_width(window, cx))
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
            .gap_2()
            .child(
                div()
                    .h_6()
                    .mb_1()
                    .flex()
                    .items_center()
                    .text_sm()
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .child("Recording metadata"),
            )
            .child(section_title("Frequency", cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .pl_3()
                    .child(self.frequency_controls(physical, window, cx))
                    .child(row("Reference", self.number.clone(), cx)),
            )
            .child(div().mt_2().child(section_title("Time", cx)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .pl_3()
                    .child(self.time_controls((absolute, format, has_start), window, cx))
                    .child(row(
                        "Start, UTC",
                        self.start_control(editable, window, cx),
                        cx,
                    )),
            )
            .when(!has_start, |panel| {
                panel.child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child("Recording start is not set"),
                )
            })
            .when(self.start_refused, |panel| {
                panel.child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().danger)
                        .child("Recording start could not be changed"),
                )
            })
            .when(valid.is_none() || self.refused, |panel| {
                panel.child(self.reference_error(editable, cx))
            })
    }
}

#[cfg(test)]
#[path = "reference_ui_test.rs"]
mod tests;

/// Effective modes in screen order: vertical above horizontal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CornerModes {
    vertical: bool,
    horizontal: bool,
}

impl CornerModes {
    fn new(frequency: bool, time: bool, vertical_time: bool) -> Self {
        let (vertical, horizontal) = if vertical_time {
            (time, frequency)
        } else {
            (frequency, time)
        };
        Self {
            vertical,
            horizontal,
        }
    }

    pub(super) fn description(self) -> String {
        let name = |absolute| if absolute { "Absolute" } else { "Relative" };
        format!(
            "Vertical: {}. Horizontal: {}",
            name(self.vertical),
            name(self.horizontal)
        )
    }
}

pub(super) fn scale_tooltip(
    frequency: bool,
    time: bool,
    cx: &mut gpui_kit::App,
) -> gpui_kit::AnyView {
    hints::passive(cx, |_| {
        Tooltip::element(move |window, cx| {
            div()
                .id("shortcut-tooltip")
                .map(gpui_kit::TestSupportExt::test_support)
                .flex()
                .flex_col()
                .gap_2()
                .px_1()
                .py_1p5()
                .child(shortcuts::tooltip_header(
                    div()
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .child("Recording metadata"),
                    Kbd::binding_for_action(&EditReference, Some("Shell"), window),
                    cx,
                ))
                .child(
                    div().flex().flex_col().gap_1().children(
                        [
                            ("Freq:", frequency, "Absolute RF"),
                            ("Time:", time, "Absolute UTC"),
                        ]
                        .into_iter()
                        .map(|(label, absolute, absolute_name)| {
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .text_xs()
                                .child(
                                    div()
                                        .w(px(32.))
                                        .text_color(cx.theme().muted_foreground)
                                        .child(label),
                                )
                                .child(if absolute { absolute_name } else { "Relative" })
                        }),
                    ),
                )
        })
    })
}

struct CurrentCornerControl {
    geometry: std::rc::Rc<std::cell::Cell<Option<PlotGeometry>>>,
    control: AnyElement,
}

impl gpui_kit::Element for CurrentCornerControl {
    type RequestLayoutState = gpui_kit::LayoutId;
    type PrepaintState = bool;

    fn id(&self) -> Option<gpui_kit::ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&gpui_kit::GlobalElementId>,
        _inspector_id: Option<&gpui_kit::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui_kit::LayoutId, Self::RequestLayoutState) {
        let control = self.control.request_layout(window, cx);
        let style = gpui_kit::Style {
            position: gpui_kit::Position::Absolute,
            ..Default::default()
        };
        (window.request_layout(style, [control], cx), control)
    }

    fn prepaint(
        &mut self,
        _id: Option<&gpui_kit::GlobalElementId>,
        _inspector_id: Option<&gpui_kit::InspectorElementId>,
        _bounds: Bounds<Pixels>,
        control: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let Some(corner) = self
            .geometry
            .get()
            .map(|geometry| geometry.reference_corner())
        else {
            return false;
        };
        let control_bounds = window.layout_bounds(*control);
        let origin = corner.center()
            - control_bounds.origin
            - gpui_kit::point(
                control_bounds.size.width / 2.,
                control_bounds.size.height / 2.,
            );
        window.with_absolute_element_offset(origin, |window| {
            self.control.prepaint(window, cx);
        });
        true
    }

    fn paint(
        &mut self,
        _id: Option<&gpui_kit::GlobalElementId>,
        _inspector_id: Option<&gpui_kit::InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _control: &mut Self::RequestLayoutState,
        painted: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if *painted {
            self.control.paint(window, cx);
        }
    }
}

impl Shell {
    pub(super) fn edit_reference(
        &mut self,
        _: &EditReference,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_reference(window, cx);
    }

    pub(super) fn open_reference(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.activate_information_panel(hints::Panel::Reference, window, cx);
    }

    #[cfg(test)]
    pub(super) fn reference_input_text(&self, cx: &gpui_kit::App) -> Option<String> {
        let editor = self
            .reference
            .hint
            .read(cx)
            .view()?
            .downcast::<Editor>()
            .ok()?;
        Some(editor.read(cx).input.read(cx).value().to_string())
    }

    #[cfg(test)]
    pub(super) fn is_reference_input_focused(&self, window: &Window, cx: &gpui_kit::App) -> bool {
        self.reference
            .hint
            .read(cx)
            .view()
            .and_then(|view| view.downcast::<Editor>().ok())
            .is_some_and(|editor| {
                editor
                    .read(cx)
                    .input
                    .read(cx)
                    .focus_handle(cx)
                    .is_focused(window)
            })
    }

    pub(super) fn corner_modes(&self) -> CornerModes {
        CornerModes::new(
            self.effective_frequency_mode() == FrequencyMode::Physical,
            self.absolute_start().is_some(),
            self.session.orientation.vertical(),
        )
    }

    pub(super) fn reference_control(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.editing()?;
        let geometry = self.plot_view()?.read(cx).reference_geometry.clone();
        let control = self.status_panel_control(StatusPanel::Reference, String::new(), cx);
        Some(
            gpui_kit::deferred(CurrentCornerControl {
                geometry,
                control: control.into_any_element(),
            })
            .with_priority(2)
            .into_any_element(),
        )
    }
}
