# Recording/reference hints and stable corner/status layout

Owner feedback subsequently identified stale reference context after a live edit
and requested whole-millisecond resolution and common metadata field styling.
See the [follow-up report](266-live-reference-hints.md). This report's observations
remain bound to its earlier binary and do not establish live-edit behavior.

## Scope and identity

This scoped follow-up starts at local product commit
`26a6a8a8cbe4a478be05d85c538d2ce9653bc216`, with its plan committed before implementation
in `5d4e8166d878915c16391e00dc7653c51aa8e3d0`. It supersedes the preceding report's
visible-date UTC hint and overview-corner placement. Historical observations remain
bound to their earlier binaries.

The standard passive UTC Tooltip now shows `Recording start (UTC)`, the full
metadata timestamp with localized millisecond fractions and no T/Z, and adaptive
physical seconds per device pixel. The frequency Tooltip shows `Reference frequency`,
the actual metadata value in the document unit, including zero, and adaptive physical
Hz per device pixel independent of that unit. Relative axes retain the actual
reference context without being described as absolute. The stock upright outlined
R/A control occupies the bottom-right ruler intersection in both orientations.
The overview retains its configured thickness without a control rail. Cursor dBFS
keeps its existing values inside a fixed, measured, right-aligned compact slot.

No SDK, dependency graph or toolchain change was made. Rendering quality #273 and
minor ticks #274 remain outside scope. Publication is not authorized. Owner manual
acceptance and Windows/macOS native behavior remain unverified.

## Validation

Fmt, all-target Clippy and all **1018 workspace tests** passed. Release was built
last, afterward. Focused tests exercise canonical physical units in both
orientations, localized adaptive units, zero/nonzero reference values, an unchanged
recording origin after viewport changes, the actual stock corner/button bounds,
real Right-pointer dispatch outside ruler menus, and real dBFS/neighbor element
bounds for placeholders, ordinary values and an extreme overflowing value.

The full gate initially found two existing panel-lifecycle tests failing because
the horizontal time context-menu hit region still extended into the newly freed
corner. Its hit region now ends at the actual ruler boundary, like the frequency
ruler. Reference uses the standard BottomRight popover anchor in both orientations.
The two lifecycle tests and a new both-orientation pointer regression pass.

Final release SHA-256:
`d7ae57a546b02f1141815a915aa45dbb58840ab9b441edf6f9fef43a2aac74cd`.
The exact 12-Rust-file manifest is `target/issue266-hints-ui/source-manifest.json`.
Raw logs are `target/issue266-hints-{fmt,clippy,tests,release}.log`, with their
hashes/order in `target/issue266-hints-ui/validation.json`. The current source/binary
identity and native evidence hashes are in that directory's `identity.json` and
`evidence-manifest.json`. Independent exact-source and native-evidence review by the assigned `gpt-6.1-sol`
high reviewer completed cleanly, with no findings or declines. Coordinator assessment
verified the source/binary identity, critical semantics/geometry and bounded native
evidence. This establishes only the scoped Linux/X11 criteria. Owner manual
acceptance remains pending.

## Bounded native production checks

Only task-owned Xvfb `:169` was used, with isolated supported XDG state and no
Wayland or owner desktop connection. The production release ran at 640×400 logical
pixels, 125% scale, producing 800×500 captures. The light theme and ru-RU locale
were selected in isolated config. The supported `GPUI_X11_SCALE_FACTOR=1.25`
setting and physical/logical dimensions establish scale. The application log
confirms `MinimapSize::Px(16.0)`, seen as a 20-device-pixel overview including its
separator. The fixture is 2 s, 1 MHz complex WAVE, reference 100.1 MHz, UTC origin
2026-11-23T23:59:59.900Z. The same window switched orientation with Ctrl+T.

| Capture | Actual observation |
| --- | --- |
| [Horizontal UTC](266-vertical-labels/recording-hints/02-utc-hint.png) | Full recording start `2026-11-23 23:59:59,900`, `Resolution: 2,646 ms/pixel`. Horizontal visible date remains before UTC. |
| [Horizontal frequency](266-vertical-labels/recording-hints/03-frequency-hint.png) | `Reference frequency`, `100,1 MHz`, independent `2,717 kHz/pixel`. |
| [Tone level](266-vertical-labels/recording-hints/04-level-tone.png) / [noise level](266-vertical-labels/recording-hints/05-level-noise.png) | Pointer movement changes −12,3 to −157,0 dBFS. The field divider remains at device x=689 and the coordinate field does not move. |
| [Horizontal panel](266-vertical-labels/recording-hints/06-horizontal-button-open.png) | Right-click then Left opens the standard panel. Re-click closes it. The outlined A/A stays in the bottom-right ruler intersection, clear of the waveform. |
| [Vertical UTC](266-vertical-labels/recording-hints/08-vertical-utc-hint.png) | The same full recording origin with `5,155 ms/pixel`. Upright A/A remains at bottom-right and overview remains 16 logical pixels. |
| [Frequency zoom](266-vertical-labels/recording-hints/10-frequency-zoom-hint.png) | Two Ctrl+Shift+= zooms change the caption/reference unit to kHz while resolution independently becomes `337,382 Hz/pixel`. |
| [Time zoom](266-vertical-labels/recording-hints/11-time-zoom-hint.png) | Three Ctrl+= zooms change resolution to `644,33 µs/pixel`. The full recording origin stays unchanged even though the visible time is on the next day. |
| [Vertical panel](266-vertical-labels/recording-hints/12-vertical-button-open.png) | Right-click then Left opens the standard panel and re-click closes it. The actual button/outline fits the bottom-right cell at the minimum size. |

Raw capture 07 is geometry only and contains no visible Tooltip. It is not used as
hint evidence. Raw capture 13 records the final closed vertical panel. No additional
native platform/theme/scale matrix is claimed. Automated tests establish zero
reference formatting and extreme status overflow, rather than native screenshots.
Both task-owned application and Xvfb were stopped, recorded in `cleanup.json`.
