# Issue #290: Stabilize deferred reference-input focus wait in editing_ui_test.rs

Resolves #290.

## Overview

Eliminate the intermittent macOS CI flake in
`shell::editing_ui::tests::undo_and_redo_in_reference_numeric_field_do_not_change_signal_edits`
and strengthen the sibling panel-undo tests in
`crates/app/src/shell/editing_ui_test.rs` without changing production behavior.

Boundaries:
- Keep changes strictly within test code in
  `crates/app/src/shell/editing_ui_test.rs`.
- Preserve genuine focus-regression detection: failing to open a panel or move
  focus into a descendant control must still panic within a tight, bounded
  frame limit.
- Do not change production popover, focus, or undo/redo behavior.

## Roles and risk

- Class: B — localized test reliability fix in one GUI test module
  (`crates/app/src/shell/editing_ui_test.rs`) with local, known invariants and
  concrete acceptance criteria.
- Primary (coordinator and executor): `Gemini 4 Neon` high — owner
  communication, investigation, plan, implementation, validation, Pull Request
  operations and final assessment.
- Consultant: `gpt-6.2-astra` high via `codex exec -s read-only` only for a
  justified, targeted question; otherwise none.
- Reviewer: `gpt-6.2-sol` high via `codex exec -s read-only` in a fresh,
  separate context.

## Context

- During macOS CI on PR `#289` (`v0.5.0`, workflow run `52477529428`, job
  `macos` attempt 1),
  `shell::editing_ui::tests::undo_and_redo_in_reference_numeric_field_do_not_change_signal_edits`
  panicked at `crates/app/src/shell/editing_ui_test.rs:873`:
  `reference numeric input must be focused inside the hint`.
- Investigation showed two compounding fragility sources in
  `crates/app/src/shell/editing_ui_test.rs`:
  1. `edited_capture_in_root` called `replace_ui::tests::open_window` (which
     enables `cx.executor().allow_parking()`), wrote a real temporary WAV file,
     opened it through `shell.open` (spawning real OS analysis, minimap, and
     statistics threads), and polled `wait_until` with `sleep(5 ms)` even
     though neither `undo_and_redo_in_reference_numeric_field_do_not_change_signal_edits`
     nor `undo_in_selection_and_analysis_panels_does_not_change_signal_edits`
     performs disk I/O or inspects FFT output.
  2. Opening the Reference, Selection, and Analysis popovers crosses multiple
     deferred boundaries (`activate_information_panel` defers `hint.open`,
     `CurrentCornerControl` requires `PlotView`'s `reference_geometry`,
     `gpui_base::Popup` requires anchor `canvas` capture before rendering
     content, `PopoverState::sync_open` defers `hint_focus.focus`, and each
     panel's `Editor`/`SelectionPanel` defers descendant input focus on first
     render via `!self.placed`). All four panel-open sites in the two tests
     used blind `for _ in 0..3 { step_frame(cx); }` loops, and three of the
     four did not assert that the panel opened and focused a descendant before
     dispatching `Undo`/`Redo`.
- Other tests in `crates/app/src/shell/editing_ui_test.rs` (such as
  `open_pan_window` and `undo_reaches_a_capture_edited_down_to_nothing`)
  already use `open_window(cx)` + `described_test_document` + `attach_plot`
  with zero OS threads and deterministic `TestScheduler` execution.

## Decisions

- Replace `edited_capture_in_root`'s `allow_parking()` + real-file/worker-thread
  setup with deterministic `open_window(cx)` + `window.activate_window()` +
  `described_test_document` + `shell.attach_plot(window, cx)` and wait for the
  plot's corner geometry before editing, eliminating background OS-thread races
  while keeping the exact same `Shell` view hierarchy and editing/undo coverage.
- Replace the four fixed `for _ in 0..3 { step_frame(cx); }` waits after
  opening the Reference, Selection, and Analysis panels with a bounded
  deterministic helper (`wait_for_panel_focus`) that steps up to a tight frame
  limit (`10` frames, no wall-clock sleep) until
  `hint.is_open() && hint_focus.contains_focused(window, cx) && !hint_focus.is_focused(window)`
  and panics with detailed focus diagnostics if focus fails to settle.

## Rejected alternatives

- Simply increasing `for _ in 0..3` to a larger blind constant (e.g. `0..10`)
  while keeping `allow_parking()` and real worker threads: leaves unnecessary
  OS-thread nondeterminism and masks missing assertions on the other three
  panel opens.
- Changing production popover or focus code when no production defect was
  observed: out of scope for a test-synchronization fix.

## Acceptance criteria and evidence

| Criterion | Verification / scenario | Result | Limits or unperformed checks |
| --- | --- | --- | --- |
| `undo_and_redo_in_reference_numeric_field_do_not_change_signal_edits` and sibling `undo_in_selection_and_analysis_panels_does_not_change_signal_edits` no longer rely on `allow_parking()`, real OS worker threads, or blind fixed frame counts for deferred popover/input focus | Code diff in `crates/app/src/shell/editing_ui_test.rs` + multi-seed `ITERATIONS=50` test run on both tests | Pending | macOS and Windows execution verified on Ready `ci/full` |
| A genuine regression where a panel fails to open or focus a descendant control still fails deterministically within the bounded frame limit with actionable diagnostics | Bounded `wait_for_panel_focus` helper asserts `hint.is_open() && contains_focused && !is_focused` at all four panel-open sites (Reference open #1, Reference open #2, Selection panel, Analysis panel) | Pending | Verified by code review and targeted negative check during development |
| Full local gate (`fmt`, `clippy --all-targets`, `test`, `build --release`) and cross-platform `ci/full` pass cleanly | Local SDK-mode gate + Ready `ci/full` (`linux`, `windows`, `macos`, `package`) | Pending | Cross-platform checks run in GitHub Actions |

## Implementation steps

- [ ] Refactor `edited_capture_in_root` in `crates/app/src/shell/editing_ui_test.rs` to use deterministic `open_window` + `activate_window` + `described_test_document` + `attach_plot` without `allow_parking()` or real background worker threads.
- [ ] Add a bounded deterministic `wait_for_panel_focus` helper in `crates/app/src/shell/editing_ui_test.rs` and use it at all four panel-open sites across `undo_and_redo_in_reference_numeric_field_do_not_change_signal_edits` and `undo_in_selection_and_analysis_panels_does_not_change_signal_edits`.
- [ ] Run multi-seed `ITERATIONS=50` stress checks on the updated tests and full local gate (`fmt`, `clippy --all-targets`, `test`, `build --release`).
- [ ] Run independent read-only review (`gpt-6.2-sol` high via `codex exec -s read-only`) and address any findings.
- [ ] Move this plan to `docs/plans/completed/` before marking the Pull Request Ready.

## Validation

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets --locked`
- [ ] `cargo test --locked`
- [ ] `cargo build --release --locked`
- [ ] `ITERATIONS=50` multi-seed run of both updated panel-undo tests in `editing_ui_test.rs`

## Post-completion

- After `ci/full` passes on the Ready PR head and review conversations are resolved, squash-merge into `main` and conditionally delete `fix/290-stabilize-reference-focus-wait` remotely and locally.
