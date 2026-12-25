# Issue #286: Migrate Argand to GPUI Kit 1.1.0

Resolves #286.

## Overview

Upgrade Argand and its standalone Linux development SDK producer from GPUI Kit
`0.12.0` (`gpui-pre 0.3.15`) to GPUI Kit `1.1.0` (superseding `0.13.0` and
`1.0.0` in this PR) on the default official standalone GPUI `0.3.0` backend
while retaining the existing X11 and Wayland backend features.

Boundaries:
- Keep the existing Rust `1.100.1` compiler pin (`rust-version = "1.100"`) and
  default backend features (X11 + Wayland). Do not enable `gpui-fast` or
  `gpui-kit/driver`.
- Preserve product behavior, Shell's originating-window texture ownership and
  intervening-frame retirement contract, and existing UI controls.
- Keep GPUI Fast, UI redesign, DSP changes, reopening `#66`, and Wireroom
  changes out of scope.
- Leave any retained older SDK installations (`0.12.0`) untouched; build,
  install, and select the new `1.1.0` SDK explicitly without modifying or
  removing older SDKs.

## Roles and risk

- Class: A — changes the toolkit/backend/renderer dependency graph, asynchronous
  window startup, GPU texture retirement path, SDK identity/linking guards,
  packaging notice verification, and UI focus/undo/dialog/menu interactions
  across more than five code files.
- Primary (coordinator and executor): `Gemini 4 Neon` high — owner
  communication, investigation, plan, implementation, validation, Pull Request
  operations and final assessment.
- Consultant: `gpt-6.2-astra` high via `codex exec -s read-only` only for a
  justified, targeted question; otherwise none.
- Reviewer: `gpt-6.2-sol` high via `codex exec -s read-only` in a fresh,
  separate context.

## Context

- Issue `#286` originally targeted GPUI Kit `0.13.0` (`gpui-pre 0.3.16`), then
  PR `#288` migrated the branch to GPUI Kit `1.0.0` (official standalone
  `gpui 0.3.0`), and the owner requested updating the same PR branch to GPUI Kit
  `1.1.0` before merge.
- GPUI Kit `1.1.0` retains the official standalone `gpui = "=0.3.0"` backend
  with X11 + Wayland and Rust `1.100` MSRV, and includes upstream improvements
  affecting Linux bold system-font selection (`Theme`), `Dialog` `Enter`
  handling with focused buttons vs `on_ok`, `PopupMenu` and `Select` layout,
  1px dividers, disabled-item skipping, and close focus,
  `DatePickerState::time_zone`, `Input`, `Tooltip`, `Kbd`, and release binary
  size (upstream `#4799`).
- Affected areas:
  - Workspace, app and SDK manifests/locks: `Cargo.toml`, `Cargo.lock`,
    `crates/app/Cargo.toml`, `tools/gpui-sdk/Cargo.toml`,
    `tools/gpui-sdk/Cargo.lock`.
  - SDK tooling and build guards: `tools/gpui-sdk/sdk.py`,
    `tools/gpui-sdk/build_support.rs`, `tools/gpui-sdk/test_sdk.py`,
    `docs/development/gpui-sdk.md`.
  - App startup, dialog, menu/select, theme/font, date picker, focus/undo, and
    texture retirement: `crates/app/src/shell/mod.rs`,
    `crates/app/src/shell/editing_ui.rs`, `crates/app/src/shell/editing_ui_test.rs`,
    `crates/app/src/shell/reference_ui.rs`, `crates/app/src/shell/app_menu_ui.rs`,
    `crates/app/src/shell/command.rs`, `crates/app/src/test_context.rs`, and tests.
  - Release packaging and notice checks:
    `.github/scripts/argand_release/third_party.py`,
    `.github/scripts/notices/manifest.json`,
    `.github/scripts/notices/gpui-kit-1.1.0.LICENSE`,
    `.github/scripts/test-package-release.py`,
    `.github/scripts/fixtures/README.md`.
  - Architecture and changelog docs: `docs/architecture/overview.md`,
    `docs/architecture/ui.md`, `docs/architecture/analysis-rendering.md`,
    `docs/development/gpui-sdk.md`, `docs/ui/124-inventory.md`, `CHANGELOG.md`.

## Decisions

- Owner approved updating PR `#288` (`chore/286-gpui-kit-100`) to GPUI Kit
  `1.1.0` (official standalone `gpui 0.3.0`, X11 + Wayland, Rust `1.100.1`)
  in the main checkout without creating an extra worktree.
- Owner explicitly authorized building, installing, and selecting the local
  Linux `1.1.0` SDK immediately after environment verification and plan update,
  leaving older installed SDKs (`0.12.0`) untouched.
- Owner approved leaving `DatePickerState::time_zone` unchanged in
  `crates/app/src/shell/reference_ui.rs` because `gpui-kit 1.1.0` does not
  re-export `jiff::tz::TimeZone` and adding a direct `jiff` dependency outside
  `gpui-kit` (plus SDK identity passthrough) is unnecessary for this PR.
- Owner approved explicit initial focus in the Linux unsaved-edits dialog
  (`crates/app/src/shell/editing_ui.rs`): focus `Save` when edits are savable
  (`"Save the edits?"`) and focus `Cancel` when the file changed on disk
  (`"Discard the edits?"`), with `on_ok` matching that safe default, so GPUI Kit
  `1.1.0`'s focused-button `Enter` routing never discards unsaved edits on an
  immediate `Enter` while still letting `Tab`/`Shift+Tab` + `Enter` activate
  the focused button.
- Owner directed resolving both observed Wayland interactive resize and
  `Alt+mouse` projection-guide lag inside PR `#288` without altering the
  installed `1.1.0` SDK build profile unless separately approved:
  - Disable GPUI's default 30 FPS `inactive_frame_interval` throttle in
    `window_options` (`None`), since GNOME/Mutter sends `wl_keyboard.leave`
    during interactive `xdg_toplevel.resize` grabs and Argand has no idle
    animation loop.
  - Cache resolved tabular-digit font metrics, measured `axes::Frame` layouts,
    and shaped horizontal/rotated tick placements in `axes::FrameCache`, and
    add a bounded window-local CPU glyph-mask cache (`512` glyphs / `512 KiB`)
    in `axes::raster::GlyphCache` for rotated ruler text.
  - Add Shell-owned minimap waveform textures (`shell/waveform_image.rs`,
    `8 MiB` active / `32 MiB` active+stale+pending, two-frame originating-window
    retirement, per-column quad fallback on rejection) so panning, zooming and
    `Alt` motion paint up to three clipped image slices instead of 1,500–3,000
    quads per frame.
  - Write padded straight-BGRA spectrogram uploads in a single pass
    (`spectrogram.rs`) and coalesce continuous-resize minimap re-uploads and
    spectrogram re-requests behind a 120 ms settle interval while stretching
    held GPU textures.
- Earlier PR `#288` decisions (About panel simplification, Recording metadata
  alignment and width, Linux top-edge resize guard, `TestScheduler` parking
  guard) remain in force.

## Rejected alternatives

- Merging `1.0.0` first and opening a separate PR immediately for `1.1.0`:
  unnecessary churn when PR `#288` is still open.
- Enabling `gpui-fast` or `gpui-kit/driver` in this PR: out of scope for the
  toolkit upgrade.
- Adding a direct `jiff` dependency to `crates/app` and forwarding it through
  `tools/gpui-sdk` solely to call `DatePickerState::time_zone(TimeZone::UTC)`:
  breaks the single-toolkit-dependency boundary without sufficient benefit.
- Silently switching `tools/gpui-sdk` from its existing `dev` profile to an
  optimized profile without explicit owner authorization: changing SDK compiler
  flags requires separate owner agreement under `docs/development/gpui-sdk.md`.

## Acceptance criteria and evidence

| Criterion | Verification / scenario | Result | Limits or unperformed checks |
| --- | --- | --- | --- |
| App and SDK producer resolve GPUI Kit `1.1.0` and official `gpui 0.3.0` with X11 + Wayland; portable source builds work without SDK; SDK mode validates matching `1.1.0` SDK and rejects stale `0.12.0`/`1.0.0` SDKs | Both locks (`sdk.approved_graph()`), `cargo tree -e features` (`gpui-kit 1.1.0`, `gpui 0.3.0`, X11 + Wayland, no `gpui-fast` / `driver`), `test_sdk.py` (7/7, rejecting both `0.12.0` and `1.0.0`), `test_build_support.py` (6/6), SDK-mode gate (`argand` 7.3 MiB dynamically linked to `1.1.0` `libgpui_kit_sdk.so`, `aspec` 4.4 MiB) and portable source gate (`argand` 41 MiB, `aspec` 5.8 MiB) | Passed | Windows and macOS desktop execution are outside local Linux |
| Launching without a file and with a capture creates the expected window; Open works after startup; saved placement preserved; window-open failure reports error and exits | Production Xvfb launches on the current release binary (`capture_a.wav`, `capture_b.wav`, `capture_alt.wav`, `session.toml` v14 recent persistence, clean `Ctrl+Q` exit 0); earlier `#286` empty-start and unreachable-display checks remain applicable to unchanged startup code | Partially verified | `File → Open` dispatch through `bind_choose_file` and native OS file-chooser portal (`xdg-desktop-portal`) were not executed in headless Xvfb (isolated from host D-Bus); post-`opening_window.await` `Err` branch is verified by code inspection; macOS Finder open awaits Ready `ci/full` |
| Texture-retirement regressions pass; repeated zoom, resize, orientation flip and capture replacement keep spectrogram, rotated ruler and minimap waveform images correct without accumulating retired images | Automated tests (`waveform_image_test`, `waveform_test::partial_slice_failure`, `ruler_text_test`, `axes_test::frame_cache`, `plot_view_test`, `replace_ui_test`) plus isolated Xvfb on the current release binary (Mesa Vulkan `llvmpipe`): 10 zooms, 4 window resizes (`1280x900` → `960x640` → `1120x760` → `800x560` → `1280x900`), vertical/horizontal orientation flips (`Ctrl+T`, crisp rotated vertical ruler labels and padded active/muted minimap waveform slices verified in screenshots), rapid consecutive resizes followed by 120 ms settle snap-back, and 4 capture swaps (`capture_a.wav` ↔ `capture_b.wav` via `File → Recent`), short-run RSS `405.9 MiB` → `445.0 MiB` → `462.0 MiB`, exit 0 | Passed | Short-run RSS under software Vulkan `llvmpipe` is a coarse check; GPU texture release relies on the two-frame originating-window contract and retirement tests; Windows/macOS GPU drivers remain CI/platform-limited |
| Interactive Wayland resize and `Alt+mouse` cursor-guide responsiveness on GNOME/Mutter (`2000x1300@60`, Intel Iris Xe Vulkan, zero client `WAYLAND_DEBUG`) | Isolated headless `gnome-shell --wayland --headless` A/B benchmark on the exact current release builds: portable static (`opt-level=3`) StartPage resize improved `25.0–26.0` → `58.2–58.6 FPS` (`late p50 0.29–0.33 ms`), file `Alt+mouse` 125/500 Hz `61.4–61.6 FPS` (`d2f 2.2–2.3 ms`, `max gap 18.1–18.2 ms`, `late p50 0.24–0.36 ms`, `max 2.6 ms`), file `resize_right` `27.0` → `48.5 FPS` (`cfg->ack 10.4 ms`, `late p50 1.64 ms`), file `resize_top` `27.1` → `60.3 FPS` (`cfg->ack 8.5 ms`, `max late 181.7` → `13.4 ms`); dynamic SDK (`opt-level=0` `libgpui_kit_sdk.so`) StartPage resize `39.5–49.5 FPS`, file `Alt+mouse` 125/500 Hz `7.9` → `45.7–48.2 FPS` (`max late 532` → `22.3 ms`), file `resize_right` `9.3` → `36.0 FPS` (`max late 247` → `40.9 ms`), file `resize_top` `10.4` → `37.4 FPS`. Live GNOME Shell 50.1 (`1920x1080@60`, `1.25x`) owner comparison against released `v0.3.0` and `v0.4.0` confirmed full `60.0 FPS` (`1.72 ms` CPU / `0.62 ms` GPU per `Alt+mouse` frame) and lower `p95` UI latency (`13.21 ms` vs `16.53` / `14.40 ms`), with remaining visual cursor lead attributable to upstream 60 Hz Wayland compositor/wgpu/resize-throttle pacing | Passed | Remaining 2–3 frame Wayland compositor/wgpu latency and upstream `resize_throttle` live in locked `gpui_platform_linux`/`gpui_renderer_wgpu` `0.3.0`; any future `tools/gpui-sdk` optimization profile change remains a separate owner decision |
| Unsaved-changes dialog (`Enter`/`Escape`), `PopupMenu`/`Select` (concentric radii, 1px dividers, disabled-item skip, close focus), Linux bold system font, `DatePicker`, and numeric-field `Ctrl/Cmd+Z` / redo isolation work on `1.1.0` | Automated `Root`-backed dialog regressions (`unsaved_dialog_focuses_save_and_routes_enter_to_focused_button`, `changed_unsaved_dialog_focuses_cancel_and_requires_explicit_discard`) and numeric-field undo/redo isolation tests, plus earlier `#286` `1.1.0` Xvfb acceptance run (unchanged dialog/menu/font/DatePicker paths): `Theme` resolved `.SystemUIFont` → `"Noto Sans"` with visible bold headings, `PopupMenu`/`Select` layout/skip/focus, `Recording metadata` alignment and `DatePicker`, dirty capture `"Save the edits?"` `Enter`/`Escape`/`Shift+Tab` flows | Passed | Interactive native macOS/Windows system prompts remain unperformed (Ready `ci/full` runs automated tests using `simulate_prompt_answer` plus Windows `ctrl-y` bindings and package lifecycle checks); bare-Xvfb screenshots did not hold WM focus for `Alt` cursor-guide overlay capture (verified by automated tests and headless Mutter runs) |
| Full local gate (SDK mode + portable source mode), Python SDK/packaging/identity tests, release notices (`gpui-kit-assets-1.1.0/LICENSE-LUCIDE`, `gpui-kit-1.1.0` supplemental notice, `taffy-0.16.1` notice), release binary size record, and `ci/full` pass | SDK-mode and portable source-mode `fmt`, `clippy --all-targets`, 1,082 workspace tests (676 app) + doc-tests, `build --release`, `test_sdk.py` (7/7), `test_build_support.py` (6/6), `test-package-release.py` (38/38), `test-checkout-identity.py` (PASS), and real `third_party.rust_notices()` (1,436 files across 890 packages) | Local Linux checks passed; Windows/macOS and Ready `ci/full` pending owner acceptance | Local Linux `.deb`/`.rpm` container builds require Docker daemon (covered by CI); Windows/macOS builds and tests remain unrun locally until Ready `ci/full` |

## Implementation steps

- [x] Verify git/worktree, PR `#288` branch, Rust `1.100.1` toolchain, installed SDKs, and `.cargo/config.toml`.
- [x] Update app and SDK manifests, locks, and SDK version guards/tests to GPUI Kit `1.1.0` (`gpui = "=0.3.0"`, X11 + Wayland, no `gpui-fast` or `gpui-kit/driver`).
- [x] Fetch locked crates, build/install local Linux `1.1.0` SDK (`sdk.py build-install`), and select it (`sdk.py select`), preserving older SDK installations (`0.12.0`).
- [x] Update release notice verification and packaging tests (`.github/scripts/argand_release/third_party.py`, `.github/scripts/notices/manifest.json`, `.github/scripts/notices/gpui-kit-1.1.0.LICENSE`, `.github/scripts/test-package-release.py`, `.github/scripts/fixtures/README.md`; verified `taffy-0.16.1` unchanged).
- [x] Audit `gpui-kit 1.1.0` changes against Argand code and tests (`editing_ui.rs` unsaved-changes dialog initial focus on `Save`/`Cancel` + `Enter` routing + regression tests, `PopupMenu`/`Select`, Linux bold font selection in `Theme`, `Input`, `Tooltip`, `Kbd`, and `DatePickerState::time_zone` left unchanged per owner decision).
- [x] Diagnose and substantially reduce Wayland interactive resize and `Alt+mouse` cursor-guide lag (`inactive_frame_interval: None`, `axes::raster::GlyphCache`, `axes::FrameCache`, Shell-owned padded `shell/waveform_image.rs` minimap textures with quad fallback, two-frame retirement, and continuous-resize reuse/settling, single-pass `spectrogram::padded_bgra`, and continuous-resize analysis coalescing in `Shell::resize`) with unit tests and isolated headless Mutter A/B benchmarks.
- [x] Update `docs/development/gpui-sdk.md`, affected `docs/architecture/` docs (`overview.md`, `ui.md`, `analysis-rendering.md`), `docs/ui/124-inventory.md`, and `CHANGELOG.md`.
- [x] Run full local validation gate in both selected SDK mode and portable source mode (`fmt`, `clippy --all-targets`, `test`, `build --release`), Python tests (`test_sdk.py`, `test_build_support.py`, `test-package-release.py`, `test-checkout-identity.py`), portable Linux packaging smoke check, and record release binary sizes.
- [x] Execute isolated Xvfb production UI acceptance and headless Mutter performance verification on the current release binaries.
- [x] Run fresh independent read-only review (`gpt-6.2-sol` high via `codex exec`: Round 1 reported 0 P0/P1, 2 P2, 4 P3 — all accepted and fixed; Round 2 reported 0 P0–P2, 2 P3 — both accepted and fixed; Round 3 clean with 0 P0–P3 findings) and complete final current-revision assessment.
- [x] Move this plan back to `docs/plans/completed/` after owner acceptance and before Ready/merge.

## Validation

- [x] SDK-mode `cargo fmt --all -- --check`, `cargo clippy --all-targets --locked --offline`, `cargo test --locked --offline`, `cargo build --release --locked --offline`
- [x] Portable source-mode `cargo fmt --all -- --check`, `cargo clippy --all-targets --locked --offline --features source-toolkit,toolkit-test-support`, `cargo test --locked --offline --features source-toolkit,toolkit-test-support`, `cargo build --release --locked --offline --features source-toolkit`
- [x] Python tests: `tools/gpui-sdk/test_sdk.py` (7/7), `tools/gpui-sdk/test_build_support.py` (6/6), `.github/scripts/test-package-release.py` (38/38), `.github/scripts/test-checkout-identity.py` (PASS)
- [x] Real fetched-graph notice collection (1,436 files across 890 packages) and portable Linux packaging smoke check
- [x] Isolated Xvfb production UI acceptance on the current release binary (`ui_accept_final.py`) and isolated headless Mutter A/B benchmarks (`mutter_bench.py`) on both portable static and dynamic SDK builds

## Post-completion

- After `ci/full` passes on the Ready PR head and review conversations are resolved, squash-merge into `main` and conditionally delete `chore/286-gpui-kit-100` remotely and locally.
- Removal of any superseded older local SDK (`0.12.0`) is handled separately after completion and consumer/reference verification, never during this PR.
