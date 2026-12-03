# Issue #274: Intermediate ruler ticks

Resolves #274.

## Overview

Add unlabeled intermediate GUI ruler marks when readable major labels leave large
screen gaps. Preserve major ticks, labels, schemes and grid lines. CLI `aspec` and
level scales are outside the owner-confirmed scope. Minor marks are presentation
only and never affect samples, navigation, selection, analysis or persistence.

## Roles and risk

- Class A: the change adds public `argand-core::axis` API and changes ruler painting
  next to navigation and held-scheme contracts.
- Coordinator: the owner-facing primary agent, owner communication and final
  assessment.
- Executor: the coordinator's built-in session agent, an owner-approved deviation
  from the `gpt-6.1-sol` medium default decided on 2026-12-01. (For the record:
  the initial plan, baseline and plan update were written by the default executor
  `gpt-6.1-sol` medium before the owner reiterated the assignment; no product code
  came from it.)
- Reviewer: `gpt-6.2-sol` medium through `codex exec`, in a separate read-only
  context, run by the coordinator after execution. This is an owner-approved
  deviation (default: `gpt-6.1-sol` high), decided on 2026-12-01. Consultant: none.
- Nonstandard widgets: none. Rulers are domain canvas drawing under CONTRIBUTING
  "UI component selection"; no widget approval is needed. Add no standard control.
- Do not delegate to other tools or models and do not run `codex` yourself.

## Context

`argand-core::axis` chooses major spacing from real label measurements and the
1/2/5 decimal or clock ladders. GUI edge marks survive suppressed labels. Both
orientations use Across label metrics and six-logical-pixel major strokes.
`TickScheme.step` remains the major division used by held panning, keyboard pan,
Alt guides and the GUI 1 ms floor. Minor vectors must remain separate from
`TickLayout.ticks`, `Frame.time` and `Frame.frequency`.

Inherited real-label baseline (`/tmp/argand-274/baseline-major-spacing.md`):

| Presentation | 640x400 major gap (logical px) | 1280x800 major gap (logical px) |
| --- | --- | --- |
| hms | 51–87 | 42–104 |
| seconds | 51–100 | 42–103 |
| UTC | 87–152 | 89–131 |
| samples | 61–121 | 62–125 |
| frequency | 31–93 | 32–77 |

The baseline uses the application's label metrics, selected major steps and
rounded first/last offsets; it is a measurement, not running-app acceptance.
Local resources were checked without installation or configuration changes:
installed Rust 1.98.1 matches the pin and immutable GPUI Kit 0.9.1 SDK, and Cargo
uses ordinary workspace-local `target/`. Fetched main and branch bases match.

## Decisions

- Owner-confirmed on 2026-12-01 after visual variant review: insertion threshold 24 logical px,
  minimum gap 10 logical px, minor length 3 logical px, major tick colour source.
  Keep each choice in one named constant or small table.
- Select the densest allowed divisor with `major_spacing / divisor >= gap`, only
  above the threshold. Derive nominal spacing from major step, `scheme.span` and axis length.
- Decimal divisors: 1/5 mantissas use 5,2; 2 uses 4,2. Clock divisors follow the
  assignment's human-friendly table. Skip sub-millisecond time intervals (with an
  intentional `1e-9` relative tolerance) or fractional samples.
- Compute toolkit-neutral minor marks separately from major layout. Use integer
  multiplication for sample coordinates, bounded counts and the major one-pixel
  escape rule. Suppress every major multiple by index, including negative ranges.
- Paint only ruler strokes, with no label or plot grid. Owner decision of 2026-12-02
  after testing in the running application: minor ticks run along the full ruler
  length to its edge, with no along-axis exclusion before captions. As for major
  marks, a mark up to one pixel outside the visible range is clamped to the edge.
  3 px ticks from the baseline cannot reach the caption line box or the 24 px
  scale-control button (a minor mark with offset 0 can lie inside the top-left
  corner of the reference-corner cell rectangle, where the centred button's inset
  separates it). (Earlier drafts excluded minor ticks along-axis before captions,
  which caused visible gaps before `UTC` and `kHz` captions on both rulers.)
- Hold density with the major scheme during pan, release it with ordinary major
  remeasurement. Do not alter any major API output or held-scheme consumer.

## Rejected alternatives

- Put minor marks in major vectors: changes grid, CLI and navigation contracts.
- Add minor plot grid lines: outside scope.
- Change major density/formatting: outside scope and harms label readability.
- Independent policies per orientation: inconsistent physical coordinate cues.
- Add level-scale support: excluded by owner decision.

## Acceptance criteria and evidence

| Criterion | Verification / scenario | Result | Limits or unperformed checks |
| --- | --- | --- | --- |
| Document insertion threshold and minimum gap | Core boundary tests (`minor_ticks_respect_threshold_and_thin_with_major_spacing`, `minor_ticks_preserve_exact_boundary_order_and_major_scale_rounding`, `minor_ticks_nominal_gap_allows_one_pixel_rounding_difference`) and `docs/architecture/navigation-selection.md` | Passed | Owner-confirmed values (24 px nominal threshold, 10 px nominal min gap from `scheme.span`; rounded offsets may come 1 px closer for comparable spans) |
| Thin subdivisions as major gaps shrink | Exact threshold/gap tests in `axis_tests.rs`; Xvfb 1280×800 (`v6-horiz-1280x800-clock-baseband-grid.png`, 0.5 s / 5 divs) vs 640×400 (`v6-horiz-640x400-clock-baseband-grid.png`, 1 s / 5 divs, 5 kHz / 5 divs) | Partial (Xvfb static); passed (automated) | Interactive zoom/pan not exercised by automation (`xdotool` and `python-xlib` absent); on 2026-12-03 the owner directed proceeding with this limit recorded, which does not confirm these scenarios; held-scheme stability covered by `axis_tests.rs::minor_ticks_suppress_negative_and_zero_major_multiples_and_hold_density_during_pan` |
| Shared orientation/time/frequency policy | Core `minor_ticks` API; Xvfb horizontal (`v6-horiz-1280x800-clock-baseband-grid.png`) and vertical (`v6-vert-1280x800-clock-rf-grid.png`, `v6-vert-1280x800-utc-1khz.png`) | Passed (automated & Xvfb) | Level scales excluded by owner decision |
| Relative/absolute units, negatives, rollover, exact samples | Focused tests in `axis_tests.rs` (including high-index sample precision `2^55`, extreme scales `1e-307`/`1e307`, and UTC midnight crossing `23:00..01:00`); Xvfb captures for hms (`v6-horiz-1280x800-clock-baseband-grid.png`), seconds (`v6-horiz-1280x800-seconds-nogrid.png`), samples (`v6-horiz-1280x800-samples-grid.png`), absolute UTC (`v6-horiz-1280x800-utc-grid.png`, `v6-vert-1280x800-utc-1khz.png`), baseband negative complex frequencies, and physical RF (`v6-vert-1280x800-clock-rf-grid.png`) | Passed (automated & Xvfb) | UTC midnight rollover verified in `axis_tests.rs::minor_ticks_handle_utc_rollover_without_major_duplicates` (Xvfb UTC fixtures use creation time) |
| No major duplicates or caption/control collisions | Index tests in `axis_tests.rs`, GUI offset-collision filter `drop_major_collisions`, 2D device-pixel non-overlap and full-ruler continuity/tail tests in `axes_test.rs` (including owner's exact 0.6..1.0 kHz / 0.1 kHz major view in `minor_ticks_continue_past_last_labelled_major_beside_caption`, right-ruler tails in both orientations, and `2^47` offset-94 regression); all 9 `v6-*.png` Xvfb captures (including the similar 0..1000 Hz / 50 Hz major scenario `v6-vert-1280x800-utc-1khz.png`) confirm continuous minor ticks past the last labelled major without intersecting captions or the 24 px scale-control button in both orientations | Passed (automated); partial (Xvfb visual) | A coinciding 3 px mark under a 6 px mark of the same colour is not distinguishable on a screenshot, so "no duplicates at major marks" rests on automated tests; the non-overlap tests model layout geometry in panel coordinates (window origin and glyph raster are not modelled), so the mounted position rests on the Xvfb captures; native Wayland/Windows/macOS not run |
| Preserve major output and grids | All 1,043 workspace tests pass (including `aspec` CLI); Xvfb grid-on (`v6-horiz-1280x800-clock-baseband-grid.png`) shows major-only grid lines and grid-off (`v6-horiz-1280x800-seconds-nogrid.png`) shows zero grid lines | Passed (automated & Xvfb) | CLI unchanged |
| Wide/narrow, zoom/pan, scale factors | Xvfb 1280×800, 640×400 narrow (`v6-horiz-640x400-clock-baseband-grid.png`), scale 1.25 (`v6-horiz-800x500-scale125.png`, 1000×625 physical), scale 1.5 (`v6-horiz-800x500-scale150.png`, 1200×750 physical) via `GPUI_X11_SCALE_FACTOR` | Partial (zoom/pan not automated; the owner's decision to proceed is recorded) | Interactive zoom/pan not exercised by automation (`xdotool`/`python-xlib` absent); scale 2.0 not captured; Xvfb does not establish native Wayland/Windows/macOS acceptance |

### UI acceptance scenario plan

Use only the gate-built production release binary on a verified free task-owned
Xvfb display. Preserve existing server PID 2570618 and application PID 1534101.
Inspect supported launch options and actual configuration/session lookup before
launch, isolate all settings and disposable input data, explicitly select X11 and
unset the child Wayland selector. Store screenshots/logs only under
`/tmp/argand-274/`. Stop only verified task-owned processes.

Compare 1280x800 and 640x400, horizontal and vertical rulers, hms/seconds/samples,
relative time and UTC across hour/midnight including date prefixes, baseband and
nonzero-reference physical RF, negative complex frequency ranges, grid shown/hidden.
Exercise each ruler's zoom and held pan: minor density must thin/disappear at smaller
major gaps and stay stable while held. Inspect geometric non-overlap with captions
and the 24 px scale-control button mounted in the reference-corner cell (the
intersection of the two measured ruler bands), with minor ticks running continuously
along the full ruler length.
Verify supported scale mechanisms before testing 1, 1.25, 1.5 and, if supported, 2.
Expected: majors/text/grid remain unchanged, minors are shorter and unlabeled,
regular coordinates stay readable without colliding with captions or controls.
Record expected/observed results, exact binary/revision identity in the external
report, and screenshots for each tested case. Input injection is not assumed:
xdotool is absent and will not be installed. Unsupported interactions remain
unexercised by automation; the owner's decision to proceed with that limit is recorded
separately below. Native Wayland/Windows/macOS results are separate from Xvfb
observations.

## Implementation steps

- [x] Read contracts, verify resources and branch base, inspect baseline.
- [x] Commit the implementation plan before product changes.
- [x] Pass ordered gate through normal-user execution, push and open Draft PR.
- [x] Implement separate core minor policy and focused coordinate/spacing tests.
- [x] Integrate separate GUI minor vectors and exclusion geometry with local tests.
- [x] Update architecture contracts and Unreleased Added changelog entry.
- [x] Complete ordered gate and production UI acceptance evidence.
- [x] Incorporate owner's final visual constants and coordinator review findings.
- [x] Move this plan to `docs/plans/completed/` before final review.

## Validation

- [x] `cargo fmt --all -- --check`
- [x] `cargo clippy --all-targets --locked`
- [x] `cargo test --locked`
- [x] `cargo build --release --locked`, last after the checks pass
- [x] Focused minor policy/coordinate and GUI exclusion checks.
- [x] Running production application scenarios above, with explicit evidence limits.

### Independent review outcome

Independent review ran seven rounds:
- Rounds 1–4 (round 4 authorized by the owner on 2026-12-02 for the threshold-slack
  fix): round 4 returned no must-fix findings. The `v5-*.png` Xvfb captures correspond
  to the round-3/round-4 code, which predates the commit
  "fix(app): run minor ruler ticks continuously along the full ruler".
- Owner-provided observations on 2026-12-02: in the earlier build (before that
  commit), the owner observed visible gaps before the `UTC` and `kHz` captions
  on both rulers and directed that minor ticks run continuously along the full
  ruler length. This is recorded as an owner-provided observation of the earlier
  build, not acceptance of the current one. After that commit removed the
  along-axis filters and the application was rebuilt, the owner reported no
  functional remarks on 2026-12-02 (recorded as an owner-provided observation
  without claiming unverified interaction details).
- Round 5 (authorized by the owner on 2026-12-02 after that commit and
  "test(app): extract 2D caption and corner non-overlap helper"): returned no
  must-fix code findings. The two documentation findings (separating `v5` vs `v6`
  evidence/artifact claims and describing clearance to the 24 px scale-control
  button rather than being outside the corner cell) and the optional test
  strengthening notes (touching-edge intersection, half-toward-zero snapping, and
  right-ruler tail checks in both orientations) were applied in follow-up commits
  as test and documentation changes only. Product code did not change after the
  continuous-tick commit, so the release binary and the `v6-*.png` Xvfb captures
  remain valid.
- Round 6 (authorized by the owner on 2026-12-03 for the follow-up to round 5, which
  changes tests and documentation only): confirmed both round 5 documentation findings
  closed and found no must-fix issue in the tests. Its must-fix finding, that the
  owner record below omitted the condition of the 2026-12-02 authorization and could
  be read as confirming interactive zoom and pan, and its optional wording note (minor
  marks run to the ruler edge, not to the last mark inside the visible range) were
  applied as documentation changes only. Not applied: the optional note to assert
  `(value, offset)` pairs in the tail checks. Reason: the non-overlap and continuity
  checks already assert offsets, and the tail checks assert that marks beside captions
  are not filtered out.
- Round 7 (2026-12-03, confirming the round 6 fix under the owner's direction to
  complete the workflow): closed the round 6 must-fix finding and returned no must-fix
  finding. Its optional wording note, that the evidence table should say zoom and pan
  were not exercised by automation, was applied in the final plan commit.

### Owner observations and decisions

- 2026-12-02: after testing the rebuilt application, the owner reported no remarks on
  the functionality and authorized the commit, the push and the Pull Request
  description update once the review returned no findings.
- 2026-12-03: with the branch pushed and `ci/quick` green, the owner was told that
  the changes made after round 5 had not been reviewed by a further round and that
  interactive zoom and pan had not been exercised by automation. The owner directed
  completing the workflow with that automation limit recorded: a confirmation round
  on the changes after round 5, Ready, full CI, moving this plan to `completed/` and
  merge. The owner did not describe which interactions were exercised. This is a
  decision to proceed, not a confirmation of zoom or pan behaviour and not an
  automated result.

### Baseline sandbox diagnosis and resolution

The initial sandboxed gate reported I/O-related failures in saving, conversion,
suppression and replacement tests. The coordinator reproduced the exact saving
test outside the sandbox using the same binary without recompilation: it passed.
The coordinator also verified green main CI. These failures are sandbox artifacts,
not product defects, and require no Issue or product repair. Run each ordered gate
command, Xvfb, production application and capture tools through approved escalated
normal-user execution. If escalation is denied, stop and report the exact command.
Initial diagnostic logs remain under `/tmp/argand-274/`.

## Post-completion

Coordinator controls independent review and owner decisions. Keep Draft until all
in-scope work, review and acceptance requirements are satisfied. Merge, branch
cleanup and release are outside this executor assignment.
