# Live reference hints and common metadata field appearance

## Scope

This follow-up starts from `06307a6908e7eed7cd480adabd30125da6a64886`.
The Class A plan was committed before implementation in `184022b`.
The preceding [hint report](266-recording-reference-hints.md) established only
its recorded scenarios. It did not establish editing the reference before hovering
the hint. Owner feedback identified that missing scenario and supersedes any
broader interpretation of its acceptance claims.

Time resolution at or above 1 ms now rounds to whole milliseconds. Thus
2.646 ms becomes 3 ms and 123.456 ms becomes 123 ms, while 34.234 s retains
millisecond precision. Submillisecond resolution retains adaptive µs/ns detail.
Timestamp formatting and exact sample coordinates are unchanged.

The reference hint previously read the immutable capture's original reference.
It now reads the current editing-history reference, just as the Reference editor
does. Metadata-only initialization keeps the original value until editing history
exists, preserving plot availability without letting it override current edits. Relative and absolute frequency modes retain their own meaning. No new
invalidation cache or analysis request was added.

Reference now uses the same underlined standard Input/stepper/unit composition
as Analysis, File and Conversion. The standard DatePicker uses its supported
appearance(false) presentation with the existing dashed rest/accent focus line.
The picker, popup, clear action and metadata commit behavior remain standard.
Measured numeric/date row widths match. Their one-pixel height difference when
only the numeric field is focused follows the shared 2 px focus/1 px rest underline.

R/A geometry is unchanged. The separate button-variant proposal is still a
proposal awaiting the owner's decision. Rendering quality #273, minor ticks #274,
SDK/toolchain changes and publication remain outside scope.

## Validation status

Fmt, all-target Clippy and all **1019 workspace tests** passed. Release was built
last, afterward. Final release SHA-256:
`a37e6908040e749d0cfc7c198ff339507611f662ca1098cf390f5eaf2b629301`.
The exact six-Rust-file manifest and binary binding are recorded in
`target/issue266-hints-followup-ui/{source-manifest,identity}.json`.
Raw logs are `target/issue266-hints-followup-{fmt,clippy,tests,release}.log`;
`validation.json` records their hashes and build order. Independent exact-source
and native-evidence review completed cleanly, with no findings or declines.
Coordinator assessment confirmed these bounded criteria. Owner acceptance and
the separate R/A variant decision remain pending.

The current-history regression performs a real Input → Enter commit, checks the
production plot snapshot and laid-out frequency hint against metadata history,
then checks undo/redo in both relative and absolute modes. The immutable source
reference remains zero while the committed reference is 12,000 Hz. The test also
checks the held unit during editing. Locale/boundary tests cover rounded whole-ms
and finer submillisecond resolutions. Existing step/unit tests remain in use.

The old-binary native reproduction was incomplete: one bounded helper attempt
did not open the popover. It is not evidence that the old interaction passed or
failed. Its task-owned application was stopped. The source root cause is direct,
and final native acceptance must edit and commit the reference in the same open
file before hovering the hint, rather than change fixture metadata before load.

Windows/macOS native behavior and owner manual acceptance remain unverified.
No push or remote Pull Request update is authorized.

## Bounded final production observations

Only task-owned Xvfb `:170` was used, with isolated supported XDG state and no
Wayland/owner desktop connection. Final PID 483345 ran the release above at
640×400 logical pixels, 125% scale, light theme and ru-RU locale, producing
800×500 captures. The supported X11 scale setting and window dimensions establish
scale. Isolated config selects the supported 16 px overview. The same 2 s,
1 MHz I/Q WAVE stayed open throughout: original reference 100.1 MHz and recording
start 2026-11-23 23:59:59.900 UTC. No metadata file save or fixture replacement
was used to produce the edited hint.

1. Right-click then Left on R/A opened the standard panel. The retained Reference
   Input showed 100 100 kHz in relative mode.
2. Clicked the Input, selected all, typed `100200`, pressed Enter and observed the
   dirty marker and committed 100 200 kHz. Closed the panel with Escape and moved
   away/back to the frequency caption for a fresh passive Tooltip.
3. Reopened the panel, selected Absolute RF and closed it. Hover showed 100.2 MHz.
   Actual Ctrl+Z outside the panel restored 100.1 MHz and removed the dirty marker.
4. Hovered UTC, opened/dismissed the standard DatePicker without changing a date,
   opened Analysis for a visual style comparison, then closed it and used Ctrl+T
   to check the other orientation's UTC hint. The recording origin stayed intact.

| Capture | Direct observation |
| --- | --- |
| [Initial panel](266-vertical-labels/live-hints/01-current-panel.png) | Underlined Reference and transparent standard DatePicker, original 100 100 kHz. |
| [Actual commit](266-vertical-labels/live-hints/02-committed-reference.png) | Typed/committed 100 200 kHz, focus underline and dirty marker. |
| [Relative live hint](266-vertical-labels/live-hints/03-relative-live-hint.png) | Current 100 200 kHz after the same-file edit, with independent 2,717 kHz/pixel resolution. |
| [Absolute live hint](266-vertical-labels/live-hints/04-absolute-live-hint.png) | Current 100,2 MHz after switching mode. |
| [Actual undo](266-vertical-labels/live-hints/05-undo-reference-hint.png) | Restored 100,1 MHz and clean marker after Ctrl+Z. |
| [Horizontal UTC](266-vertical-labels/live-hints/06-whole-ms-utc-hint.png) | Full localized recording origin and 3 ms/pixel, replacing the previous 2,646 ms/pixel. Horizontal date remains before UTC. |
| [Standard picker](266-vertical-labels/live-hints/07-standard-picker-open.png) | Calendar/time popup still works, with the shared focus underline. Dismissed without changes. |
| [Analysis comparison](266-vertical-labels/live-hints/08-analysis-style.png) | Existing dashed/accent underlined property controls match the Reference convention. |
| [Vertical UTC](266-vertical-labels/live-hints/09-vertical-whole-ms.png) | Unchanged full recording origin, 5 ms/pixel, upright R/A in its unchanged corner. |

All selected captures were inspected. Zero-reference, redo and finer-resolution
boundaries are established by automated tests, not additional native interactions.
No wider theme/platform/scale matrix or rotation-quality acceptance is claimed.
Both task-owned application and Xvfb were stopped, recorded in `cleanup.json`.
