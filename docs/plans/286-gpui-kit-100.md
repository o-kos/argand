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
| App and SDK producer resolve GPUI Kit `1.0.0` and official `gpui 0.3.0` with X11 + Wayland; portable source builds work without SDK; SDK mode validates matching SDK and rejects stale SDKs | Lock graphs, `cargo tree`, SDK Python tests, `build_support` tests, portable source build and SDK-mode build | Pending | Native Wayland, Windows and macOS desktop execution are outside local Linux Xvfb |
| Launching without a file and with a capture creates the expected window; Open works after startup; saved placement preserved; window-open failure reports error and exits | Startup unit/integration checks plus production Xvfb launches (empty, with capture, saved geometry, forced failure path inspection/test) | Pending | Window-manager placement quirks beyond Xvfb/headless |
| Texture-retirement regressions pass; repeated zoom, resize and capture replacement keep spectrogram/ruler images correct without accumulating retired images | Automated retirement/plot tests plus production Xvfb repeated zoom, resize and capture replacement | Pending | Native Wayland/macOS/Windows GPU drivers remain CI/platform-limited |
| Nested menus and settings `Select` in a small window, focus on dismissal, unsaved-edits dialog, and `Ctrl/Cmd+Z` / redo with numeric field focus work without undoing/redoing a signal edit | Focused automated tests plus production Xvfb interaction scenarios | Pending | Native Wayland and non-Linux desktops |
| Local validation gate, packaging notice checks (`LICENSE-LUCIDE` + Taffy notice) and packaged-binary smoke checks pass; full Linux/Windows/macOS CI passes before merge | `fmt`, `clippy`, `test`, `build --release` (portable and SDK), `package-release.py` and Python tests, then Ready `ci/full` | Pending | Local packaging tests Linux target; Windows/macOS verified by Ready `ci/full` |

## Implementation steps

- [ ] Inspect installed Rust/SDK state and update app/SDK manifests and locks to GPUI Kit `1.0.0`.
- [ ] Update SDK version guards, tests and release packaging notice checks (`LICENSE-LUCIDE`, Taffy notice validation).
- [ ] Adapt `open_window` startup to await the window-opening task while preserving command binding and failure exit semantics.
- [ ] Audit and protect numeric-field `Ctrl/Cmd+Z` and redo handling against bubbling into Shell signal undo/redo; fix any `1.0.0` compilation or test regressions.
- [ ] Run the full portable source validation gate (`fmt`, `clippy`, `test`, `build --release`), SDK/packaging Python tests and portable Linux packaging smoke check.
- [ ] Build, install and select the new `1.0.0` local SDK (leaving older SDKs intact) and run the ordinary SDK-mode validation gate (`fmt`, `clippy`, `test`, `build --release`).
- [ ] Execute isolated Xvfb production UI acceptance scenarios covering all acceptance criteria and record exact evidence and limits.
- [ ] Update affected documentation and changelog as needed.
- [ ] Run independent read-only review (`gpt-6.2-sol` high) and complete final current-revision assessment.
- [ ] Move this plan to `docs/plans/completed/` after owner acceptance and before Ready/merge.

## Validation

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets --locked --features source-toolkit,toolkit-test-support`
- [ ] `cargo test --locked --features source-toolkit,toolkit-test-support`
- [ ] `cargo build --release --locked --features source-toolkit`
- [ ] `python3 tools/gpui-sdk/test_sdk.py` and `python3 tools/gpui-sdk/test_build_support.py`
- [ ] Packaging tests (`python3 .github/scripts/test-package-release.py`) and real Linux packaging smoke check
- [ ] Ordinary SDK-mode `cargo fmt`, `cargo clippy --all-targets --locked`, `cargo test --locked`, `cargo build --release --locked`
- [ ] Isolated Xvfb production UI acceptance scenarios on the final release binary

## Post-completion

- After `ci/full` passes on the Ready PR head and review conversations are resolved, squash-merge into `main` and conditionally delete `chore/286-gpui-kit-100` remotely and locally.
- Removal of any superseded older local SDK (`0.12.0`) is handled separately after completion and consumer/reference verification, never during this PR.
