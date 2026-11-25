# Post-main cursor ruler and UTC hint acceptance

## Revision and scope

Main was merged locally in `cb0f5e48a4c42aee8b9e6f070dd7c5c9783ca7f8`, with
`0d65e5a0f94edc81e0590386c68212953f1f300f` as its second parent. The implementation
plan is `ba0696a79c5da581ee8fa4bba95e5ec45b1823d8`. The exact external review packet
records the post-merge source manifest, merge-resolution diff and validation logs.
No toolkit, dependency graph or Rust toolchain change was made. Publication is
not authorized. Owner manual acceptance remains pending.

Cursor badges now share the selected tick formatter and precision. The right
badge rotates −90°. Vertical UTC ticks and captions contain no date. The existing
passive UTC hint retains resolution and adds the visible date or inclusive date
range. Horizontal date context is unchanged. Reference and Conversion suffixes
use the actual scaled frequency unit after integrating main.

## Independent review corrections

R1 accepted a P2 that cursor badges could cover caption ink. Both badges now
reserve measured caption intervals including their rings. R2 accepted a P2 that
an acute filled callout triangle could create an unbounded ring miter. R3 replaces
that triangle with two bounded axis-aligned leader strokes. The actual painted
stroke rectangles include square caps and are tested for caption clearance. The
true guide coordinate is preserved. Final R3 independent source and native evidence
review by the assigned `gpt-6.1-sol` high reviewer completed without further
findings. Both accepted P2 findings are resolved, with none declined. Coordinator
assessment verified the exact source, critical resource/geometry invariants and
bounded Linux/X11 native evidence. Owner manual acceptance remains pending.
Rendering quality #273 is deferred and minor ticks #274 are excluded. The PR stays
Draft and publication is not authorized.

## Native protocol and limits

Only verified task-owned Xvfb `:168` was used. Each case has isolated supported
XDG config/state/cache/data/tmp. The production release was launched directly,
with no Wayland or owner desktop connection. The fixture is 2 s, 1 MHz complex WAVE,
RF 100.1 MHz, UTC start 2026-11-23T23:59:59.900Z. ru-RU provides comma fractions.
The supported `GPUI_X11_SCALE_FACTOR` setting controls scale. Wide cases used the default 48 px overview: the initial helper supplied an invalid
unitless size, which correctly fell back to the default. Minimum cases use valid
`16px`, confirmed as `MinimapSize::Px(16.0)` in the application log and as
20/24 device pixels at 125/150% in native geometry. Explicit task-window keyboard focus is established because
this isolated X server has no window manager. Initial unfocused attempts and
intermediate/stale pointer captures are excluded from evidence.

Rotated text quality remains deferred to #273, not fixed or newly accepted here.
Minor ticks #274 are excluded. Linux/X11 is the only native platform tested.
Windows and macOS native behavior and owner manual acceptance remain unverified.

## Unaffected R2 observations

These observations used R2 release SHA-256
`a1e4d7575777463109766d5b8a6b28a37dfd7abf25da3b7a09cbb96c6c85b52c`.
The only R3 production change is the displaced badge connector. These captures
establish unaffected formatting, hint and standard-control behavior, not the
final connector geometry.

- Four captures taken during 112 Alt-held pointer motions over about 2.2 s show
  current readouts while moving, without a blank-until-stop interval. Cursor
  width remains stable. This is bounded visual observation, not an exact raster
  allocation counter or exhaustive frame recording.
- The vertical UTC hint shows `2026-11-23 … 2026-11-24` for the full view and
  `2026-11-24` after two zoom-in actions. Dates follow the visible interval rather
  than the recording origin. Both preserve resolution and have no `T`/`Z`.
- Right-click UTC opens the existing menu while suppressing the passive hint.
- The outlined Reference editor displays `100,1 MHz`. The plain Conversion carrier
  field displays the same scaled value and suffix. The conversion draft is
  dismissed without applying it.

## Final R3 validation

The final release SHA-256 is
`a4c192f32280a4da8a9bb0860e02df8afb013c4b13d92139eb638cd635d8d66c`.
The 16-file Rust source manifest SHA-256 is
`287facfdc55d12bd0a2fcdd8a3aa29fd8c2ed85866e2bb72571d76548c3619f4`.
The post-plan Rust patch SHA-256 is
`736bc79c9fbbf9b7f1a9731d3cd03319cff773ce5aa2cabbf75ad1c5665c15b6`.
Rust 1.98.1 and the immutable GPUI Kit 0.9.1 SDK were preserved.

The final `cargo fmt --all -- --check`,
`cargo clippy --workspace --all-targets --locked -- -D warnings` and
`cargo test --workspace --locked` all passed. The suite contains 1015 tests:
619 app, 51 CLI, 24 CLI integration, 50 core, 106 DSP, 12 edit and 153 I/O.
`cargo build --release --locked` ran after all checks and completed successfully.
Raw logs are `target/issue266-hover-{fmt-check,clippy,tests,release}-r3.log`.
The focused production geometry regression exercises the actual painted stroke
rectangles at 100/125/150%, both orientations and both ends. Cache/retirement,
sub-millisecond no-op and exact sample counts beyond2^53 are covered by the
production-route tests in this suite.

| Final native scenario | Observation and evidence |
| --- | --- |
| Wide horizontal, dark 100% | Both caption-adjacent badges keep caption ink clear. Elbow leaders have bounded caps with no miter spike and retain the true guide position. [Capture](266-vertical-labels/main-hover/r3-02-horizontal-caption.png). |
| Continuous movement, vertical time | 108 Alt-held motions over about 2.2 s, with four captures while moving. All four captured current badges rather than blank-until-stop readouts. [One capture](266-vertical-labels/main-hover/r3-focused-continuous-2.png). |
| Vertical UTC hint | Date is absent from ticks and caption. The passive hint contains the visible date range and resolution. [Capture](266-vertical-labels/main-hover/r3-03-utc-hint.png). |
| Minimum 640×400, dark 150% | Native 960×600. Caption-safe horizontal badges, negative baseband frequency, complete horizontal date and upright corner control. [Horizontal](266-vertical-labels/main-hover/r3-10-min150-active-horizontal.png). Vertical appearance has useful date-free UTC ticks and the 16 px overview/corner rail. [Vertical appearance](266-vertical-labels/main-hover/r3-18-dark150-vertical-cursor.png). The latter capture has no active Alt badge and is not evidence of moving cursor behavior. |
| Minimum 640×400, light 125% | Native 800×500. Active badges and leaders remain clear of captions in both orientations. [Horizontal](266-vertical-labels/main-hover/r3-15-light125-horizontal.png), [vertical](266-vertical-labels/main-hover/r3-16-light125-vertical-cursor.png). |
| Selection no-op | Ctrl+A, Ctrl+E, unchanged Enter, Tab, unchanged Enter preserve the displayed UTC endpoints and 2 s duration. [Before](266-vertical-labels/main-hover/r3-11-selection-before-noop.png), [after](266-vertical-labels/main-hover/r3-12-selection-after-noop.png). Native observation covers this whole-recording selection. Exact sub-millisecond sample preservation is established by automated regressions, not inferred from rounded text. |

The unaffected R2 standard-control captures are [Reference](266-vertical-labels/main-hover/05-reference-outlined.png)
and [Conversion](266-vertical-labels/main-hover/06-conversion-plain.png). Its visible-date
checks are [rollover range](266-vertical-labels/main-hover/08-utc-hint-rollover.png),
[context menu](266-vertical-labels/main-hover/09-utc-context.png) and
[zoomed date](266-vertical-labels/main-hover/10-utc-visible-date.png).

A bounded external idle observation after interaction measured 2 CPU ticks over 2 s
at 100 ticks/s (about 1% of one CPU). No sustained repaint loop was observed. This
is not an exact allocation counter. Cache reuse and resource bounds are supported
by the tests and earlier narrow proof. No extra production telemetry was added.
The task application and verified Xvfb process were stopped. Cleanup and exact
case/source/evidence identities remain in `target/issue266-hover-ui/`.
