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
  than adding timers, invalidation loops, or another layout pass.
- Add focused coverage that distinguishes current-frame positioning from the
  retained previous-frame measurement.
- Keep the branch stacked on the owner-selected local
  `feature/274-minor-ruler-ticks` revision. Minor ruler ticks are not part of
  this fix.

## Rejected alternatives

- Keeping an absolutely positioned Shell sibling driven by retained or stale
  geometry: this cannot establish the required same-frame invariant. The
  retained sibling itself remains, but now receives current-prepaint geometry.
- Triggering another Shell render after geometry publication: this would add
  layout/paint work and could still permit a visibly stale frame.

## Acceptance criteria and evidence

| Criterion | Verification / scenario | Result | Limits or unperformed checks |
| --- | --- | --- | --- |
| The button matches the ruler corner on every painted frame during continuous resize in both orientations | Focused positioning test plus 36 production-application resize cases: 12 captures at each of 100%, 125%, and 150% scale | Passed | Linux X11/Xvfb only, using programmatic `XResizeWindow` rather than window-manager frame dragging |
| No jump or lag remains after resize ends | Inspect grow, shrink, and settled frames in both orientations | Passed | Native Wayland, Windows, and macOS were not exercised |
| Ruler geometry, plot size, analysis requests, and cold-start behavior are unchanged | Inspect the scoped diff and run the complete workspace suite | Passed | No formal cold-start benchmark was run |
| Positioning is covered at 100% and 125–150% scale | Run the production application with `GPUI_X11_SCALE_FACTOR` at 1.0, 1.25, and 1.5 | Passed | Toolkit scale factor on X11, not a compositor-controlled native Wayland scale |
| Appearance and behavior remain unchanged | Exercise tooltip, click, pinned panel dismissal, outside click, reopening, orientation switching, and existing automated reference-control tests | Passed | Software rendering emitted DRI3 warnings on Xvfb |

## Implementation steps

- [x] Reproduce or isolate the stale-frame positioning path and add focused
  current-frame coverage. The new regression failed on the base revision with
  the Horizontal 1000x600 Button centered at x=784 instead of x=984.
- [x] Move the existing reference control to current-frame measured layout with
  the smallest supported composition change. The plot canvas now publishes
  current-prepaint geometry to the existing deferred Shell sibling.
- [x] Update relevant UI architecture and inventory documentation if the
  positioning invariant changes.
- [x] Record the user-visible fix in `CHANGELOG.md`.
- [x] Complete automated and running-application validation.
- [ ] Obtain and address independent `gpt-6.2-sol` high review.
- [ ] Move this plan to `docs/plans/completed/` before final review.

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
  reopening, and `Ctrl+T` orientation switching. The owner desktop was not used.
  Native Wayland, Windows, macOS, and window-manager frame dragging remain untested.

## Post-completion

- Wait for the Ready Pull Request's current-revision `ci/full` result and resolve
  all review conversations before squash merge.
- After an authorized merge, remove the accepted branch and linked worktree
  using the safe completion checks.
