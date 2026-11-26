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
| Production UI behavior and appearance | Current release binary in isolated Xvfb, both corner placements, pointer and keyboard, radios, grouped frequency input, timestamp edit/empty clear, Enter/blur/Escape, menus/shortcuts, busy and unavailable states | Local scenarios pass | Owner manual acceptance pending, Xvfb does not prove native Wayland/other OS behavior |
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
- [ ] Obtain owner manual UI acceptance while the PR remains Draft.
- [ ] Move plan to `docs/plans/completed/`, rebuild current release and request Ready/full CI
  only after all agreed implementation and acceptance work is complete.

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
- [ ] Current Ready PR full CI succeeds explicitly on Linux, Windows and macOS.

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
and in dark/light themes. [Follow-up evidence](../ui/265-recording-scales/followup-acceptance.md)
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
theme. See [the acceptance report](../ui/265-recording-scales/acceptance.md) for exact
build identity, steps, captures and limits. Owner manual acceptance remains pending,
so this plan remains active and the PR remains Draft.

Follow-up verification: final formatting and all-target Clippy pass, 976 tests plus
doc tests pass, and the current release passed bounded isolated Xvfb scenarios.
The standard DatePicker opens by pointer/Enter, commits date/time immediately,
keeps the parent open for calendar clicks outside its original bounds and closes
its popup before the parent on Escape. Built-in clear survives current-document
save rebinding. Unchanged dismissal retains `.321` and precise internal offsets.
Both orientations, locale grouping and 640px light layout were checked. See
[the follow-up report](../ui/265-recording-scales/followup-acceptance.md). Owner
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
- [ ] Obtain owner manual acceptance. Passing presentation and no-op checks do not
  waive owner acceptance or native-platform limits.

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
  See [current acceptance evidence](../ui/265-recording-scales/readable-endpoints-acceptance.md).
- [x] Obtain exact-snapshot independent review and coordinator assessment: clean
  first round, no findings or declined findings.

## Related evaluation: vertical ruler labels

The owner requested [Issue #266 evaluation](266-vertical-ruler-labels.md) in this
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
  See [local production evidence](../ui/265-recording-scales/corner-button-acceptance.md).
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
  See [production evidence](../ui/265-recording-scales/corner-ink-acceptance.md).
- [x] Obtain independent exact-snapshot review and coordinator assessment.
  Fresh read-only `gpt-6.1-sol` high R2 is clean. R1 evidence findings P2/P3
  were accepted and resolved, with none declined. The coordinator assessed
  the final source, native comparisons and exact source/binary identity.
- [ ] Obtain owner manual acceptance. Native Wayland/Windows/macOS remain unverified.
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

- [ ] Replace only custom status button styling and remove unused helper pieces.
- [ ] Move vertical units, hitboxes and tick/badge collision intervals together.
- [ ] Add meaningful both-orientation bounds/collision regressions.
- [ ] Pass formatting, all-target Clippy, workspace tests and final release build.
- [ ] Exercise current production in isolated Xvfb: both orientations, themes and
  narrow windows, status hover/open, bottom-unit tooltip/context menu and badges.
- [ ] Obtain independent review and coordinator assessment of the exact state.
- [ ] Obtain owner manual acceptance. Native Wayland/Windows/macOS remain unverified.
  No remote publication is authorized.

## Post-completion

After accepted merge, verify accepted branch-head identity, unique/unpushed/untracked
work and clean checkout before normal branch cleanup under CONTRIBUTING. No release
or tag is authorized by this Issue.
