# Issue #275: Migrate Argand to GPUI Kit 0.12.0

Resolves #275.

**Status:** completed and accepted by the owner on 2026-12-04. The owner authorized
the remaining standard workflow: final plan/docs push, Ready/full CI, squash merge
and safe branch cleanup after all required exact-head checks pass. This supersedes
earlier stage-specific Draft/acceptance holds below. No release or SDK removal is
part of executor finalization; conditioned old-SDK cleanup is coordinated separately.

## Overview

Upgrade Argand's source toolkit and standalone SDK producer from GPUI Kit 0.9.1
to 0.12.0, using its ordinary default gpui-pre 0.3.15 backend with X11 and Wayland.
Preserve recording-start UTC, precision, clearing and commit semantics. Retain the
current renderer workarounds and application controls unless compilation proves a
migration is necessary, with the separately approved focus-guard follow-up below.
No DSP, session-schema or optional UI redesign is in scope.

## Roles and risk

- Class A: toolkit/backend/renderer graph and SDK integration across multiple files.
- Coordinator: `gpt-6.1-sol` medium, owner communication and exact-result assessment.
- Executor: `gpt-6.1-sol` medium, investigation, implementation, validation and Draft PR.
- Reviewer: `gpt-6.1-sol` high, fresh read-only context, coordinated separately.
- Consultant: `gpt-6.2-astra` high through read-only Codex CLI only if needed.

## Decisions and boundaries

- Owner-approved scope supersedes the original Issue's 0.11.0/shared-project target:
  migrate Argand only to 0.12.0. Wireroom is frozen and must not be changed.
- Use the clean main checkout on a normal Issue branch. No additional worktree.
- The initial Rust 1.98.1 constraint was superseded after the concrete upstream
  compiler failure: the owner explicitly authorized replacing it with stable
  1.100.1, updating the Argand pin/minimum and removing the old installed
  toolchain after verification. Preserve features outside the agreed graph,
  workspace-local target paths and the current machine-local SDK selection.
- Leave the installed 0.9.1 SDK immutable during implementation. After portable
  validation and clean independent review, the owner explicitly authorized building,
  installing and selecting the new SDK. Removal of the old SDK is conditioned on
  successful build and completion of this Issue, with consumer/reference checks
  coordinated separately. Do not delete it during validation.
- The portable source path may be built now. Do not remove SDK selection merely
  to exercise source mode, which bypasses the selected SDK by feature.
- Keep chrono/jiff conversion at the standard DatePicker string boundary without
  adding an application jiff dependency if the toolkit API permits it.
- Apply the project UI acceptance workflow. Native runs use isolated Xvfb, never
  the owner's desktop. X11 evidence does not establish native Wayland behavior.
- Missing-icon diagnostics are upstream debug-only, once per rendered missing
  path. Portable source release builds gain no such warnings; SDK diagnostics
  follow the producer profile.
- No Ready transition, merge or release in the present authorization.

## Context

The source app aliases GPUI Kit in `crates/app/Cargo.toml`. The standalone producer
has its own lock and exact toolkit pin. SDK identity creation, verification and
the app build guard must agree with that version. Release notice collection also
checks the exact assets version. The standard DatePicker now uses jiff rather
than chrono. Existing menu/Element/Path APIs need an exact-source audit, not
speculative replacements. Relevant architecture remains in the overview and UI
documents, with SDK integration in `docs/development/gpui-sdk.md`.

## Acceptance criteria and evidence

| Criterion | Verification / scenario | Result | Limits |
| --- | --- | --- | --- |
| Reproducible 0.12.0/default 0.3.15 graph with X11 and Wayland | Both locks, feature tree, source build | Portable source checks passed | No enabled Fast or registry patch; native Wayland untested |
| Recording start retains UTC, original fractional precision, clear/commit behavior | Existing and focused DatePicker tests plus production interaction | Automated and native X11 scenarios passed | Extended platform coverage remains unperformed |
| SDK producer and consumers agree and reject stale installations | SDK safety tests, build guard and explicit new-SDK validation | Passed on new explicitly selected SDK | Old SDK retained pending conditioned cleanup |
| UI and renderer regression checks | Tooltips, buttons, menus, popup focus, ordinary released gesture, rulers and settled resize in production Xvfb | Local X11 scenarios passed | Native Wayland, Windows/macOS, compositor-intercepted release and continuous-drag/flicker checks remain unperformed |
| Correct release notices | Packaging policy tests and current-graph notice collection | Passed | No publication |

## Approved follow-up: delegate Button focus protection

After the read-only stock-control audit, the owner approved only the first
candidate: remove redundant right/middle `keeps_focus` capture where standard
GPUI Component 0.12.0 Button already prevents default mouse focus. Preserve
existing left activation, styles, identities, popup ownership and title drag.
No menu-row, Advice, numeric, shortcut, title-bar or corner redesign is authorized.

The covering controls are the application menu button, both orientation and
selection groups, Grid, About, File information, Recording metadata, Analysis
settings and actionable range. Inspect enabled and disabled Button/Group/Popover
paths separately; retain a narrow guard wherever a non-Button or unprotected
structural case genuinely requires it. `title_control` keeps its left-press and
double-click propagation barriers, and bare toolbar gaps retain title dragging.

Expected behavior: Right/Middle neither changes the previous focus nor activates
commands/panels. An ordinary focusable non-Button remains a positive control for
native GPUI focus dispatch. Left activation occurs once; disabling/re-enabling,
nested popups and gap/drag behavior stay unchanged. Verify focused automated
scenarios and actual current production Xvfb input before fresh independent review.

- [x] Inspect and identify the redundant versus still-required guard consumers.
- [x] Replace only proven redundant capture with stock Button behavior and extend focused coverage.
- [x] Refresh the local fmt/Clippy/test gate, followed by final release build.
- [x] Execute isolated Xvfb positive/negative focus and left/gap scenarios.
- [x] Refresh exact evidence/handoff and obtain independent review, including the owner-authorized targeted exception.

Observed boundary: completely removing the guard fails on Middle over the bare
orientation group frame, outside the child Button bounds. Orientation/selection
group wrappers retain a late non-left fallback when the default was not already
prevented. The accepted third-review correction below adds the same fallback only
for proven disabled Application/Grid and File/Analysis controls. Ordinary title/status/actionable-range wrappers
retain layout/IDs but no non-left capture. Left/double-click barriers are unchanged.

The pre-third-review SDK-mode gate passed 1,046 tests (640 application tests), Clippy and
formatting, followed by the final release build. Production Xvfb verified all 26
Right/Middle cases over 13 controls/frames using the subsequent Plot-only shortcut,
a positive Left Grid action, popup press/release/outside ownership, and positive
bare-gap versus negative Button/frame move/zoom requests. The real X11 requests do
not establish actual window-manager movement. See the follow-up section in
[the validation report](../../development/275-gpui-kit-validation.md). Fresh review
of this widened accepted scope reached its third round; disposition of the
accepted substantive finding below belongs to the coordinator, not a fourth review.

Prior migration checks/reviews below remain historical evidence; this follow-up
requires refreshed checks and UI evidence for the changed code. The same Class A
and role assignments apply. Old-SDK cleanup remains post-completion only.

## Implementation steps

- [x] Inspect clean checkout, workflow, installed compiler, current SDK selection and published target APIs.
- [x] Update app/SDK manifests and reproducible lock files on the agreed graph.
- [x] Adapt DatePicker formatting boundary only where required, with unchanged commit logic and additional second-resolution civil presentation assertion.
- [x] ➕ Remove the redundant CurrentCornerControl IntoElement implementation after the new GPUI blanket implementation produced E0119. The Element layout/prepaint/paint wrapper is unchanged.
- [x] ➕ Migrate the existing marker/button stacking assertion to final scene-quad positions: the new renderer batches overlapping quads at equal DrawOrder while preserving their final insertion order. Keep the click-ownership assertion and product painting unchanged.
- [x] Update SDK identity/verification/build guards, release notice fixtures and docs/changelog.
- [x] ➕ Replace the host Rust with owner-authorized 1.100.1, synchronize pins/minimums and remove old 1.98.1 after verification.
- [x] Run the complete portable source local gate with the replacement compiler. Affected Python checks passed.
- [x] Obtain explicit authorization before building/installing/selecting a new SDK.
- [x] Validate the explicitly selected new SDK with the ordinary local gate.
- [x] Exercise current production UI on isolated Xvfb and record limitations.
- [x] Complete independent review and current-revision assessment.
- [x] Move this plan to completed after explicit owner acceptance of all required work.

## Validation

- [x] `cargo fmt --all -- --check`
- [x] `cargo clippy --all-targets --locked --features source-toolkit,toolkit-test-support`
- [x] `cargo test --locked --features source-toolkit,toolkit-test-support`
- [x] `cargo build --release --locked --features source-toolkit` after previous checks
- [x] SDK and packaging Python tests, lock-graph inclusion and feature inspection
- [x] Ordinary SDK Clippy/tests/release gate after authorization and explicit selection
- [x] Production Xvfb interactions after required checks and current release build

Initial plan-only push skips the code hook and full build gate: it changes only
this plan and does not claim source or SDK validation. Every later code push
requires the full applicable local gate. Draft CI is quick-only, not full validation.

## Validation evidence and resolved compatibility findings

- `cargo fmt --all -- --check` passed.
- SDK safety tests passed (7), including rejection of an old 0.9.1 toolkit with a
  correctly computed manifest identity. Packaging policy tests passed (9).
- The SDK external locked graph is a subset of the application lock. Both enabled
  feature trees include gpui-pre 0.3.15, X11 and Wayland with no enabled Fast.
  Cargo retains upstream optional Fast packages in the locks, as it did before.
- Real fetched-graph notice collection passed: 1,430 notice files across 894
  downloaded packages, including the new 0.12.0 toolkit/assets/component notices.
  Lucide/Feather fixture bytes are unchanged from upstream 0.12.0.
- Portable all-target Clippy failed in upstream `gpui-pre-macros` 0.3.15,
  `src/derive_inspector_reflection.rs:169`: `line.trim_prefix(' ')` uses unstable
  `trim_prefix_suffix` on the approved installed Rust 1.98.1 (E0658).
  Log: `/tmp/argand-275-clippy.log` (task-local, not a portable artifact).
- Upstream follow-up identifies Rust 1.100 as the minimum for this graph:
  [gpui-kit #4331](https://github.com/longbridge/gpui-kit/issues/4331) and
  [gpui-kit #4332](https://github.com/longbridge/gpui-kit/issues/4332).
  The coordinator verified this evidence. The owner then explicitly authorized
  replacement of host Rust with 1.100.1 and removal of the old toolchain.
- The replacement is complete: exact installed 1.100.1 compiler, Cargo, rustfmt,
  Clippy and components were verified before switching default/pin. No running
  process used the old compiler before rustup removed it. Exactly one toolchain
  remains, active/default 1.100.1. The unrelated rustup profile, disabled automatic
  installation and empty overrides are unchanged. Root and SDK minimums plus the
  README badge now agree at 1.100. No backend patch or override was introduced.
- On 1.100.1 the final formatting and all-target Clippy checks passed, followed
  by all 1,044 workspace tests (638 application tests) and doc-tests. The final
  portable release build passed after those checks. Cargo emits two non-failing
  manifest warnings for existing unused workspace `gpui-kit`/`image` declarations
  because consumers use source aliases. No Clippy suppression was added.
- The first full application run exposed a test-oracle mismatch, not a paint
  inversion: marker and button share DrawOrder 1 at final quad positions 192
  and 195. The new renderer preserves tie insertion order and assigns quad GPU
  depth from the final vector index. The migrated assertion requires strictly
  ordered final positions and retains the click assertion. The focused scenario
  and final full application suite pass, without product paint changes.
- The dependency-free checkout-identity regression passed with the new compiler,
  including live/removed previous checkout and alternate final output cases.
- Release packaging and CLI smoke checks passed for both portable Linux archives,
  including packaged aspec rendering the synthetic I/Q FLAC fixture. Both binaries
  report 0.3.0. ELF dependencies contain no SDK dylib or SDK runtime path. Artifacts
  remain under the workspace-local target; no package was published.
- After explicit authorization the 0.12.0 SDK was built, installed and selected.
  Ordinary SDK-mode fmt/Clippy and all 1,044 tests plus doc-tests passed, followed
  by the final SDK-linked release build. Existing consumer build-support tests
  passed all six cases. The old 0.9.1 SDK remains untouched pending completion.
- Current-production Xvfb scenarios passed at 100%, 125% light and 150% dark,
  with actual date editing/clearing/save, nested popup/menu/Select interactions,
  released selection, and settled resize/orientation checks. Exact binary/SDK
  identity, scenarios, 34 captures and explicit extended/platform limits are in
  [the validation report](../../development/275-gpui-kit-validation.md). No product
  code changed after the reviewed snapshot or passing gates.
- Independent read-only review and coordinator assessment are complete for the
  implementation and final SDK/UI evidence. Owner acceptance remains pending.
  The PR stays Draft; Ready, merge and release are not authorized.

## Independent review

- Round 1, `gpt-6.1-sol` high: no substantive findings on the exact portable
  implementation snapshot before SDK authorization.
- Round 2, `gpt-6.1-sol` high: no substantive findings on the final implementation,
  SDK and UI evidence snapshot. The reviewer independently checked exact ELF
  linkage, SDK/test logs, scenario captures and cleared WAVE metadata/PCM.
- No substantive findings were accepted or rejected in either round. The final
  round is clean. The coordinator independently verified the newly selected SDK
  and the continued presence of the old installation.
- The owner still controls acceptance, Ready/merge and conditioned SDK cleanup.

## Post-completion

Merge, branch cleanup and release require the normal workflow and authorization.
After successful new-SDK validation and completion of this Issue, remove the old
0.9.1 SDK only under the owner's explicit authorization and after the coordinator
checks references and running consumers. Preserve it while any application still
uses it, throughout implementation, review and CI. Wireroom remains untouched.

### Current review follow-up: conversion-disabled controls

The third review identified that Component Button delegates non-left focus protection
only while enabled. The earlier replacement-state scenario did not disable title
controls, and the standalone probe shared its origin with the ancestor focus target.
A real busy-conversion fixture and an independent-origin probe now distinguish
these cases. Reproduce before changing product code; retain only proven disabled
control fallbacks, never restore redundant capture on enabled Button leaves.
Earlier follow-up gates/UI evidence do not validate this additional change. Refresh
the affected gate and evidence before coordinator disposition. No push is authorized
at that review follow-up stage; the later owner-authorized disposition below supersedes this hold.

The accepted third-review fix now retains a late fallback on conversion-disabled
Application/Grid and unavailable File/Analysis controls only. The independent-origin
probe no longer masks ancestor focus transfer. Before-fix evidence contains six
real Plot focus losses; all 13 focused tests pass after correction. Refreshed fmt,
Clippy and 1,047 workspace tests (641 application tests) plus doc-tests pass, followed
by the successful release-last build. Current production Xvfb reran all 26 enabled
non-left cases, positive Left Grid/Range/popup activation and six gap/control move/zoom
request checks. Busy native interaction remains unperformed, not an implied pass.
The report binds exact binary/code identity and evidence. The third-review finding
is accepted. The owner explicitly authorized one extra targeted review beyond the
normal three-round limit. The same independent reviewer confirmed the corrected
snapshot, resolved P2, and found no residual substantive issues. The coordinator
independently verified the snapshot and gate, then authorized normal commit/push
to the existing Draft. This exception does not authorize Ready, merge, release or
SDK removal. Product/test code remained unchanged after the reviewed snapshot.

## Approved remaining stock-component attempts

The owner authorized the remaining two audit candidates after focus delegation.
Class A remains applicable to the issue and its overlay/focus validation. Existing
coordinator/executor/reviewer roles continue. The investigation initially stayed
local pending review routing. The owner subsequently explicitly chose all changes
within PR #280 and authorized the narrow same-PR review exception recorded below.
Ready, merge, release and SDK cleanup remain outside this authorization.

1. Replace normal command-row rendering with stock PopupMenuItem only where the
   dispatched action equals the displayed shortcut action and exact context,
   keyboard/click/disabled/checked/focus/accessibility and geometry remain valid.
   Native keycap appearance is an explicitly disclosed authorized experiment;
   compare its concrete presentation and do not force materially inconsistent
   mixed rows. Retain recent digits, distinct shortcut actions and special submenus
   where required. Prefer exposed styling hooks over recreating a stock renderer.
2. Try stock Component Popover rendering for Range and Sample Format advice.
   Preserve close X, fresh-hover reopening, passive focus, Select suppression,
   Range action/keycap, readable-side choice, bounded width and tooltip fallback.
   If required hooks are absent, demonstrate exact-source/targeted limits rather
   than adding machinery to recreate existing behavior around the stock control.

NumericEditor, CurrentCornerControl and Linux TitleBar replacements remain HOLD.
No other toolkit/version/toolchain/SDK or data-processing changes are included.

- [x] Inspect exact stock APIs and current consumer contracts.
- [x] Run bounded row/Popover experiments and record before/after evidence.
- [x] Keep only contract-preserving production simplifications, or document
      concrete blockers and hand off the smallest actual owner decision.
- [x] Refresh affected tests, local gate, production acceptance and exact handoff
      before coordinator review routing.

Remaining-attempt results: a two-file normal-row candidate passed the full local
gate (1,047 tests, 641 app) and release-last. Production dark100% and light125%
captures compare File/Edit menus, including native versus framed special keycaps.
Grid mouse/Enter each dispatch once and restore Plot focus; disabled Save stays
inert/open. Styled Popover's controlled opening demonstrably moves independent
focus even without outside dismissal. PropertyAdvice therefore remains unchanged.
Exact source, harness, identities and native limits are recorded in
[the experiment report](../../development/275-stock-component-experiments.md).
The owner explicitly chose all changes within PR #280 and authorized one narrow
same-PR review of these remaining attempts. The same independent reviewer checked
the exact complete snapshot and found no substantive issues. The coordinator
independently verified the code hash, complete patch including the new report,
and matched Edit/View captures, finding no basis to block the subtle readable
stock keycaps. Normal commit/push to the existing Draft is authorized. This
review-scope decision is not final owner acceptance or Ready/merge authority.
Product/test code is unchanged after the reviewed snapshot.

## Owner decision: unify command-item presentation

The owner explicitly chose the existing Argand command-row renderer for all
command rows, restoring uniform framed keycaps between File and Edit while
retaining registered Ctrl+X on disabled Cut. The tested stock-row alternative is
withdrawn for visual consistency, not because its normal-row dispatch failed.
Restore the two affected product/test files exactly to the independently reviewed
and tested focus-delegation revision, if comparison confirms no other required
behavior would be lost. Keep action/context/disabled/checked semantics, stock
popup infrastructure, separators/submenus and specialized recent rows unchanged.
No tooltip or other-widget edits, toolkit/SDK change or Wireroom work.

The issue remains Class A with existing role assignments. First verify the entire
tracked product/test graph equals that reviewed revision, then run the current
normal gate and isolated production File/Edit comparisons, including disabled
Cut with no file, selection/focus/activation and scaled small-window geometry.
Coordinator scopes the evidence/documentation review if there is no new product
diff; any divergence must be reported before push, without assuming another review
exception. Only a later normal Draft push is in scope after assessment. Ready,
merge, release and old-SDK cleanup remain pending final owner acceptance.

- [x] Restore exact prior product/test source and verify graph equality.
- [x] Refresh normal gate and current production native scenarios.
- [x] Record alternative withdrawal and exact evidence for coordinator assessment.

Uniform restoration result: the two source files exactly match the reviewed
focus-delegation revision; the complete tracked non-documentation graph also
compares equal. Current fmt/Clippy, all 1,047 tests (641 app) plus doc-tests and
release-last pass. Nine inspected current Xvfb captures show consistently framed
File/Edit/View rows, disabled empty-window Cut with Ctrl+X before/after its inert
click, real released selection enabling Cut/Copy, Copy dismissal with Plot focus,
and 125% light File/Edit at the supported 640x400 logical minimum. Grid mouse and
focused Enter each toggle once and restore Plot shortcuts. Exact current binary
and artifacts are recorded in the experiment report. Earlier ignored screenshot
paths may no longer exist and were not reconstructed or used as current evidence.
The coordinator independently confirmed the exact complete snapshot, byte equality
of the entire non-documentation graph to the previously reviewed revision, and
matched File/Edit captures. This is restoration of previously approved/reviewed
product/test source plus documentation/evidence updates, not new substantive code
or a new reviewer round. Normal commit/push to the existing Draft is authorized.
Ready, merge, release and SDK removal remain outside this disposition.

## Final owner acceptance and workflow handoff

The owner accepted the latest exact uniform-menu restoration and authorized the
remaining standard Issue workflow. All implementation and acceptance tasks above
are complete. The final product/test graph remains identical to the independently
reviewed focus-delegation state; only completion/acceptance documentation changes
in this finalization commit. No new substantive source or review round is claimed.
Current source-local and native evidence/limits remain as recorded.

Normal pre-push checks precede the final push. The Ready transition requests
current full Linux/Windows/macOS validation and ci/full; merge must wait for every
required platform to succeed and all review conversations to be resolved on the
exact current head with an up-to-date base. Then squash merge without bypass and
conditionally remove only accepted Issue refs after preservation/cleanliness checks.
Do not create a release/tag. Old SDK removal remains the coordinator's separate
post-completion operation after Issue closure and consumer/reference verification.
