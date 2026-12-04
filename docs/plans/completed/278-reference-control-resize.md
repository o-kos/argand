# Issue #278: Keep the scale settings corner button attached during resize

Resolves #278.

## Overview

The standard Ghost button that opens Recording metadata and scales is positioned
from the previously retained plot geometry, so it can trail the rulers while the
window resizes. Place the existing button from the same current-frame geometry as
the rulers in both orientations without changing its 24 px appearance, behavior,
plot geometry, analysis requests, or startup work.

## Roles and risk

- Class: B. This is a local fix in the existing plot/reference GUI composition
  with concrete acceptance criteria. It does not change DSP, scheduling, cache,
  texture lifetime, public APIs, or data safety.
- Coordinator (primary): the current Kimi Code session, owner communication and
  final assessment, as explicitly directed by the owner.
- Executor: the current Kimi Code session, implementing directly as explicitly
  directed by the owner instead of delegating.
- Consultant: none unless focused investigation leaves a concrete unresolved
  technical question.
- Reviewer: `gpt-6.2-sol` high through the system `codex exec` CLI in a fresh
  read-only context, as explicitly directed by the owner.

These assignments are owner-approved deviations from the default role table.

## Context

`Shell::reference_control` currently creates a deferred absolute sibling of the
plot from `PlotView::geometry` and `panel_bounds`. The plot refreshes that
geometry during layout/paint. The existing corner zoom controls instead lay out
and prepaint their standard buttons inside the plot canvas from the current
frame's measured rectangles. The reference button must retain the standard
Ghost `Button`, existing pinned-panel lifecycle, accessible labels, tooltips,
and pointer/focus behavior. No new nonstandard widget is proposed.

The primary task remains inspecting and navigating a capture. The corner button
must stay centered in the bottom-right ruler intersection on every painted
frame, including horizontal and vertical orientations and fractional display
scales. Its existing keyboard and panel entry paths remain unchanged.

## Decisions

- Reuse the existing standard button and current-frame plot composition rather
  than adding timers, invalidation loops, or another layout pass. The button
  remains in the main layout tree, while a positioning-only wrapper applies the
  current corner offset during deferred prepaint. The wrapper adds no visual,
  focus, pointer, or keyboard behavior.
- Add focused coverage that distinguishes current-frame positioning from the
  retained previous-frame measurement.
- Start from the owner-selected local `feature/274-minor-ruler-ticks` revision.
  Minor ruler ticks are not part of this fix. After #274 was merged, integrate
  `main` and resolve its documentation conflicts so the final Pull Request diff
  contains only #278 changes.

## Rejected alternatives

- Keeping an absolutely positioned Shell sibling driven by retained or stale
  geometry: this cannot establish the required same-frame invariant. The
  retained sibling itself remains, but now receives current-prepaint geometry.
- Calling `prepaint_as_root` for the button from a deferred canvas: this performs
  a separate layout of the button subtree instead of retaining main-tree layout.
- Triggering another Shell render after geometry publication: this would add
  layout/paint work and could still permit a visibly stale frame.

## Acceptance criteria and evidence

| Criterion | Verification / scenario | Result | Limits or unperformed checks |
| --- | --- | --- | --- |
| The button matches the ruler corner on every painted frame during continuous resize in both orientations | A focused test forces the first resized frame with stale retained geometry; 36 production-application captures inspect settled post-resize frames at 100%, 125%, and 150% scale, with expected geometry and a fully painted bottom border verified for every capture | First-frame test and captured frames passed | The captures do not prove every intermediate frame, flicker absence, or continuous window-manager dragging |
| No jump or lag remains after resize ends | Inspect grow, shrink, and settled frames in both orientations | Passed for captured X11 frames | Native Wayland, Windows, and macOS were not exercised |
| Ruler geometry, plot size, and analysis requests are unchanged | Inspect the scoped diff and run the complete workspace suite | Passed | No new analysis request or separate layout pass was found |
| Cold-start and first-display performance | No timing benchmark performed | Not measured | Performance remains unverified even though the diff adds no analysis request or separate layout pass |
| Positioning is covered at 100% and 125–150% scale | Run the production application with `GPUI_X11_SCALE_FACTOR` at 1.0, 1.25, and 1.5 | Passed for captured X11 frames | Toolkit scale factor on X11, not a compositor-controlled native Wayland scale |
| Appearance and behavior remain unchanged | Exercise tooltip, click, pinned panel dismissal, outside click, reopening, orientation switching, and existing automated reference-control tests | Passed | Software rendering emitted DRI3 warnings on Xvfb |

## Implementation steps

- [x] Reproduce or isolate the stale-frame positioning path and add focused
  current-frame coverage. The new regression failed on the base revision with
  the Horizontal 1000x600 Button centered at x=784 instead of x=984.
- [x] Move the existing reference control to current-frame measured layout with
  the smallest supported composition change. The plot canvas publishes
  current-prepaint geometry to the existing deferred Shell sibling. The standard
  Button stays in the main layout tree and only its prepaint offset changes.
- [x] Update relevant UI architecture and inventory documentation if the
  positioning invariant changes.
- [x] Record the user-visible fix in `CHANGELOG.md`.
- [x] Complete automated and running-application validation.
- [x] Obtain and address independent `gpt-6.2-sol` high review.
- [x] Move this plan to `docs/plans/completed/` before final review.

## Validation

- [x] `cargo fmt --all -- --check`
- [x] `cargo clippy --all-targets --locked` (warnings are denied in `[workspace.lints]`)
- [x] `cargo test --locked`, including 638 application tests and doc-tests
- [x] `cargo build --release --locked`, after the checks above passed
- [x] Focused reference-control positioning and interaction tests
- [x] `python3 target/ui-acceptance-278/acceptance.py` against the current release
  binary on isolated Xvfb `:278` with disposable HOME/XDG configuration. Evidence
  is under `target/ui-acceptance-278/final-scale-{100,125,150}/evidence/`.
  The run covered six grow/shrink window sizes in both orientations at each scale,
  tooltip and pinned-panel interactions, outside-click and Escape dismissal,
  reopening, and `Ctrl+T` orientation switching. Each capture sequence started
  after a 250 ms resize wait, pointer positioning, and a further 50 ms wait.
  Every one of the 36 resized captures was accepted only after its X11 geometry
  matched the requested size and its complete bottom border was painted in the
  window border color. These are settled post-resize observations, not a
  continuous-drag or flicker recording. The owner desktop was not used. Native
  Wayland, Windows, macOS, window-manager frame dragging, and cold-start timing
  remain untested.

## Independent review

- Round 1, `gpt-6.2-sol` high: accepted both findings. The separate button
  subtree layout was replaced by main-tree layout plus a positioning-only
  deferred prepaint wrapper. The evidence now distinguishes forced first-frame
  regression coverage from settled X11 captures and explicitly leaves continuous
  dragging and flicker unverified.
- Round 2, `gpt-6.2-sol` high: no positioning defects found; both P3 evidence
  findings accepted. All application captures were retaken with expected
  geometry and fully painted bottom-border verification for every resized frame.
  Cold-start and first-display performance is now explicitly marked unmeasured.
- Round 3, `gpt-6.2-sol` high: clean final round with no substantive findings.
  The reviewer verified that all four earlier findings were resolved and
  confirmed the exact revision, clean worktree, patch hash, implementation, and
  revised acceptance evidence.

## Post-completion

- Wait for the Ready Pull Request's current-revision `ci/full` result and resolve
  all review conversations before squash merge.
- After an authorized merge, remove the accepted branch and linked worktree
  using the safe completion checks.
