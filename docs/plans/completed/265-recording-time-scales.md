# Issue #265: Recording start metadata and persistent scale presentation

Resolves [#265](https://github.com/o-kos/argand/issues/265).

## Overview

Allow recording-start metadata to be set, edited, cleared, saved and reopened.
Present time relative to the recording or as absolute UTC, and frequency relative
to baseband or as physical RF, without changing samples, sample coordinates or
analysis requests. Keep the presentation preferences between application launches.

Work takes place in the main checkout on the Issue branch. No linked worktree,
toolkit change, SDK rebuild, toolchain installation or build-directory change is
authorized. Existing ignored mock artifacts and build outputs are preserved.
The owner has approved storage, presentation controls, timeline semantics and UTC
interpretation of bare auxi. Product implementation is authorized.

## Current acceptance and integration status

On November 30, 2026 the owner accepted the accumulated visual result demonstrated
by the production source/binary binding in `target/issue265-utc-hint-title-source.json`.
Current approved UI uses the standard borderless Ghost SlidersHorizontal button,
plain Freq/Time tooltip rows with a shared title/keycap header, and idle Arrow
ruler cursors with directional cursors only during active ruler gestures. The
compact Recording metadata panel has a peer-sized title, quiet section labels,
indented rows, right-aligned controls and valid numeric Enter apply-and-close.
The standard DatePicker retains topmost-first dropdown Enter behavior.

Earlier geometric R/A/symbol corner, outline, idle directional/OpenHand ruler and
rich-tooltip-symbol decisions below are superseded historical stages. Earlier
pending owner-acceptance entries describe their then-current state, not an open
request for the now-accepted pre-integration visual result. Integration with main,
renewed tests and coordinator-led independent review are complete. Publication and
the current-revision remote CI merge gate are explicitly authorized.
The affected merge/gate fixes were assessed through regression coverage, clean
review and the bounded current-release native smoke.

## Roles and risk

- Class: A. Changes cross public core metadata, readers/writers, immutable history,
  asynchronous save guards and multiple GUI consumers. Data safety and timestamp
  correctness require independent review and current-revision evidence.
- Coordinator: `gpt-6.1-sol` medium, owner communication and final assessment,
  without product-code edits.
- Executor: `gpt-6.1-sol` medium, investigation, plan, implementation, tests,
  acceptance evidence and Pull Request operations.
- Reviewer: `gpt-6.1-sol` high, read-only in a fresh separate context.
- Consultant: none currently. A justified unresolved question may use
  `gpt-6.2-astra` high through the read-only Codex CLI under the repository rules.

## Context

- `SignalMeta` in `crates/core/src/signal.rs` carries effective sample rate,
  frequency reference, sample domain and length, but no recording start.
- `crates/io/src/riff.rs` reads the reference from `auxi`. The existing writer
  creates a 164-byte body with start/stop SYSTEMTIME slots at offsets 0 and 16,
  reference at 32 and sample rate at 36. Start/stop are currently zero.
- `crates/io/src/decoder.rs` and `crates/io/src/write.rs` already read/write FLAC
  Vorbis comments `AUXI` and `ARGAND_SAMPLE_RATE`.
- `crates/app/src/editing.rs` versions reference and selection together. Metadata
  changes advance dirty/save serials with immutable capture ownership. Shell
  updates reference presentation without requesting FFT analysis.
- `crates/app/src/navigation/time_ruler.rs`, `navigation/selection_entry.rs`,
  `axes/`, and `shell/plot/navigation_ui.rs` share ruler, cursor and editable
  selection formatting. Selection endpoints need inverse parsing as well as text.
- `shell/reference_ui.rs` provides the existing metadata panel and numeric editor.
  `shell/hints.rs` supplies the shared information-panel lifecycle.
- `shell/app_menu_ui.rs` has View / Time scale format. The time ruler has its own
  context menu; the existing spectrum context menu belongs to the plot content.
- `session.rs` persists the existing hms/seconds/samples format using advisory,
  atomic, merged session writes and guarded version compatibility.

Read the current architecture contracts in `docs/architecture/overview.md`,
`analysis-rendering.md`, `navigation-selection.md`, `ui.md`, `editing-io.md` and
`processing.md`, the control inventory, and the GPUI Kit coding/design and Argand
UI-acceptance skills before changing their respective paths.

## Decisions

### Approved storage and precision

- Recording start is UTC with one millisecond precision in both containers.
- WAVE/IQW uses the existing `auxi` start SYSTEMTIME fields. No private RIFF chunk,
  reserved-byte extension or unrelated metadata format is introduced.
- FLAC uses the existing VORBIS_COMMENT block with `DATE` and a full RFC3339 UTC
  timestamp, for example `DATE=2026-11-23T12:34:56.123Z`.
- Approved follow-up supersedes the original no-filesystem-default decision: absent
  embedded start uses supported creation time from the stable opened file as a clean
  initial origin. Never substitute modification/change time or the current clock.
  Missing or malformed metadata does not prevent valid sample data from opening.
  Samples, true rate and domain are preserved by metadata edits.
- Reference remains the physical frequency of baseband zero. Presentation changes
  retain the stored reference, including zero, with real one-sided and complex
  two-sided spectra unchanged.

### Approved controls and presentation preferences

- View / Time scale offers Relative and Absolute UTC. The existing relative
  formats hms, seconds and samples remain available and remembered independently.
- View / Frequency scale offers Relative and Absolute RF.
- The corresponding ruler context menus expose the same commands in either
  orientation. Do not repurpose the plot content's edit context menu.
- Ctrl+Shift+T toggles relative/absolute time and Ctrl+Shift+F toggles frequency
  presentation, using the existing Cmd mapping on macOS. Ctrl+T remains orientation.
- Store application-wide presentation preferences in the session file, retaining
  existing session safety and compatibility rules. They are not per-file metadata.
- Without recording start, Absolute UTC is unavailable with an explanatory reason.
  Effective time presentation is Relative, while the saved preference is retained.
- A small standard Button at the overview/frequency-ruler junction indicates both
  effective modes and opens one common panel: bottom-left or top-right according to
  orientation. The label order is always frequency/time, such as `R/A`.
- Remove the separate reference-frequency status-bar metadata button. The shared
  panel owns both metadata editors and both presentation mode groups.
- Use standard radio buttons for frequency Relative / Absolute RF, time Relative /
  Absolute UTC, and the relative time formats. Reuse the existing numeric reference
  editor and locale digit grouping for frequency values.
- Include the standard UTC DatePicker with seconds-precision time and built-in
  inline clear. Real user Change events commit immediately. Unchanged dismissal
  preserves exact origin. Escape closes popup before parent. No separate footer
  Apply/Cancel/Clear/close buttons are added. Numeric editing retains existing
  Enter/blur commit and Escape uncommitted-draft conventions, mutual exclusion,
  external-tooltip and focus policies.
- Cosmetic layout details may be refined during implementation and running-app
  acceptance. No new nonstandard widget is approved by this layout decision.

### Approved timeline and import semantics

- Full conversion, normalization, inversion, band suppression and same-length DSP
  retain recording start. Prefix deletion, time-selection export and extraction
  advance start to the first remaining input sample. Tail deletion retains start.
- Interior deletion, insertion and replacement that change duration clear start.
  Undo/Redo restore start together with content. Keep precise internal offsets to
  avoid cumulative rounding drift; serialization rounds to nearest millisecond,
  with maximum error 0.5 ms. Sample endpoints remain sample-accurate and are not
  quantized to metadata precision.
- Read and write bare auxi calendar fields as UTC, never the host timezone. The
  owner explicitly selected this interpretation after the source comparison.
  Document that external local-time writers (including the inspected SDRangel
  writer) cannot be distinguished by auxi alone; the user can edit actual start.
- Clearing the recording-start field clears metadata without a separate button.

### Implementation invariants

- Version recording start alongside reference and selection in immutable history.
  No-op edits stay clean. Undo/Redo/Discard restore effective metadata correctly.
- Metadata-only updates and presentation switches do not ask for a new analysis
  generation. Existing source metadata/hints/stamps and capture identity stay intact.
- Keep selections in integer sample coordinates and internal frequency coordinates.
  Apply presentation conversion at shared formatting and inverse-entry seams.
- Absolute endpoints use start plus physical sample offset; durations stay durations.
  Avoid epoch-sized floating-point addition that loses subsecond/sample precision.
- Saves use effective versioned metadata under existing source protection, staged
  publication, cancellation and stale-save guards. RAW cannot persist new metadata:
  follow the existing metadata-change Save As route rather than silently lose it.
- Define DATE duplicate/conflict and invalid-input handling, range validation,
  and start/stop auxi behavior explicitly in code/tests and current documentation.

## Rejected alternatives

- Replacing or clearing the stored reference to implement baseband display.
- Treating a date-only FLAC DATE as a known absolute recording-start instant.
- Claiming auxi has a universal UTC convention: primary implementations disagree.
- Adding BWF, iXML, GUANO or a private metadata chunk/block automatically. Existing
  auxi and Vorbis-comment mechanisms are the owner-approved storage scope.
- New status-bar metadata controls, comboboxes or panel action buttons.
- Mock-only UI acceptance, a toolkit test build, or an older installed binary as
  evidence for the changed production application.

## Acceptance criteria and evidence

| Criterion | Verification / scenario | Result | Limits or unperformed checks |
| --- | --- | --- | --- |
| Set, edit, clear and reopen start with reference | WAVE/native and decoder-backed layouts, RF64 where supported, FLAC DATE round trips; compare samples, count, rate and domain | Pass | Native Enter/blur clear/save/reopen verified |
| Safe invalid and absent metadata | Zero/short/malformed SYSTEMTIME, invalid dates, incomplete DATE, unsupported precision/zone and conflicting tags | Automated pass | UTC import convention documented |
| Correct UTC labels and entries | Start before midnight, fractional seconds, selection endpoints/duration, zoom and both orientations; absolute entry maps to original sample span | Pass | Both orientations and640px production scenarios verified |
| Presentation leaves data and analysis intact | Toggle each command entry point, inspect selection/view/reference and analysis request count/generation | Pass | Native analysis invariant also checked by GPUI tests |
| Persistent and consistent modes | Isolated session normal restart, unavailable Absolute, files with zero/missing reference, checked menu and radio state, corner frequency/time label | Pass | Normal restart verified Absolute/Baseband and retained Seconds |
| Metadata history and file safety | No-op/Undo/Redo/Discard, whole and selection saves, RAW Save As, stale save completion, source protection and cancellation regression cases | Automated pass | Existing publication regressions pass |
| Processing and timeline semantics | Agreed prefix/tail/interior/paste/extraction/conversion scenarios and undo/save/reopen | Automated pass | Precise private-conversion origin regression passes |
| Production UI behavior and appearance | Current release binary in isolated Xvfb, both corner placements, pointer and keyboard, radios, grouped frequency input, timestamp edit/empty clear, Enter/blur/Escape, menus/shortcuts, busy and unavailable states | Local scenarios pass | Owner accepted the accumulated UI on November 30, 2026; Xvfb does not prove native Wayland/other OS behavior |
| Current revision independently reviewed | Neutral exact handoff, fresh read-only reviewer, dispositions and clean final round or explicit remaining findings | Two rounds complete, final code clean | Review does not replace owner UI acceptance |

## Implementation steps

- [x] Resolve and record pending owner decisions before product edits.
- [x] Verify installed toolchain selection without triggering a proxy download,
  existing toolkit/SDK selection and workspace-local target setup before Rust work.
- [x] Add validated recording-start value and metadata propagation at core/I/O seams.
- [x] Implement auxi/DATE reading and writing, invalid-input handling and round trips.
- [x] Version metadata and apply agreed save, processing and timeline semantics.
- [x] Add shared relative/absolute presentation, endpoint entry and session persistence.
- [x] Implement approved corner button/common panel and synchronized menu/shortcut paths.
- [x] Update metadata, navigation, UI and session architecture documentation and changelog.
- [x] Complete targeted tests, full local gate, local production scenarios and independent review.
- [x] Obtain owner manual UI acceptance while the PR remains Draft (November 30, 2026).
- [x] Complete the implementation/acceptance gate and move the plan to `docs/plans/completed/`.
  Rebuild the publication revision and request Ready/full CI before the authorized merge.

## Validation

For the initial plan-only commit, review the diff and local links. No product code,
Rust build or test is claimed. The complete code-change gate applies before code
pushes; initial plan publication follows the coordinator's scoped workflow decision.

- [x] Targeted timestamp, I/O, history, presentation, inverse-entry and session tests.
- [x] Relevant production-control GPUI interaction regressions with normal cleanup.
- [x] `cargo fmt --all -- --check`
- [x] `cargo clippy --all-targets --locked`
- [x] `cargo test --locked`
- [x] `cargo build --release --locked`, after the checks above pass.
- [x] Isolated production Xvfb acceptance report with exact revision/local-diff identity,
  binary/build command, scenarios, observations and remaining limitations.
- [x] Independent review of the corrected exact code snapshot. Coordinator assessment remains part of final handoff.
Current Ready PR full CI must succeed explicitly on Linux, Windows and macOS
before the already-authorized merge. This is a remote merge gate, not an
unimplemented product task.

## Owner UI feedback follow-up

The owner rejected the initial visual balance and corner affordance after manual
inspection. Class A and the existing roles remain unchanged. Previous production
captures are historical evidence for the first implementation, not acceptance of
this correction.

Approved independent corrections:

- [x] Use a visibly outlined standard corner Button positioned from the actual
  minimap/frequency-ruler corner geometry in both orientations.
- [x] Give the reference NumericEditor and current timestamp Input matching
  standard outlined field frames without changing other property panels.
- [x] Align Frequency and Time sections on shared label/control columns. Label
  each Scale radio group and the relative Time Format radio group explicitly.
- [x] Use Relative / Absolute RF or Absolute UTC consistently in the panel and
  both main/ruler menus.
- [x] Route menu command rows through the shared command/keycap wrapper. Resolve
  explicit scale commands to their canonical toggle shortcut for presentation,
  preserving explicit selection behavior and avoiding duplicated key strings.
- [x] Verify pointer/keyboard, alignment, frame consistency and shortcut labels
  in automated tests and the current production application under isolated Xvfb.

Approved follow-up policy:

- Use the standard DatePicker with UTC date/time at Second precision and its built-in clear. Actual user changes commit immediately through the standard Change event. Opening or dismissing an unchanged picker preserves the exact internal origin and history. No separate millisecond field or footer buttons.
- Embedded recording start wins. Otherwise use filesystem creation time as the initial effective clean origin, obtained from the same stable opened file. Unsupported birthtime remains unset, without modification/change-time or current-clock substitution.
- Source metadata remains the embedded metadata for identity/reopen checks. Initial history carries the effective default. Save rebinding and private conversion do not reapply birthtime, so explicit clear remains cleared in the current document. Serialization remains nearest millisecond.

Focused regressions pass for the real corner center/containment at 800/640 widths
in both orientations, equal field frame edges/heights, preserved pointer/keyboard
reference stepping, actual rendered shortcut keycaps and idempotent explicit mode
selection. The existing 27 menu tests pass. Standard InputGroup supplies the
reference field's shared frame and contains the retained Input/buttons/unit,
without changing the other property editors.

The independent correction passed formatting, Clippy, all 971 tests and the release
build, followed by bounded production Xvfb checks in both orientations, at 640px
and in dark/light themes. [Follow-up evidence](../../ui/265-recording-scales/followup-acceptance.md)
records exact identity, actual input/outcomes and remaining decisions. Do not commit
or push this correction before coordinator assessment.

## Review progress

The first independent review identified three accepted corrections: preserve the
precise retained origin when an unchanged millisecond editor draft closes, step
relative durations in their own units while endpoints use UTC, and retain exact
origin through private conversion backing files. Focused regressions cover panel
blur/Escape without history or analysis changes, all relative duration modes and
sample fallback, and repeated conversions followed by millisecond user-file save.
The second independent review found all three root causes corrected and no further
findings. The test-only helper extraction was separately checked as behavior
preserving. Current formatting, Clippy and the complete test suite passed: 968
tests across the application, CLI, core, DSP, editing and I/O suites, plus doc tests.
The release build passed after that gate. Bounded production pointer/keyboard
scenarios passed in isolated Xvfb, including both orientations, menus/shortcuts,
metadata Enter/blur/Escape/clear/save/reopen, normal session restart,640px and light
theme. See [the acceptance report](../../ui/265-recording-scales/acceptance.md) for exact
build identity, steps, captures and limits. Owner manual acceptance remains pending,
so this plan remains active and the PR remains Draft.

Follow-up verification: final formatting and all-target Clippy pass, 976 tests plus
doc tests pass, and the current release passed bounded isolated Xvfb scenarios.
The standard DatePicker opens by pointer/Enter, commits date/time immediately,
keeps the parent open for calendar clicks outside its original bounds and closes
its popup before the parent on Escape. Built-in clear survives current-document
save rebinding. Unchanged dismissal retains `.321` and precise internal offsets.
Both orientations, locale grouping and 640px light layout were checked. See
[the follow-up report](../../ui/265-recording-scales/followup-acceptance.md). Owner
manual acceptance remains pending.

## Follow-up: concise absolute ruler marks

Owner request: omit `Z` only from absolute time tick labels. UTC/date captions,
cursor and selection readouts, DatePicker and RFC3339 millisecond storage retain
their existing semantics. The private shared `utc_tick` formatter serves both
ruler orientations and every tick precision, including date-rollover prefixes.
This bounded presentation-only follow-up is class B: one private formatter and
one existing GUI axis regression, with no public API, DSP or source-safety change.
Role assignments remain unchanged. A new scoped review covers this owner request
separately from the completed previous review cycle.

- [x] Remove the suffix only in `utc_tick`, preserving date context and decimals.
- [x] Extend the existing ruler regression to reject `Z`, run the required local
  gate and current release, and inspect the affected ruler in isolated Xvfb.
- [x] Submit the exact narrow snapshot and evidence for coordinator assessment.

## Follow-up: millisecond human time presentation

Owner-approved scope: all human time readouts and editable selection fields use
at most three fractional digits, the numeric locale's decimal separator and a
space between UTC date and time. Samples retain exact integer counts. Canonical
RecordingTime parsing/formatting and WAVE/FLAC metadata remain unchanged.
This follow-up is class A because it spans shared GUI presentation consumers and
more than five code/test files. Existing coordinator, executor and independent
reviewer assignments above apply. No new widget or toolkit change is required.

- [x] Cap GUI ruler marks, cursor/status readouts and selection fields at milliseconds.
- [x] Localize UTC formatting and inverse entry, retain safe large-coordinate sample fallback.
- [x] Verify millisecond stepping, rollover, unchanged high-rate drafts and frequency precision.
- [x] Complete the current gate/release and independent review evidence: formatting,
  all-target Clippy and 980 tests plus doctests pass. Round 1 accepted one UTC stepping
  correction, and round 2 is clean with no declined findings.
- [x] After explicit owner authorization following the two launch-review timeouts,
  execute bounded production Xvfb checks for localized UTC/relative presentation,
  unchanged high-rate drafts, canonical UTC stepping and the other orientation.
- [x] Correct selection-panel UTC endpoint clipping in the current Issue using
  measured standard Input/frame widths and both-orientation minimum-window evidence.
- [x] Owner acceptance obtained on November 30, 2026 for the accumulated final UI.
  Native Wayland/Windows/macOS runtime limits remain explicit.

## Follow-up: readable UTC endpoints and bottom date placement

The owner authorized correction of clipped UTC endpoint fields and moving the
horizontal time ruler's date to the bottom-right, immediately before UTC.
Class B: local GUI layout in selection-panel and axes modules, with existing
sample-coordinate, editing and metadata semantics unchanged. The existing
coordinator/executor/reviewer assignments apply. Reuse standard Inputs and their
existing shared painted frames, measuring actual text instead of guessing widths.

- [x] Fully show UTC endpoint dates, times and milliseconds in both orientations,
  including a 640px window, without overlapping fields or changing entry semantics.
- [x] Place horizontal date directly before UTC and reserve real label space.
  Keep vertical date placement, rollover tick prefixes and physical tick positions.
- [x] Verify meaningful geometry/input regressions: fmt, all-target Clippy and
  982 tests plus doctests pass, followed by the final production release build.
- [x] Exercise current production in isolated Xvfb at 1280x800 and 640x400 in both
  orientations, including actual endpoint edits, unchanged drafts and 1ms steps.
  See [current acceptance evidence](../../ui/265-recording-scales/readable-endpoints-acceptance.md).
- [x] Obtain exact-snapshot independent review and coordinator assessment: clean
  first round, no findings or declined findings.

## Related evaluation: vertical ruler labels

The owner requested [Issue #266 evaluation](../266-vertical-ruler-labels.md) in this
branch/PR scope because rotated text, UTC/date context and ruler gutters depend
on one another. This is a local comparison prototype pending an explicit owner
choice, with no product rendering change or setting yet. Publication remains
prohibited until owner review and separate authorization.

## Follow-up: geometric scale corner button

The owner approved the selected 24×24px two-row symbolic button in the existing
32px ruler intersection, with 4px surrounding clearance. Upper content names the
vertical axis and lower content the horizontal axis in either orientation.
Absolute uses concentric circles and Relative a rightward arrow with a starting
bar. Icons are geometric and centered in each half, with a horizontal divider.
No auxiliary axis markers, ruler resizing, plot padding or label movement.

Class B: presentation changes in the existing reference/status-control modules.
Coordinator and executor: `gpt-6.1-sol` medium. Independent reviewer:
`gpt-6.1-sol` high in a fresh read-only context. No consultation currently needed.
The standard outlined Button retains pointer, focus, keyboard, hover, tooltip,
disabled and panel behavior. Owner approval covers custom symbolic content only.
The locked standard Button supports child composition and fixed sizing, so no
custom interaction widget, SDK or dependency change is required.

- [x] Compose geometric symbols with orientation-aware effective mode order.
- [x] Preserve the existing ruler geometry and shared panel/action wrapper.
- [x] Update current architecture and changelog descriptions.
- [x] Verify ordering, exact button geometry and existing panel regressions.
- [x] Pass fmt, all-target Clippy, all 1021 workspace tests and final release build.
- [x] Exercise the current production binary in isolated Xvfb in both
  orientations and all four mode combinations, with hover, focus and panel use.
  See [local production evidence](../../ui/265-recording-scales/corner-button-acceptance.md).
- [x] Obtain independent review and coordinator assessment of the exact snapshot.
  Fresh read-only `gpt-6.1-sol` high R1 returned no substantive findings or
  declined findings. The coordinator verified source/binary identity and
  independently inspected the native state, focus and narrow dark evidence.
- [ ] Obtain owner manual acceptance. Linux/X11 evidence does not establish
  native Wayland, Windows or macOS behavior. No publication is authorized.

## Follow-up: scale corner foreground states

Owner feedback requires the scale symbols to match status summary ink at rest
and ordinary standard-control hover ink. The source comparison found that status
summaries use the shared `ControlForegrounds` muted/midpoint composition, the About
title Button uses Ghost hover ink, and the application-menu About row uses standard
menu hover ink. The outlined scale Button instead inherits the same full foreground
at rest and on hover. This is a presentation choice, not a different button widget.

Class B, existing coordinator/executor `gpt-6.1-sol` medium and fresh read-only
reviewer `gpt-6.1-sol` high. Reuse `ControlForegrounds` content composition with
explicit muted rest and accent-foreground hover colors. Keep the stock outlined
Button responsible for background, border, focus, pressed, open and disabled
behavior. Disabled content inherits the stock disabled foreground. Preserve all
symbol geometry, mode mapping, ruler geometry, tooltip and panel semantics.
Existing About, status summary and menu styles are outside this correction.
No new widget, dependency, toolchain or SDK change is required.

- [x] Reuse shared foreground composition for the scale symbols only.
  Give only this content a stable identity so the toolkit retains group-hover
  state. Existing status content and editor pointer-ink consumers are unchanged.
- [x] Verify existing consumers remain unchanged and disabled/open behavior stays coherent.
- [x] Run formatting, all-target Clippy, all 1021 workspace tests and final release build.
- [x] Compare actual production rest/hover ink with status and About in isolated
  Xvfb, light and dark themes, plus panel opening and keyboard focus.
  Center/outer-border hover and pointer-leave restoration pass in both themes.
  See [production evidence](../../ui/265-recording-scales/corner-ink-acceptance.md).
- [x] Obtain independent exact-snapshot review and coordinator assessment.
  Fresh read-only `gpt-6.1-sol` high R2 is clean. R1 evidence findings P2/P3
  were accepted and resolved, with none declined. The coordinator assessed
  the final source, native comparisons and exact source/binary identity.
- [x] Owner acceptance obtained on November 30, 2026 for the accumulated final UI.
  Native Wayland/Windows/macOS runtime limits remain explicit.
  No remote publication is authorized.

## Follow-up: standard status buttons and bottom vertical units

The owner requested standard status-bar button styling and the unit caption at
the bottom of the right vertical ruler in both plot orientations. Class B:
bounded presentation/layout in the status and axes GUI modules, including the
necessary cursor-badge collision seam. Coordinator/executor: `gpt-6.1-sol` medium.
Independent reviewer: fresh read-only `gpt-6.1-sol` high. Reassess if scope grows
past the Class A size/file thresholds. No consultation is currently needed.

Status inventory: File and Analysis summaries and actionable Range currently use
the custom status foreground scheme. Save/suppression/level/conversion dismiss
and Reopen buttons already use standard Ghost styling. Notices, cursor/status
readouts, adjustment text and nonactionable Range are informational, not buttons.
Use standard Ghost summaries and actionable Range with muted rest like About,
standard hover/open/focus/disabled states and the same compact geometry/actions.
The warning Range button retains its explicit warning sign and tooltip while
using standard button ink. Informational warning text retains semantic color.
Remove unused custom status-state helpers without changing approved scale-button
ink, fixed geometry or interaction. Existing About/menu behavior stays unchanged.

Place the right rotated unit above the bottom ruler intersection with the existing
outer clearance. A common caption bound must drive paint, hitbox and collision
placement. Reserve geometric bottom space for both downward time and upward
frequency coordinates. Cursor badges clamp above that same interval. Preserve
rotation, physical ticks, horizontal captions/date, numeric alignment and metadata
hint/context-menu semantics. No new widget or toolkit/dependency change is needed.

- [x] Replace only custom status button styling and remove unused helper pieces.
- [x] Move vertical units, hitboxes and tick/badge collision intervals together.
- [x] Add meaningful both-orientation bounds/collision regressions.
- [x] Pass formatting, all-target Clippy, all 1022 workspace tests and final release build.
- [x] Exercise current production in isolated Xvfb: both orientations, themes and
  narrow windows, status hover/open, bottom-unit tooltip/context menu and badges.
  Weak-signal Range pointer/shortcut transitions also pass. See
  [production evidence](../../ui/265-recording-scales/standard-status-bottom-units.md).
- [x] Independent review and coordinator assessment completed for the integrated final state.
- [x] Owner acceptance obtained on November 30, 2026 for the accumulated final UI.
  Native Wayland/Windows/macOS runtime limits remain explicit.
  No remote publication is authorized.

## Follow-up: scale tooltip content

Class B, coordinator/executor `gpt-6.1-sol` medium. The owner approved the
scale-tooltip-content mockup: heading, fixed Freq/Time rows with effective mode
symbols and labels, and a separate muted edit instruction. Reuse the corner's
geometric paint routine and standard passive Tooltip shell with the registered
EditReference action. Preserve all other tooltips and pending status/ruler edits.
By owner override, perform only implementation and a release build, without tests,
review, commits or native validation. Owner acceptance remains pending.

## Follow-up: unified tooltip shortcut headers

The owner approved one shortcut layout across application tooltips: muted plain
shortcut text at the right of the first title row, aligned by text baseline,
with descriptions and rich content below. Single-line hints keep one row.
Class B: shared presentation composition across the existing shell shortcut,
recent-file, status and recording-scale tooltip paths. Coordinator and executor:
`gpt-6.1-sol` medium. By explicit owner override, this follow-up performs only
implementation and `cargo build --release --locked`. Tests, formatting/Clippy
checks, review, UI launches/acceptance, commits and publication are excluded.
The standard Tooltip shell, registered binding resolution, platform notation,
zoom key names, passive lifecycle and suppression remain unchanged. Menu
keycaps and the separate interactive advice balloon retain their styling.

- [x] Share the baseline-aligned title/shortcut composition across all four paths.
- [x] Preserve tooltips without shortcuts and synchronize current documentation.
- [x] Build the current release and record exact source/binary identity.
  The earlier environment blocker is resolved through permitted host execution.
  The actual installed compiler is Rust 1.98.1 in the existing rustup toolchain,
  matching the repository pin, with automatic installation disabled. No
  toolchain, PATH, default, pin or SDK selection changed. The ordinary
  `cargo build --release --locked` succeeded. Source hashes are unchanged across
  the build and the current binary identity is recorded in
  `target/issue265-tooltip-shortcuts-source.json`. No tests, formatting/Clippy,
  review or UI validation were run for this follow-up.

## Follow-up: standard scale settings icon

The owner approved replacing only the corner button's two-row mode drawing with
one standard toolkit horizontal-sliders icon. Class B: local GUI presentation in
reference/status modules, retaining the outlined 24px Button, corner geometry,
foreground states, focus, panel action and rich tooltip mode rows. Coordinator
and executor: `gpt-6.1-sol` medium. Existing ruler captions already show effective
absolute time as UTC and relative time as the selected hms/s/# format in both
orientations. Frequency caption behavior is unchanged. By owner override, only
implementation and `cargo build --release --locked` are authorized here, without
tests, review, formatting/Clippy checks, UI launches, commits or publication.

- [x] Replace the button-only canvas with the toolkit SlidersHorizontal icon.
  Use the stock Button icon slot and native state inheritance, with muted rest
  like status summaries. Remove the now-unused custom content foreground wrapper.
- [x] Retain rich tooltip symbols and existing orientation-aware time captions.
- [x] Update current descriptions and build the release with source/binary identity.
  `cargo build --release --locked` succeeds with the unchanged installed Rust
  1.98.1 and immutable SDK. Current source/binary binding is recorded in
  `target/issue265-scale-settings-icon-source.json`, with source hashes unchanged
  across the build. Tests, review, formatting/Clippy and UI validation were not run.


Native checking found the initial icon blank: the enum is part of the full
catalog but its SVG is absent from the default component asset bundle. Add
SlidersHorizontal through the existing application `icon_assets!` composition,
like the retained toolbar/Tag icons, without changing toolkit dependencies or SDK.
Rebuild and repeat the affected native scenarios before claiming visibility.

The owner subsequently authorized focused native visual checking of this result
("Ну так проверь"). This supersedes the earlier no-launch restriction only for
this check. Use isolated Xvfb/configuration and the source-bound current release
for icon, corner geometry, hover, rich tooltip and both-orientation time captions.
Automated tests, review, formatting/Clippy, commits and publication remain excluded.

## Follow-up: restore tooltip keycaps and text alignment

The owner explicitly requested the existing shortcut pill in all shared tooltip
headers and actual shortcut/title text baseline alignment. Class B, coordinator
and executor `gpt-6.1-sol` medium. Reuse standard Kbd and the existing keycap
refinement, retaining action lookup and named zoom keys. Perform only the release
build and focused isolated native single/multiline tooltip checks. No tests,
review, formatting/Clippy checks, commits or publication are authorized.

The standard keycap refinement is restored through the shared header. Native
pixel checks found center alignment two pixels high and a six-pixel first-line
inset one pixel low. The final scaled five-pixel inset preserves wrapped-title
first-line placement and matches File/F11 and Grid/Ctrl+G baseline ink exactly.
Analysis/Ctrl+, is also visually checked. The current release build succeeds;
source/binary identity is in `target/issue265-tooltip-keycap-source.json` and
native captures/measurements in `target/issue265-tooltip-keycap-ui/`. This focused
Linux/X11 dark check does not establish other platforms or all theme/scale cases.

## Follow-up: directional ruler hover cursors

Owner-approved trial, class B: change only the ordinary ruler hover fallback.
Coordinator/executor `gpt-6.1-sol` medium. Horizontal screen rulers use
ResizeLeftRight and vertical screen rulers ResizeUpDown in either orientation.
Retain Space OpenHand, active pan ClosedHand, selection edge-specific cursors,
spectrogram Crosshair and unit-caption Arrow. Build release and perform focused
isolated native cursor checks. No tests, review, formatting/Clippy checks, commits
or publication are authorized. Toolkit, toolchain and SDK remain unchanged.

The release build succeeds. Focused production Xvfb observations confirm the
bottom left-right and right up-down cursors in both orientations, with OpenHand
while Space is held on either ruler, spectrum Crosshair and unit-caption Arrow.
Actual native cursor pixels and observations are in
`target/issue265-ruler-cursors-ui/`; Xvfb supplies no cursor-name atoms. Source and
binary identity are in `target/issue265-ruler-cursors-source.json`. Active pan and
selection-edge routing were inspected unchanged, not separately exercised here.
No automated tests or other forbidden checks ran. Native Wayland, Windows and
macOS remain outside this focused Linux/X11 trial.

## Follow-up: retain ruler cursor throughout new selection

Owner feedback found left press reverted the directional ruler hover to Crosshair.
Class B, coordinator/executor `gpt-6.1-sol` medium. The fresh selection constructor
stored Crosshair independently of origin. Share the screen-axis ruler mapping
between hover and fresh ruler selection, retaining it through press and drag.
Keep spectrogram Crosshair, existing edge/interior/Alt grabs and pan precedence.
Build release and observe actual native press/drag/release on both rulers in both
orientations, plus Space behavior. Tests, review, formatting/Clippy checks, commits
and publication remain excluded by owner override.

The release build succeeds. Focused native production Xvfb captures verify full
hover/left-press/held-drag/release on bottom and right rulers in both orientations:
directional cursors remain throughout, and Space retains its hand cursor. Native
cursor pixels are recorded in `target/issue265-ruler-selection-cursors-ui/` and
exact source/binary identity in `target/issue265-ruler-selection-cursors-source.json`.
The first hover observation was sampled before a settled frame; its retained
original record and successful fresh-entry recheck are both preserved. No automated
checks, review, commits or publication were performed.

## Follow-up: idle ruler arrows and borderless scale settings

Owner-approved class B correction, coordinator/executor `gpt-6.1-sol` medium.
Both rulers keep Arrow while idle, including Space and selection-edge hover.
Only active gestures use directional selection/resize cursors or ClosedHand pan.
Central cursor precedence must suppress idle Space/grab overrides on rulers while
preserving spectrogram behavior and active gesture ownership. Replace the scale
button's outline with the stock Ghost variant, retaining its 24px geometry,
standard icon/state styling, tooltip and panel action. No custom widget or
handmade border styling. Build release and check the actual current production
application in isolated Xvfb in both orientations, including idle/Space, full
selection/pan gestures and scale-button rest/hover/panel use. No tests, review,
formatting/Clippy checks, commits or publication are authorized.

The release build succeeds with the reverified unchanged installed Rust 1.98.1
and immutable SDK. Focused native Xvfb checks pass for both orientations and both
rulers: idle, Space-held idle and selected edge/interior hover show Arrow; active
selection press/drag shows the screen-axis cursor; release returns to Arrow.
Space pan press/drag shows ClosedHand and release restores Arrow even while Space
remains held. Spectrogram Crosshair/OpenHand behavior is unchanged and observed.
The stock Ghost scale button has no resting outline, retains its icon and 24px
placement, shows standard hover/open surfaces and opens its panel in both
orientations. Actual native cursor and button captures are in
`target/issue265-idle-ruler-ghost-ui/`, with exact source/binary identity in
`target/issue265-idle-ruler-ghost-source.json`. No excluded checks or operations ran.

## Follow-up: state-dependent scale-choice shortcuts

Owner-approved final class B design for both frequency and time scales.
Coordinator/executor `gpt-6.1-sol` medium. Keep only Relative and Absolute choices.
The checked choice has no shortcut; only the unchecked enabled target advertises
the existing toggle binding when the toggle itself is enabled. Direct choice
dispatch and checkmarks remain idempotent. Both View and ruler contexts use the
same builders and optional advertised-action wrapper. Other commands retain their
own-action shortcut lookup. No unconditional alias, new binding or hardcoded key.
Without recording start, Absolute UTC is disabled and neither time choice shows
a misleading toggle key. The earlier separate toggle-row trial is superseded;
its native artifacts remain historical. Only release and focused isolated native
menu/state/disabled checks are authorized, without tests, review, formatting/Clippy,
commits or publication.

The release build succeeds. Focused native Xvfb captures confirm frequency and
time menus in both states: one toggle key on the unchecked target, no key on the
checked row and no third command. Actual shortcuts and direct-choice clicks move
the checkmark/key placement correctly. Shared View submenus match. Clearing start
in the disposable document disables Absolute UTC and hides the key; Ctrl+Shift+T
leaves Relative unchanged. Evidence is in `target/issue265-scale-choice-shortcuts-ui/`
and exact source/binary identity in `target/issue265-scale-choice-shortcuts-source.json`.
No excluded checks or operations were performed.

## Follow-up: muted reference value in ruler hints

Owner-approved class B presentation correction, coordinator/executor
`gpt-6.1-sol` medium. Only the reference-frequency context row in the shared unit
hint uses theme muted foreground; heading, resolution and UTC context retain their
existing formatting/styling. Perform only release build and a focused isolated
native hint capture, without tests, review, formatting/Clippy, commits or push.
The release succeeds and the isolated production capture confirms the muted value
with unchanged heading/resolution. Source/binary binding is recorded in
`target/issue265-reference-hint-ink-source.json` and native capture in
`target/issue265-reference-hint-ink-ui/reference-muted.png`.

## Follow-up: muted recording-start value in ruler hints

Owner-approved class B correction, coordinator/executor `gpt-6.1-sol` medium.
Both context variants in the shared unit hint use theme muted foreground. The UTC
timestamp joins the reference-frequency value without changing the heading,
resolution or formatting. Only release build and one isolated native UTC hint
capture are authorized, without tests, review, formatting/Clippy, commits or push.

The release succeeds and the isolated native UTC hint confirms the gray timestamp
with normal title and unchanged resolution. Source/binary identity is recorded in
`target/issue265-time-hint-ink-source.json`; capture is
`target/issue265-time-hint-ink-ui/utc-muted.png`. Task-owned processes are stopped.

## Follow-up: conditional frequency-hint context

Owner-approved class B fix, coordinator/executor `gpt-6.1-sol` medium. Populate
frequency-unit reference context only for Physical mode with a nonzero effective
reference. Otherwise use the Frequency scale title without a context row. Preserve
resolution, muted formatting and UTC context. Rebuild
release and capture only Relative/nonzero, Physical/zero and Physical/nonzero
native hints. No tests, review, formatting/Clippy, commits or push are authorized.

The final release succeeds. All three native hints match the criteria, including
live Relative-to-Physical switching in one process. Evidence and source/binary
binding are in `target/issue265-frequency-hint-context-ui/` and
`target/issue265-frequency-hint-context-source.json`. Task-owned processes stopped.

## Follow-up: disable relative formats during Absolute UTC

Owner-approved class B fix, coordinator/executor `gpt-6.1-sol` medium. Shared typed
command availability disables hms, Seconds and Sample numbers under effective
Absolute UTC, matching the metadata panel. Retain the remembered relative format
and restore availability under Relative, including missing-start fallback. Only
release and focused isolated native menu checks are authorized, without tests,
review, formatting/Clippy, commits or push.

The release succeeds. Native View/context captures confirm disabled Absolute
formats, restored Relative availability and the remembered Seconds checkmark after
a disabled Samples click. Clearing recording start in the supported panel confirms
effective Relative fallback with enabled formats. Evidence and source/binary binding
are in `target/issue265-time-format-availability-ui/` and
`target/issue265-time-format-availability-source.json`. Task-owned processes stopped.
The analogous frequency inventory has no relative-only format group: its shared
menus/panel offer only Relative and Absolute RF. Reference metadata remains useful
in either mode, so no frequency change is needed.

## Follow-up: effective Relative frequency at zero reference

Owner-approved class A follow-up (six GUI code files), coordinator/executor
`gpt-6.1-sol` medium. Keep stored frequency preference, deriving one effective mode
from it and the document's nonzero reference. Missing/zero reference presents
Relative, disables Absolute RF and its toggle in shared policy/panel, and retains
metadata editing. Restoring nonzero reference restores the stored preference.
Menus, snapshot/mapping, panel and mode tooltips share this effective seam. No unit,
DSP, axes-model or I/O changes. Only release and focused isolated native reference
edit/menu/shortcut checks are authorized, without tests, review, formatting/Clippy,
commits or push.

The release succeeds. Native editing from Physical/nonzero to zero updates the
open panel to Relative with disabled Absolute RF. View/context and rich tooltip
agree; the zero-reference toggle does nothing and advertises no key. Restoring
nonzero reference restores saved Physical immediately, and the actual toggle then
switches to Relative. Evidence and binding are in
`target/issue265-effective-frequency-ui/` and
`target/issue265-effective-frequency-source.json`. Task-owned processes stopped.

## Follow-up: concise Recording metadata tooltip and shortcut

Owner-approved class B presentation/binding follow-up, coordinator/executor
`gpt-6.1-sol` medium. Rename current UI to Recording metadata. Use the unused
Ctrl+Alt+M (Cmd+Option+M on macOS) Shell binding for EditReference through shared
command policy. Keep the common keycap title header and plain effective Freq/Time
rows, removing tooltip-only symbols and instruction. Preserve the Ghost button,
icon, geometry and effective-state rules. Only release and focused isolated native
shortcut/open/Escape/tooltip checks are authorized, without tests, review,
formatting/Clippy, commits or push.

The release succeeds. Native captures confirm the concise title and common
shortcut keycap, plain Freq/Time rows without symbols or instruction, actual
Ctrl+Alt+M panel opening, Escape closing, and the renamed Edit menu item/key.
Evidence and source/binary binding are in
`target/issue265-recording-metadata-shortcut-ui/` and
`target/issue265-recording-metadata-shortcut-source.json`. Task-owned processes stopped.

## Follow-up: Recording metadata panel layout and confirmation

Owner-approved class B fix, coordinator/executor `gpt-6.1-sol` medium. Add the peer
semibold common heading, size from the longest standard control row with viewport
clamping, and align the existing value lane to the right. Valid numeric Enter and
panel Confirm apply and close through PinnedHint, while invalid values stay open.
Preserve current guarded metadata commits and Escape semantics. Standard DatePicker
Enter owns its topmost dropdown, which includes the TimeField; its closed trigger
opens the picker. No replacement widget or key interception. Only release and
focused isolated native layout/edit/confirmation checks are authorized, without
tests, review, formatting/Clippy, commits or push.

The final release succeeds. Native captures show a 342px compact panel with common
heading/right-aligned controls in both orientations, beside the Analysis peer.
Reference Enter applies 101.2 MHz and closes; reopening confirms it. Invalid text
stays open with an error. Changing the picker date to November 24 commits it,
Enter closes its dropdown first, and subsequent numeric Enter closes the panel.
The closed DatePicker trigger still opens its dropdown on Enter by toolkit contract.
Evidence and source/binary binding are in `target/issue265-metadata-panel-ui/` and
`target/issue265-metadata-panel-source.json`. Task-owned processes stopped.

## Follow-up: metadata heading hierarchy

Owner-approved final class B typography correction, coordinator/executor
`gpt-6.1-sol` medium. Match the Analysis peer title with text_sm/semibold in the
existing h6 heading. Use text_xs/normal and theme muted foreground for Frequency
and Time section labels, preserving the intergroup gap. Keep compact width, value
alignment and confirmation unchanged. This supersedes the larger-title trial.
Only release and one focused isolated native panel capture are authorized, without
tests, review, formatting/Clippy, commits or push.

The release succeeds. The focused native open-panel capture confirms the standard
peer-sized common title and quieter smaller muted section labels, retaining compact
layout. Binding and capture are in
`target/issue265-metadata-quiet-sections-source.json` and
`target/issue265-metadata-quiet-sections-ui/quiet-sections.png`. Task-owned processes stopped.

## Follow-up: indent metadata group rows

Owner-approved class B layout adjustment, coordinator/executor `gpt-6.1-sol`
medium. Keep the common title and group-label spine. Wrap each group's existing
rows with standard pl_3, retaining the right value edge and gaps. Include the
inset in content-measured width and rename Start UTC to Start, UTC. Preserve
confirmation and typography. Only release and one focused isolated native open
panel capture are authorized, without tests, review, formatting/Clippy, commits
or push.

The release succeeds. The focused native open-panel capture confirms all five
rows inset from the group spine, Start, UTC, and the common right control edge
without overlap/clipping. Binding and capture are in
`target/issue265-metadata-indent-source.json` and
`target/issue265-metadata-indent-ui/indented-rows.png`. Task-owned processes stopped.

## Follow-up: UTC hint title punctuation

Owner-approved class B copy correction, coordinator/executor `gpt-6.1-sol` medium.
Use Recording start, UTC in the production unit hint, preserving context/resolution.
Only release and one isolated native UTC hover are authorized, without tests,
review, formatting/Clippy, commits or push.

The release succeeds. The focused native UTC hint confirms the exact title and
unchanged muted context/resolution. Binding and capture are in
`target/issue265-utc-hint-title-source.json` and
`target/issue265-utc-hint-title-ui/utc-title.png`. Task-owned processes stopped.

## Integration and renewed validation

The owner accepted the accumulated visual changes in the current release, then
explicitly lifted the earlier build-only/no-tests/no-review restriction for
integration. This phase is class A. Coordinator and executor remain
`gpt-6.1-sol` medium; the coordinator prepares a fresh read-only
`gpt-6.1-sol` high review after the integration snapshot and local gate.

- [x] Preserve the pre-integration dirty patch, index and legitimate untracked evidence.
- [x] Commit the accepted accumulated UI changes locally, preserving normal hooks.
- [x] Fetch origin and merge origin/main into the current feature branch without rebase or push.
- [x] Revalidate the installed compiler/pin and approved immutable SDK graph after merge.
- [x] Run formatting, all-target Clippy and workspace tests, correcting branch-local failures.
- [x] Complete coordinator-led independent review and affected verification.
- [x] Build the current review release after checks, recording exact source identity. Rebuild if later review fixes affect source.

Earlier build-only validation records are historical evidence under the owner's
then-current restriction. They do not establish this phase's required local gate
or review. Earlier visual acceptance applies to the demonstrated pre-integration
source; assess any later merge/fix changes before carrying it forward.

The renewed local gate passes with the unchanged installed Rust 1.98.1 and
immutable SDK: `cargo fmt --all -- --check`, `cargo clippy --all-targets --locked`,
`cargo test --locked` (1030 passed), then `cargo build --release --locked`.
Logs and exact source/binary binding are in `target/issue265-integration/`.
Initial failures exposed stale accepted-UX assertions, a missing observational
rich-tooltip ID, maintainability limits and the incoming ready-test fixture's
SignalMeta contract. Corrections preserve the accepted UI and strengthen actual
ruler press/drag/release/pan, zero-reference dispatch/restoration, effective UTC
format availability and numeric Enter coverage. Focused reference tests (16) and
the ruler gesture regression pass before the full workspace gate.

R1's accepted documentation finding corrected the stale idle-ruler OpenHand
paragraph, retaining minimap OpenHand and active pan ClosedHand. Coordinator-led
R2 returned clean on the exact merged source and uncommitted gate fixes. No findings
were declined. The coordinator independently verified the snapshot, source/binary
identity, test totals and bounded native smoke.
A bounded production smoke on the gate-built release verifies the upstream
bottom-right analysis feedback clear of the bottom rulers, the unchanged compact
metadata panel opened through Ctrl+Alt+M, and Escape dismissal. Captures are in
`target/issue265-integration-ui/`. This confirms the affected merge/refactor paths,
not every earlier UI scenario or native Wayland/Windows/macOS. All task-owned
application/display processes were stopped, with owner settings/processes untouched.

## Publication authorization

The owner explicitly authorized committing and pushing the reviewed changes,
updating the existing Pull Request, requesting full CI, squash-merging after all
required current-head checks pass, switching to local main and deleting the
accepted feature branch with identity-bound cleanup. No tag or release is
authorized. Product code is unchanged after the clean final review; completion
edits only record that result and relocate this plan.

## Post-completion

After accepted merge, verify accepted branch-head identity, unique/unpushed/untracked
work and clean checkout before normal branch cleanup under CONTRIBUTING. No release
or tag is authorized by this Issue.
