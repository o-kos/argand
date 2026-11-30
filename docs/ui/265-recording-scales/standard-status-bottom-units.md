# Standard status buttons and bottom vertical units

The owner requested standard status-bar buttons and the right vertical ruler's
unit caption at the bottom in both orientations. This corrects presentation and
caption placement without changing physical coordinates, analysis or metadata.

This report records an earlier bounded implementation snapshot. Later owner-approved
#265 refinements replace the geometric scale corner with the standard settings
icon and adjust tooltips, modes and metadata controls. Its source/binary identity
and scenario results remain historical evidence, not current full-branch validation.
The owner subsequently accepted the accumulated visual work and authorized renewed
integration, tests and independent review recorded in the active plan.

## Scope and implementation

File and Analysis summaries and actionable Range previously used custom status
foreground/background composition. They now use stock compact Ghost Buttons,
with muted resting ink like About and standard hover/open/focus/disabled states.
Their actions, keycaps, separators, density and panel ownership remain unchanged.
The warning Range action retains its explicit warning sign and explanatory tooltip
with standard button ink. Nonactionable Range remains informational and retains
semantic warning color. Save, suppression, level and conversion cancel/dismiss
and Reopen buttons already use standard Ghost styling and were not changed.
Notices, adjustment text, cursor readouts and ready status remain informational.

Unused custom status foreground mixing, variant styling, hover groups and advice
hover color are removed. The approved scale corner alone retains its symbolic
content foreground composition, exact size, axis mapping and existing behavior.

The right unit's common caption bounds now end above the bottom-right intersection
with existing outer clearance. The same bounds drive rotated paint, unit hint
hitboxes and cursor-badge limits. Time and frequency tick suppression reserve the
same geometric bottom interval despite opposite value-growth directions. Alt
badges move above it. Unit rotation remains -90 degrees, and vertical UTC has no
date. Horizontal captions, date spacing, numeric centering and physical tick/grid
coordinates retain their existing rules. Metadata/resolution hints and ruler
context-menu ownership use the updated caption geometry.

## Validation

Formatting, all-target Clippy and all 1022 workspace tests passed. The focused
axis/badge suite passed 33 tests. The new regression checks common unit paint/hint
centers and bottom collision clearance in both orientations, four device scales
and Hz/kHz/MHz/GHz units, including UTC time. Existing time-format, physical
resolution, geometry and badge-leader tests were updated for the approved bottom
caption interval and passed. Two initial failures were assertions of the previous
top-caption behavior, corrected before the successful final gate.

The exact tested state is plan HEAD `411caee` plus the five code-file changes
identified by [source/binary identity](standard-status-bottom-units/identity.json).
The final SDK-mode command `cargo build --release --locked` passed in 1m 13s,
after the successful final gate, using the unchanged installed Rust 1.98.1 and
selected immutable SDK. Source hashes were checked before launch and after cleanup.
The release SHA-256 is
`ace7b0fc9059386fc02eef4c66ab143b88223b1545875621c40a1a1e65fa7957`.
Its About hash names the plan revision because the product diff was uncommitted
when built. The recorded hashes identify the tested source and binary.

## Executed production scenarios

All production interaction used verified task-owned Xvfb `:170`, X11, scale 1,
ru-RU formatting, supported isolated XDG config/state/cache/data/temp paths and
`WAYLAND_DISPLAY` unset only in each task-owned child. Light large windows were
1280×700. Both orientations were also checked at 640×400 in both light and dark
themes. Every configuration loaded supported `minimap_size = "16 px"`, with no
fallback. The original synthetic 2s, 1MHz I/Q fixture supplies RF reference and
UTC start metadata. The weak copy preserves those RIFF metadata chunks, dividing
PCM16 sample values by 1024 with integer rounding solely to trigger the existing
low-signal range recommendation. Its quantization is fixture preparation, not an
application processing result.

| Scenario | Actual observation | Evidence |
| --- | --- | --- |
| Standard status hover | File now changes its foreground with the standard Ghost hover. Analysis uses the same standard hover. Density, separators and neighboring informational text remain in place. Dark File also changes foreground normally | [Status comparison](standard-status-bottom-units/status-contact.png) |
| Status panels and open states | File and Analysis clicks open their existing panels in light and dark themes. Their triggers show stock open presentation. Escape dismisses the panel. The dark narrow Analysis panel fits the viewport | Raw `light-file-open.png`, `light-analysis-open.png`, `dark-narrow-file-open.png`; [dark Analysis](standard-status-bottom-units/dark-narrow-analysis-open.png) |
| Actionable warning and range transitions | Weak signal shows neutral warning sign plus 110 dB. Hover explains the low level, recommends 120 dB and shows Ctrl+R. Pointer click applies 120 dB. Ctrl+R restores full 110 dB with warning, and the next Ctrl+R applies 120 dB again | [Warning tooltip](standard-status-bottom-units/weak-light-range-hover.png), [pointer correction](standard-status-bottom-units/weak-light-corrected.png); raw `weak-light-full.png` and `weak-light-recorrected.png` |
| Units at the bottom | Right frequency MHz in horizontal orientation and right UTC in vertical orientation sit above the scale corner, with no visible numeric/caption overlap. Both narrow orientations/themes fit | [Narrow four cases](standard-status-bottom-units/narrow-contact.png) |
| Unit hints follow the caption | Hover at the bottom frequency unit shows 100,1 MHz reference and physical resolution. Hover at bottom UTC shows the full recording start and whole-millisecond resolution. Light large and dark/light narrow UTC paths were exercised | [Frequency hint](standard-status-bottom-units/light-frequency-bottom-hint.png), [UTC hint](standard-status-bottom-units/light-utc-bottom-hint.png), raw narrow hints |
| Context menus follow bottom units | Right-click at the moved frequency unit opens its RF mode menu. Right-click at the moved UTC unit opens Relative/Absolute UTC and relative format commands. Escape dismisses each menu | [UTC menu](standard-status-bottom-units/light-utc-bottom-menu.png); raw frequency and dark narrow UTC menu captures |
| Cursor badges clear bottom units | With the pointer inside the spectrum near its bottom-right and Alt held, frequency and UTC right badges clamp above the new bottom unit interval. Their bottom counterparts clear horizontal captions. Both orientations were observed in dark narrow production | [Frequency badge](standard-status-bottom-units/dark-narrow-horizontal-alt.png), [UTC badge](standard-status-bottom-units/dark-narrow-vertical-alt.png) |

The selected contact sheets magnify actual captures, not simulations. The status
comparison's before capture comes from the prior verified release identified in
raw `before-identity.json`. All four final narrow captures, both hints, the UTC
menu, status hover/open examples, warning/corrected/full states and both Alt-badge
examples were visually inspected. Early Alt observations with the pointer in the
ruler gutter showed no badge: the established readout contract requires the
pointer inside the spectrum. The final observations use that supported scenario.

Existing nonactionable warning color, disabled/busy guards and cancel/reopen
controls were audited in source and covered by the workspace regression suite.
The cancel/reopen buttons were not separately exercised in this bounded run;
their code is unchanged. Fractional-scale placement is automated evidence at
1/1.25/1.5/2, while this native run uses scale 1 only. No pixel-extrema or universal
color-equality claim is made from these screenshots.

Raw evidence, scripts, supported config/session files, X11 bounds, source identity
and cleanup are retained under `target/issue265-standard-status-ui`. Gate logs are
`target/issue265-standard-status-{fmt,clippy,tests,release}.log`; the focused log is
`target/issue265-standard-status-focused.log`. All task-owned applications and
Xvfb were stopped after identity verification. No owner desktop/settings, active
application, source capture or installed toolkit was changed.

## Limits

Owner manual acceptance and independent review remain pending. Xvfb does not
establish native Wayland, Windows or macOS behavior. No remote publication is
authorized.
