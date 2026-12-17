# Issue #286: Migrate Argand to GPUI Kit 1.0.0

Resolves #286.

## Overview

Upgrade Argand and its standalone Linux development SDK producer from GPUI Kit
`0.12.0` (`gpui-pre 0.3.15`) to GPUI Kit `1.0.0`, which supersedes `0.13.0` and
moves the default backend to the official standalone GPUI `0.3.0` family while
retaining the existing X11 and Wayland backend features.

Boundaries:
- Keep the existing Rust `1.100.1` compiler pin (`rust-version = "1.100"`) and
  default backend features (X11 + Wayland). Do not enable `gpui-fast` or
  `gpui-kit/driver`.
- Preserve product behavior, Shell's originating-window texture ownership and
  intervening-frame retirement contract, and existing UI controls.
- Keep GPUI Fast, UI redesign, DSP changes, reopening `#66`, and Wireroom
  changes out of scope.
- Leave any retained older SDK installations untouched during implementation;
  build, install, and select the new `1.0.0` SDK only after portable-source
  validation succeeds, without removing older SDKs.

## Roles and risk

- Class: A — changes the toolkit/backend/renderer dependency graph, asynchronous
  window startup, GPU texture retirement path, SDK identity/linking guards,
  packaging notice verification, and UI focus/undo interactions across more than
  five code files.
- Primary (coordinator and executor): `Gemini 4 Neon` high — owner
  communication, investigation, plan, implementation, validation, Pull Request
  operations and final assessment.
- Consultant: `gpt-6.2-astra` high via `codex exec -s read-only` only for a
  justified, targeted question; otherwise none.
- Reviewer: `gpt-6.2-sol` high via `codex exec -s read-only` in a fresh,
  separate context.

## Context

- Issue `#286` originally targeted GPUI Kit `0.13.0` (`gpui-pre 0.3.16`), which
  made `open_window` asynchronous, returned `DialogId` from dialog helpers,
  changed input undo/redo propagation when an input's local history is empty,
  and updated GPU image atlas removal behavior.
- GPUI Kit `1.0.0` was published on 2026-12-14 directly after `0.13.0`: it
  includes all `0.13.0` changes, commits to SemVer `1.x` stability for the Kit
  API, switches the default backend from `gpui-pre 0.3.16` snapshots to official
  standalone `gpui 0.3.0` (`gpui`, `gpui_platform`, `gpui_platform_apple`,
  `gpui_platform_web`, `gpui_sum_tree` pinned to `=0.3.0`; macros remain
  `gpui-pre-macros = "=0.3.16"` so `::gpui_kit::` paths keep working without
  `extern crate gpui_kit as gpui`), and retains Rust `1.100` MSRV.
- Affected areas:
  - Workspace, app and SDK manifests/locks: `Cargo.toml`, `Cargo.lock`,
    `crates/app/Cargo.toml`, `tools/gpui-sdk/Cargo.toml`,
    `tools/gpui-sdk/Cargo.lock`.
  - SDK tooling and build guards: `tools/gpui-sdk/sdk.py`,
    `tools/gpui-sdk/build_support.rs`, `tools/gpui-sdk/test_sdk.py`,
    `docs/development/gpui-sdk.md`.
  - App startup, dialog, focus/undo, and texture retirement:
    `crates/app/src/shell/mod.rs`, `crates/app/src/shell/editing_ui.rs`,
    `crates/app/src/shell/numeric_editor.rs`, `crates/app/src/test_context.rs`,
    and associated tests.
  - Release packaging and notice checks:
    `.github/scripts/argand_release/third_party.py`,
    `.github/scripts/notices/manifest.json`,
    `.github/scripts/test-package-release.py`,
    `.github/scripts/fixtures/README.md`.
  - Architecture and changelog docs: `docs/architecture/ui.md`,
    `docs/architecture/analysis-rendering.md`, `CHANGELOG.md`.

## Decisions

- Owner approved targeting GPUI Kit `1.0.0` (official standalone `gpui 0.3.0`)
  directly instead of intermediate `0.13.0` under Issue `#286`, avoiding a
  second toolkit migration and second SDK rebuild.
- Use the clean main checkout on branch `chore/286-gpui-kit-100`; no extra
  worktree.
- Validate portable source mode first (`--features source-toolkit` /
  `toolkit-test-support`), then build, install, and select the new `1.0.0` SDK
  and re-run the ordinary SDK-mode gate while preserving older installed SDKs.
- Owner requested tightening the About Argand panel and tooltip in this branch:
  remove the `Licence` row, display the commit calendar date (`YYYY-MM-DD`, or
  `unavailable`), and display `Tag` only when present and distinct from the
  package version (`VERSION` / `v{VERSION}`).
- Initial plan-only push uses `--no-verify` because it touches only this plan
  file and claims no code/build validation; every subsequent code push runs the
  full applicable local gate.

## Rejected alternatives

- Migrating to `0.13.0` first and immediately migrating again to `1.0.0`:
  doubles dependency/SDK churn and validation cost with no user benefit.
- Enabling `gpui-fast` or `gpui-kit/driver` in this PR: out of scope for the
  toolkit upgrade; keep backend features unchanged and evaluate optional
  features separately if wanted later.

## Acceptance criteria and evidence

| Criterion | Verification / scenario | Result | Limits or unperformed checks |
| --- | --- | --- | --- |
| App and SDK producer resolve GPUI Kit `1.0.0` and official `gpui 0.3.0` with X11 + Wayland; portable source builds work without SDK; SDK mode validates matching SDK and rejects stale SDKs | Both locks (`sdk.approved_graph()`), `cargo tree -e features`, `test_sdk.py` (7 passed, including stale `0.12.0` rejection), `test_build_support.py` (6 passed), portable source gate + ELF check (`ldd` has OS libraries only) and SDK-mode gate | Passed | Native Wayland, Windows and macOS desktop execution are outside local Linux Xvfb |
| Launching without a file and with a capture creates the expected window; Open works after startup; saved placement preserved; window-open failure reports error and exits | Production Xvfb launches on the portable release binary: empty start page (`1280x900`, `File → Open` row visible and enabled via `F10`, clean `Ctrl+Q` exit 0), capture launch (`capture_a.wav – Argand`), relaunch with saved `session.toml` geometry (`960x640` restored), in-window opening via `File → Recent`, and unreachable X11 display `:299` (platform connection fails before `on_finish_launching`, exits 101 in 0.02s) | Partially verified | `File → Open` dispatch through `bind_choose_file` and native OS file-chooser portal (`xdg-desktop-portal`) were not executed in headless Xvfb (isolated from host D-Bus); post-`opening_window.await` `Err` branch (`tracing::error!` + `cx.quit()`) is verified by code inspection only; macOS Finder open awaits Ready `ci/full` |
| Texture-retirement regressions pass; repeated zoom, resize and capture replacement keep spectrogram/ruler images correct without accumulating retired images | Automated retirement and rotated-ruler tests (`ruler_text_test`, `plot_view_test`, `replace_ui_test`) plus production Xvfb: 10 zooms, 4 window resizes, vertical/horizontal orientation flips (`Ctrl+T`), and 4 in-window capture replacements (`capture_b.wav` ↔ `capture_a.wav`); visually verified crisp spectrogram and rotated ruler labels; short-run process RSS stayed bounded on the portable release binary (`337.5 MiB` → `329.0 MiB` across zoom/resize/orientation, `259.1 MiB` → `263.3 MiB` across 4 capture swaps; SDK-linked release run: `502.6 MiB` → `494.3 MiB`, `424.8 MiB` → `431.1 MiB`); rotated-label env vars synchronized to `GPUI_FONTS_GAMMA` / `GPUI_FONTS_GRAYSCALE_ENHANCED_CONTRAST` | Passed | Short-run RSS is a coarse process check; GPU texture release relies on the two-frame originating-window contract and retirement tests; native Wayland, Windows and macOS GPU drivers remain CI/platform-limited |
| Nested menus and settings `Select` in a small window, focus on dismissal, unsaved-edits dialog, and `Ctrl/Cmd+Z` / redo with numeric field focus work without undoing/redoing a signal edit | Focused automated tests verifying local field text undo/redo (platform `Input` bindings) and signal-history isolation (`undo_and_redo_in_reference_numeric_field_do_not_change_signal_edits`, `undo_in_selection_and_analysis_panels_does_not_change_signal_edits`, `undo_reaches_a_capture_edited_down_to_nothing`) plus production Xvfb at `640x400`: nested menus (single framed keycap per row + `.accessibility_label` on element menu rows), Analysis settings FFT size `Select` open → choose `4 096` (verified applied in panel, status bar and analysis log) → re-open/Escape-dismiss → second Escape close & revert to `2 048`, verified Plot focus return via `Ctrl+G` grid toggle, numeric field `Ctrl+Z` and `Ctrl+Shift+Z` preserving signal edit state (`• capture_a.wav` / `capture_a.wav`), and unsaved-edits dialog Escape cancel + Discard exit | Passed | Native Wayland and non-Linux desktops; Windows `ctrl-y` binding is guarded in code/tests and awaits Windows execution on Ready `ci/full` |
| Local validation gate, packaging notice checks (`LICENSE-LUCIDE` + `gpui-kit-1.0.0` + `taffy-0.16.1` notices) and packaged-binary smoke checks pass; full Linux/Windows/macOS CI passes before merge | Portable and SDK-mode `fmt`, `clippy --all-targets`, 1,072 workspace tests (666 app) + doc-tests, `build --release`, `test-package-release.py` (38 ran, 2 skipped, 0 failed), `test-checkout-identity.py`, real fetched-graph notice collection (1,437 files across 893 packages including `gpui-kit-assets-1.0.0/LICENSE-LUCIDE`, supplemental `gpui-kit-1.0.0/LICENSE` Apache-2.0 and `taffy-0.16.1/LICENSE` MIT), and portable Linux `tar.gz` packaging with `aspec` FLAC smoke check | Local checks passed; Ready `ci/full` pending owner acceptance | Local Linux `.deb`/`.rpm` container builds require Docker daemon (covered by CI); Windows/macOS verified by Ready `ci/full` |

## Implementation steps

- [x] Inspect installed Rust/SDK state and update app/SDK manifests and locks to GPUI Kit `1.0.0`.
- [x] Update SDK version guards, tests and release packaging notice checks (`LICENSE-LUCIDE`, `taffy-0.16.1` and `gpui-kit-1.0.0` supplemental notices and provenance).
- [x] Adapt `open_window` startup to await the window-opening task while preserving command binding and failure exit semantics.
- [x] ➕ Adapt `crates/app/src/shell/ruler_text_test.rs` to GPUI `0.3.0`'s `ShapedGlyphs::from_vec` constructor and synchronize `crates/app/src/axes/raster.rs` Linux font env vars to `GPUI_FONTS_GAMMA` / `GPUI_FONTS_GRAYSCALE_ENHANCED_CONTRAST`.
- [x] Audit and protect numeric-field `Ctrl/Cmd+Z` and redo handling against bubbling into Shell signal undo/redo (`Shell && !Input && !PinnedHint && !BadgeEntry && !ApplicationMenu`) and add focused regression tests verifying both local field text undo/redo and signal-history isolation.
- [x] ➕ Fix duplicate shortcut rendering on `PopupMenuItem::element` rows caused by GPUI Kit `1.0.0` PR `#4670` by dispatching through `command::Availability::item`'s `on_click` with the target focus handle instead of `.action(..)`, keeping uniform single framed keycaps and setting `.accessibility_label` on element menu rows.
- [x] Run the full portable source validation gate (`fmt`, `clippy`, `test`, `build --release`), SDK/packaging Python tests and portable Linux packaging smoke check.
- [x] Build, install and select the new `1.0.0` local SDK (leaving older SDKs intact) and run the ordinary SDK-mode validation gate (`fmt`, `clippy`, `test`, `build --release`).
- [x] Execute isolated Xvfb production UI acceptance scenarios on the portable and SDK-linked release binaries and record exact coverage and limits (launch row remains `Partially verified`: `File → Open` via `bind_choose_file` / `xdg-desktop-portal` and post-`opening_window.await` `Err` branch were not triggered in headless Xvfb; Ready `ci/full` runs Linux Xvfb, best-effort Windows launch and macOS Launch Services document open; native Wayland and interactive real-GPU desktop runs remain outside that matrix).
- [x] Update affected documentation and changelog (`overview.md`, `ui.md`, `analysis-rendering.md`, `gpui-sdk.md`, `124-inventory.md`, `CHANGELOG.md`).
- [x] ➕ Tighten About Argand panel and tooltip per owner request: remove `Licence` row, format commit date as `YYYY-MM-DD` (preserving `unavailable`), and show `Tag` only when present and distinct from the package version; add unit tests and update `docs/architecture/ui.md`.
- [x] ➕ Align Frequency/Time `Scale` (`Relative` / `Absolute`) radio columns vertically and widen `Start, UTC` `DatePicker` to fit the full `YYYY-MM-DD HH:MM:SS` timestamp and clear button without truncation in `crates/app/src/shell/reference_ui.rs`; verify with layout assertions and isolated Xvfb screenshot.
- [x] ➕ Fix Linux top-edge resize conflict with `title_drag_pending` in `crates/app/src/shell/mod.rs` (do not arm title drag inside `WindowBorder`'s top resize band, clear pending drag on pointer exit/window deactivation/motion without left button held); verified with regression test and live KDE Wayland check.
- [x] ➕ Mark `gpui_scheduler 0.3.0`'s `TestScheduler` as permitting external OS worker wakeups in `crates/app/src/test_context.rs` (`allow_parking()` + `forbid_parking()`) so native `Shell` threads (`argand-disk-check`, `argand-recent`, etc.) never trigger false non-determinism panics in `end_test` while keeping deterministic simulated timers intact.
- [x] Run independent read-only review (`gpt-6.2-sol` high, 3 rounds: all 6 Round 1 findings and 2 Round 2 findings resolved; final round reported zero code defects and one P3 plan-summary wording fix, applied above) and complete final current-revision assessment.
- [x] Move this plan to `docs/plans/completed/` after owner acceptance and before Ready/merge.

## Validation

- [x] `cargo fmt --all -- --check`
- [x] `cargo clippy --all-targets --locked --features source-toolkit,toolkit-test-support`
- [x] `cargo test --locked --features source-toolkit,toolkit-test-support`
- [x] `cargo build --release --locked --features source-toolkit`
- [x] `python3 tools/gpui-sdk/test_sdk.py` and `python3 tools/gpui-sdk/test_build_support.py`
- [x] Packaging tests (`python3 .github/scripts/test-package-release.py`), `test-checkout-identity.py`, real notice collection and portable Linux packaging smoke check
- [x] Ordinary SDK-mode `cargo fmt`, `cargo clippy --all-targets --locked`, `cargo test --locked`, `cargo build --release --locked`
- [x] Isolated Xvfb production UI acceptance scenarios on the final release binary

## Post-completion

- After `ci/full` passes on the Ready PR head and review conversations are resolved, squash-merge into `main` and conditionally delete `chore/286-gpui-kit-100` remotely and locally.
- Removal of any superseded older local SDK (`0.12.0`) is handled separately after completion and consumer/reference verification, never during this PR.
