//! The window itself: where GPUI meets everything decided without it.
//!
//! What the configuration says, where the window may open, when to write the
//! session, what a file is doing and what the status bar says about it are all
//! settled in [`crate::config`], [`crate::session`], [`crate::document`] and
//! [`crate::analysis`], none of which know about a toolkit and all of which are
//! tested without one. This module converts between those answers and GPUI.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Instant;

use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants};
use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{
    ActiveTheme, Colorize, InteractiveElementExt, Root, Sizable, ThemeMode, TitleBar,
};
use gpui_kit::{
    Action, AppContext, Bounds, Context, Corners, DisplayId, Entity, ExternalPaths, FocusHandle,
    FontWeight, InteractiveElement, IntoElement, KeyBinding, MouseButton, ParentElement,
    PathPromptOptions, Pixels, Render, RenderImage, StatefulInteractiveElement, Styled,
    Subscription, Task, TitlebarOptions, WeakEntity, Window, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowOptions, actions, canvas, div, point,
    prelude::FluentBuilder, px, size,
};

use self::plot::selection_panel;
use crate::settings::Settings;
use argand_dsp::AnalysisRequest;

mod about_ui;
mod ruler_text;
mod waveform_image;

mod app_menu_ui;

mod shortcuts;

mod backdrop;
mod badge_entry;

mod command;
mod conversion_ui;
mod disk_change_ui;
mod editing_ui;
#[cfg(target_os = "macos")]
mod finder_open;
mod hints;
mod levelling_ui;
mod reference_ui;
mod replace_ui;

mod numeric_editor;
mod plot;
mod property_advice;
mod saving_ui;
mod settings_ui;
mod statistics_ui;
mod suppression_ui;

use crate::analysis::Delivery;
use crate::axes;
use crate::chrome;
use crate::config::{Aggregation, Config, Theme};
use crate::document::{Document, Effect, MetadataHint, Origin, Status};
use crate::recent::RecentFiles;
#[cfg(target_os = "macos")]
use crate::session::matching_display;
use crate::session::{
    Geometry, Placement, ReportAction, Saver, Session, WindowReport, WindowReports, WindowState,
    place, place_with_display,
};
use crate::spectrogram;
use crate::{panels, waveform};

/// What the window is called, in its title bar and to the desktop environment.
const TITLE: &str = crate::about::NAME;
/// Reverse-DNS identifier desktop environments group windows by.
const APP_ID: &str = "io.github.o_kos.argand";

actions!(
    shell,
    [
        FocusNext,
        FocusPrevious,
        ChooseFile,
        Save,
        SaveAs,
        SaveSelectionAs,
        ConvertCapture,
        EditAnalysis,
        EditReference,
        UseRecommendedRange
    ]
);

#[derive(Clone, PartialEq, serde::Deserialize, Action)]
#[action(namespace = shell, no_json)]
struct OpenRecent {
    index: usize,
}

/// The window's own keys, which a headless test registers as the window does.
pub(super) fn window_keys(cx: &mut gpui_kit::App) {
    editing_ui::init(cx);
    badge_entry::init(cx);
    selection_panel::init(cx);
    about_ui::init(cx);
    // The pointer is the plot's working tool, so navigation keys must not hide it.
    cx.set_cursor_hide_mode(gpui_kit::CursorHideMode::Never);
    cx.bind_keys([
        KeyBinding::new("f10", app_menu_ui::OpenApplicationMenu, Some("Shell")),
        command::binding("f11", ConvertCapture, None),
        command::binding(
            if cfg!(target_os = "macos") {
                "cmd-alt-m"
            } else {
                "ctrl-alt-m"
            },
            EditReference,
            Some("Shell"),
        ),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "cmd-q"
            } else {
                "ctrl-q"
            },
            chrome::CloseWindow,
            None,
        ),
        KeyBinding::new("tab", FocusNext, Some("FileInformation")),
        KeyBinding::new("shift-tab", FocusPrevious, Some("FileInformation")),
        KeyBinding::new("tab", FocusNext, Some("Shell")),
        KeyBinding::new("shift-tab", FocusPrevious, Some("Shell")),
        command::binding(
            if cfg!(target_os = "macos") {
                "cmd-o"
            } else {
                "ctrl-o"
            },
            ChooseFile,
            None,
        ),
        command::binding(
            if cfg!(target_os = "macos") {
                "cmd-s"
            } else {
                "ctrl-s"
            },
            Save,
            None,
        ),
        command::binding(
            if cfg!(target_os = "macos") {
                "cmd-shift-s"
            } else {
                "ctrl-shift-s"
            },
            SaveAs,
            None,
        ),
        command::binding(
            if cfg!(target_os = "macos") {
                "cmd-alt-s"
            } else {
                "ctrl-alt-s"
            },
            SaveSelectionAs,
            None,
        ),
    ]);
    let recent_keys: [&str; crate::app_menu::DIGITS] = [
        "alt-1", "alt-2", "alt-3", "alt-4", "alt-5", "alt-6", "alt-7", "alt-8", "alt-9", "alt-0",
    ];
    cx.bind_keys(
        recent_keys
            .into_iter()
            .enumerate()
            .map(|(index, key)| KeyBinding::new(key, OpenRecent { index }, Some("StartPage"))),
    );
}

/// A connected display in the form startup placement needs.
struct Display {
    id: DisplayId,
    geometry: Geometry,
    #[cfg(target_os = "macos")]
    uuid: Option<String>,
}

impl Display {
    fn new(id: DisplayId, geometry: Geometry, uuid: Option<String>) -> Self {
        #[cfg(not(target_os = "macos"))]
        let _ = uuid;
        Self {
            id,
            geometry,
            #[cfg(target_os = "macos")]
            uuid,
        }
    }
}

#[cfg(target_os = "macos")]
fn stable_display_uuid(display: &dyn gpui_kit::PlatformDisplay) -> Option<String> {
    display
        .uuid()
        .map(|uuid| uuid.to_string())
        .map_err(|error| {
            tracing::debug!(%error, "display has no stable UUID");
        })
        .ok()
}

#[cfg(not(target_os = "macos"))]
fn stable_display_uuid(display: &dyn gpui_kit::PlatformDisplay) -> Option<String> {
    let _ = display;
    None
}

/// Open the window and run until it closes.
pub fn run(config: Config, saved: Session, writer: Option<Saver>, opening: Option<Origin>) {
    let platform = gpui_kit::platform::current_platform(false);
    let ruler_platform = platform.text_system();
    // Wayland Enter reapplies the cached style even when the pointer stays still.
    #[cfg(target_os = "linux")]
    platform.set_cursor_style(gpui_kit::CursorStyle::Arrow);
    // The toolkit's own icons -- the window controls among them -- are loaded
    // by path through an asset source. Without one they resolve to nothing and
    // the buttons render as blank space that still responds to a click.
    let application = gpui_kit::Application::with_platform(platform)
        .with_quit_mode(gpui_kit::QuitMode::LastWindowClosed);
    #[cfg(target_os = "macos")]
    let finder_requests = finder_open::register(&application);
    application
        .with_assets(crate::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            cx.set_global(ruler_text::Platform(ruler_platform));
            Root::register_plugin(cx, |_, _| FrameObserver);
            settings_ui::init(cx);
            hints::init(cx);
            crate::shell::plot::navigation_ui::init(cx);
            app_menu_ui::init(cx);
            window_keys(cx);
            let theme = saved.theme.unwrap_or(config.theme);
            crate::theme::install(theme_mode(theme, cx.window_appearance()), cx);

            // Opening from a spawned task rather than straight from `run` follows
            // the toolkit's own examples and gives the platform a turn of its event
            // loop first.
            cx.spawn(async move |cx| {
                let displays: Vec<Display> = cx.update(|cx| {
                    cx.displays()
                        .iter()
                        .map(|display| {
                            Display::new(
                                display.id(),
                                from_bounds(display.bounds()),
                                stable_display_uuid(display.as_ref()),
                            )
                        })
                        .collect()
                });
                let options = window_options(&saved, &displays);
                tracing::debug!(
                    displays = displays.len(),
                    saved = ?saved.geometry,
                    opening_at = ?options.window_bounds,
                    "placing the window"
                );

                let opening_window = cx.update(|cx| {
                    gpui_kit::open_window(options, cx, move |window, cx| {
                        build_shell(config, writer, saved, opening, window, cx)
                    })
                });
                let opened = opening_window.await;

                // A window that will not open is the end of the run, and a task
                // whose error nobody reads would end it silently: there is nothing
                // else this program does.
                match &opened {
                    Ok((window, shell)) => cx.update(|cx| {
                        Shell::bind_choose_file(shell.downgrade(), *window, cx);
                        #[cfg(target_os = "macos")]
                        finder_open::bind(finder_requests, shell.downgrade(), *window, cx);
                    }),
                    Err(error) => {
                        tracing::error!(%error, "cannot open a window");
                        cx.update(|cx| cx.quit());
                    }
                }
                Ok::<(), anyhow::Error>(())
            })
            .detach();
        });
}

fn build_shell(
    config: Config,
    writer: Option<Saver>,
    saved: Session,
    opening: Option<Origin>,
    window: &mut Window,
    cx: &mut gpui_kit::App,
) -> Entity<Shell> {
    let shell = cx.new(|cx| Shell::new(config, writer, saved, window, cx));
    shell.update(cx, |shell, cx| shell.check_recent(window, cx));
    if let Some(origin) = opening {
        shell.update(cx, |shell, cx| shell.open(origin, window, cx));
    }
    shell
}

/// Where and how the window opens.
fn window_options(saved: &Session, displays: &[Display]) -> WindowOptions {
    let geometries: Vec<_> = displays.iter().map(|display| display.geometry).collect();
    #[cfg(target_os = "macos")]
    let uuids: Vec<_> = displays
        .iter()
        .map(|display| display.uuid.clone())
        .collect();
    #[cfg(target_os = "macos")]
    let display = matching_display(saved.display_uuid.as_deref(), &uuids);
    #[cfg(not(target_os = "macos"))]
    let display: Option<usize> = None;
    let bounds = match display {
        Some(index) => place_with_display(saved.geometry, &geometries, Some(index)),
        None => place(saved.geometry, &geometries),
    }
    .map(to_bounds);
    let display_id = display.map(|index| displays[index].id);
    let window_bounds = bounds.map(|bounds| match saved.window_state {
        WindowState::Normal => WindowBounds::Windowed(bounds),
        WindowState::Maximized => WindowBounds::Maximized(bounds),
        WindowState::Fullscreen => WindowBounds::Fullscreen(bounds),
    });

    WindowOptions {
        // `None` leaves the placement to the platform, which is what a first
        // run and a rectangle with nowhere to go both want.
        window_bounds,
        display_id,
        // The application draws its own title bar, so it asks to draw the rest
        // of the frame too. Left unset, gpui requests *server-side*
        // decorations, and the desktop then draws a title bar of its own above
        // ours -- two of them, with the outer one owning the window controls.
        // `chrome` owns the frame, shadow and resize regions.
        window_decorations: Some(WindowDecorations::Client),
        titlebar: Some(TitlebarOptions {
            title: Some(TITLE.into()),
            // macOS keeps its traffic lights and hands us the rest of the bar.
            appears_transparent: true,
            traffic_light_position: Some(point(px(9.0), px(9.0))),
        }),
        app_id: Some(APP_ID.into()),
        window_min_size: Some(size(px(640.0), px(400.0))),
        // The frame draws its shadow into the client inset; an opaque
        // surface would show that ring as a solid border instead.
        window_background: WindowBackgroundAppearance::Transparent,
        // Wayland compositors such as GNOME/Mutter send keyboard and pointer
        // leave events during an interactive border resize grab, which GPUI
        // treats as an inactive window. Argand has no idle animation loop, so
        // disabling the inactive throttle keeps idle cost at zero while
        // avoiding a 30 fps cap during interactive resizes.
        inactive_frame_interval: None,
        ..Default::default()
    }
}

fn theme_mode(theme: Theme, appearance: gpui_kit::WindowAppearance) -> ThemeMode {
    match theme {
        Theme::System => appearance.into(),
        Theme::Dark => ThemeMode::Dark,
        Theme::Light => ThemeMode::Light,
    }
}

fn sync_theme(theme: Theme, window: &mut Window, cx: &mut gpui_kit::App) {
    let mode = theme_mode(theme, window.appearance());
    if mode == cx.theme().mode {
        return;
    }
    gpui_kit::component::theme::Theme::change(mode, Some(window), cx);
    cx.refresh_windows();
}

fn from_bounds(bounds: Bounds<Pixels>) -> Geometry {
    Geometry::new(
        bounds.origin.x.into(),
        bounds.origin.y.into(),
        bounds.size.width.into(),
        bounds.size.height.into(),
    )
}

fn to_bounds(geometry: Geometry) -> Bounds<Pixels> {
    Bounds {
        origin: point(px(geometry.x), px(geometry.y)),
        size: size(px(geometry.width), px(geometry.height)),
    }
}

/// One open file, with the thread analysing it and the task delivering what
/// that thread says.
///
/// The three live and die together. The thread stops when both the request
/// sender in [`Analyst`] and the update receiver inside the task are gone, so
/// keeping them in one struct is what makes closing a document a single drop
/// rather than three that have to happen in the right order.
pub(super) struct UnsavedDocument {
    name: String,
    directory: std::path::PathBuf,
    container: argand_io::write::Container,
    backing: Arc<crate::scratch::Scratch>,
}

struct OpenFile {
    unsaved: Option<UnsavedDocument>,
    /// Which document this is among those the window has opened.
    id: u64,
    state: crate::open_file::OpenFileState,
    _updates: Task<()>,
    _minimap_updates: Option<Task<()>>,
    opened_at: Instant,
    first_picture: Arc<AtomicBool>,
    /// The edits, created once the file has described itself.
    editing: Option<crate::editing::Editing>,
    /// Set while new readers open the file under a picture already shown.
    rebinding: Option<replace_ui::Rebinding>,
    /// Handed to every thread that reads the file, so closing it can wait for them all.
    lease: crate::release::Lease,
    released: crate::release::Released,
    /// Envelopes being built for files pasted in, and the file's own description.
    _edit_tasks: Vec<Task<()>>,
    /// Created once the file has described itself, and dropped with it.
    plot: Option<PlotHandle>,
    /// The pending check that the capture's files are still the ones opened.
    disk_check: Option<Task<()>>,
}

/// The document's plot, with the subscription that carries its intents.
struct PlotHandle {
    view: gpui_kit::Entity<crate::shell::plot::plot_view::PlotView>,
    _intents: Subscription,
}

/// Frequency editing keeps one document unit until the surface finishes its transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FrequencyEdit {
    Information(hints::Panel),
    Selection,
    Badge(gpui_kit::EntityId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FrequencyHold {
    owner: FrequencyEdit,
    document: u64,
    token: u64,
    unit: argand_core::frequency::FrequencyUnit,
}

/// The size of the plot in device pixels, which is the size the transform is
/// asked to fill.
///
/// The plot, not the panel: the axis labels take a gutter out of the panel,
/// and a transform sized to the whole of it would be squeezed into what is
/// left. Device pixels rather than logical ones, so one column of the
/// transform is one column of the screen on a scaled display as well as on an
/// unscaled one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PlotSize {
    width: usize,
    height: usize,
}

/// What the analysis hint opened with, which a reverting close restores.
#[derive(Clone, Copy)]
struct HintOpening {
    settings: Settings,
    view: Option<crate::navigation::View>,
    frequency: crate::navigation::frequency::View,
}

/// The window's content: a title bar, the spectrogram, and the status bar.
struct Shell {
    /// What the person configured.
    ///
    /// The colour scheme, range mode and transform defaults go into every
    /// analysis request built below.
    config: Config,
    settings: Settings,
    /// The analysis settings surface, pinned open until a click outside, Enter or Escape.
    analysis_hint: gpui_kit::Entity<hints::PinnedHint>,
    reference: reference_ui::State,
    about: about_ui::State,
    information_panel: Option<hints::Panel>,
    information_panel_request: u64,
    external_help_suppressed: bool,
    external_help_epoch: u64,
    external_help_cleared_epoch: Option<u64>,
    /// What the analysis hint opened with, which Escape restores.
    hint_opening: Option<HintOpening>,
    /// The selection panel under the toolbar's selection segments.
    selection_hint: gpui_kit::Entity<hints::PinnedHint>,
    /// The selection the panel opened with, which Escape restores.
    selection_opening: Option<argand_core::Selection>,
    /// The press on the title bar under way closed the selection panel.
    press_closed_selection: bool,
    ready_status_dismissed: bool,
    ready_status_epoch: u64,
    ready_status_timeout: Option<Task<()>>,
    /// Whether the mouse has moved in the window since it last left it.
    pointer_in_window: bool,
    settings_error: Option<String>,

    /// Absent when the platform offers nowhere to keep state, or when the file
    /// there was written by a version this one must not overwrite. Either way
    /// the window simply does not remember itself.
    writer: Option<Saver>,
    /// What the next run should get back.
    ///
    /// Held whole rather than assembled at each offer, because two unrelated
    /// things write to it: the toolkit reports the window moving, and a person
    /// opens a file. Building a `Session` from whichever of the two happened
    /// last would have it guess at the other.
    ///
    /// Its `geometry` is the rectangle to come back to, which is not what a
    /// maximized or fullscreen window reports. `WindowBounds` documents its
    /// payload as the restore size, but the backends that omit a variant do
    /// not have one to give: X11 hands back the bounds its last configure
    /// event set, and macOS reads the live window frame. Both are the screen
    /// while the window covers it. Saving that would restore a maximized
    /// window correctly and then un-maximize it to the size of the display, so
    /// the last settled ordinary rectangle is kept instead. [`WindowReports`]
    /// rejects transient animation and minimize reports without judging a
    /// legitimate resize by its size.
    session: Session,
    /// Recent window reports and the ordinary rectangle awaiting settling.
    window_reports: WindowReports,
    window_settling: Option<Task<()>>,
    /// The file on screen, or `None` for a window nobody has opened anything
    /// in yet.
    file: Option<OpenFile>,
    /// The size the plot was last laid out at.
    ///
    /// Layout sizes the display request. The worker rebins its retained
    /// overview without restarting analysis when only these dimensions change.
    plot: Option<PlotSize>,
    view: Option<crate::navigation::View>,
    /// The time selection, in samples of the open file.
    selection: Option<argand_core::SampleSpan>,
    /// The selected band in physical hertz, with `selection` a rectangle and without it the whole capture.
    band: Option<argand_core::FrequencyBand>,
    /// A save in progress, which outlives the file it was started from.
    saving: Option<saving_ui::Saving>,
    save_notice: Option<saving_ui::Notice>,
    save_updates: Option<Task<()>>,
    conversion: conversion_ui::State,
    statistics: statistics_ui::State,
    suppressing: Option<suppression_ui::Suppressing>,
    suppress_updates: Option<Task<()>>,
    levelling: Option<levelling_ui::Levelling>,
    level_updates: Option<Task<()>>,
    /// What was copied, which outlives the capture it came from.
    clipboard: Option<crate::editing::Clipboard>,

    /// Set while the open file is let go of and replaced, when nothing may open or close.
    replacement_active: bool,
    pending_document_prompt: bool,
    /// Counts opened documents, so a finished save knows whether its document is still the one shown.
    opened_documents: u64,
    frequency: crate::navigation::frequency::View,
    frequency_scheme: Option<argand_core::axis::TickScheme>,
    frequency_hold: Option<FrequencyHold>,
    frequency_edit_serial: u64,
    time_scheme: Option<argand_core::axis::TickScheme>,
    tick_pan: Option<crate::navigation::TickPan>,
    /// The picture currently on the GPU.
    ///
    /// Held so that the one it replaces can be released: gpui keeps an
    /// uploaded image in the window's texture atlas until it is told to let go.
    texture: Option<Arc<RenderImage>>,
    ruler_text: Option<ruler_text::Cache>,
    waveform_image: waveform_image::Cache,
    waveform_settle_task: Option<Task<()>>,
    last_resize_at: Option<Instant>,
    resize_analysis_task: Option<Task<()>>,
    deep_preview: Option<Arc<crate::shell::plot::plot_ui::DeepPreview>>,
    backdrop: Option<backdrop::Backdrop>,
    backdrop_refresh: Option<backdrop::Refresh>,
    upload_pending: bool,
    title_drag_pending: bool,
    waveform: Option<Arc<waveform::Waveform>>,
    focus: FocusHandle,
    application_menu: Option<Entity<PopupMenu>>,
    /// The File branch, whose keyboard focus a digit row belongs to.
    application_file_menu: Option<Entity<PopupMenu>>,
    application_recent_focus: Option<FocusHandle>,
    /// The captures its numbered rows name, as drawn when the menu opened.
    application_file_rows: Option<Vec<Origin>>,
    application_menu_dismissed: Option<Subscription>,
    /// Refocuses the menu when the branch that held the keyboard stops being drawn.
    application_menu_focus: Option<Subscription>,
    recent_files: RecentFiles,
    recent_updates: Option<Task<()>>,
    /// Kept because dropping it stops the notifications.
    _bounds: Subscription,
    _activation: Subscription,
    _visibility: Subscription,
    _display: Subscription,
    _appearance: Subscription,
    _keystrokes: Subscription,
    _pinned: Subscription,
    _selection_pinned: Subscription,
}

impl Shell {
    fn observe_close(window: &mut Window, cx: &mut Context<Self>) {
        let closing = cx.entity().downgrade();
        // A close with unsaved edits is refused here and carried out once the question is answered.
        window.on_window_should_close(cx, move |window, cx| {
            closing
                .update(cx, |shell, cx| {
                    shell.settle_unsaved(editing_ui::Pending::Close, window, cx)
                })
                .unwrap_or(true)
        });
    }

    fn observe_placement(
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Subscription, Subscription, Subscription) {
        let bounds = cx.observe_window_bounds(window, |shell, window, cx| {
            shell.remember(window, cx);
        });
        let visibility = cx.observe_window_visibility(window, |shell, _, window, cx| {
            shell.remember(window, cx);
        });
        let display = cx.observe_window_display(window, |shell, window, cx| {
            shell.remember(window, cx);
        });
        (bounds, visibility, display)
    }

    fn window_reports(saved: &Session, cx: &gpui_kit::App) -> WindowReports {
        let settled_display_uuid = if cfg!(target_os = "macos") {
            saved.display_uuid.clone()
        } else {
            None
        };
        WindowReports::new(settled_display_uuid, cx.compositor_name() == "X11")
    }

    fn new(
        config: Config,
        writer: Option<Saver>,
        saved: Session,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // A drag reports every step, which the session writer throttles
        crate::profiling::watch_ui(cx);
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        window.set_window_title(TITLE);
        let (bounds, visibility, display) = Self::observe_placement(window, cx);
        let activation = cx.observe_window_activation(window, Self::activation_changed);
        sync_theme(saved.theme.unwrap_or(config.theme), window, cx);
        let appearance = cx.observe_window_appearance(window, Self::appearance_changed);
        let keystrokes = gpui_kit::App::observe_keystrokes(cx, |_, window, cx| {
            Self::dismiss_window_ready_status(window, cx);
        });
        let settings = Settings::restored(saved.analysis_settings, &config);
        let analysis_hint = Self::new_analysis_hint(cx);
        let pinned = cx.subscribe(&analysis_hint, |shell, _, event, cx| {
            shell.information_panel_changed(hints::Panel::Analysis, *event, cx);
        });
        let selection_hint = Self::new_selection_hint(cx);
        let selection_pinned = cx.subscribe(&selection_hint, Self::selection_hint_changed);
        let reference = reference_ui::State::new(window, cx);
        let window_reports = Self::window_reports(&saved, cx);
        Self::observe_close(window, cx);
        Self {
            settings,
            analysis_hint,
            reference,
            about: about_ui::State::new(cx),
            information_panel: None,
            information_panel_request: 0,
            external_help_suppressed: false,
            external_help_epoch: 0,
            external_help_cleared_epoch: Some(0),
            hint_opening: None,
            selection_hint,
            selection_opening: None,
            press_closed_selection: false,
            ready_status_dismissed: false,
            ready_status_epoch: 0,
            ready_status_timeout: None,
            pointer_in_window: false,
            settings_error: None,

            config,
            writer,
            recent_files: RecentFiles::new(&saved.recent),
            session: saved,
            window_reports,
            window_settling: None,
            file: None,
            plot: None,
            view: None,
            selection: None,
            band: None,
            saving: None,
            save_notice: None,
            save_updates: None,
            conversion: conversion_ui::State::new(cx),
            statistics: statistics_ui::State::default(),
            suppressing: None,
            suppress_updates: None,
            levelling: None,
            level_updates: None,
            clipboard: None,

            replacement_active: false,
            pending_document_prompt: false,
            opened_documents: 0,
            frequency: crate::navigation::frequency::View::default(),
            frequency_scheme: None,
            frequency_hold: None,
            frequency_edit_serial: 0,
            time_scheme: None,
            tick_pan: None,
            texture: None,
            ruler_text: ruler_text::Cache::from_app(cx),
            waveform_image: waveform_image::Cache::default(),
            waveform_settle_task: None,
            last_resize_at: None,
            resize_analysis_task: None,
            deep_preview: None,
            backdrop: None,
            backdrop_refresh: None,
            upload_pending: false,
            title_drag_pending: false,
            waveform: None,
            focus,
            application_menu: None,
            application_file_menu: None,
            application_recent_focus: None,
            application_file_rows: None,
            application_menu_dismissed: None,
            application_menu_focus: None,
            recent_updates: None,
            _bounds: bounds,
            _activation: activation,
            _visibility: visibility,
            _display: display,
            _appearance: appearance,
            _keystrokes: keystrokes,
            _pinned: pinned,
            _selection_pinned: selection_pinned,
        }
    }

    fn appearance_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        sync_theme(self.theme(), window, cx);
    }

    fn new_analysis_hint(cx: &mut Context<Self>) -> Entity<hints::PinnedHint> {
        let owner = cx.entity().downgrade();
        cx.new(|cx| {
            hints::PinnedHint::new(
                move |window, cx| settings_ui::analysis_editor(owner.clone(), window, cx),
                cx,
            )
        })
    }

    fn new_selection_hint(cx: &mut Context<Self>) -> Entity<hints::PinnedHint> {
        let owner = cx.entity().downgrade();
        cx.new(|cx| {
            hints::PinnedHint::new(
                move |window, cx| selection_panel::selection_panel(owner.clone(), window, cx),
                cx,
            )
        })
    }

    fn external_tooltips_allowed(&self, cx: &gpui_kit::App) -> bool {
        !self.external_help_suppressed
            && self.application_menu.is_none()
            && !self.selection_hint.read(cx).is_open()
            && hints::Panel::ALL
                .into_iter()
                .all(|panel| !self.information_hint(panel).read(cx).is_open())
    }

    fn suppress_external_tooltips(&mut self) {
        self.external_help_suppressed = true;
        self.external_help_epoch += 1;
        self.external_help_cleared_epoch = None;
    }

    fn acknowledge_tooltip_teardown(
        shell: WeakEntity<Self>,
        window: &Window,
        cx: &mut gpui_kit::App,
    ) {
        let Some(owner) = shell.upgrade() else { return };
        let state = owner.read(cx);
        if !state.external_help_suppressed
            || state.external_help_cleared_epoch == Some(state.external_help_epoch)
        {
            return;
        }
        let epoch = state.external_help_epoch;
        // Paint follows all prepaint, including deferred plot controls. Defer the
        // acknowledgement until draw unwinds, after old tooltip listeners retire.
        let handle = window.window_handle();
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                let _ = shell.update(cx, |shell, cx| {
                    shell.complete_external_tooltip_teardown(epoch, window.is_window_active(), cx);
                });
            });
        });
    }

    fn complete_external_tooltip_teardown(
        &mut self,
        epoch: u64,
        active: bool,
        cx: &mut Context<Self>,
    ) {
        if self.external_help_epoch != epoch {
            return;
        }
        self.external_help_cleared_epoch = Some(epoch);
        self.restore_external_tooltip_builders(active, cx);
    }

    fn activation_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if window.is_window_active() {
            self.restore_external_tooltip_builders(true, cx);
            self.recent_files.refresh(&self.session.recent);
            self.check_disk(window, cx);
        } else {
            self.title_drag_pending = false;
            self.suppress_external_tooltips();
            self.close_hints(cx);
            if let Some(plot) = self.plot_entity() {
                // The release may happen in another window and never arrive here.
                plot.update(cx, |plot, cx| plot.end_gestures(cx));
            }
        }
        cx.notify();
    }

    /// A finished save is announced until the next input, a mouse move included.
    fn dismiss_saved_notice(&mut self, cx: &mut Context<Self>) {
        if matches!(self.save_notice, Some(saving_ui::Notice::Saved(_))) {
            self.save_notice = None;
            cx.notify();
        }
    }

    fn dismiss_ready_status(&mut self, cx: &mut Context<Self>) {
        self.cancel_ready_status_timeout();
        self.dismiss_saved_notice(cx);
        if self.ready_status_dismissed
            || !self
                .file
                .as_ref()
                .is_some_and(|file| matches!(file.state.document.status(), Status::Ready { .. }))
        {
            return;
        }
        self.ready_status_dismissed = true;
        cx.notify();
    }

    fn cancel_ready_status_timeout(&mut self) {
        self.ready_status_epoch = self.ready_status_epoch.wrapping_add(1);
        self.ready_status_timeout = None;
    }

    fn refresh_ready_status_timeout(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.cancel_ready_status_timeout();
        let Some(file) = self
            .file
            .as_ref()
            .filter(|file| matches!(file.state.document.status(), Status::Ready { .. }))
        else {
            return;
        };
        let document = file.id;
        let epoch = self.ready_status_epoch;
        self.ready_status_dismissed = false;
        self.ready_status_timeout = Some(cx.spawn_in(window, async move |shell, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(3))
                .await;
            let _ = shell.update_in(cx, |shell, _, cx| {
                let current = shell.ready_status_epoch == epoch
                    && shell.file.as_ref().is_some_and(|file| {
                        file.id == document
                            && matches!(file.state.document.status(), Status::Ready { .. })
                    });
                if current {
                    shell.ready_status_dismissed = true;
                    cx.notify();
                }
            });
        }));
    }

    /// Dismiss the ready status in the window an event arrived for.
    ///
    /// The window root is a `Root` whose child is the shell; this is the one
    /// place that resolves the shell through it, for observers that fire for
    /// whichever window an event hit rather than the window that registered them.
    fn dismiss_window_ready_status(window: &Window, cx: &mut gpui_kit::App) {
        if let Some(Some(root)) = window.root::<Root>() {
            root.update(cx, |root, cx| {
                if let Ok(shell) = root.view().clone().downcast::<Shell>() {
                    shell.update(cx, Self::dismiss_ready_status);
                }
            });
        }
    }

    /// Follows whether the mouse is in the window, which GPUI's stale position after leaving does not say.
    fn pointer_presence(shell: WeakEntity<Self>) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |_, _, window, cx| {
                Self::acknowledge_tooltip_teardown(shell.clone(), window, cx);
                let moved = shell.clone();
                window.on_mouse_event(move |_: &gpui_kit::MouseMoveEvent, phase, _, cx| {
                    if phase != gpui_kit::DispatchPhase::Capture {
                        return;
                    }
                    let _ = moved.update(cx, |shell, cx| shell.pointer_moved(cx));
                });
                let left = shell.clone();
                window.on_mouse_event(move |_: &gpui_kit::MouseExitEvent, phase, _, cx| {
                    if phase == gpui_kit::DispatchPhase::Capture {
                        let _ = left.update(cx, |shell, cx| shell.set_pointer_in_window(false, cx));
                    }
                });
            },
        )
        .absolute()
        .size_full()
    }

    fn dismiss_frame_overlays(window: &mut Window, cx: &mut gpui_kit::App) {
        let Some(Some(root)) = window.root::<Root>() else {
            return;
        };
        let Ok(shell) = root.read(cx).view().clone().downcast::<Shell>() else {
            return;
        };
        shell.update(cx, |shell, cx| {
            shell.close_hints(cx);
            shell.dismiss_application_menu(window, cx);
        });
    }

    fn restore_external_tooltip_builders(&mut self, active: bool, cx: &mut Context<Self>) {
        if active
            && self.external_help_suppressed
            && self.external_help_cleared_epoch == Some(self.external_help_epoch)
        {
            self.external_help_suppressed = false;
            cx.notify();
        }
    }

    fn pointer_moved(&mut self, cx: &mut Context<Self>) {
        self.set_pointer_in_window(true, cx);
        self.dismiss_saved_notice(cx);
    }

    fn set_pointer_in_window(&mut self, inside: bool, cx: &mut Context<Self>) {
        if !inside {
            self.title_drag_pending = false;
        }
        if self.pointer_in_window == inside {
            return;
        }
        self.pointer_in_window = inside;
        if !inside && let Some(plot) = self.plot_entity() {
            plot.update(cx, |plot, cx| plot.clear_pointer(cx));
        }
        cx.notify();
    }

    fn plot_input_observer(shell: WeakEntity<Self>) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                let on_press = shell.clone();
                window.on_mouse_event(move |_: &gpui_kit::MouseDownEvent, phase, _window, cx| {
                    if phase != gpui_kit::DispatchPhase::Capture {
                        return;
                    }
                    let _ = on_press.update(cx, |shell, cx| {
                        shell.refresh_plot_navigation(cx);
                        shell.dismiss_ready_status(cx);
                    });
                });
                let on_scroll = shell.clone();
                window.on_mouse_event(move |_: &gpui_kit::ScrollEvent, phase, _window, cx| {
                    if phase == gpui_kit::DispatchPhase::Capture {
                        let _ = on_scroll.update(cx, Self::dismiss_ready_status);
                    }
                });
            },
        )
        .absolute()
        .size_full()
    }

    /// Open a file, replacing whatever was open before it.
    ///
    /// Nothing is read here. [`crate::analysis::prepare`] starts a thread that
    /// does the opening as well as the transforms, because a capture asked to
    /// normalize is scanned for its peak before the first sample reaches a
    /// transform, and that is a pass over the file that must not happen on the
    /// thread drawing the window.
    fn open(&mut self, origin: Origin, window: &mut Window, cx: &mut Context<Self>) {
        if self.conversion_active()
            || self.refuse_save_target(&origin.path, cx)
            || self.refuse_while_replacing(cx)
        {
            return;
        }
        if !self.settle_unsaved(editing_ui::Pending::Open(origin.clone()), window, cx) {
            return;
        }
        self.open_document(origin, None, None, window, cx);
    }

    /// Adopt a fully written document; conversion bypasses the old document's save prompt.
    fn open_document(
        &mut self,
        origin: Origin,
        unsaved: Option<UnsavedDocument>,
        prepared: Option<replace_ui::Readers>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dismiss_application_menu(window, cx);
        self.close_hints(cx);
        self.cancel_ready_status_timeout();
        // The old plot goes with its document, so focus must not stay on it.
        window.focus(&self.focus, cx);
        self.settings.dynamic_range = self.config.dynamic_range;
        tracing::info!(path = %origin.path.display(), "opening");
        window.set_window_title(&format!("{} – {TITLE}", origin.name()));

        self.settings_error = None;

        // Nothing of the previous file is left standing. Its picture would
        // otherwise be drawn under this one's axes until the first transform
        // lands, and its plot size would send the first request at a width
        // this file's labels may not leave.
        self.release(window, cx);
        self.frequency_hold = None;
        self.plot = None;
        self.view = None;
        self.selection = None;
        self.band = None;
        // A band computed for the previous file has nowhere to go.
        self.conversion.running = None;
        self.conversion.pending = None;
        self.conversion.updates = None;
        self.suppressing = None;
        self.suppress_updates = None;
        self.levelling = None;
        self.level_updates = None;
        self.recent_files.clear_current();
        self.time_scheme = None;
        self.tick_pan = None;

        let ready = prepared.is_some();
        let replace_ui::Readers {
            analyst,
            pump,
            start,
            lease,
            released,
        } = prepared.unwrap_or_else(|| self.readers(&origin, window, cx));
        if !ready {
            window.on_next_frame(move |window, _| {
                window.on_next_frame(move |_, _| start.start());
            });
        }

        // Replacing the previous file drops both ends of its queue, which is
        // what stops its thread: a transform nobody will look at should not go
        // on holding a mapped file and a core.
        self.opened_documents += 1;
        self.file = Some(OpenFile {
            unsaved,
            id: self.opened_documents,
            state: crate::open_file::OpenFileState::new(Document::opening(origin), analyst),
            _updates: pump,
            _minimap_updates: None,
            opened_at: Instant::now(),
            first_picture: Arc::new(AtomicBool::new(false)),
            editing: None,
            rebinding: None,
            lease,
            released,
            _edit_tasks: Vec::new(),
            plot: None,
            disk_check: None,
        });
        cx.notify();
    }

    fn check_recent(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let updates = self.recent_files.updates();
        self.recent_files.refresh(&self.session.recent);
        self.recent_updates = Some(cx.spawn_in(window, async move |shell, cx| {
            while let Ok((path, exists)) = updates.recv().await {
                if shell
                    .update_in(cx, |shell, _, cx| {
                        shell.recent_files.apply(path, exists);
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        }));
    }

    fn open_recent(&mut self, action: &OpenRecent, window: &mut Window, cx: &mut Context<Self>) {
        if self.file.is_some() {
            return;
        }
        let entry = self.recent_files.shortcut(action.index);
        if let Some(entry) = entry {
            self.open(
                Origin {
                    path: entry.path,
                    hints: entry.hints.to_open_hints(),
                },
                window,
                cx,
            );
        }
    }

    /// Put the opened file first in history, hide it from Recent, and save the session.
    pub(super) fn remember_file(&mut self, origin: &Origin) {
        if self
            .file
            .as_ref()
            .is_some_and(|file| file.unsaved.is_some())
        {
            return;
        }
        self.session.remember(&origin.path, &origin.hints);
        self.recent_files.set_current(&origin.path);
        self.recent_files.refresh(&self.session.recent);
        self.save();
    }

    /// Offer the session as it now stands.
    fn save(&mut self) {
        if let Some(writer) = &self.writer {
            writer.offer(self.session.clone());
        }
    }

    /// Fold one update from the analysis thread into the document, and do
    /// whatever it asks for.
    fn receive(&mut self, delivery: Delivery, window: &mut Window, cx: &mut Context<Self>) {
        let Some(file) = self.file.as_mut() else {
            return;
        };
        if !file.state.analyst.accepts(&delivery) || file.state.holds_picture(&delivery) {
            return;
        }
        let Some(delivery) = self.refresh_backdrop_style(delivery, window, cx) else {
            return;
        };
        let Some(file) = self.file.as_mut() else {
            return;
        };
        let Some(effect) = file.state.accept(delivery, &self.settings) else {
            return;
        };
        self.refresh_ready_status_timeout(window, cx);

        match effect {
            Effect::Opened
                if self
                    .file
                    .as_ref()
                    .is_some_and(|file| file.rebinding.is_some()) =>
            {
                if let Some(rebinding) = self.file.as_mut().and_then(|file| file.rebinding.take()) {
                    self.rebound(rebinding, window, cx);
                }
            }
            Effect::Opened => {
                self.start_editing(cx);
                self.reset_view();
                self.attach_plot(window, cx);
                self.start_minimap(false, window, cx);
                // Remembered now rather than when it was asked for. A file
                // that will not open must not overwrite the hints of the entry
                // that did: a raw capture first opened with `--raw iq_i16@2M`
                // and later picked from a dialog with nothing would lose the
                // one spelling that reads it.
                if let Some(origin) = self
                    .file
                    .as_ref()
                    .map(|file| file.state.document.origin().clone())
                {
                    self.remember_file(&origin);
                }
                // The span to analyse is the length the file has just
                // reported, so this is the first moment a request can be built
                // at all.
                self.ask_for_a_picture();
            }
            Effect::Analysis => self.upload_pending = true,
            Effect::Status => {}
        }
        if matches!(self.showing(), Showing::Failed(_))
            && self
                .plot_view()
                .is_some_and(|plot| plot.read(cx).focus.is_focused(window))
        {
            window.focus(&self.focus, cx);
        }
        cx.notify();
    }

    /// Give the described document its plot, focused unless something else holds focus.
    fn attach_plot(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.new(|cx| crate::shell::plot::plot_view::PlotView::new(window, cx));
        let intents = cx.subscribe_in(&view, window, Self::apply_plot_intent);
        let owner = cx.entity().downgrade();
        view.update(cx, |view, _| view.ruler_text_owner = Some(owner));
        if self.focus.is_focused(window) {
            let focus = view.read(cx).focus.clone();
            window.focus(&focus, cx);
        }
        if let Some(file) = &mut self.file {
            file.plot = Some(PlotHandle {
                view,
                _intents: intents,
            });
        }
    }

    pub(super) fn plot_view(
        &self,
    ) -> Option<&gpui_kit::Entity<crate::shell::plot::plot_view::PlotView>> {
        Some(&self.file.as_ref()?.plot.as_ref()?.view)
    }

    /// An owned handle, for callers that go on to borrow other fields mutably.
    pub(super) fn plot_entity(
        &self,
    ) -> Option<gpui_kit::Entity<crate::shell::plot::plot_view::PlotView>> {
        self.plot_view().cloned()
    }

    /// End the plot's gestures and hover before an overlay takes the input.
    pub(super) fn interrupt_plot(&self, cx: &mut gpui_kit::App) {
        if let Some(plot) = self.plot_entity() {
            plot.update(cx, |plot, cx| plot.interrupt(cx));
        }
    }

    /// Where keyboard focus belongs when an overlay closes or a command runs.
    pub(super) fn focus_target(&self, cx: &gpui_kit::App) -> FocusHandle {
        match (self.showing(), self.plot_view()) {
            (Showing::Plot(_), Some(plot)) => plot.read(cx).focus.clone(),
            _ => self.focus.clone(),
        }
    }

    /// The readers of the file at `origin`, not started until their `Start` says so.
    fn readers(
        &self,
        origin: &Origin,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> replace_ui::Readers {
        self.preparing_readers(origin, None, None, window, cx)
    }

    fn preparing_readers(
        &self,
        origin: &Origin,
        pending: Option<conversion_ui::ReaderRoute>,
        backing: Option<Arc<crate::scratch::Scratch>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> replace_ui::Readers {
        let (lease, released) = crate::release::lease();
        let lease = match backing {
            Some(backing) => lease.retaining(backing),
            None => lease,
        };
        let (analyst, updates, start) = crate::analysis::prepare(
            origin.path.clone(),
            origin.hints.clone(),
            self.config.analysis,
            lease.clone(),
        );
        // Dropping this task drops the receiver, which is half of what tells
        // the thread that nobody is waiting for it any more.
        //
        // It is spawned against the window rather than the application because
        // letting go of a texture needs one: gpui takes the window being
        // updated out of its own list, so an image released without naming it
        // stays in that window's atlas.
        let pump = cx.spawn_in(window, async move |shell, cx| {
            while let Ok(update) = updates.recv().await {
                tracing::trace!(target: "argand::ui_latency",
                    age_us = update.prepared_at.elapsed().as_micros(), "analysis delivery received");
                if shell
                    .update_in(cx, |shell, window, cx| {
                        match &pending {
                            Some(route) => shell.receive_conversion_reader(route, update, window, cx),
                            None => shell.receive(update, window, cx),
                        }
                    })
                    .is_err()
                {
                    // The window has gone; so has anything to tell.
                    break;
                }
            }
        });

        replace_ui::Readers {
            analyst,
            pump,
            start,
            lease,
            released,
        }
    }

    /// Scan the file for its minimap, showing the scan's previews unless `quiet`.
    pub(super) fn start_minimap(
        &mut self,
        quiet: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(file) = &mut self.file else { return };
        let document = &file.state.document;
        // The file's own description, which edits leave unchanged.
        let source = match &file.editing {
            Some(editing) => Some(editing.file().source_file()),
            None => document.meta().map(|meta| argand_io::write::SourceFile {
                meta: meta.clone(),
                hints: document.origin().hints.clone(),
                stamp: document.stamp(),
                encoding: None,
            }),
        };
        let Some(source) = source else { return };
        let updates = crate::minimap::start(source, file.lease.clone());
        file._minimap_updates = Some(cx.spawn_in(window, async move |shell, cx| {
            while let Ok(update) = updates.recv().await {
                // A minimap already shown stays until the one replacing it is complete.
                if quiet && update.as_ref().is_ok_and(|snapshot| !snapshot.complete) {
                    continue;
                }
                if shell
                    .update_in(cx, |shell, _, cx| {
                        shell.receive_minimap(update, cx);
                    })
                    .is_err()
                {
                    break;
                }
            }
        }));
    }

    fn receive_minimap(
        &mut self,
        update: anyhow::Result<Arc<crate::minimap::Snapshot>>,
        cx: &mut Context<Self>,
    ) {
        let Some(file) = &mut self.file else { return };
        if file.state.document.is_changed() {
            return;
        }
        if update.is_err()
            && let Some(editing) = &mut file.editing
        {
            editing.fail_statistics(argand_edit::SourceId(0));
        }
        // The opened file can be edited out of the capture, and then its scan says nothing about it.
        let read = file
            .editing
            .as_ref()
            .is_none_or(|editing| editing.source_files().first().is_some_and(Option::is_some));
        match update {
            Ok(snapshot) => {
                file.state.document.minimap_ready(&snapshot);
                if let Some(editing) = &mut file.editing {
                    editing.set_envelope(argand_edit::SourceId(0), snapshot.clone());
                }
                self.waveform = Some(Arc::new(waveform::Waveform::new(snapshot)));
                if self
                    .editing()
                    .is_some_and(|editing| !editing.is_untouched())
                {
                    self.refresh_waveform();
                }
            }
            // A scan of a file the capture no longer reads says nothing about the minimap shown.
            Err(error) if !read => {
                tracing::debug!(%error, "minimap of a file no longer read failed");
            }
            Err(error) => {
                tracing::warn!(%error, "minimap unavailable");
                file.state.document.note_failure(&error);
                // A changed file keeps the minimap of the file as it was opened.
                if !file.state.document.is_changed() {
                    file.state.document.minimap_failed(format!("{error:#}"));
                    self.waveform = None;
                }
            }
        }
        cx.notify();
    }

    /// Note the size the plot was laid out at, and ask for a picture that
    /// size.
    ///
    /// Called only when the size actually changed, so a window merely being
    /// redrawn asks for nothing.
    fn resize(&mut self, plot: PlotSize, cx: &mut Context<Self>) {
        const RESIZE_SETTLE: std::time::Duration = std::time::Duration::from_millis(120);
        tracing::debug!(
            width = plot.width,
            height = plot.height,
            "the plot was laid out"
        );
        let width_changed = self.plot.is_none_or(|old| old.width != plot.width);
        if self.plot.is_none_or(|old| old.height != plot.height) {
            self.frequency_scheme = None;
        }
        self.plot = Some(plot);
        if width_changed {
            self.time_scheme = None;
            self.tick_pan = None;
            self.bound_view_for_layout(cx);
        }
        let now = Instant::now();
        let continuous = self.texture.is_some()
            && self
                .last_resize_at
                .is_some_and(|at| now.saturating_duration_since(at) < RESIZE_SETTLE);
        self.last_resize_at = self.texture.is_some().then_some(now);
        if continuous {
            self.resize_analysis_task = Some(cx.spawn(async move |shell, cx| {
                cx.background_executor().timer(RESIZE_SETTLE).await;
                let _ = shell.update(cx, |shell, _| {
                    shell.resize_analysis_task = None;
                    shell.ask_for_a_picture();
                });
            }));
        } else {
            self.ask_for_a_picture();
        }
        cx.notify();
    }

    /// What the axes span, which is what the file says it holds.
    ///
    /// `None` until the file has been opened. The extents come from the file
    /// rather than from a finished analysis so that the labels can be measured,
    /// and the plot sized, before the first transform runs.
    fn hold_frequency_unit(
        &mut self,
        owner: FrequencyEdit,
        unit: Option<argand_core::frequency::FrequencyUnit>,
    ) {
        let Some(document) = self.file.as_ref().map(|file| file.id) else {
            return;
        };
        let unit = unit.unwrap_or_else(|| self.frequency_unit());
        self.frequency_edit_serial += 1;
        self.frequency_hold = Some(FrequencyHold {
            owner,
            document,
            token: self.frequency_edit_serial,
            unit,
        });
    }

    fn release_frequency_unit(&mut self, expected: FrequencyHold, cx: &mut Context<Self>) {
        if self.frequency_hold != Some(expected) {
            return;
        }
        self.frequency_hold = None;
        // Reselect for the geometry accepted while editing, rather than the old pan scheme.
        self.frequency_scheme = None;
        cx.notify();
    }

    fn frequency_hold_for(&self, owner: FrequencyEdit) -> Option<FrequencyHold> {
        self.frequency_hold.filter(|hold| hold.owner == owner)
    }

    pub(super) fn frequency_unit(&self) -> argand_core::frequency::FrequencyUnit {
        use argand_core::frequency::FrequencyUnit;
        if let Some(hold) = self.frequency_hold {
            return hold.unit;
        }
        if let Some(unit) = self
            .frequency_scheme
            .and_then(|scheme| scheme.frequency_unit())
        {
            return unit;
        }
        let Some(meta) = self
            .file
            .as_ref()
            .and_then(|file| file.state.document.meta())
        else {
            return FrequencyUnit::Hz;
        };
        let (low, high) = self.frequency.hertz(meta.frequency_span());
        let offset = self.frequency_offset();
        let pixels = self.plot.map_or(1, |plot| plot.height.max(1));
        FrequencyUnit::coordinates(low + offset, high + offset, (high - low) / pixels as f64)
    }

    fn extents(&self) -> Option<axes::Extents> {
        let meta = self.file.as_ref()?.state.document.meta()?;
        Some(axes::Extents {
            frequency_unit: self.frequency_unit(),
            orientation: self.session.orientation,
            time: crate::navigation::time_ruler::Ruler {
                start: self.absolute_start(),
                mode: self.session.time_ruler,
                view: self.view?,
                total: meta.len_samples,
            },
            seconds: self.view?.seconds(meta.sample_rate),
            hertz: self.frequency.hertz(meta.frequency_span()),
            frequency_offset: self.frequency_offset(),
        })
    }

    /// Ask the analysis thread for the picture the window can currently show.
    ///
    /// Silent when the file has not opened yet or the panel has not been laid
    /// out: both arrive on their own, and each one calls back here.
    pub(super) fn ask_for_a_picture(&mut self) {
        self.resize_analysis_task = None;
        // A changed file would be drawn as another one; the held picture stays.
        if self.capture_changed() {
            return;
        }
        let Some(file) = self.file.as_ref() else {
            return;
        };
        let Some(request) = self.request(&file.state.document) else {
            return;
        };
        let frequency = self.extents().map(|extents| extents.hertz);
        let Some(file) = self.file.as_mut() else {
            return;
        };
        file.state.document.requested_range(request.range);
        if !file.state.analyst.request_view(request, frequency) {
            tracing::warn!("the analysis thread has stopped; nothing more will be drawn");
        }
    }

    /// What to ask for: this file, at this size, with the settings from
    /// `argand.toml`.
    fn request(&self, document: &Document) -> Option<AnalysisRequest> {
        let meta = document.meta()?;
        let plot = self.plot?;
        let mut request = self
            .settings
            .analysis_request(meta, plot.width, plot.height);
        request.range = self.view?.range();
        request.waveform_columns = None;
        Some(request)
    }

    /// Put the newest picture on the GPU and release the one it replaces.
    fn upload(&mut self, window: &mut Window, cx: &mut gpui_kit::App) {
        self.release_deep_preview(window, cx);
        let started = Instant::now();
        let fresh = self
            .file
            .as_ref()
            .and_then(|file| file.state.document.analysis())
            .and_then(|analysis| {
                spectrogram::texture(&analysis.spectrogram, self.session.orientation)
            });
        let stale = std::mem::replace(&mut self.texture, fresh);
        retire(self.plot_view(), stale, window, cx);
        tracing::trace!(target: "argand::ui_latency", elapsed_us = started.elapsed().as_micros(),
            "texture prepared");
    }

    /// Let go of whatever picture is on the GPU, leaving nothing to draw.
    fn release(&mut self, window: &mut Window, cx: &mut gpui_kit::App) {
        self.waveform = None;
        self.waveform_settle_task = None;
        self.resize_analysis_task = None;
        self.last_resize_at = None;
        self.waveform_image.clear(window, cx);
        self.release_picture(window, cx);
    }

    /// Let go of the spectrogram pictures on the GPU, keeping the minimap.
    fn release_picture(&mut self, window: &mut Window, cx: &mut gpui_kit::App) {
        self.release_backdrop(window, cx);
        self.release_deep_preview(window, cx);
        let stale = self.texture.take();
        retire(self.plot_view(), stale, window, cx);
    }

    /// Record where the window is and what state it is in.
    fn remember(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.writer.is_none() {
            return;
        }
        // The rectangle comes from `WindowBounds`, which is the one that
        // carries the size to restore *to* rather than the screen a maximized
        // window currently covers.
        //
        // The state cannot come from that variant alone. Each backend answers
        // with only the variants it tracks: X11 returns `Maximized` or
        // `Windowed` and never `Fullscreen`, macOS returns `Fullscreen` or
        // `Windowed` and never `Maximized`. Reading the variant alone would
        // record a fullscreen X11 window, or a maximized macOS one, as
        // ordinary. Every backend reports what it omits through one of the two
        // predicates, so both are asked.
        let bounds = window.window_bounds();
        let window_state =
            if window.is_fullscreen() || matches!(bounds, WindowBounds::Fullscreen(_)) {
                WindowState::Fullscreen
            } else if window.is_maximized() || matches!(bounds, WindowBounds::Maximized(_)) {
                WindowState::Maximized
            } else {
                WindowState::Normal
            };
        let display_uuid = window
            .display(cx)
            .and_then(|display| stable_display_uuid(display.as_ref()));
        let report = WindowReport {
            geometry: from_bounds(bounds.get_bounds()),
            state: window_state,
            display_uuid,
            visible: window.is_visible(),
        };
        match self.window_reports.observe(report) {
            ReportAction::Commit(placement) => {
                self.window_settling = None;
                self.commit_placement(placement);
            }
            ReportAction::Settle(generation) => self.settle_placement(generation, window, cx),
        }
    }

    fn settle_placement(&mut self, generation: u64, window: &Window, cx: &mut Context<Self>) {
        self.window_settling = Some(cx.spawn_in(window, async move |shell, cx| {
            cx.background_executor()
                .timer(WindowReports::SETTLING)
                .await;
            let _ = shell.update_in(cx, |shell, _, _| {
                if !shell.window_reports.is_current(generation) {
                    return;
                }
                shell.window_settling = None;
                if let Some(placement) = shell.window_reports.settle(generation) {
                    shell.commit_placement(placement);
                }
            });
        }));
    }

    fn commit_placement(&mut self, placement: Placement) {
        if let Some(geometry) = placement.geometry {
            self.session.geometry = Some(geometry);
        }
        self.session.window_state = placement.state;
        self.session.display_uuid = placement.display_uuid;
        self.save();
    }
}

impl Drop for Shell {
    fn drop(&mut self) {
        self.window_settling = None;
        if let Some(placement) = self.window_reports.flush() {
            self.commit_placement(placement);
        }
    }
}

impl Shell {
    /// Bind the app-level actions to this window's shell.
    ///
    /// Updates go through the weak shell inside its own window; a closed
    /// window or a dropped shell makes the action a no-op.
    fn bind_choose_file(
        shell: WeakEntity<Self>,
        owner: gpui_kit::AnyWindowHandle,
        cx: &mut gpui_kit::App,
    ) {
        // Overlays have their own focus path. Close still belongs to the window
        // that registered this shell, and always uses its unsaved/conversion guard.
        cx.on_action({
            let shell = shell.clone();
            move |_: &chrome::CloseWindow, cx| {
                if cx.active_window() != Some(owner) {
                    cx.propagate();
                    return;
                }
                cx.stop_propagation();
                let shell = shell.clone();
                cx.defer(move |cx| Self::close_owning_window(shell, owner, cx));
            }
        });
        // Popup focus sits outside the shell subtree; defer until dispatch releases the window.
        command::bind::<ChooseFile>(shell.clone(), cx, Self::choose_file);
        command::bind::<Save>(shell.clone(), cx, Self::save_over);
        command::bind::<SaveAs>(shell.clone(), cx, |shell, window, cx| {
            shell.save_as(false, window, cx)
        });
        command::bind::<ConvertCapture>(shell.clone(), cx, Self::convert_dialog);
        command::bind::<SaveSelectionAs>(shell.clone(), cx, |shell, window, cx| {
            shell.save_as(true, window, cx)
        });
        cx.on_action({
            let shell = shell.clone();
            move |_: &UseRecommendedRange, cx| {
                let shell = shell.clone();
                cx.defer(move |cx| {
                    let _ = shell.update_in(cx, |shell, _, cx| shell.use_recommended_range(cx));
                });
            }
        });
        command::bind::<EditReference>(shell.clone(), cx, Self::open_reference);
        command::bind::<EditAnalysis>(shell, cx, Self::deferred_edit_analysis);
    }

    fn close_owning_window(
        shell: WeakEntity<Self>,
        owner: gpui_kit::AnyWindowHandle,
        cx: &mut gpui_kit::App,
    ) {
        let _ = shell.update_in(cx, |shell, window, cx| {
            if window.window_handle() != owner {
                return;
            }
            shell.request_close(window, cx);
        });
    }

    /// Adapter for [`Self::bind_choose_file`]: carries the action the
    /// deferred dispatch already knows into [`Self::edit_analysis`].
    fn deferred_edit_analysis(shell: &mut Shell, window: &mut Window, cx: &mut Context<Self>) {
        shell.edit_analysis(&EditAnalysis, window, cx);
    }

    fn choose_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.conversion_active() {
            return;
        }
        self.dismiss_application_menu(window, cx);
        self.close_hints(cx);
        // The release happens over the dialog, so nothing held now may stay pressed.
        self.interrupt_plot(cx);
        window.focus(&self.focus_target(cx), cx);
        cx.notify();
        Self::choose(&cx.entity().downgrade(), window, cx);
    }

    /// Ask the desktop for a file, and open whatever comes back.
    ///
    /// The dialog is the platform's own -- the file chooser portal on Linux,
    /// the native panel on Windows and macOS -- so it looks and behaves like
    /// every other one on the desktop, and nothing here has to be drawn.
    ///
    /// A file chosen this way is opened on what it says about itself. A
    /// headerless capture has nothing to say, so it fails and says how; the
    /// recent list is what carries hints back for the next time.
    fn choose(view: &WeakEntity<Self>, window: &mut Window, cx: &mut gpui_kit::App) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        let view = view.clone();
        window
            .spawn(cx, async move |cx| {
                // A cancelled dialog, a platform without one, and a dialog that
                // failed all mean the same thing here: no file was chosen.
                let Ok(Ok(Some(paths))) = chosen.await else {
                    return;
                };
                let Some(path) = paths.into_iter().next() else {
                    return;
                };
                let _ = view.update_in(cx, |shell, window, cx| {
                    shell.open(Origin::new(path), window, cx);
                });
            })
            .detach();
    }

    /// The recent list as a menu shows it: a name to read, and everything it
    /// takes to open the file again.
    ///
    /// The hints are what make the entry worth storing. A headerless capture
    /// opened once as `iq_i16@2M` cannot be reopened from its path alone, so
    /// choosing it here does not ask for those flags a second time.
    fn recent_entries(&self) -> Vec<(String, Origin)> {
        let recent = self.recent_files.visible();
        let labels = crate::recent::labels(&recent);
        recent
            .iter()
            .zip(labels)
            .map(|(entry, label)| {
                let origin = Origin {
                    path: entry.path.clone(),
                    hints: entry.hints.to_open_hints(),
                };
                (label, origin)
            })
            .collect()
    }

    fn file_name(&self) -> String {
        let Some(file) = self.file.as_ref() else {
            return String::new();
        };
        let name = file.unsaved.as_ref().map_or_else(
            || file.state.document.origin().name(),
            |unsaved| unsaved.name.clone(),
        );
        if file.unsaved.is_some()
            || file
                .editing
                .as_ref()
                .is_some_and(crate::editing::Editing::is_dirty)
        {
            format!("• {name}")
        } else {
            name
        }
    }

    fn title_bar(
        &self,
        corners: Corners<Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = chrome::TitlePalette::for_window(window, cx);
        let bar = if cfg!(target_os = "linux") {
            div()
                .id("title-bar")
                .flex()
                .items_center()
                .h(gpui_kit::component::TITLE_BAR_HEIGHT)
                .pl_3()
                .rounded_tl(corners.top_left)
                .rounded_tr(corners.top_right)
                .border_b_1()
                .border_color(palette.border)
                .bg(palette.background)
                .text_color(palette.foreground)
                .on_double_click(|_, window, _| window.zoom_window())
                .on_mouse_down_out(cx.listener(|shell, _, _, _| shell.title_drag_pending = false))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|shell, event: &gpui_kit::MouseDownEvent, window, _| {
                        shell.title_drag_pending =
                            chrome::overlay_window_area(window).contains(&event.position);
                    }),
                )
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|shell, _, _, _| shell.title_drag_pending = false),
                )
                .on_mouse_move(
                    cx.listener(|shell, event: &gpui_kit::MouseMoveEvent, window, _| {
                        if event.pressed_button != Some(MouseButton::Left) {
                            shell.title_drag_pending = false;
                        } else if std::mem::take(&mut shell.title_drag_pending) {
                            window.start_window_move();
                        }
                    }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .flex_1()
                        .h_full()
                        .on_mouse_down(MouseButton::Right, |event, window, _| {
                            window.show_window_menu(event.position)
                        })
                        .min_w_0()
                        .child(self.title_contents(window, cx)),
                )
                .child(chrome::controls(
                    corners.top_right,
                    self.focus.clone(),
                    window,
                    cx,
                ))
                .into_any_element()
        } else {
            TitleBar::new()
                .bg(palette.background)
                .border_color(palette.border)
                .text_color(palette.foreground)
                .child(self.title_contents(window, cx))
                .into_any_element()
        };
        // A press on the title bar closes the settings hint and still reaches the control there.
        div()
            .flex_shrink_0()
            .capture_any_mouse_down(cx.listener(|shell, _, window, cx| {
                shell.cancel_status_select(window, cx);
                // The press reaches a selection segment after this, which must not open the panel again.
                shell.press_closed_selection = shell.selection_hint.read(cx).is_open();
                shell.close_hints(cx);
            }))
            .child(bar)
    }

    fn title_contents(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let leading = if cfg!(target_os = "macos") {
            px(80.)
        } else {
            px(12.)
        } + if !cfg!(target_os = "linux") && window.is_fullscreen() {
            window.rem_size() * 0.75
        } else {
            px(0.)
        };
        let controls = if cfg!(target_os = "macos") {
            px(0.)
        } else {
            gpui_kit::component::TITLE_BAR_HEIGHT * 3.
        };
        let about_width = about_ui::button_width(window, cx) + window.rem_size() * 0.25;
        let margin = (leading + app_menu_ui::toolbar_width(window, cx, self.view.is_some()))
            .max(controls + about_width)
            + window.rem_size() * 0.75;
        div()
            .flex()
            .items_center()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(
                div()
                    .w(margin - leading)
                    .flex_shrink_0()
                    .child(self.toolbar(window, cx)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .text_sm()
                    .text_center()
                    .child(self.file_name()),
            )
            .child(
                div()
                    .w(margin - controls)
                    .flex_shrink_0()
                    .flex()
                    .justify_end()
                    .pr_1()
                    .child(app_menu_ui::title_control(
                        "title-about-control",
                        self.about_button(cx),
                    )),
            )
    }

    fn content(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .when(!matches!(self.showing(), Showing::Plot(_)), |content| {
                content.child(
                    div()
                        .h_12()
                        .flex_shrink_0()
                        .border_b_1()
                        .border_color(cx.theme().border),
                )
            })
            .child(self.middle(window, cx))
    }

    /// What fills the middle of the window.
    ///
    /// Decided in one place and drawn in another, so that neither has to hold
    /// the other's conditions: four states, and each of them one element.
    fn middle(&self, window: &Window, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        let notice = |text: String, color| {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .px_4()
                .text_color(color)
                .child(text)
                .into_any_element()
        };

        match self.showing() {
            Showing::Plot(_) => match self.plot_view() {
                Some(plot) => div()
                    .flex()
                    .flex_col()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(plot.clone())
                    .children(self.reference_control(cx))
                    .into_any_element(),
                None => div().flex_1().min_h_0().into_any_element(),
            },
            // Physical labels need the metadata; their boundaries can appear immediately.
            Showing::Opening => div()
                .flex_1()
                .min_h_0()
                .relative()
                .when_some(self.analysis_status(), |area, status| {
                    area.child(div().absolute().bottom_2().right_2().max_w_full().child(
                        plot::plot_ui::analysis_notice(
                            status,
                            self.external_tooltips_allowed(cx),
                            cx,
                        ),
                    ))
                })
                .p_1()
                .pr(px(52.0))
                .pb(px(24.0))
                .child(
                    div()
                        .size_full()
                        .border_r_1()
                        .border_b_1()
                        .border_color(cx.theme().muted_foreground),
                )
                .into_any_element(),
            Showing::Nothing => self.start_page(window, cx).into_any_element(),
            Showing::Failed(reason) => notice(reason, cx.theme().danger),
        }
    }

    fn recent_button(
        entry: crate::session::Recent,
        label: String,
        index: usize,
        width: Pixels,
        tooltips_allowed: bool,
        cx: &mut Context<Self>,
    ) -> Button {
        let directory = entry
            .path
            .parent()
            .map(|dir| dir.display().to_string())
            .filter(|dir| !dir.is_empty())
            .unwrap_or_default();
        // The hint names the file over its whole folder, which the label may have elided.
        let hint = entry
            .path
            .file_name()
            .map_or_else(|| label.clone(), |name| name.to_string_lossy().into_owned());
        let mut button = Button::new(("start-recent", index))
            .ghost()
            .small()
            .h_6()
            .max_w(width)
            .px_2()
            .justify_start()
            .cursor_pointer()
            .child(
                div()
                    .max_w(width - px(24.))
                    .flex()
                    .gap_2()
                    .child(
                        div()
                            .w_6()
                            .flex_shrink_0()
                            .text_color(cx.theme().muted_foreground)
                            .child(
                                crate::app_menu::digit(index)
                                    .map(crate::numbers::number)
                                    .unwrap_or_default(),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .line_clamp(1)
                            .text_ellipsis_middle()
                            .child(label.clone()),
                    ),
            )
            .on_click(cx.listener(move |shell, _, window, cx| {
                shell.open(
                    Origin {
                        path: entry.path.clone(),
                        hints: entry.hints.to_open_hints(),
                    },
                    window,
                    cx,
                );
            }));
        if tooltips_allowed {
            button.interactivity().tooltip(move |_, cx| {
                let action = crate::app_menu::digit(index)
                    .map(|_| Box::new(OpenRecent { index }) as Box<dyn Action>);
                recent_hint(
                    hint.clone(),
                    directory.clone(),
                    action,
                    "StartPage",
                    width,
                    cx,
                )
            });
        }
        button
    }

    fn start_page(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let recent = self.recent_files.visible();
        let labels = crate::recent::full_labels(&recent);
        let width = window.viewport_size().width - px(96.);
        let empty = recent.is_empty();
        let list_height = cx.theme().font_size * (recent.len() as f32 * 1.75 - 0.25).max(0.);
        let mut chooser = Button::new("start-open")
            .ghost()
            .small()
            .h_6()
            .px_2()
            .max_w(width)
            .justify_start()
            .cursor_pointer()
            .label("Open a signal file…")
            .on_click(|_, window, cx| window.dispatch_action(Box::new(ChooseFile), cx));
        if self.external_tooltips_allowed(cx) {
            chooser.interactivity().tooltip(move |_, cx| {
                shortcut_tooltip(
                    "Open a signal file".to_owned(),
                    Some(Box::new(ChooseFile)),
                    "Shell",
                    width,
                    cx,
                )
            });
        }
        div()
            .id("start-page")
            .map(gpui_kit::TestSupportExt::test_support)
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .p_4()
            .child(
                div()
                    .id("start-block")
                    .map(gpui_kit::TestSupportExt::test_support)
                    .max_w(width)
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .when(!empty, |page| {
                        page.child(
                            div()
                                .flex_shrink_0()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child("Recent files"),
                        )
                        .child(
                            div()
                                .id("start-links")
                                .max_w(width)
                                .h(list_height)
                                .min_h_0()
                                .overflow_y_scroll()
                                .on_scroll(cx.listener(|shell, _, _, cx| {
                                    // Native wheel dismissal leaves pending hover timers alive.
                                    // Retire their builders through the shared frame teardown.
                                    shell.suppress_external_tooltips();
                                    cx.notify();
                                }))
                                .flex()
                                .flex_col()
                                .items_start()
                                .gap_1()
                                .children(recent.into_iter().zip(labels).enumerate().map(
                                    |(index, (entry, label))| {
                                        Self::recent_button(
                                            entry,
                                            label,
                                            index,
                                            width,
                                            self.external_tooltips_allowed(cx),
                                            cx,
                                        )
                                    },
                                )),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child("or"),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .flex_shrink_0()
                            // Match the recent row's number column and gap; button padding is shared.
                            .when(!empty, |row| row.pl_8())
                            .child(chooser),
                    ),
            )
    }

    fn analysis_status(&self) -> Option<(String, Option<MetadataHint>)> {
        if self.capture_changed() {
            return None;
        }
        self.file
            .as_ref()?
            .state
            .document
            .status()
            .presentation(self.ready_status_dismissed)
    }

    /// Which of the four the window is in.
    fn showing(&self) -> Showing {
        let Some(file) = self.file.as_ref() else {
            return Showing::Nothing;
        };
        if let Status::Failed(reason) = file.state.document.status()
            && file.state.document.analysis().is_none()
        {
            return Showing::Failed(reason.clone());
        }
        match self.extents() {
            Some(extents) => Showing::Plot(extents),
            None => Showing::Opening,
        }
    }
}

/// What the middle of the window has to show.
enum Showing {
    /// No file has been opened.
    Nothing,
    /// A file is being opened and has not described itself yet.
    Opening,
    /// A file that could not be read, and why.
    Failed(String),
    /// The picture and the axes around it.
    Plot(axes::Extents),
}

/// Observe presses left to the standard frame without taking over resizing.
struct FrameObserver;

impl Render for FrameObserver {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

impl gpui_kit::base::RootPlugin for FrameObserver {
    fn decorate(
        &self,
        surface: gpui_kit::AnyElement,
        _: &Root,
        _: &mut Window,
        _: &mut gpui_kit::App,
    ) -> impl IntoElement {
        chrome::observe_frame(
            surface,
            chrome::overlay_window_area,
            Shell::dismiss_frame_overlays,
        )
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frequency_unit = self.frequency_unit();
        if let Some(file) = &mut self.file {
            file.state.document.set_frequency_unit(frequency_unit);
        }
        self.prepare_statistics(window, cx);
        if self.upload_pending {
            self.upload_pending = false;
            self.upload(window, cx);
        }
        self.prepare_backdrop(window, cx);
        self.prepare_deep_preview(window, cx);
        // Rebuilt every frame, so the plot never paints an image retired since the last one.
        let snapshot = self.plot_snapshot(cx);
        if let Some(plot) = self.plot_view() {
            plot.update(cx, |plot, _| plot.snapshot = snapshot);
        }
        let corners = gpui_kit::component::window_corner_radii(window, cx);
        let free = chrome::overlay_area(window);
        // The hint leaves the title bar live as well as the frame's edges.
        let title = (gpui_kit::component::TITLE_BAR_HEIGHT - free.origin.y).max(px(0.));
        let hint_area = gpui_kit::Bounds::new(
            free.origin + gpui_kit::point(px(0.), title),
            gpui_kit::size(free.size.width, (free.size.height - title).max(px(0.))),
        );
        let content =
            div()
                .size_full()
                .flex()
                .flex_col()
                .font_family(cx.theme().font_family.clone())
                .text_color(cx.theme().foreground)
                .id("shell")
                .track_focus(&self.focus)
                .key_context(if self.file.is_none() {
                    "Shell StartPage"
                } else {
                    "Shell"
                })
                .on_modifiers_changed(cx.listener(|_, _, _, cx| cx.notify()))
                .on_action(cx.listener(Self::toggle_application_menu))
                .on_action(command::listener(cx, Self::show_about))
                .on_action(cx.listener(Self::open_recent))
                .on_action(command::listener(cx, Self::edit_analysis))
                .on_action(command::listener(cx, Self::edit_reference))
                .on_action(cx.listener(|shell, _: &UseRecommendedRange, _, cx| {
                    shell.use_recommended_range(cx)
                }))
                // An open analysis hint keeps the keyboard until it closes.
                .on_action(cx.listener(|shell, _: &FocusNext, window, cx| {
                    if !shell.analysis_hint.read(cx).is_open() {
                        window.focus_next(cx);
                    }
                }))
                .on_action(cx.listener(|shell, _: &FocusPrevious, window, cx| {
                    if !shell.analysis_hint.read(cx).is_open() {
                        window.focus_prev(cx);
                    }
                }))
                // A capture dropped anywhere on the window opens, which is where a
                // person aims when the window is showing the wrong file.
                .on_drop(cx.listener(|shell, dropped: &ExternalPaths, window, cx| {
                    if let Some(path) = dropped.paths().first() {
                        shell.open(Origin::new(path.clone()), window, cx);
                    }
                }))
                .child(self.title_bar(corners, window, cx))
                .child(self.content(window, cx))
                .child(self.status_bar(corners, window, cx));
        let content = self.view_commands(content, cx);
        let content = self.edit_commands(content, cx);
        let menu_backdrop = self
            .application_menu
            .is_some()
            .then(|| self.application_menu_backdrop(free, window));
        div()
            .relative()
            .size_full()
            .child(content)
            .children(menu_backdrop)
            .children(self.conversion_cover(gpui_kit::Bounds::new(
                hint_area.origin,
                gpui_kit::size(
                    hint_area.size.width,
                    (hint_area.size.height - window.rem_size() * 1.5).max(px(0.)),
                ),
            )))
            .children(self.information_panel_backdrop(
                gpui_kit::Bounds::new(
                    hint_area.origin,
                    gpui_kit::size(
                        hint_area.size.width,
                        (hint_area.size.height - window.rem_size() * 1.5).max(px(0.)),
                    ),
                ),
                cx,
            ))
            .children(hints::backdrop(&self.selection_hint, hint_area, cx))
            .child(Self::plot_input_observer(cx.entity().downgrade()))
            .child(Self::pointer_presence(cx.entity().downgrade()))
    }
}

fn shortcut_tooltip(
    text: String,
    action: Option<Box<dyn Action>>,
    context: &'static str,
    width: Pixels,
    cx: &mut gpui_kit::App,
) -> gpui_kit::AnyView {
    hints::passive(cx, |_| {
        Tooltip::element(move |window, cx| {
            let shortcut = action.as_deref().and_then(|action| {
                shortcuts::zoom_keycap(action)
                    .or_else(|| Kbd::binding_for_action(action, Some(context), window))
            });
            shortcuts::tooltip_header(text.clone(), shortcut, cx)
                .id("shortcut-tooltip")
                .map(gpui_kit::TestSupportExt::test_support)
                .max_w(width.min(window.viewport_size().width - px(48.)))
        })
    })
}

fn metadata_hint_width(hint: &MetadataHint, window: &Window, cx: &gpui_kit::App) -> Pixels {
    let limit = px(320.).min(window.viewport_size().width - px(48.));
    [
        (hint.title, 0.875, FontWeight::SEMIBOLD),
        (hint.value.as_str(), 0.875, FontWeight::NORMAL),
        (hint.explanation.as_str(), 0.875, FontWeight::NORMAL),
    ]
    .into_iter()
    .flat_map(|(text, scale, weight)| {
        let style = gpui_kit::TextStyle {
            font_family: cx.theme().font_family.clone(),
            font_weight: weight,
            ..Default::default()
        };
        text.lines().map(move |line| {
            window
                .text_system()
                .shape_line(
                    line.to_owned().into(),
                    window.rem_size() * scale,
                    &[style.to_run(line.len())],
                    None,
                )
                .width
                .ceil()
        })
    })
    .fold(px(0.), Pixels::max)
    .min(limit)
}

/// The start page's own hint for one recent capture: its name over the
/// directory holding it, beside the digit that opens it.
fn recent_hint(
    name: String,
    directory: String,
    action: Option<Box<dyn Action>>,
    context: &'static str,
    width: Pixels,
    cx: &mut gpui_kit::App,
) -> gpui_kit::AnyView {
    hints::passive(cx, |_| {
        Tooltip::element(move |window, cx| {
            let shortcut = action
                .as_deref()
                .and_then(|action| Kbd::binding_for_action(action, Some(context), window));
            div()
                .id("recent-tooltip")
                .map(gpui_kit::TestSupportExt::test_support)
                .max_w(width.min(window.viewport_size().width - px(48.)))
                .flex()
                .flex_col()
                .gap_1()
                .child(shortcuts::tooltip_header(name.clone(), shortcut, cx))
                .child(
                    div()
                        .w_full()
                        .flex_shrink_0()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(directory.clone()),
                )
        })
    })
}

fn metadata_tooltip(hint: MetadataHint, cx: &mut gpui_kit::App) -> gpui_kit::AnyView {
    hints::passive(cx, |_| {
        Tooltip::element(move |window, cx| {
            if !hint.rows.is_empty() {
                return div()
                    .w(px(330.).min(window.viewport_size().width - px(48.)))
                    .py_1()
                    .text_sm()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .mb_1()
                            .child(hint.title),
                    )
                    .children(hint.rows.iter().map(|(label, value)| {
                        settings_ui::detail_row(label.clone(), value.clone(), cx)
                    }))
                    .child(
                        div()
                            .mt_1()
                            .pt_2()
                            .border_t_1()
                            .border_color(cx.theme().border)
                            .text_color(cx.theme().muted_foreground)
                            .child(hint.explanation.clone()),
                    )
                    .into_any_element();
            }
            // A definite content width lets wrapped lines contribute their full layout height.
            let width = metadata_hint_width(&hint, window, cx);
            div()
                .id("metadata-tooltip-content")
                .map(gpui_kit::TestSupportExt::test_support)
                .text_sm()
                .w(width)
                .whitespace_normal()
                .py_1()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .w_full()
                        .flex_shrink_0()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(hint.title),
                )
                .child(
                    div()
                        .w_full()
                        .flex_shrink_0()
                        .text_color(cx.theme().muted_foreground)
                        .child(hint.value.clone()),
                )
                .when(!hint.explanation.is_empty(), |tooltip| {
                    tooltip.child(
                        div()
                            .w_full()
                            .flex_shrink_0()
                            .text_color(cx.theme().muted_foreground)
                            .child(hint.explanation.clone()),
                    )
                })
                .into_any_element()
        })
    })
}

/// Hand uploaded pictures back to the toolkit, after the plot stops referencing them.
///
/// The only place images are retired. The plot's snapshot is cleared first, so
/// no later frame can paint one of them, and the shell's next render republishes
/// a snapshot built from what it still holds.
///
/// An uploaded image stays in the window's texture atlas until gpui is told to
/// let go of it. A spectrogram is the size of the plot and a resize produces
/// one per step, so saying nothing fills the atlas with pictures nobody can
/// see any more.
fn retire(
    plot: Option<&gpui_kit::Entity<crate::shell::plot::plot_view::PlotView>>,
    images: impl IntoIterator<Item = Arc<RenderImage>>,
    window: &mut Window,
    cx: &mut gpui_kit::App,
) {
    let mut images = images.into_iter().peekable();
    if images.peek().is_none() {
        return;
    }
    if let Some(plot) = plot {
        plot.update(cx, |plot, _| plot.snapshot = None);
    }
    retire_images(images.collect(), window, cx, || {});
}

/// Originating-window release shared by spectral and label images. Label-only
/// retirement calls this directly and cannot clear the analysis snapshot.
fn retire_images(
    images: Vec<Arc<RenderImage>>,
    window: &mut Window,
    cx: &mut gpui_kit::App,
    released: impl FnOnce() + 'static,
) {
    if images.is_empty() {
        released();
        return;
    }
    window.on_next_frame(move |window, _| {
        window.refresh();
        window.on_next_frame(move |window, cx| {
            for image in images {
                cx.drop_image(image, Some(window));
            }
            released();
            window.refresh();
        });
    });
    let _ = cx;
}

/// A laid-out rectangle in the pixels the display actually has.
///
/// The transform is sized in these rather than in logical pixels, so a column
/// of the spectrogram is a column of the screen whatever the display is scaled
/// to. [`axes::Frame::measure`] has already put both edges of the plot on
/// device pixels, so this rounding lands on a whole number rather than
/// choosing one.
fn device_size(plot: axes::Rect, scale: f32) -> PlotSize {
    let edge = |logical: f32| (logical * scale).round().max(0.0) as usize;
    PlotSize {
        width: edge(plot.width),
        height: edge(plot.height),
    }
}

#[cfg(test)]
#[path = "window_restoration_test.rs"]
mod window_restoration_tests;

#[cfg(test)]
#[path = "shell_analysis_hint_test.rs"]
mod analysis_hint_tests;

#[cfg(test)]
#[path = "shell_frame_observer_test.rs"]
mod frame_observer_tests;

#[cfg(test)]
#[path = "shell_start_page_test.rs"]
mod start_page_tests;

#[cfg(test)]
#[path = "test_context_test.rs"]
mod test_context_tests;

#[cfg(test)]
include!("document_support_test.rs");

#[cfg(test)]
#[path = "shell_ready_status_test.rs"]
mod ready_status_tests;
