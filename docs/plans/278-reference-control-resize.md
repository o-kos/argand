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

- Keeping an absolutely positioned Shell sibling driven by retained geometry:
  this is the suspected stale-frame path and cannot establish the required
  same-frame invariant.
- Triggering another Shell render after geometry publication: this would add
  layout/paint work and could still permit a visibly stale frame.

## Acceptance criteria and evidence

| Criterion | Verification / scenario | Result | Limits or unperformed checks |
| --- | --- | --- | --- |
| The button matches the ruler corner on every painted frame during continuous resize in both orientations | Focused positioning test plus production-application resize on isolated X11/Xvfb | Pending | Native Wayland remains owner-observed unless separately available |
| No jump or lag remains after resize ends | Continue and end each native resize, then inspect the settled frame | Pending | Requires executable interaction and captured observations |
| Ruler geometry, plot size, analysis requests, and cold-start behavior are unchanged | Inspect the diff and focused tests; run the standard suite and compare resize behavior without extra analysis work | Pending | No formal cold-start benchmark is planned for this geometry-only move |
| Positioning is covered at 100% and 125–150% scale | Run focused scale cases and native Xvfb observations at available scale settings | Pending | Record exact available scale settings and any unperformed native case |
| Appearance and behavior remain unchanged | Exercise hover, click, pinned panel dismissal, orientation switching, and existing automated reference-control tests | Pending | Xvfb does not establish Wayland behavior |

## Implementation steps

- [ ] Reproduce or isolate the stale-frame positioning path and add focused
  current-frame coverage.
- [ ] Move the existing reference control to current-frame measured layout with
  the smallest supported composition change.
- [ ] Update relevant UI architecture and inventory documentation if the
  positioning invariant changes.
- [ ] Record the user-visible fix in `CHANGELOG.md`.
- [ ] Complete automated and running-application validation.
- [ ] Obtain and address independent `gpt-6.2-sol` high review.
- [ ] Move this plan to `docs/plans/completed/` before final review.

## Validation

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets --locked` (warnings are denied in `[workspace.lints]`)
- [ ] `cargo test --locked`
- [ ] `cargo build --release --locked`, after the checks above pass
- [ ] Focused reference-control positioning and interaction tests
- [ ] Current-revision production application on an isolated Xvfb display with
  disposable configuration/session and test data, including continuous resize
  in both orientations and supported scale settings

## Post-completion

- Wait for the Ready Pull Request's current-revision `ci/full` result and resolve
  all review conversations before squash merge.
- After an authorized merge, remove the accepted branch and linked worktree
  using the safe completion checks.
