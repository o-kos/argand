# Issue #290: Stabilize deferred reference-input focus wait in editing_ui_test.rs

Resolves #290.

## Overview

Eliminate the intermittent macOS CI flake in
`shell::editing_ui::tests::undo_and_redo_in_reference_numeric_field_do_not_change_signal_edits`
and strengthen the sibling panel-undo tests in
`crates/app/src/shell/editing_ui_test.rs` without changing production behavior.

Boundaries:
- Keep changes strictly within test code and `#[cfg(test)]` target-focus
  helpers (`crates/app/src/shell/editing_ui_test.rs`,
  `crates/app/src/shell/reference_ui_test.rs`, and `#[cfg(test)]` focus
  predicates in `reference_ui.rs`, `plot/selection_panel.rs`,
  `settings_ui/editor.rs`, and `settings_ui/mod.rs`).
- Preserve genuine focus-regression detection: failing to open a panel or move
  focus into the expected target control must still panic within a tight,
  bounded frame limit.
- Do not change production popover, focus, or undo/redo behavior.

## Roles and risk

- Class: A — touches six Rust source files (two shell test modules plus four
  `#[cfg(test)]` target-focus predicates), exceeding the five-code-file
  threshold in `AGENTS.md`, with no production behavior changes.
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

- Replace `edited_capture_in_root`'s `allow_parking()` + real-worker
  `shell.open` setup with `edited_capture_for_panel_undo`, which uses
  deterministic `open_window(cx)` + `window.activate_window()` +
  `cx.run_until_parked()` (settling deferred activation before opening a
  stamped document so `activation_changed` does not spawn an
  `argand-disk-check` OS thread) + `open_test_document` with a temporary WAV
  file (`write_wave` + `SourceStamp::of(&path)` so `Editing::is_described()`
  and `is_reference_editable()` become true through `TestExecutor`'s
  `cx.background_spawn` without OS worker threads or `allow_parking()`), plus
  `shell.attach_plot(window, cx)`.
- Replace the four fixed `for _ in 0..3 { step_frame(cx); }` waits after
  opening the Reference, Selection, and Analysis panels in
  `editing_ui_test.rs` with a bounded deterministic helper
  (`wait_for_panel_focus`) that steps up to `10` frames (no wall-clock sleep)
  until `hint.is_open()`, `hint_focus.contains_focused(window, cx)`,
  `!hint_focus.is_focused(window)`, and the exact expected target control is
  focused (`is_reference_input_focused`, `is_selection_panel_input_focused`,
  `is_analysis_initial_control_focused`), panicking with detailed focus
  diagnostics if focus fails to settle.
- Apply the same activation settling (`cx.run_until_parked()` after
  `activate_window()`) and bounded `wait_for_reference_input_focus` helper to
  every Reference panel open across `reference_ui_test.rs`.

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
| `undo_and_redo_in_reference_numeric_field_do_not_change_signal_edits`, sibling `undo_in_selection_and_analysis_panels_does_not_change_signal_edits`, and all Reference panel opens in `reference_ui_test.rs` no longer rely on brittle fixed frame counts or unnecessary `allow_parking()` / OS-thread races for deferred popover/input focus | Diff in `crates/app/src/shell/editing_ui_test.rs` and `crates/app/src/shell/reference_ui_test.rs`; `ITERATIONS=50` on both `editing_ui_test.rs` tests (50/50 seeds each) and `ITERATIONS=10` on `shell::reference_ui::tests` (17 `#[gpui_kit::test]` cases at 10/10 seeds each + 1 plain `#[test]` `corner_modes_follow_screen_axes_in_every_state` run once) | Passed (local Linux) | macOS and Windows execution pending Ready `ci/full` |
| A genuine regression where a panel fails to open or focus its expected target control still fails deterministically within the bounded frame limit with actionable diagnostics | Bounded `wait_for_panel_focus` / `wait_for_reference_input_focus` helpers assert `hint.is_open() && contains_focused && !hint_focused && target_focused` at all affected panel-open sites (Reference numeric input, Selection first field input, Analysis FFT Select control); negative check observed during development when `edited_capture_for_panel_undo` used `described_test_document` (missing `SourceStamp`/WAV format so `edit_reference` did not open the panel), causing `undo_and_redo_in_reference_numeric_field_do_not_change_signal_edits` (seed 0) to panic after 10 frames with `open=false, contains_focused=false, hint_focused=false` | Passed | Missing-open negative path observed dynamically; wrong-target-control rejection verified by predicate inspection |
| Full local gate (`fmt`, `clippy --all-targets`, `test`, `build --release`) and cross-platform `ci/full` pass cleanly | Local SDK-mode `cargo fmt --all -- --check`, `cargo clippy --all-targets --locked --offline`, `cargo test --locked --offline` (1,082 tests + doc-tests), `cargo build --release --locked --offline` | Local Linux gate passed; `ci/full` pending Ready | Portable source-mode and macOS/Windows execution pending Ready `ci/full` |

## Implementation steps

- [x] Refactor `edited_capture_in_root` in `crates/app/src/shell/editing_ui_test.rs` to use deterministic `open_window` + `activate_window` + `open_test_document` + `attach_plot` without `allow_parking()` or real background worker threads.
- [x] Add a bounded deterministic `wait_for_panel_focus` helper in `crates/app/src/shell/editing_ui_test.rs` and use it at all four panel-open sites across `undo_and_redo_in_reference_numeric_field_do_not_change_signal_edits` and `undo_in_selection_and_analysis_panels_does_not_change_signal_edits`.
- [x] Run multi-seed `ITERATIONS=50` stress checks on the updated tests and full local gate (`fmt`, `clippy --all-targets`, `test`, `build --release`).
- [x] Run independent read-only review (`gpt-6.2-sol` high via `codex exec -s read-only`: Round 1 reported 0 P0/P1, 3 P2, 1 P3 — all accepted and fixed; Round 2 reported 0 P0/P1, 1 P2, 2 P3 — all accepted and fixed; Round 3 reported 0 P0–P2 code findings and 1 P3 prose precision note in this plan, fixed above).
- [x] Move this plan to `docs/plans/completed/` before marking the Pull Request Ready.

## Validation

- [x] `cargo fmt --all -- --check`
- [x] `cargo clippy --all-targets --locked`
- [x] `cargo test --locked`
- [x] `cargo build --release --locked`
- [x] `ITERATIONS=50` multi-seed run of both updated panel-undo tests in `editing_ui_test.rs`

## Post-completion

- After `ci/full` passes on the Ready PR head and review conversations are resolved, squash-merge into `main` and conditionally delete `fix/290-stabilize-reference-focus-wait` remotely and locally.
