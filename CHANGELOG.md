# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Until `1.0.0`, a minor version may change behaviour that a `1.x` release would
treat as breaking. Command line options and report fields are the surface this
promise applies to.

## [Unreleased]

## [0.5.0] - 2026-12-29

### Changed

- Upgrade the GUI toolkit to GPUI Kit 1.1.0 on official standalone GPUI 0.3.0 (#286).

### Fixed

- Reduce interactive window-resize and `Alt` cursor-guide lag by disabling inactive-window 30 FPS frame throttling during Wayland resize grabs, caching measured axis layouts, shaped tick labels, rotated glyph masks and Shell-owned minimap waveform textures, and coalescing continuous-resize texture/spectrogram updates (#286).

## [0.4.0] - 2026-12-15

### Added

- Add short unlabeled minor ticks on GUI time and frequency rulers when major marks are far apart, keeping grid lines on the major ticks (#274).
- Publish a Debian package, an RPM package, a Windows installer and a macOS application bundle in a disk image with every release. CI installs, upgrades and removes each on a clean system of its own, and starts the Linux packages there without a GPU (#40, #86).
- Open WAV and FLAC recordings from Finder in the installed macOS app (#40, #86).
- Ship the commented default configuration, `argand.toml`, inside every Argand distribution under `share/argand/` of its installation root, where it does not shadow the user's own file (#86).

### Changed

- Upgrade the GUI toolkit to GPUI Kit 0.12.0 with improved tooltips, popup focus and mouse-gesture handling. Building from source now requires Rust 1.100 or newer (#275).
- The Windows executable carries the Argand icon and its version information (#40).
- A tag publishes a release only after every platform's packaging and install checks succeed and the artifact set is complete. Releases are unsigned and not notarized (#86).

### Fixed

- Keep the Recording metadata corner button attached to the ruler intersection throughout window resizing in both orientations (#278).
- Improve readability of rotated vertical ruler labels by applying perceptual contrast and gamma correction matching GPUI's monochrome text rendering (#273).
- Preserve the pre-maximize window size across X11 minimize and macOS maximize transitions, and reopen macOS windows on their previous display (#38, #37).

## [0.3.0] - 2026-11-30

### Added

- Editable recording-start UTC metadata in WAVE and FLAC, with persistent relative/absolute time and baseband/RF scales controlled from the rulers and a shared metadata panel.

- Edit reference frequency in whole Hz from the shared recording metadata panel
  or Edit → Recording metadata…. Changes support Undo/Redo and
  enable Convert until saved or undone. The existing Save command writes metadata
  to the file. File information shows only the reference declared in the source.
  Reference edits do not update Recent before Save. Saving a changed RAW reference
  proposes a WAVE file and preserves the original (#185).

### Changed

- Open Recording metadata with Ctrl+Alt+M (Cmd+Option+M on macOS), the Edit menu,
  or a borderless standard sliders button in the ruler corner. The compact panel
  groups right-aligned controls under Frequency and Time, uses a standard UTC
  date/time picker and applies valid numeric edits on Enter before closing.
  Missing embedded start defaults to supported filesystem creation time (#265).
- Use effective Relative frequency when the reference is zero and disable
  Absolute RF switching, while retaining the saved scale preference. Disable
  relative time formats while Absolute UTC is effective. Menus show toggle
  shortcuts only beside the available unchecked target choice (#265).
- Human time labels and selection fields use at most millisecond precision,
  localized fractions and a space between UTC date and time. Absolute ruler marks
  omit the redundant `Z` suffix while retaining date context. Exact sample
  coordinates and metadata storage are preserved (#265).
- Ruler hints follow committed metadata edits and Undo/Redo, with muted recording
  start or reference values and adaptive physical resolution per pixel. Reference
  context appears only for Absolute RF with a nonzero reference, and time
  resolution rounds to whole milliseconds above 1 ms (#265).
- Rotate vertical ruler labels, cursor readouts and units −90° while retaining
  upright selection badges and editors. Both orientations share tick formatting,
  precision and collision layout, with equal ruler bands and units above the
  reserved bottom-right scale-control corner. Vertical UTC date context stays in
  the unit hint. Rotated-text rendering quality is deferred to #273 (#266).
- Center horizontal time and frequency tick labels on their marks, with matching
  edge and caption collision bounds (#265).
- Unify spectrogram and ruler navigation and selection gestures, including
  Shift-drag or Ctrl-drag band selection, Ctrl+Shift-drag rectangles and Alt-click
  boundary adjustment. Idle rulers keep ordinary arrows, with directional cursors
  during selection drags (#265).
- Use standard status-bar buttons and shared tooltip title rows with aligned
  shortcut keycaps and descriptions below. The Recording metadata hint shows the
  current frequency and time modes (#265).
- Show analysis progress and completion in the spectrogram’s bottom-right corner,
  using status-bar text color and automatically hiding completion after three
  seconds (#272).
- Linux archives use system shared libraries instead of bundled runtime libraries
  and a library-path launcher, avoiding Wayland/Mesa version conflicts (#259).
- WAVE/IQW saves whole-Hz reference metadata using only `auxi`, without the
  Argand-specific `argd` chunk. FLAC uses an integer `AUXI` comment. WAVE export
  uses whole-Hz sample rates, preserving exact internal DSP parameters separately.
  Reference input accepts edited space-separated integer groups (#185).
- Selection bandwidth displays and accepts its own Hz/kHz/MHz unit, independent
  of absolute frequency labels (#185).

### Fixed

- Show complete UTC endpoints in the selection panel in both orientations, including
  minimum-width windows. Place the horizontal ruler date directly before UTC at
  the bottom right, reserving space against tick labels (#265).
- Refresh File information size after saving while preserving open conversion drafts.

- Recent filenames use available start-page width before truncating, and scrolling cancels stale recent-file tooltips.

- Share one precision-aware frequency unit across rulers, readouts, selections,
  metadata fields and reports. Use smaller units for fine coordinate precision,
  keep fractional tick precision consistent and leave integers bare (#256).

- Keep held plot and ruler drags active when longer tick labels resize the plot.
- Start new plot drags from the latest requested view when input arrives between frames.
- Preserve an active middle-button or Space+left pan when wheel events arrive during the drag.

- Spectrum and ruler drag panning responds immediately when reversing after
  reaching either capture boundary (#261).
- Menu commands and shortcuts share availability, including context menus.
  Unavailable Save is inert rather than showing an error (#185).
- Reference frequency shares the information-panel lifecycle and suppresses
  competing tooltips. Display range help uses the same title and muted
  description as neighboring status-bar tooltips (#185).
- Keep the read-only Reference frequency label on one line in File information
  (#185).

## [0.2.0] - 2026-11-15

### Changed

- File information, Analysis settings and About use explicit panels with informative tooltips and consistent names. File information is the final File command, Analysis settings is in View, and Recent files use a submenu. Unavailable menu commands remain visible and Edit shows registered shortcuts. Quit Argand uses Ctrl+Q (Cmd+Q on macOS); Quit and the first caption Close click preserve unsaved-edit and conversion protection while panels or menus are open. Information panels suppress competing external tooltips and close on window deactivation (#246).

### Added

- Downloadable Argand GUI archives for Windows and Linux, alongside the separate aspec archives. Windows needs no Visual C++ Redistributable; Linux bundles native libraries and requires Ubuntu 24.04 or a compatible newer desktop and graphics driver.

- About Argand opens from a version button in the title bar or the application menu and shows package details, the repository link and build commit identity. Its tooltip identifies the version, exact tag, commit and commit date (#107).

- Packed signed 24-bit PCM opens natively in real and I/Q RIFF/RF64/BW64 and raw captures (`rl_i24` / `iq_i24`). Supported 24-bit WAVE saves can use RF64, with normalization, gain and original integer units preserved. File information and WAVE conversion offer Int 24-bit (#192).

- File information edits the target sample rate, reference frequency, real/IQ sample format and WAV/FLAC file type. File → File information… (F11) opens the same panel. Conversion preserves the whole currently edited signal’s level and replaces the document only after success, without Undo. Switching real/IQ derives rate/carrier defaults from the source, applies the carrier in sample coordinates and gives the result a zero-origin frequency axis; custom choices filter frequencies outside the target band. The result is unsaved until File → Save chooses a destination; the original disk file remains unchanged. File and Analysis property panels share numeric editing and open from their status summaries (#189).

- A selection's values can be typed. A double click on one of its badges turns it into an input holding the value; Enter applies it, Escape leaves it, and Up and Down step it by its last digit (ten with Shift). Three segments in the title bar, Time, Band and Both, select that kind and open a panel under them (also Ctrl+E) showing the time start, end and length and the band's low edge, high edge and width around a drawing of the selection; it moves the selection on the plot as values are entered, also makes one when nothing is selected, and Escape restores the selection it opened on. Time is typed in the time ruler's format (a leading `#` names a sample in any of them) and frequency in the frequency ruler's unit, both in the regional number format; a length or width moves the end, values stay inside the capture and time snaps to whole samples. Each edge's badge on the plot and each edge's field in the panel points at its edge, and the spectrogram is dimmed outside a selection as well as tinted inside it, so it shows on bright and dark pictures alike (#219).

- A time selection shows its start and end in badges at its edges and its length over it, in the time ruler's units with a fixed width, instead of in the status bar, and a band or rectangle shows its edges and width the same way; the extent stands on a dimension line from edge to edge. Its edges, and a band's or rectangle's frequency edges, can be dragged on the spectrogram, the minimap and the frequency ruler, a drag inside moves the whole selection, and Shift+click extends it from the nearer edge (#183).

- The tenth recent file carries 0 on the start page and in File → Recent files, and opens with Alt+0 on the start page or 0 in the Recent files submenu, after 1 to 9. Recent files sharing a name are told apart by the nearest parent folder that differs, with the folders between elided, such as `…/123/…/iq.wav` beside `…/12/…/iq.wav`, and long file and folder names keep their start and end, as long as still tells them apart (#216).

- Edit → Invert spectrum (Ctrl+Shift+I) mirrors the spectrum of the whole capture: an I/Q capture is conjugated, a real one is multiplied by (−1)^n. Edit → Normalize level (Ctrl+Shift+N) measures the peak of the whole capture (the largest |I + jQ|, or |x| for a real capture) in the background and scales it to just below full scale (−0.1 dBFS), I and Q by one factor. Both are available while nothing is selected, are applied while the capture is read, are undone and redone like other edits, are shown in the status bar, and are written into the file when it is saved, every sample encoded again with integers rounded and clamped. A copy pastes only into a capture inverted and levelled as it was (#188, #190).

- Edit → Suppress band (Ctrl+Shift+M) takes the selected frequency band out of the capture and fills it with noise as loud as the frequencies beside it, following that level over time, over the whole capture for a band or over the selected time for a rectangle, fading in and out just outside it. Everything outside the band, the length, the timing and the selection are kept. It runs in the background with progress and a cancel, is undone and redone at once, and Save writes it in the capture's own format, clamping integer samples beyond full scale (#212).

- A capture whose file is replaced or rewritten while it is open is no longer drawn as the other file. When a read finds the file changed, or the window finds it changed on returning to it, the status bar says so and offers Reopen; the picture already shown stays, and edits on it can only be discarded (#200).

- Select a frequency band by dragging along the frequency ruler, or a rectangle of time and frequency with Ctrl+drag on the spectrogram, and save it with Save selection as… as a float WAVE preserving real or I/Q samples. The saved I/Q band is centred at 0 Hz; a real band starts at 0 Hz. Samples are resampled to a rate rounded up to a multiple of 1000 Hz, with 25% bandwidth headroom. The frequency ruler now pans with the middle button or Space+drag. Full-band I/Q resampling has a narrow transition at the original Nyquist edges (Fs/131072 wide); tones within it share their amplitude with an image, while the original samples are retained in the intermediate signal.

- WAV files whose samples span several `data` chunks, as KiwiSDR recorders write them, open whole instead of as their first 512 samples. Saving such a capture writes an ordinary WAV with one `data` chunk (#204).

- File → Save (Ctrl+S) writes the edits over the open file. The capture is written to a temporary file first, the original is replaced only when that is complete and the file has not changed on disk since it was opened, and the window opens it again where it looked. A headerless capture stays headerless. The question about unsaved edits now offers Save.

- Edit a capture: Delete removes the selected time range, Cut, Copy and Paste move ranges within a capture or between captures with the same sample rate and storage, and Undo and Redo walk the history. Edits are immediate on multi-hour files, because nothing is copied: the capture becomes a list of pieces of the files it reads. They are in a new Edit menu, on the usual keys, and in a context menu on the spectrogram whose Paste here inserts at the clicked position. Unsaved edits mark the title with `•` and are asked about before another file opens or the window closes; Save as writes the edited capture and goes on from the saved file, keeping the picture on screen. An edit moves the picture with its samples at once and replaces it when the edited one is ready, without a coarse preview; the question about unsaved edits is the toolkit's dialog where the system has none.

- File → Save as… (Ctrl+Shift+S) saves the open capture as a new file, and File → Save selection as… (Ctrl+Alt+S) saves the selected time range. The output keeps the source's format: WAVE keeps its sample type and bit depth, a headerless capture becomes WAVE, FLAC is encoded again without loss, and data past 4 GB is written as RF64. Saving runs in the background with progress and a cancel button at the right end of the status bar, says when it is done in the corner of the spectrogram, and the target is replaced only by a complete file. The open file cannot be saved over.
- A FLAC source at a sample rate above what the FLAC encoder can state (over 96 kHz) is saved as WAV of the same bit depth. A 24-bit selection larger than 4 GB cannot be saved yet, because Argand cannot open 24-bit RF64 (#192).
- Saved files carry the reference frequency: an `auxi` chunk as SDR#, HDSDR and SDRuno write it, an exact Argand chunk, or a Vorbis comment in FLAC. Opening a file reads it back, including from `auxi` chunks other SDR software wrote.

### Changed

- Upgrade to GPUI Kit 0.9.1 and its standard window frame, retaining Argand's colours and rounded corners. The Linux frame has a wider shadow inset, leaving 16 fewer logical pixels of content per axis at the same window size. Enter now opens application-menu submenus as Right does (#226).

- Building from source now requires Rust 1.98 or later; the pinned toolchain is stable Rust 1.98.1 (#233).

- `--center` now overrides a frequency stored in the file instead of always replacing it with 0 Hz when absent.

### Fixed

- Center the start-page recent files block horizontally and vertically.

- File, FFT and Range status controls use compact, consistent spacing between their highlighted surfaces and separators (#225).

- Corner zoom buttons stay attached to the plot while the window is resized, without waiting for deferred plot measurements (#226).

- Truncated FLAC captures with a declared length and unsupported decoder resets report a read error instead of ending silently; incomplete saves remain unpublished (#230).

- Save as of a fully computed capture keeps its original encoding when the original file has moved, disappeared or changed (#214).

- A save fails, leaving no file behind, when one of the files it reads changes size or modification time while the save copies it, instead of writing a mix of old and new samples (#206).
- Initialize the Linux pointer to an arrow before opening the window, so a stationary Wayland entry can replace a resize cursor left by the previous instance (#152).

## [0.1.1] - 2026-10-05

### Added

- Select a time range with a left drag on the spectrogram, in either orientation. The selection is tinted on the spectrogram and the minimap, and the status bar shows its start, end and length in the time ruler's units. A click on the spectrogram or Escape clears it.

### Changed

- Panning the spectrogram by dragging now uses the middle mouse button, or the left button while Space is held, because a left drag selects. Dragging the rulers and the minimap, and the wheel, are unchanged.

### Fixed

- Release archives are published again. The v0.1.0 tag exists, but its release build failed and published nothing, so this is the first published release with the 0.1.0 changes; they are listed under 0.1.0 in `CHANGELOG.md`, which every archive includes.
- A right or middle click on an application-menu, toolbar or status-bar button no longer moves the keyboard focus away from the plot, so plot keys keep working without clicking the plot again.

## [0.1.0] - 2026-10-05

### Added

- The analysis settings hint works from the keyboard alone: it opens on FFT size, Tab and Shift+Tab go round its values and Reset to defaults, Enter or the arrows open a list, the arrows step a number, and the focused value is marked.
- The range warning balloon has an × that hides it until the hint closes; the warned value then shows the same words on hover.
- View → Theme chooses System, Light or Dark for the interface, with or without a file open, and remembers the choice. The View menu is now available before a file is opened.
- Set the waveform minimap's size with `minimap_size` in the `[panels]` section of `argand.toml`, in font-relative or logical pixels, such as `"4 rem"` or `"64 px"`, written in quotes.
- Translucent `[+|-]` zoom pairs in the spectrogram's corners, each beside the ruler of the axis it zooms in either orientation, with rounded corners; the cursor readout and Alt guides pause over them; View → Show scale controls (Ctrl+U) hides or shows them. Zoom tooltips use uniform key names: Ctrl+Plus, Ctrl+Shift+Plus, Ctrl+Minus, Ctrl+Shift+Minus.
- File → Settings opens the existing analysis settings editor.
- Ctrl+T switches between Horizontal and Vertical spectrogram orientation and appears in the mode button tooltip.
- Ctrl+G toggles spectrogram grid visibility using the same saved setting as View → Show grid.
- A persistent Horizontal/Vertical spectrogram button. Vertical mode places time downwards, frequency to the right and the minimap on the left; rulers, navigation and Alt guides follow the selected layout. Switching reuses the transform unless a longer time axis needs the existing coordinate-precision guard to widen an extreme-index range.
- View → Show grid toggles the spectrogram grid and remembers the choice between sessions. Both rulers have longer ticks; time ticks and grid lines remain visible when an edge label cannot fit.
- Independent frequency zoom, pan and fit, with draggable frequency ruler, Shift+wheel panning and Ctrl+Shift+wheel zoom. Rulers and cursor guides follow the visible band immediately; cached redraws need no new FFTs. Every file opening restores the full frequency range.
- Hover hints describe the time and frequency ruler units and report the current resolution per screen pixel. The frequency caption sits beside the minimap at the top of the frequency ruler in horizontal mode and at the lower-right end of the frequency ruler in vertical mode; the spectrum meets its separator without a dark top gap. Ruler hand cursors appear only when panning is available.
- The default `theme = "system"` follows OS light/dark appearance changes; explicit `dark` and `light` overrides remain available.
- A complete `argand.toml` template with English comments and explicit built-in defaults in the application installation assets.
- View → Time scale format and the time-ruler context menu select hours/minutes/seconds, elapsed seconds or zero-based sample numbers, with the unit shown once at the right. The Alt time badge follows the selection, and the format survives restarts without preserving file zoom or position.
- GUI numbers, hints and analysis settings follow the system numeric locale, including decimal marks, digit grouping and localized numeric input. The configuration-only `number_format` option can override it with an explicit locale such as `ru-RU`.
- Hold Alt over the spectrogram to show guide lines to the time and frequency rulers with rounded coordinate badges, vertically centred text and white/black/white lines visible across palettes.
- Two compact status-bar groups: combined file details with sample count, file size
  and sample extrema, and analysis controls. Adjust FFT, window,
  overlap, aggregation, colours and display range; settings survive restarts.
  Colour/range changes reuse analysis, and a yellow range offers a clickable recommendation.
- Select Peak (MAX) or Mean power from the GUI analysis settings window. The new mean
  averages squared spectral amplitudes across time and frequency before conversion
  to dB, and is also available as `aspec --reduce mean-power`. The existing CLI
  `mean` keeps its dB averaging behavior. The top-level `aggregation` configuration
  sets the GUI's initial choice.
- The GUI shows a sparse signal preview before full analysis, then refines both
  panels from left to right. New requests cancel obsolete work, interim display
  scales remain stable, and opening-level scans have a 64 MiB budget.
- A linear waveform above the GUI spectrogram, preserving short transients and
  merging I and Q into one trace, matching `aspec` without extra labels. The waveform has no grid or extra captions; both panels share the time
  scale, and a subtle draggable separator ends at the waveform edge and remembers their proportions between runs. Ruler borders match the tick marks, with the frequency border joined to the separator.
- Starting without a file shows links to existing recent captures, with Alt+1
  through Alt+9 for the first nine. Availability checks run in the background,
  independently for each path, so offline network locations do not block startup.
  Recent rows highlight their text-sized area on hover without underlines;
  `or` aligns with the heading and the file chooser with the filenames below the list. Content-sized shortcut hints show
  the binding separately at the right edge and wrap long paths within the window.
- Ctrl+O (Cmd+O on macOS) opens the file chooser. The File menu and start-page
  button use the same action and show its registered shortcut.
- A second binary, `argand`: the graphical application. It opens a signal file
  and shows its spectrogram, with time and frequency axes placed by the same
  tick policy `aspec` uses -- two-sided around the centre frequency for an I/Q
  capture, one-sided for a real one. `aspec` is unchanged.
- `argand <file>` takes the same seven options `aspec` takes for reading a
  capture: `--raw`, `--sample-type`, `--rate`, `--center`, `--offset`,
  `--normalize` and `--gain`. Started with no file, it opens an empty window.
- The transform runs on a thread of its own, so the window stays usable while a
  long capture is analysed and the status bar reports progress and the elapsed
  analysis time on completion. A
  large capture is still slow to appear: making the first frame fast comes
  next.
- The status bar names the container, the sample type, the sample rate and the
  duration, and the centre frequency of a capture that was tuned to one. A file
  that cannot be read is reported in the window, with the same message `aspec`
  would print, and leaves the application working.
- `argand.toml`, read from beside the binary or from the platform configuration
  directory, sets the theme, the colour scheme, the dynamic-range mode and the
  transform defaults. Names are spelled as `aspec`
  spells them. The application only ever reads this file.
- The window remembers its size and state between runs, in `session.toml` in the
  platform state directory, wherever the toolkit reports the window state
  reliably. Its position is remembered only where the toolkit reports enough to
  restore it, which excludes Wayland and excludes a second display on macOS.
  Neither file can prevent the application starting: a missing, unreadable,
  malformed or future-versioned one is logged and replaced by the defaults.

### Changed

- The range warning balloon wraps into the room left in a narrow window and moves to the left of the settings hint when the right has none, and it no longer covers an open list.
- The window can be resized by its edges while the settings hint or the application menu is open; the press closes the overlay.
- Hints, menus, lists, the settings hint and the status bar now stand apart from each other and from the window in the dark theme, the row under the pointer in a menu or list is clearly marked, and the window's outline is visible beside other dark windows.
- The title bar is muted while the window is inactive, and on Linux the minimize and maximize icons brighten under the pointer and dim while pressed.
- The settings hint's − and + and Reset to defaults change their ink under the pointer and while pressed, and Reset to defaults has a visible frame.
- The waveform minimap is dark in the light theme too, on the darkest colour of the spectrogram palette.
- Edit the analysis settings directly in the FFT hint over the status bar. Hover it, click it, choose File → Settings or press Ctrl+, (Cmd+, on macOS); each value with a dashed underline opens a list or takes a number, and every change previews at once. A click outside, Enter or Ctrl+, again keeps the changes; Escape restores the settings and view the hint opened with; Reset to defaults applies the configuration values. A low-level range is marked with ⚠ in the hint's Range row and explained, with Ctrl+R, in a balloon pointing at the sign; a click on either applies the recommended range. The separate settings window with OK and Cancel is gone.
- Draw the application menu with the standard menu component. The menu still offers the same File and View branches, recent captures, checks and shortcuts, and still opens from the application button and F10. Its rows show the same framed shortcut keys as every other shortcut in the application, and a long recent capture name truncates in the middle instead of running past the row.
- Recent captures are listed by file name alone, in the application menu and on the start page. A start-page row's hint shows the containing directory under the name, and two captures that share a name are told apart there.
- Escape now closes the whole application menu instead of one level at a time, Home, End and Space do nothing in it, and Enter or Space on a branch row no longer opens it, so a branch is entered with Right.
- The application menu now covers the window beneath it while it is open, so the click that dismisses it no longer reaches the plot or the title bar, and a wheel over the window behind it no longer reaches them either.
- The waveform minimap now has a fixed size, 3 rem by default: its height above the spectrogram, or its width beside it in vertical orientation. Its boundary with the spectrogram can no longer be dragged, and a size saved by an earlier version is ignored.
- Outline the Alt coordinate badges with a thin ring in the background colour, so a badge over a bright part of the spectrogram keeps its full size.
- Draw the Alt guide lines as a background-coloured stroke around a foreground core, matching the badges: black–white–black in the dark theme.
- Place vertical-orientation frequency labels beside their ticks like the horizontal time ruler. Both bottom rulers leave a little more room below their labels than above, so the labels no longer crowd the status bar.
- Size the right-hand ruler to its visible labels. Zooming in or panning never narrows it. Zooming out or fitting the axis shown on the right lets it fit its labels again, and so do opening a file, switching orientation, and changing the time format while time is on the right.
- Place horizontal time-ruler labels right beside their ticks and give the freed space to the spectrogram.
- Align the Alt coordinate badges with their rulers. Bottom badge text shares the ruler labels' row without covering the ruler line, and the right badge keeps the same margin to the window edge as the bottom badge keeps to the ruler's edge.
- Keep keyboard focus on the plot while a signal is shown. Tab no longer moves focus onto toolbar or status-bar buttons, so plot shortcuts keep working after any button is used.
- Hide the completed-analysis status and its timing hint after a mouse button press, a key press, a wheel scroll or the cursor readout appearing. Each completed analysis shows its timing again.
- Show cursor frequency before time and place the signal level in a separate status-bar field. Match the Alt guide badges, including the selected time-ruler mode, frequency units and precision.
- Leave the status group empty before a file is opened.
- Simplify File and View: recent captures appear directly in File, and View keeps grid, orientation, Fit time, Fit frequency and time-scale format controls. The first nine recent rows carry digit keycaps; the digit opens that capture while the File list is open. Frequency fit now uses Ctrl+Shift+0 instead of Ctrl+Shift+Home, and the File menu drops from the application button's edge without covering it.
- Replace the application and desktop launcher icon with the B0 intertwined I/Q ribbons, including dedicated 16- and 24-pixel artwork.
- Menu shortcuts and toolbar/start-page hints use the same framed keycaps as analysis settings hints, with slightly stronger text and border contrast, platform-specific notation and matching menu-width measurement.
- Enlarge and brighten the toolbar icons for better visibility within their buttons, with orientation before grid.
- The orientation control is a two-segment switch that shows the mode in force, rather than one button naming the next mode. The segments and the grid toggle appear only while a file is open.
- Toolbar buttons lose their outline frames. The current orientation, a grid that is on, hover and a pressed button are now the accent surfaces of the interface theme, and the grid icon and the orientation segment that changes the mode tint while hovered.
- The orientation control is one framed group of two segments with a divider, showing a panel strip on the top or the left for the mode in force. A grid that is on, and the application button while its menu is open, take a stronger accent that still reads under the pointer.
- The FFT summary and the range item follow the pointer directly, and the FFT summary stays lit while its analysis hint is open.
- In vertical mode, place frequency units at the lower right and time units at the top of the right ruler. Captions reserve space from numeric labels, keep unit/resolution hints and use an arrow cursor without starting navigation gestures.
- Frequency resolution hints choose their own Hz/kHz/MHz/GHz units and omit redundant decimal zeros, independently of the ruler unit.
- The waveform is now a full-capture minimap that darkens the waveform outside the visible interval, without a frame. Zoom, pan and spectral settings leave its content unchanged; outside click/Ctrl+click pan one/five ruler divisions, outside double-click centres, inside clicks leave the range unchanged, and dragging moves the interval. When zoomed in, open-hand cursors mark the interval and time ruler. Its independent bounded scan continues when the initial FFT analysis is interrupted.
- Every file opening resets time zoom and position. Ctrl+wheel zoom and wheel horizontal pan work over both the spectrogram and time ruler. Left/Right move by one ruler division, Ctrl+Left/Right by five, preserving ruler spacing and format. The crosshair is limited to the spectrogram. Zoom keys use Ctrl+Plus/Minus and Ctrl+0 (fit).
- Analysis settings preview until OK, with Cancel and Reset to defaults controls.
  Dynamic range now belongs to the current file rather than the saved session.
  Opening the editor dismisses its hint; Ctrl+R (Cmd+R on macOS)
  applies range advice, and a yellow ⚠ marks the warning.
- File details use aligned hint rows; FFT details appear on hover with muted status text. Analysis settings use standard dropdowns and numeric fields with full keyboard access. Yellow range warnings are limited to low-level signals in the absolute display scale.
- Reduce full-pass spectrogram overhead by reusing FFT scratch buffers and updating only changed display columns during refinement.
- The GUI frequency scale sits on the right with vertically centered labels,
  and time labels follow their ticks. The frequency unit sits inside the right
  gutter beside the image, while a separate time row and 4-logical-pixel outer
  margins keep the scales clear of adjacent panels and window edges.
- The window title is centred, normal client-decorated windows have subtle rounded
  corners, and the waveform placeholder stays 3 rem (normally 48 logical pixels) high. The legacy
  `panels.waveform_fraction` setting is still accepted but no longer controls it.
- File menu text matches the popup menu size. The Close hover/press background
  follows the window corner, and status metadata has separate fields with tooltips
  and compact duration units. Sample domain and storage format use a middle dot.
  Hints show a heading, a muted current value at the same size, and an optional
  smaller muted one-sentence explanation without a terminal period. The duration hint shows a
  millisecond clock; the completed-analysis timing now has an explanatory hint.
  Wrapped explanations contribute their full height and stay inside the hint background.
- The Rust toolchain is now 1.97.1, which the GUI toolkit requires. `aspec`
  renders identically.

### Fixed

- Remembering the window and the recent files no longer pauses the window on a slow or stalled disk, and a change held back for half a second is now saved when that time is up rather than waiting for the next change or the window closing.
- Two Argand windows running at once no longer lose each other's remembered state: both keep the files they opened in the recent list, with the options that open them, and a setting changed in one is not reverted by the other.
- The crosshair, cursor readout and Alt guides appear as soon as a file opens or a hint or menu closes under a resting pointer, without moving the mouse first.
- Tab and the navigation keys no longer hide the mouse pointer, and the first key press no longer makes the crosshair and cursor readout blink.
- The cursor readout clears when the mouse leaves the window, and switching orientation keeps the crosshair under a resting pointer.
- The analysis hint now stays open once shown: moving the pointer away no longer closes it. A click outside, Enter or Escape closes it; Escape also undoes a range applied from it. While it is open, the plot ignores the pointer, wheel and navigation keys, and the click that closes the hint does not start a pan. A right click on the FFT summary also opens it.
- Opening a menu, the analysis settings or the file chooser, or switching to another window, now ends a drag in progress, and a drag keeps following the pointer across a hint.
- Stop Ctrl+U and other plot shortcuts from acting behind the open time-ruler context menu.
- Make the hinted spectrogram range in the status bar apply an available recommendation or restore the full range on click and Ctrl+R / Cmd+R without opening analysis settings.
- Correct the README Rust version badge to state Rust 1.97+.
- Hide the currently loaded file from Recent lists while preserving saved history and opening hints.
- Match the minimap waveform colour to the displayed spectrogram palette and keep the active and muted spans distinct in both interface themes.
- Show vertical time-ruler labels near both ends when they fit between the unit captions.
- Restore the README logo using the current B0 application artwork.
- Remove the four-pixel top gap above the vertical spectrogram and minimap.
- Restore Ctrl+Shift+plus/minus frequency zoom and prevent shifted symbol shortcuts from also zooming time. Top-row and keypad keys use the physical Shift state consistently.
- Spectrum dragging now pans both axes; ruler and minimap dragging remain constrained. Shift+wheel frequency pan and Ctrl+Shift+wheel frequency zoom also handle horizontal deltas emitted by Linux backends.
- File > Recent now shares the start page's available-file list, hiding missing
  files and directories without removing saved history or raw opening hints.
  Availability refreshes in the background when returning to the window or
  opening File; an already open menu keeps its entries stable until reopened.
- Alt coordinate badges keep a fixed width for the current ruler range and precision, center their text, and meet the guide lines without a gap.
- FLAC seeks discard old decoder packets, preventing incomplete progressive analysis and full-capture waveform scans.
- Time zoom keeps the current detail until a complete replacement is ready instead
  of flashing sparse previews. Deep zoom computes short ranges in one pass and
  avoids repeating identical display work; a retained wider picture fills known areas on zoom out.
- Resizing the GUI window or dragging its panel separator reuses a bounded
  spectral overview instead of restarting complete file analysis. Refinement
  continues during resizing, and status timing and colour levels remain stable.
  Cached cell overlap preserves peaks and weights mean power before shading;
  detail within a cache cell is limited by the documented overview resolution.
- Replacing a spectrogram during resize no longer destroys its GPU texture
  while a preceding frame can still be using it, which could freeze the window.
- Resize cursors return to the normal pointer inside the window, and the
  right-hand title-bar area no longer starts a resize when the window is expanded.

## [0.0.2] - 2026-09-01

### Changed

- The report is now one section per file: a header naming the file and its
  facts indented under it, comma-separated and each printed once. A single
  input takes six lines instead of twelve, and the batch line uses the same
  field names, order and units. The render's path now reaches stdout only
  when stdout is not a terminal, where a single file used to echo it even on
  a terminal that had just been told where the render went, and `-v` restores
  the sample count, the divisor, the scaling, the reduce mode, the levels in
  the file's own units and the render's full path.
- The range recommendation reads `try -d N to fit the drawn range` in the
  report, beside the range it argues with. The image footer keeps `sugg -d N`.
- Sample counts put a space before their unit: `43.2 Mspl`, not `43.2Mspl`.
- Dynamic-range selection now uses one option: omitting `-d` keeps the
  absolute `0...-110 dBFS` scale, a numeric value selects that range below the
  measured peak, and `-d auto` calculates and applies a peak-to-floor range.
  The separate `--ref` option was removed. Excessive non-auto ranges now carry
  a recommendation in the report and a yellow `(sugg -d N)` in the image
  footer; JSON reports requested, effective and recommended ranges separately.
- Axis tick density now follows the length of the axis and the measured width
  of its labels rather than a count fixed per axis, so a large render carries
  many more coordinates and a small one no longer overlaps them. Labels that
  would not fit whole inside the canvas are dropped with their grid lines
  instead of being clipped.
- Time axis labels read as a clock: `1:02:09` over a span of an hour or more
  and `3.07` below that. Ticks never step finer than one second and labels no
  longer carry fractional seconds.
- Axis units are named once beside the axis instead of on every tick: `MHz` at
  the head of the frequency labels and `dB` above the colour bar, with bare
  numbers under them. One unit is chosen for the whole frequency axis, so
  neighbouring values can no longer print as `999.999 Hz` and `1.000 kHz`.
- The plot's footer names the vertical scale as `dBFS, ENBW <bandwidth>` in one
  field, replacing `bin <bandwidth> · dBFS/bin`. The scale divides by the
  window's coherent gain rather than by a bandwidth, so its levels are not a
  density per hertz, and the bandwidth quoted is the window's equivalent noise
  bandwidth rather than the raw `Fs / N` bin spacing.
- Panels sharing an axis are given one set of tick values, so the waveform
  strip's time grid and the spectrum panel's frequency grid line up with the
  spectrogram's exactly. The spectrum panel gained frequency grid lines.
- The gutters holding axis labels are measured from the widest label the axis
  can print. Frequency labels on a tuned capture, such as `12.579887 MHz`, no
  longer run off the left of the image.

## [0.0.1] - 2026-08-28

### Added

- `aspec`, a command line tool that renders a signal file to a PNG: a
  spectrogram with an optional waveform strip, averaged spectrum and colour
  bar beside it.
- Container detection by content rather than by extension, covering WAV, FLAC
  and headerless files through `--raw <token>[@<rate>]`.
- Ten sample types across real and complex domains: `u8`, `i16`, `i32`, `f32`
  and CoolEdit `f16x8`, each as `rl_` or interleaved `iq_`.
- Two-sided `fftshift`ed spectra for complex captures and one-sided spectra
  for real ones, with frequency axes in physical hertz derived from
  `--center` and the capture sample rate.
- Streaming STFT that folds frames into image columns as they are computed, so
  memory follows the output size rather than the length of the capture.
- Waveform, PSD and colour-bar panels sharing the spectrogram's axes, selected
  with `--panels`.
- Six colour schemes, four window functions, configurable transform size, hop,
  dynamic range, reference level and column reduction.
- Span selection with `--start` and `--duration`, normalization control with
  `--normalize` and `--gain`, and format overrides with `--sample-type`,
  `--rate` and `--offset`.
- Batch processing of several inputs, each an exact path or a non-recursive
  filename mask, with a compact line per file and a run summary.
- A machine-readable report on stdout under `--json`.
- Continuous integration on Linux and Windows, and a tag-driven release
  workflow producing archives and checksums for both platforms.
- A workspace-wide lint policy: ten maintainability lints with explicit
  thresholds, enforced identically on a developer's machine and in CI.

[Unreleased]: https://github.com/o-kos/argand/compare/v0.5.0...HEAD
[0.5.0]: https://github.com/o-kos/argand/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/o-kos/argand/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/o-kos/argand/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/o-kos/argand/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/o-kos/argand/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/o-kos/argand/compare/v0.0.2...v0.1.0
[0.0.2]: https://github.com/o-kos/argand/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/o-kos/argand/releases/tag/v0.0.1
