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
- Executor: `gpt-6.1-sol` medium, the approved default role. (History for the
  record: on 2026-12-01 the owner first approved the coordinator's built-in session
  agent as executor because the Codex CLI was unreachable; that agent stopped on a
  usage limit after creating the branch and measuring the baseline, and the default
  executor continued the task.)
- Reviewer: `gpt-6.2-sol` medium through `codex exec`, in a separate read-only
  context, run by the coordinator after your work. This is an owner-approved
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

- Pending the owner's visual variant choice: insertion threshold 24 logical px,
  minimum gap 10 logical px, minor length 3 logical px, major tick colour source.
  Keep each choice in one named constant or small table.
- Select the densest allowed divisor with `major_spacing / divisor >= gap`, only
  above the threshold. Derive spacing from major step, visible span and axis length.
- Decimal divisors: 1/5 mantissas use 5,2; 2 uses 4,2. Clock divisors follow the
  assignment's human-friendly table. Skip sub-millisecond time or fractional samples.
- Compute toolkit-neutral minor marks separately from major layout. Use integer
  multiplication for sample coordinates, bounded counts and the major one-pixel
  escape rule. Suppress every major multiple by index, including negative ranges.
- Paint only ruler strokes, with no label or plot grid. Exclude caption rectangles
  and the existing 24 px reference-corner cell using current frame geometry.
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
| Document insertion threshold and minimum gap | Core boundary tests and architecture text | Pending | Owner final density choice pending |
| Thin subdivisions as major gaps shrink | Exact threshold/gap tests, production zoom/resize | Pending | Actual interactions required |
| Shared orientation/time/frequency policy | Core API and both GUI ruler integrations | Pending | Level scales excluded |
| Relative/absolute units, negatives, rollover, exact samples | Focused coordinate tests; hms/seconds/samples, UTC hour/midnight, baseband/RF production captures | Pending | No sample-coordinate mutation permitted |
| No major duplicates or caption/control collisions | Index tests and geometry tests; wide/narrow production inspection | Pending | Both orientations required |
| Preserve major output and grids | Existing major tests, separate vectors, grid on/off production comparison | Pending | CLI unchanged |
| Wide/narrow, zoom/pan, scale factors | Production matrix below | Pending | Xvfb does not establish Wayland acceptance |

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
major gaps and stay stable while held. Inspect caption and 24 px corner clearance.
Verify supported scale mechanisms before testing 1, 1.25, 1.5 and, if supported, 2.
Expected: majors/text/grid remain unchanged, minors are shorter and unlabeled,
regular coordinates stay readable without colliding with captions or controls.
Record expected/observed results, exact binary/revision identity in the external
report, and screenshots for each tested case. Input injection is not assumed:
xdotool is absent and will not be installed. Unsupported interactions remain
incomplete, keeping the PR Draft. Native Wayland/Windows/macOS and owner acceptance
are separate from Xvfb observations.

## Implementation steps

- [x] Read contracts, verify resources and branch base, inspect baseline.
- [x] Commit the implementation plan before product changes.
- [ ] ⚠️ Pass ordered gate, push and open Draft PR: baseline tests fail before implementation.
- [ ] Implement separate core minor policy and focused coordinate/spacing tests.
- [ ] Integrate separate GUI minor vectors and exclusion geometry with local tests.
- [ ] Update architecture contracts and Unreleased Added changelog entry.
- [ ] Complete ordered gate and production UI acceptance evidence.
- [ ] Incorporate owner's final visual constants and coordinator review findings.
- [ ] Move this plan to `docs/plans/completed/` before final review.

## Validation

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets --locked`
- [ ] `cargo test --locked`
- [ ] `cargo build --release --locked`, last after the checks pass
- [ ] Focused minor policy/coordinate and GUI exclusion checks.
- [ ] Running production application scenarios above, with explicit evidence limits.

### Baseline gate blocker

Formatting and all-target Clippy passed. The full `cargo test --locked` run
reported failures in three saving tests, two conversion UI tests and one
suppression UI test before it was interrupted (exit 130) after several conversion
tests exceeded 60 seconds. At interruption the log contained 619 `ok` and six
`FAILED` lines, not a completed suite result. No release build or push followed.
Logs: `/tmp/argand-274/plan-clippy.log`, `/tmp/argand-274/plan-tests.log`.

A focused reproduction using
`cargo test --locked -p argand processing::saving::tests::flac_band_and_rectangle_exports_are_encoded_before_publication -- --exact --nocapture`
failed: 0 passed, 1 failed, 633 filtered out, exit 101. At
`crates/app/src/processing/saving_test.rs:134`, `extract_flac(...).unwrap()`
receives `OutOfRange`. Evidence:
`/tmp/argand-274/baseline-failure-detail.log`.

Only this plan differs from main, so this is a pre-existing baseline failure,
not introduced by minor ruler work. Its cause is not established. Under the
assignment's stop condition implementation is paused for coordinator disposition.
It prevents the mandatory gate and belongs in the active blocking validation
record under CONTRIBUTING's first out-of-scope routing rule. Do not silently
repair saving/conversion/suppression in this ruler task. Coordinator should decide
whether to route a separate baseline repair and when this task can resume.
Production acceptance, minor API, painting, focused ruler tests, docs and changelog
remain unimplemented/unperformed. No PR exists.

## Post-completion

Coordinator controls independent review and owner decisions. Keep Draft until all
in-scope work, review and acceptance requirements are satisfied. Merge, branch
cleanup and release are outside this executor assignment.
