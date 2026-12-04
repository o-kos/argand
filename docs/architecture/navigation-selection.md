# Navigation and selection

Physical coordinates, plot navigation and selection presentation. Read this before changing gestures, axis layout or typed selection.

## Time navigation (#30)

`navigation/mod.rs` owns bounded sample ranges and held-grid level lookup without GPUI.
The shell starts every opened file at its full sample range, clamps its span to
one FFT or the shorter capture, and sends range changes through the existing
cancellable mailbox. Size and style changes retain their previous cache semantics.
`shell/plot/navigation_ui.rs` routes spectrogram wheel pan/zoom to physical time by
default and frequency with Shift. Ctrl chooses zoom. Each ruler always routes
wheel input to its own axis. Middle-button and Space+left drag pan both axes on
the spectrogram and only the ruler's own axis. Left drags select as described
below. Keyboard commands and the View menu retain their explicit physical axes.
When a spectrum/ruler drag reaches a capture bound, that axis rebases its pointer
anchor to the bounded view. Further overshoot is discarded, so reversing direction
immediately moves away from the bound. Each axis rebases independently; a fitted
axis stays fixed, and minimap drag mapping retains its full-capture behavior.
An active middle-button or Space+left pan owns navigation until release. Incoming
wheel events are consumed without cancelling or redirecting that held gesture.
Ordinary wheel routing is unchanged when no pan is active.
Label remeasurement can widen a ruler while a gesture is held. Geometry-only
layout feedback preserves the gesture when the bounded time and frequency views
are unchanged. A changed axis length rebases its pan scale at the last input
position and requested view, independently of asynchronous snapshot rendering.
An actual bounds correction still cancels held gestures, as do capture and
analysis-settings changes.
Before a mouse-down reaches PlotView, Shell's capture-phase input observer copies
its current accepted extents and frequency view into the existing plot snapshot.
A new gesture therefore starts from authoritative navigation even when multiple
gestures arrive before the next Shell render. This refresh copies navigation
values only. Geometry and the snapshot's GPU resources remain unchanged, and the
normal Shell render still supplies the complete presentation snapshot.
`shell/plot/plot_ui.rs` immediately maps held spectral pictures into
the requested time interval and clips the spectrogram to its plot. Cursor levels
come from the displayed grid's own extents; uncovered time has no reported level.
The completed full-capture minimap updates the file hint's extrema independently
of spectral navigation; partial minimap previews never supply complete extrema.
At zoom ratios above 1024, the few visible source columns are cached as one-pixel-wide textures and drawn
with clipped bounds to avoid losing the viewport in large GPU f32 image coordinates.
`AxisKind::PreciseTime` extends the shared clock ladder with fractional seconds
for the GUI; CLI whole-second clock formatting remains unchanged.
Recent entries contain no time view; deserialization ignores legacy saved ranges. Each file opening starts with the full capture, even within the same run. Navigation gestures perform no filesystem writes.
The minimum span also reserves two floating-point ULPs per display column at
extreme sample counts (at least ten columns for keyboard pans). Width changes
reapply this floor before requesting analysis. Escape in the settings hint restores automatic view expansion; explicit navigation while it is open becomes the new view to restore.
Cursor time precision follows the visible time per pixel, up to nanoseconds.

Every analysis after a file's first one replaces a picture already shown, whether the
range moved or a transform setting changed (#108), and uses
`ProgressiveOptions::final_only` (`Requested::replacement` in `analysis/mod.rs`): sequential
sample reading, no sparse previews or intermediate pictures, and cancellation between
bounded batches. Only the first analysis of an opened file previews and refines, because
it has no picture to keep; an edit keeps its picture moved with the samples (#193). A settings change used to restart the preview sequence, which
replaced a complete picture with a coarse one and changed its brightness several times
in the peak-relative range mode. `analysis/progress.rs` forwards source hints and sends bounded, nonblocking
progress-only notifications from sequential reads every 50 ms. At most 128 frames fitting one configured memory/work-bounded batch use a
single FFT accumulator; larger workloads retain parallel frame groups. Navigation
textures use one logical column for a single FFT frame; multi-frame pictures retain
pixel-width time cells so toolkit filtering cannot blend different FFT frames.
The overview computes and shades identical adjacent time-cell overlaps once and
copies their pixels. Waveform columns still match the plot width. Spectrogram
textures replicate their edge texels and clip the padding at paint time to prevent
linear atlas sampling from bleeding neighbouring allocations into stretched images.
`shell/backdrop.rs` keeps one additional wider picture (CPU grid/image, GPU
texture) to fill only time uncovered by the foreground. It is scoped
to the displayed transform and file. It keeps the widest extent, upgrades a matching
preview on completion, and reports cursor levels only from completed backdrops.
A held preview can seed it when navigation interrupts initial analysis; it remains
an approximate visual placeholder. Style changes shade the retained grid in a
background task and coalesce the pending foreground delivery; both pictures change
style together after delivery-generation validation. Retention defers wider-picture
replacement and completion upgrades while that delivery is parked for shading, so
releasing a backdrop cannot discard a valid foreground result. Equivalent rounded-hop settings
retain it. Both
foreground and backdrop use bounded source-column textures above 1024x stretch.
This spectral navigation placeholder is separate from the full-capture minimap.

`axes::CursorGuides` paints transient Alt-held cursor-to-ruler lines and coordinate
badges from the requested physical extents, with precision based on device pixels. Badges use axis font metrics and remain
within the spectrum panel; they do not change layout or submit analysis. Modifier
and window-activation events repaint the shell, with current window modifier state
read during painting. Guides are absent outside the spectrum, during panning, with
an open menu or while the window is inactive. Frequency navigation is described in [Frequency navigation](navigation-selection.md#frequency-navigation-80).

Frequency ticks share fractional precision derived from the selected step in the
displayed unit, bounded by that unit's resolution. Fractional labels retain trailing
zeros, while integer labels have no decimal part. Localization precedes measurement
and collision checks for both fresh and retained schemes.

Shell selects one common frequency unit from the requested physical band and the
finest coordinate resolution per accepted device pixel. More than three fractional
digits selects the next smaller unit, with Hz as the floor. All visible frequency
values use this unit, including file/reference/sample-rate/carrier fields, widths
and auxiliary hints. Auxiliary measurements and exact metadata retain their own
precision, which can exceed three digits in that common unit. Formatting does not
change physical Hz, persistence, analysis, or source identity. CLI report and image
share an equivalent context; JSON and arguments retain physical Hz. The public
axis caption consumes the accepted TickScheme, including its retained unit, rather
than selecting a magnitude unit independently. Callers migrate from min/max
caption arguments to the scheme returned by tick_layout.

`axis::TickScheme` retains the selected frequency unit, division spacing and clock-format span while
panning. Frequency editing surfaces hold the common document unit across resize
until close/commit/cancel, so dirty text and every other displayed frequency keep
the same unit. Acquisition tokens prevent an old deferred close from releasing a
reopened editor. Closing the surface permits presentation-only reselection.
Zoom, file opening and corresponding axis-size changes release that scheme for fresh layout.
If wider labels collide after a pan, the grid remains stable and colliding label text
is omitted. Left/Right pan by one measured division; Ctrl+Left/Right by five.
`navigation::TickPan` accumulates divisions before sample rounding, preventing drift
for nonintegral samples per division; hitting either capture edge resets its origin.
On the spectrogram, Shift+wheel pans frequency and unmodified wheel pans time.
Ctrl+wheel zooms time and Ctrl+Shift+wheel zooms frequency. On a ruler, Shift
does not redirect wheel input from its own axis.

All time zoom keys use Control: Ctrl+Plus/Equals, Ctrl+Minus and Ctrl+0 (fit).
Alt guides use a three-logical-pixel stroke in the theme's paper colour with a
one-pixel core in its ink colour (#148). That is the same sequence as a badge (ink
fill inside a paper ring), black–white–black in the dark theme. The guides are
clipped to the plot, and the coordinate badges are slightly rounded. Guide colours
follow the interface theme, independent of the spectrogram palette. Badges (#141) wrap the digits' ink with
3 logical pixels on every side. A one-pixel ring in the paper colour (#148) surrounds
each badge so its edge stays visible over picture areas of its own shade. Rings are
painted before the guide lines, which therefore meet the badge fill without a gap. The bottom badge is centred on the bottom
ruler's text row, so its text shares the labels' row and clears the ruler line.
The right badge rotates−90° and is centered on the guide line and the right ruler's ink column, matching the bottom ruler's ink-row alignment. Clamping moves a badge only where the
panel has no room; `cursor_guides::badge_rects` holds the geometry.

## Time ruler modes (#81)

`navigation/time_ruler.rs` owns the toolkit-neutral clock/seconds/samples presentation.
`View > Time scale format` and the time-ruler context menu share the mode items; session version 7 remembers it, while older
sessions default to clock and file openings still reset the navigation range.
`AxisKind::Seconds` uses decimal second steps with matching fractional labels;
`AxisKind::Samples` uses integer decimal steps and exact integer-multiple labels
prefixed with `#`. The ruler receives native sample bounds so a complex sample
counts one I/Q pair. Held schemes use the selected ruler's units; keyboard pan
converts its step to samples once. Changing mode clears the held scheme, preserves
the view and performs no analysis request. The Alt time badge uses the same mode;
its sample index is computed relative to the integer view start and clamped to an
existing sample. Alt badge widths are measured from the current extent endpoints
with the same widest-digit font policy and selected tick-scheme precision; pointer
motion only changes centered text and position. The shell retains a lazy measurement
cache keyed by extents, selected schemes, plot geometry, display scale and font; it is accessed only
while Alt guides are visible. Numeric locale is immutable after startup.
Guide lines overlap the rounded
badge backgrounds, including across the gap below the spectral image.
Status-bar coordinates share the Alt badge formatter and follow both ruler units. CLI defaults and
CLI frequency axes are unchanged.

`numbers/mod.rs` formats GUI numbers with ICU/CLDR using the regional numeric locale
read by `numbers/system.rs` at startup. Top-level `Config::number_format` defaults
to `system` and accepts an explicit BCP 47 tag or C/POSIX. It has no visual editor
or session override. Configuration loads before numeric initialization, which
precedes session restoration and window creation; invalid locale strings reset
only this field to `system`. Numeric settings use the same formatter
and validate localized grouping when parsing. `LabelMeasure::localize` runs before
tick measurement; CLI implementations keep the default identity hook. GUI HMS
labels use colons between clock fields, and fractions use the locale decimal mark.
Time units are painted once at the right; space for all three captions is reserved
independently of the mode. In horizontal orientation switching the mode therefore
cannot resize the spectral image. In vertical orientation time formats change along-axis label occupancy, not the cross-axis gutter width (#266).
Unit hints use measured caption rectangles from the axis frame. The time hint
belongs to the ruler context-menu element so right-click handling is preserved;
the frequency hint occupies only its visible caption beside the minimap, not the frequency ticks. Hints observe the shell and report the current view span per physical device pixel, in adaptive physical time units and an independently selected frequency unit (Hz through GHz)
based on resolution magnitude, without redundant decimal zeros. Time resolutions at
or above 1 ms round to whole milliseconds (up to three decimal places in seconds);
smaller resolutions retain microsecond/nanosecond detail. Reference context reads
the current editable metadata history, including undo/redo and zero, rather than
the immutable capture metadata. Rulers keep an arrow while idle, including Space-held and selection-edge hover. Only an active new ruler selection shows the horizontal resize cursor on the bottom ruler or vertical resize cursor on the right ruler, until release, in either orientation. Active pans retain a closed hand and existing boundary gestures retain their resize cursors. Idle Space over the spectrogram retains its open hand. Spectrogram hover retains its crosshair and unit captions their arrow cursor. The frequency ruler supports frequency panning and zooming.
Machine-readable persistence and CLI number formatting do not use this module.

The time-ruler context menu retains its popup entity after closing (a toolkit
reference cycle, #144). `PlotView` tracks its DismissEvent explicitly, clears only the matching menu, and restores
the pointer from the owning window through the ordinary plot filter. This keeps
Alt guides and cursor feedback available without a mouse move after dismissal.

## Frequency navigation (#80)

Reference editing (#185) separates source-frequency coordinates from their
presentation. The document worker, retained grids and internal selected bands
keep the opened source's frequency basis. `Extents::frequency_offset` translates
only ruler labels, cursor/Alt readouts and typed selection values. The
offset is effective reference minus source reference. Selection widths and processing bins do not change.
The normalized viewport survives reference changes without an FFT request.
`selection_entry::Scale` applies the offset to edge formatting and removes it on
entry, leaving widths unchanged. The status-bar reference control shows the
effective physical reference. File information instead shows only the optional
read-only reference declared by the opened user file.

After a successful save rebind, the new file becomes the source basis. The held
foreground grid/image frequency bounds and selected band are translated by the
new source reference minus the previous source reference; their sample/bin
identity stays unchanged. Old worker deliveries remain gated by the reader swap.
The old wider/deep previews are retired through their existing owners.

`navigation/frequency.rs` owns a normalized, bounded frequency viewport independent of the time
range. Each file opening resets it. Its minimum span is one retained frequency
cell, with at most 2048 cells across the capture band and a physical-coordinate
precision floor for extreme centre frequencies. The document mailbox treats
frequency bounds as a display revision, never a new analysis generation.
`Overview::render_band` rebins overlapping native-bin/cache-cell intervals in the
value domain on the worker; full-band rendering retains its existing reduction
policy. Held textures, the wider backdrop and numeric level lookup use both time
and frequency extents. Frequency panning holds the tick scheme until zoom or a
height change. Shift+wheel pans frequency; Ctrl+Shift+wheel zooms it. The frequency
ruler supports middle/Space+left drag pan, wheel pan and Ctrl+wheel zoom. Frequency keyboard zoom uses
Ctrl+Shift+plus/minus and Ctrl+Shift+0; Up/Down and Ctrl+Up/Down pan one/five divisions. No navigation
state is persisted, and the full-capture minimap is independent of both viewports.

## Time selection (#178)

`argand_core::selection` holds `Selection { time, band }`: an optional
`SampleSpan` in whole samples (a complex sample counts once, so I and Q stay
together) and an optional `FrequencyBand` in physical hertz (#202).
The kinds and their later operations are phase 5 of `IMPLEMENTATION_PLAN.md`.
`PlotView::press` decides a gesture once per press. Space+left and middle drag pan
before selection handling. On the spectrogram, left selects time, Shift+left or
Ctrl+left selects a band and Ctrl+Shift+left selects a rectangle. Both rulers use left drag
to select their own physical axis. Alt+left adjusts existing nearest boundaries
before direct edge/interior grabs, and creates no gesture without a selected axis.
Shift, Ctrl and Ctrl+Shift on the spectrogram start their requested selection type before
grabs. Unmodified presses retain edge resizing and interior movement. The minimap
retains its existing time pan and edge-resize behavior. Changes to modifiers after
mouse-down never change the gesture's selected axes or operation. A pan remembers its
button (`pan_button`), because GPUI's `MouseMoveEvent::dragging` means the left
button only. A selection's boundaries come from `View::boundary` on the time
fraction, so it follows the time axis in both orientations and stops at the
visible edge beyond the plot. A press that moves less than 3 logical pixels is a
click and clears the selection; Escape on the focused plot clears it too
(`ClearSelection`). Space is tracked by key down and up on the plot surface and
forgotten on blur and in `end_gestures`; while it is held the spectrum shows an
open hand. A new ruler selection keeps its screen-axis directional cursor while a spectrogram selection keeps the crosshair. Shell keeps `selection`, clears it when a
file opens and never persists it; navigation and orientation changes keep it.
The snapshot carries it as view fractions (`View::fractions_of`); the spectrum
dims the picture outside it under the grid, black at 0.55 (`waveform::outside`, #219, the
owner's variant C), which shows it on a bright picture, and tints it with `blue_light` at 0.3,
which shows it on a dark one; the minimap only tints it (`waveform::time_band`, at least one
device pixel wide).

## Selection on the plot (#183)

A selection carries its readouts as badges over the plot (`axes::SelectionBadges`,
`axes/selection_badges.rs`), in the Alt badge look, one `AxisBadges` per selected axis, dimensioned
as on a drawing: each edge's badge just beyond the selection on one side, running from its
edge towards the other so the corners stay free for the other axis. Where the edges are too
close for both, a rectangle shows only that axis's extent, while a selection of one axis
(`Extent::alone`), whose badges meet no others, turns them outward past its edges. Edge badges
that have no room beyond the selection and, pressed inside, would cover the other side's
dimension line stand just past that line instead, at their edges, and give way to the extent
badge where they would meet it. Badges are settled one after another, time's first
(`selection_badges::settle`): an edge badge that would cover one already placed is dropped,
since only its place ties it to its edge, and an extent badge moves along its axis to the
nearest free place (`clear_of`), its dimension line following it. The
extent over the middle of the visible selection just beyond it on the other
(`selection_badges::Layout`), pressed back inside the plot where there is no room beyond it.
Time puts its start and end below the selection and its length above it, or left and right of
it in vertical orientation; a band or a rectangle puts its high and low edges left of it and its
width right of it, or above and below it with frequency running right. A selection that spans
the other axis therefore has its badges at the plot's edges. `time_ruler::Mode::counters` gives the time values
in the ruler's mode with at most three fractional digits, as the Alt
badges do, the clock with the fields the capture's own
length needs; `Scale::band_texts` gives the band's as numbers in the frequency ruler's unit, which
only the ruler names for its edges. The width uses the same document unit and
includes it in its badge input and selection-panel field. Bare input and last-digit
steps use the displayed unit; an explicit frequency suffix selects its own unit.
Width precision retains the coordinate family's hertz resolution.
The extent badge sits on a dimension line (`selection_badges::Dimension`),
a paper stroke around an ink core like the Alt guides, running from edge to edge of the
visible selection with an arrowhead at each edge in view. Where the badge and its arrowheads do
not fit between the edges, the arrowheads stand outside them pointing in, the line runs on past
them, and the badge stands beside the selection away from the other axis's extent
(`Layout::narrow_before`): time's before its start, a band's below it, or before it with
frequency running right, and on the other side without room there. A hidden edge has no badge;
badges stay inside the plot, painted over the grid and under the zoom pairs and the Alt guides,
and take only a left press (see [Typing a selection (#219)](navigation-selection.md#typing-a-selection-219)). Each edge's badge stands a little
farther from the selection (`EDGE_GAP`) and points at its edge with a tail drawn as one shape with
it, inside one paper ring: one side of the tail runs along the edge from the badge's corner there,
squared, to the selection, its base runs from the edge into the badge, and the ring's tip ends on
the selection, so two edges meeting at a corner keep their tails apart (`selection_badges::pointer`). A badge pressed against the
selection stands far enough from it that the badge input opened over it keeps one logical pixel
clear (`Extent::clear`, from `badge_entry::entry_size`). The status bar shows no selection.

`shell/plot/selection_gestures.rs` reshapes and moves a selection; each gesture is a `Selecting`, so
every place that ends a gesture ends these too. A left press without an explicit selection modifier within 4 logical
pixels of an edge grabs it (`Grab::Edges`): a time edge on the spectrum along the band's
extent and on the time ruler or minimap, a band edge on the spectrum along the time extent and on the
frequency ruler, both at a corner. The other edge is the anchor and the axis not grabbed is
kept (`Selecting::keep_time`, `keep_band`), so dragging past the other edge swaps them and an
edge laid on its partner leaves the selection as it was; a click on an edge changes nothing.
Inside the selection on the spectrum (`Grab::Inside`) a drag moves it whole
(`PlotView::moved_selection`), its length and width kept, held to the capture's time and band;
a click there clears it. Alt+press moves the nearer edge of each selected axis to the
pointer and keeps dragging it. On a ruler only its own selected axis moves. No
selected axis means no adjustment gesture. The pointer shows the resize cursor across the grabbed axis,
a diagonal at a corner, an open hand inside and a closed hand while moving
(`selection_gestures::grab_cursor`, `PlotView::hover_cursor`). Space and the middle button
still pan everywhere.

## Typing a selection (#219)

`navigation/selection_entry.rs` (toolkit-neutral) writes and reads a selection's six values
(`Field::{TimeStart, TimeEnd, TimeLength, BandLow, BandHigh, BandWidth}`) against a `Scale`
the shell gives (`Shell::entry_scale`), which the badges' own texts come from too, so the badges,
the badge input and the dialog show one value alike: time in the ruler's mode to one pixel of the
visible time, frequency in the ruler's unit to one row, numbers through the numeric locale. A
text left unchanged is never read again, so its rounding moves no edge. A clock
takes one to three colon fields, seconds an optional `s`, frequency an optional unit name, and
a leading `#` is a sample index in every mode, the end naming the last sample; where the mode
writes indexes (`Mode::writes_samples`) a plain number is one. Times round to whole samples,
values are held to the capture, edges swap like a drag past each other, a length or width moves
the end or high edge, and an equal edge or a text that does not parse gives nothing.

The badge layout is `SelectionBadges::place`, run in the canvas's prepaint; each badge carries
its `Field` and `BadgeLayout` hands the rectangles to `PlotView::place_badges`. A left press on a
badge (`PlotView::badge_at`) starts no gesture and the pointer is an arrow there; a double click
opens a `BadgeEntry` (`shell/badge_entry.rs`), an extra-small stock `Input` with `appearance(false)` in
the badge's type and padding, keeping its own height centred on the badge in a frame as wide as
the badge with room for the caret, a sibling of the plot
surface so no `Plot` binding matches while it holds the keyboard, and the badge under it is not
painted. Enter applies it as `PlotIntent::Select` or marks the text it refuses in the danger
colour, Escape (the `BadgeEntry` context, since the input passes it on) and blur close it
unchanged, unchanged text applies nothing, and a selection changed elsewhere closes it.

The selection panel (`shell/plot/selection_panel.rs`), which replaced a modal dialog at the owner's
request, is a `PinnedHint` hanging under three title-bar segments right of Grid, Time, Band and
Both (`app_menu_ui::selection_segments`, toolbar-styled `Button`s in a `ButtonGroup` with the
Lucide `move-horizontal`, `move-vertical` and `square-dashed` artwork, the arrows running along
the axis they select as the plot turns). The segment of the kind selected is lit; a segment of
another kind selects it, taking a missing axis from the visible range, and opens the panel, and
the lit one toggles the panel (`Shell::choose_selection_kind`). Each segment takes its own click,
since a `ButtonGroup`'s handler hears the mouse only. Ctrl+E (Cmd+E, `EditSelection`, in the
`Plot` context and in the panel's own, where it closes the panel as Enter does) and Edit → Selection panel toggle it too; with nothing selected they open it on
time and band, both from the visible range. The lit segment is `selected`, as the orientation
segment in force is, so both groups light alike. `hints::pinned` takes the trigger and
the anchor, so the panel hangs below its trigger where the analysis hint stands above its own.

The panel draws the selection as the badges show it, with the six `Input`s placed around it, the
start and end under it, the length on a dimension line above, the low and high edges at its left
and the width on a dimension line at its right (`paint_dimension`), each line naming its unit
past its end, in the hint's own look and type. With the plot turned (`Drawing::vertical`) it sides them as the turned plot's
badges: the start and end left of it, the length on a dimension line at its right with the time
unit above, the low and high edges above it and the width on a dimension line below. Each field is the standard `Input` with `appearance(false)` in a frame
the drawing paints (`axes::callout`), so the four edge fields point at their edges with the
plot badges' tails, the frame in the input's own colours, the ring colour while it holds the
keyboard and the danger colour while it is refused. Endpoint fields measure their complete
text with the standard small Input font and padding. Horizontal endpoints extend outwards
into the free lower corners, and vertical endpoints widen the left column, retaining
the edge tails and fitting the 640px minimum window. Other fields keep their usual width.
An axis not selected shows the visible range
muted, and a value typed there selects it. It applies live through `Shell::select`: a field whose
text changed is read on Enter or blur, and every other field is written again from the result,
except one holding the keyboard that is already typed in, since a field's blur arrives after the
next one took the keyboard. Tab and Shift+Tab go round its six fields, bound in its own context
(`NextField`, `PreviousField`) because the window's Tab would walk out of it.
Up and Down step the focused field, here and in the badge input, by one of the last digit it
shows, ten with Shift, and a sample index by one sample (`Scale::time_step`,
`Scale::band_step`); a changed text is read first. It closes as the analysis hint does, which the
owner chose over a live plot: its backdrop freezes the plot and a press outside closes it keeping
the selection, and so do the title bar, the frame's edges and the application menu
(`Shell::close_hints`). Opening it closes the analysis hint and opening that closes it, keeping the values, so only one
frozen backdrop stands at a time. A press on the title bar that closed it does not reopen it from the lit
segment (`Shell::press_closed_selection`). `SelectionPanel::follow` still takes up a selection
changed while it is open. Enter keeps the values and closes it once every changed field reads,
since the panel handles `Confirm` before the popover; Escape restores the selection as it stood before the
panel or its segment changed it (`Shell::selection_opening`). Ctrl+O closes it keeping the selection
(`Shell::close_selection_hint`), and it selects only in the document it opened on, closing when
another one opens. A badge input that loses the keyboard to nothing, as when the window is left,
hands it back to the plot. A typed selection is an ordinary selection, never an edit.

## Ruler marks and grid visibility (#71, #72)

GUI time labels request `LabelMetrics::keep_edge_marks`: spacing is selected using
readable labels as before, then edge-clipped labels become empty strings while
their valid marks remain. Default CLI layout is unchanged. Both GUI ruler ticks extend six logical pixels. When the nominal on-screen major spacing—derived from `scheme.span` (the span the major step was selected for) and the axis length—exceeds 24 logical pixels (`argand_core::axis::MINOR_TICK_THRESHOLD_PX`), `argand_core::axis::minor_ticks` inserts unlabeled intermediate ticks using the densest allowed decimal or clock divisor whose nominal on-screen minor spacing is at least 10 logical pixels (`argand_core::axis::MINOR_TICK_MIN_GAP_PX`), applying a `1e-9` relative comparison slack to both the 24 px threshold and the 10 px minimum gap so mathematically exact boundaries behave consistently. For comparable spans, rounded pixel offsets may come one pixel closer; if a held scheme's `scheme.span` differs from the current visible range (for example, step 0.1 and `scheme.span = 0.5` over a 0..1 range of length 251), the divisor still follows `scheme.span` (nominal 10 px, actual 5 px), which keeps minor density constant while a `TickScheme` is held during panning. Subdivisions skip sub-millisecond time intervals (with an intentional `1e-9` relative tolerance), non-integer sample steps, and high sample indices that cannot be represented without loss in `f64`. `minor_ticks` suppresses every mathematical multiple of the major step by index; at magnitudes where `f64` spacing exceeds the minor step, distinct indices can round to one offset, so GUI ruler layout also drops any minor mark whose rounded offset coincides with a placed major mark. Minor ticks paint at three logical pixels in the major tick colour without labels or plot grid lines, running along the full ruler length to its edge (like a major mark, a mark up to one pixel outside the visible range is clamped to the edge); because they are too short to reach the caption row or the 24 px scale-control button (a minor mark with offset 0 can lie in the top-left corner of the reference-corner cell rectangle, where the centred button's inset separates it), no along-axis exclusion applies. Major ticks, `TickScheme.step`, grid lines, and CLI `aspec` output remain unchanged. Both ruler bands share a measured cross-axis thickness
and center their ink in that band. Bottom-ruler numeric labels center their actual
shaped advance on the one-pixel tick center. Conservative centered collision
bounds suppress edge/caption collisions without moving the tick. The band reserves the label line height and the
24px outlined scale control, with device-pixel rounding. An Alt
badge wraps the ink with 3 pixels, so it clears the ruler line by at least 3. `session.show_grid`
(version 8, default true for older files) controls only grid strokes; View > Show
grid saves the choice and notifies the UI without requesting analysis.

## Spectrogram orientation (#82)

`orientation::Mode` maps physical time/frequency fractions and rectangles to the
screen; spectral grids retain their original time-column/frequency-row order.
Horizontal mode is the default. Vertical mode puts time downwards, frequency to
the right and the independent minimap on the left. Both the vertical spectrum
and minimap meet the panel top without an outer inset. Uploaded BGRA pixels rotate
clockwise in vertical mode, including padded deep-preview strips; held pictures
and backdrop coverage use the same orientation mapping. GPU retirement still
waits two frame callbacks. Switching mode reuploads retained images and requests
a cached display size, preserving physical ranges unless the existing time ULP
floor requires expansion for a longer time axis. That exceptional range change
restarts analysis just as an ordinary resize does.
`PlotSize` always counts time columns and frequency rows; axes, hints, gestures,
minimap rebinning and the minimap height use the corresponding screen dimension.
The mode segments and Ctrl+T share one orientation action and persist session version 9.
Its shortcut hint resolves the registered binding; plot bindings match only while
the plot surface itself has focus, so they cannot toggle behind a popup or input. Arrow bindings use Horizontal/Vertical
key contexts so panning follows the screen; named time/frequency zoom shortcuts
retain their axes. In vertical mode time labels occupy the right gutter, frequency
labels the bottom row, with the rotated time unit at the bottom of the right gutter and upright frequency
units at bottom-right. Numeric ink uses its full rotated width along the right axis,
including clearance from context and the painted half-pixel center offset, without moving the spectrum top or removing grid marks. Unit hitboxes retain an
arrow cursor and exclude pan/zoom gestures; the time unit retains its context menu. The grid and time-format settings apply
to both layouts.

A middle-button or Space+left drag on the spectrum pans both physical axes, including frequency-only zoom when
time remains fitted. Rulers and minimap constrain dragging to their own axis.
A pointer event updates both viewports before submitting one display request.
Wheel handling uses the dominant nonzero delta component because Linux GPUI
backends remap Shift+wheel to horizontal deltas; modifiers select the axis only on the spectrogram.

Symbolic zoom keys are normalized by a keystroke interceptor that each `PlotView`
owns and drops with itself. It runs before GPUI binding match, which is the only hook
that early, and acts only when its window is the event's window and its own plot
surface is exactly focused; otherwise it neither matches nor consumes anything. Grid
and orientation keys are ordinary bindings. It combines the keystroke Shift flag with the
window's physical Shift state, which Linux symbol normalization otherwise loses.
Ctrl plus/minus targets time; adding Shift targets frequency, including
underscore and keypad aliases; a top-row `=` keystroke is accepted silently as
the same physical key as `+`, and the keycaps show the four zoom commands
uniformly as Ctrl+Plus, Ctrl+Shift+Plus, Ctrl+Minus, Ctrl+Shift+Minus
(`shortcuts::zoom_keycap`). Ctrl+Shift+0 fits frequency; the interceptor handles
both `0` and the US shifted `)` with physical Shift state, leaving unshifted Ctrl+0
to the time-fit binding. Named menu actions retain their explicit axes.
Ctrl+Shift+Up/Down are not zoom bindings; arrow pan bindings stay unchanged.

## Waveform and axis layout

The waveform is 3 rem (48 logical pixels with the default font) by default, with a 1-logical-pixel theme-border separator spanning only the waveform plot. The time and frequency ruler baselines use the same colour as their ticks; the spectrum starts directly below the waveform separator without a top inset. The minimap is not resizable (#132): `[panels].minimap_size` in `argand.toml` fixes its height, or its width in vertical orientation, as `"<number> rem"` (1 to 20, following the interface font) or `"<number> px"` (16 to 320 logical pixels), default `"3 rem"`. The value must be a quoted string in TOML. An unusable value is logged and replaced by the default alone. A `waveform_fraction` left in an older session is ignored and dropped on the next save. `panels.rs` parses the size and computes it on device pixels, while `waveform.rs` draws one merged real or I/Q envelope without grid lines, a zero-axis line or labels, using the exact horizontal geometry measured for the spectrogram. `WaveformEnvelope::pixel_spans` shares channel merging, pixel rounding and continuity with `aspec`; The minimap amplitude scale comes from its full-capture peak, independently of spectral dynamic range. Its envelope survives spectrum replacement. The old `[panels].waveform_fraction` configuration remains readable for compatibility but does not size the panel. Progressive waveform integration is implemented by #29; synchronized time navigation is implemented by #30.

The configured overview thickness is preserved even at the supported 16 px minimum.
The 24px outlined scale control is centered in the bottom-right intersection of the
ruler bands in both orientations. Its cell is independent of the overview and
spectral image, so no extra overview rail or waveform overlap is needed.

The window measures its axis labels through `argand_core::axis::LabelMeasure`, shared with `aspec`. Both GUI rulers use the existing tick ladder, formatter and width-based along-axis collision policy. The bottom ruler paints upright numeric text centered on its ticks. The shared
placement path uses center anchors for numeric labels, with the upright adapter
subtracting half the actual shaped advance and the rotated adapter retaining its
existing centered image mapping. Captions keep their separate left-edge anchors. The right ruler rotates whole shaped runs −90°, independently of whether values increase upwards (frequency) or downwards (time). The right ruler shows only its rotated unit, aligned above the bottom-right
intersection with the existing outer clearance. One caption bound drives text,
unit hints and tick/badge collision limits. Its UTC ticks omit date prefixes, with the full recording-start timestamp in the existing passive UTC hint alongside resolution. The bottom UTC ruler keeps its date before UTC with an explicit nine-logical-pixel gap. Both caption blocks stay inside their ruler bands and reserve their complete along-axis ink bounds. `axes::Frame::text_placements` supplies both orientations through one placement path. Context suppresses colliding labels while retaining real ticks/grid marks and source coordinates. Held gutter and tick schemes retain their existing navigation release rules. GUI geometry changes may rebin the retained spectral image; label-only resource changes never request FFT work.

## Recording-relative and absolute presentation (#265)

View / Time scale format and the time-ruler context menu share Relative and Absolute
UTC commands and the retained hms/seconds/samples choices. Only the unchecked enabled target choice shows the existing Ctrl+Shift+T origin toggle binding.
View / Frequency scale and the frequency-ruler context menu share Baseband and
Physical RF commands; only the unchecked enabled target choice shows the existing Ctrl+Shift+F toggle binding. Checked choices have no shortcut, and unavailable time toggling advertises none. Existing Cmd mapping applies
on macOS. These commands also share the radio controls in Recording metadata and
scales, in either orientation. Application-wide preferences are kept in session
version 13, independent of per-document metadata and history. An absent start leaves
effective Relative presentation and explains why Absolute UTC is unavailable, while
retaining the absolute preference for a later capture with a known origin. The hms,
seconds and samples format commands share menu/dispatch availability: disabled
under effective Absolute UTC, retaining the remembered relative format, and enabled
under Relative or the missing-start fallback, matching the metadata panel.

Internal navigation, sample selections and analysis frequencies do not move when a
presentation mode changes. Baseband subtracts the effective reference only at the
presentation seam; its inverse is applied to entered frequency edges. Physical RF
retains real one-sided and complex two-sided frequency spans. At zero reference both
modes coincide numerically. Missing/zero reference forces effective Relative and
disables Absolute RF and toggle commands in menus, panel and dispatch. The stored
frequency preference is retained and becomes effective again when reference is
nonzero. Metadata editing remains available. The frequency-unit hint shows its muted reference
context and Reference frequency title only in Physical mode with a nonzero
effective reference. Otherwise its title is Frequency scale without context.
Resolution remains in both modes. Display changes invalidate tick measurement and repaint;
changed plot dimensions may rebin the retained analysis without restarting FFT work.

Absolute time adds a physical sample offset to an integer UTC origin. Ruler ticks
use concise time-of-day text, a date context immediately before the bottom-right UTC caption on a horizontal ruler
and month/day prefixes on horizontal ticks across a date transition. Vertical
UTC ticks have no dates, and the existing passive UTC hint supplies the full recording-start timestamp on a separate line while retaining resolution. Tick text omits the redundant `Z` suffix because
the ruler caption identifies UTC. Cursor badges share tick formatting. Status and selection endpoints use full UTC
calendar timestamps with at most millisecond display precision, a space between
date and time, and the numeric locale's fraction separator. GUI time ticks stay
on a grid no finer than one millisecond, so submillisecond zoom does not repeat
rounded labels. Selection steps follow the displayed digit, while unchanged
Enter/blur preserves exact sample coordinates. Canonical RFC3339 metadata storage
and exact sample-mode counts are unchanged. Selection durations remain relative. Timestamp entry subtracts integer
origins before converting relative seconds to sample indices. Where seconds cannot
address adjacent samples safely, existing exact sample-number fallback remains.

Alt cursor badges use the selected `TickScheme` formatter and precision, including
the common frequency unit without repeating its suffix in each badge. Metadata
status and selection editors keep their own presentation contracts. The right
badge rotates −90° and uses the same along/cross ink centering as the bottom
badge. Widths are measured lazily from extent endpoints with full fractional
frequency padding and the widest-digit measure, keyed by schemes, font, scale and
view. Pointer motion changes text and position without resizing the badge. Sample
offsets are added in integer space even beyond2^53. Badge rings reserve measured
caption intervals. Displaced badges connect to the true guide coordinate along
the ruler baseline using bounded square-capped paper/ink strokes. They do not
move the guide or use acute polygon miters.


Caption hints retain canonical physical seconds/hertz per device pixel, independent
of sample-count mode and the document's frequency unit. The standard passive UTC
Tooltip shows `Recording start (UTC)` and the metadata origin, with localized
millisecond fractions and no T/Z. The frequency Tooltip shows `Reference frequency`
and the actual metadata reference, including zero, grouped in the document unit.
This context does not claim that a relative axis is absolute. Resolution adapts
ns/µs/ms/s and Hz/kHz/MHz/GHz independently, with at most three trimmed fractional
digits. Tiny positive values retain scientific notation instead of false zero.
Hints observe the same current geometry and metadata snapshot as their captions.
