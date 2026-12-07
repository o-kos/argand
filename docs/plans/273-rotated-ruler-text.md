# Issue #273: Improve rotated ruler text rendering without changing the shared SDK

Resolves #273.

## Overview

Vertical ruler labels rotated by −90° are rasterized on CPU into `RenderImage`
textures and painted through GPUI's `PolychromeSprite` shader. On Linux (`wgpu`)
and Windows (`DirectX`), that path bypasses the perceptual contrast and gamma
correction that GPUI's native `MonochromeSprite` text shader applies, making
rotated labels visibly thinner and dimmer than normal toolkit text, especially
on dark backgrounds and at small sizes.

This task audits Zed PR #66840 and PR #37167 against the locked `gpui-kit` 0.12.0
(`gpui-pre` 0.3.15) public APIs without modifying the shared SDK or dependency
graph, implements CPU-side perceptual contrast/gamma correction matching GPUI's
monochrome text shader on Linux and Windows (while preserving CoreGraphics
dilation on macOS), and adds an owner-requested **temporary** keyboard shortcut
(`Ctrl+Alt+G`, `Cmd+Alt+G` on macOS) to toggle live between the corrected and
legacy raw vertical label rendering during owner comparison. Once the owner
decides which rendering to keep, the temporary toggle will be removed before
final Ready/merge.

## Roles and risk

- Class: A — rendering quality, Shell-owned GPU image cache invalidation, and
  two-frame originating-window texture retirement across `axes::raster` and
  `shell::ruler_text`.
- Primary (coordinator and executor): `Gemini 4 Neon` high, owner
  communication, investigation, plan, implementation, validation, Pull Request
  operations and final assessment.
- Consultant: `gpt-6.2-astra` high via `codex exec -s read-only` only for a
  justified, targeted question; otherwise none.
- Reviewer: `gpt-6.2-sol` high via `codex exec -s read-only` in a fresh,
  separate context.

## Upstream audit against locked `gpui-kit` 0.12.0 (`gpui-pre` 0.3.15)

| Upstream technique (Zed PR #66840 / #37167) | Locked `gpui-pre` 0.3.15 status | Usability without SDK changes |
| --- | --- | --- |
| `ShapedLine::paint_transformed` / `Window::paint_glyph_transformed` | Absent. `Window::paint_glyph` hardcodes `TransformationMatrix::unit()`; `Scene` insertion is private. | Not usable without modifying `gpui` / the shared SDK. |
| Transformed culling/ordering bounds (`Primitive::clipped_bounds`) | Present in `gpui-pre` 0.3.15 for `MonochromeSprite` / `SubpixelSprite` (`scene.rs`), absent on `PolychromeSprite`. | Pre-rotated `RenderImage` bounds are already screen-aligned, so narrow-ruler clipping already works. |
| Device-pixel-snapped pivot & integer placement | N/A in public glyph API. | Already implemented in `shell::ruler_text` (1:1 device pixels, rounded origin) and `axes::raster` (`1/4` x, `1` y quantization). |
| Grayscale AA for rotated glyphs | `RenderGlyphParams::subpixel_rendering` is public. | Already implemented (`subpixel_rendering: false`) because horizontal RGB stripes break under −90° rotation. |
| Perceptual contrast & gamma correction (PR #37167) | `fs_mono_sprite` (`gpui-pre-wgpu`) and `monochrome_sprite_fragment` (`gpui-pre-windows`) run `apply_contrast_and_gamma_correction`; `gpui_kit::get_gamma_correction_ratios(f32)` is public. `gpui-pre-apple` Metal shader applies no gamma/contrast and relies on CoreGraphics `glyph_dilation_for_color`. | Usable on CPU when encoding the `RenderImage` BGRA buffer for Linux and Windows; skipped on macOS so dilation is not doubled. |

## Context

- Affected application modules:
  - `crates/app/src/axes/raster.rs` & `raster_test.rs`: CPU glyph rasterization,
    source-over composition, −90° rotation, request key, and contrast/gamma
    alpha transfer.
  - `crates/app/src/shell/ruler_text.rs` & `ruler_text_test.rs`: Shell-owned
    bounded `RenderImage` cache, batch admission, invalidation, and two-frame
    originating-window retirement.
  - `crates/app/src/shell/mod.rs`, `crates/app/src/shell/command.rs`,
    `crates/app/src/shell/plot/plot_ui.rs`: temporary shortcut action
    (`Ctrl+Alt+G` / `Cmd+Alt+G`) toggling vertical text rendering mode without
    clearing spectral snapshots or triggering FFT work.
  - `docs/architecture/analysis-rendering.md`: synchronize rotated ruler text
    contract once accepted.
- Invariants preserved:
  - No shared SDK change, no `Cargo.toml` / `Cargo.lock` dependency change.
  - −90° vertical orientation, shared ruler geometry, upright editors/badges,
    and exact sample/UTC/locale formatting remain unchanged.
  - Bounded memory (`MAX_ENTRIES`, `MAX_ACTIVE_BYTES`, `MAX_TOTAL_BYTES`,
    `MAX_PIXELS`), two-frame originating-window retirement, and zero FFT
    invalidation on label-only updates or mode toggles.

## Decisions

- Apply the exact `apply_contrast_and_gamma_correction` transfer from GPUI's
  `shaders.wgsl` / `shaders.hlsl` (using public
  `gpui_kit::get_gamma_correction_ratios`) per glyph before source-over
  composition in `axes::raster::compose`, matching GPUI's per-glyph sprite
  blending on Linux and Windows:
  - Linux (`target_os = "linux"`): read `ZED_FONTS_GAMMA` (default `1.8`,
    clamped `1.0..=2.2`) and `ZED_FONTS_GRAYSCALE_ENHANCED_CONTRAST` (default
    `1.0`, clamped `>= 0.0`) once per process, matching `gpui-pre-wgpu`'s
    `RenderingParameters::new()`.
  - Windows (`target_os = "windows"`): **known implementation approximation** —
    uses the same formula with fixed `gamma = 1.8` and
    `grayscale_enhanced_contrast = 1.0` without adding a new Windows DirectWrite
    FFI dependency, whereas locked `gpui-pre-windows` reads live
    `IDWriteRenderingParams::GetGamma()` and `GetGrayscaleEnhancedContrast()`
    (which may differ on Windows even with default DirectWrite settings or
    ClearType Tuner customization).
  - macOS (`target_os = "macos"`): keep raw CoreGraphics coverage unchanged
    because `shaders.metal`'s `monochrome_sprite_fragment` performs plain
    `color.a *= sample.a` and relies on `glyph_dilation_for_color`.
- Precompute a 256-entry alpha lookup table per `(color, mode)` before
  per-glyph composition, preserving exact `0 -> 0` and
  `255 -> round(color.a * 255)` endpoints.
- Provide a **temporary** comparison shortcut (`Ctrl+Alt+G`, `Cmd+Alt+G` on
  macOS) scoped to `Shell` that toggles `TextCorrection::Corrected` (default)
  and `TextCorrection::Raw`, invalidates only the rotated ruler image cache via
  normal two-frame retirement, logs the selected mode, and triggers a redraw
  without touching spectral snapshots or analysis generation.
- **Workflow exception (owner-authorized local state):** `commit.gpgsign = true`
  uses an SSH key whose passphrase is not cached in this session's `ssh-agent`;
  the owner explicitly instructed proceeding directly to local implementation
  and live A/B comparison before committing or opening a Draft PR.

## Rejected alternatives

- **Extending or patching the shared GPUI Kit SDK (`paint_glyph_transformed`):**
  prohibited by #273 constraints without a separate owner decision. Retain the
  audited Zed PR #66840 design as the upstream target when `gpui` adds native
  transformed text painting.
- **Routing rotated text through `Window::paint_svg`:** `paint_svg` emits a
  `MonochromeSprite` with a transform, but rasterizes SVG via `resvg` at 2×
  scale, cannot accept raw glyph masks, and exposes no `drop_svg` atlas
  eviction API (would leak GPU atlas memory on pan/zoom).
- **Applying CPU contrast/gamma on macOS:** would double-thicken text relative
  to native Metal `monochrome_sprite_fragment`, which does not run gamma
  correction.
- **Adding a visible UI toggle or menu item for the temporary A/B comparison:**
  unnecessary UI churn for a temporary evaluation aid; a non-conflicting
  shortcut keeps layout and UI invariants intact.

## Acceptance criteria and evidence

| Criterion | Verification / scenario | Result | Limits or unperformed checks |
| --- | --- | --- | --- |
| Audit Zed PR #66840 against locked `gpui-kit` 0.12.0 public APIs and report usable techniques / limitations | Exact source audit of `gpui-pre` 0.3.15, `gpui-pre-wgpu`, `gpui-pre-windows`, `gpui-pre-apple`, and PR #66840 diff | Completed (recorded above) | Upstream PR #66840 remains closed/unmerged |
| Concrete API limitation documented if native GPU path is unavailable | Documented missing `Window::paint_glyph_transformed` / `ShapedLine::paint_transformed` and `paint_svg` atlas-leak limit | Completed | Native GPU path remains deferred to upstream GPUI |
| Compare normal toolkit text and rotated text (Corrected vs Raw) in dark/light themes at 100%, 125%, and 150% scale, including narrow clips and device-pixel alignment | Unit tests for per-glyph transfer math/cache/retirement/toggle + isolated Xvfb production captures across all 6 horizontal theme/scale pairs (`dark-100`, `light-100`, `dark-125-16px`, `light-125-16px`, `dark-150-16px`, `light-150-16px`) with parked off-plot pointer and per-case vertical-ruler crop diffs (`target/issue273-ui-acceptance/`) | Local Xvfb A/B checks passed on all 6 horizontal pairs: ruler-crop pixel diffs (`460`, `473`, `708`, `717`, `918`, `933` px) confirm visibly stronger strokes in `Corrected` vs `Raw` and aligned visual weight against bottom horizontal text in `dark-100` | Linux X11/Xvfb only (software EGL/llvmpipe); narrow-window/narrow-ruler clipping stress not separately captured in Xvfb; native Wayland, hardware GPU subpixel-vs-grayscale comparison, Windows (fixed `1.8 / 1.0` approximation vs live DirectWrite `IDWriteRenderingParams`), and macOS visual checks unperformed |
| Validate in current production binary in both orientations, small overview rails, pan/zoom, and unchanged-frame reuse; obtain owner visual acceptance | Automated `Cache::update` reuse/retirement tests + isolated Xvfb partial A/B runs on pre-R2 release binary `923af2f7...` (`dark-100` horizontal + vertical + zoom/pan + 2 s external idle, `light-100`, `dark/light` 125% & 150% with `16 px` minimap, clean `Ctrl+Q` exit) + owner live comparison on current binary `cf118b4e...` via temporary `Ctrl+Alt+G` toggle | Automated cache reuse/retirement tests pass on current revision; partial Xvfb A/B checks on `923af2f7...` confirmed toggle, `16 px` minimap, zoom/pan, vertical ruler crop diff (`895` px; `2480` of `4498` full-window diff pixels were the transient `ready in 102ms` notice expiring between shots), external 2 s idle stability (`19` CPU ticks, steady RSS), and exit 0; **UI acceptance on current binary `cf118b4e...` and owner visual decision remain open** | Pre-R2 binary `923af2f7...` captures are partial A/B evidence only (not complete UI acceptance on current binary `cf118b4e...`); external 2 s idle observation (`dark-100` only) does not prove zero raster calls (unchanged-frame cache reuse is proven by automated `Cache` tests); narrow-ruler clip stress unperformed; owner live visual decision pending; temporary `Ctrl+Alt+G` toggle to be removed after decision |

## Implementation steps

- [x] Audit Zed PR #66840, #37167, #59413, #53306, and GPUI Kit #1512 against locked `gpui-kit` 0.12.0 (`gpui-pre` 0.3.15).
- [x] Implement perceptual contrast/gamma alpha transfer (`TextCorrection::Corrected` vs `Raw`) in `crates/app/src/axes/raster.rs` and `crates/app/src/shell/ruler_text.rs`, with platform-appropriate defaults and `0`/`255` endpoint preservation.
- [x] Wire temporary comparison shortcut (`Ctrl+Alt+G` / `Cmd+Alt+G`) through `Shell` so toggling switches rotated ruler text mode via existing bounded cache and two-frame retirement without triggering FFT work.
- [x] Add unit and headless GPUI tests covering transfer math (dark/light luminance, endpoints, parameter clamping/fallback, macOS no-op), cache invalidation/retirement on mode switch, and zero spectral-snapshot invalidation.
- [x] Run full local gate (`fmt`, `clippy --all-targets --locked`, `test --locked`, `build --release --locked` last).
- [x] Run partial isolated Xvfb A/B verification on pre-R2 release binary `923af2f7...` (all 6 horizontal dark/light × 100%/125%/150% pairs, vertical orientation, `16 px` minimap, zoom/pan, live `Ctrl+Alt+G` toggle, `dark-100` 2 s idle); unchanged-frame cache reuse covered by automated `Cache` tests.
- [x] Run independent read-only external review (`gpt-6.2-sol` high via `codex exec -s read-only`) through Round 3 (zero code findings remaining; R3 plan-wording finding corrected here).
- [ ] Complete UI acceptance on the current final binary (`cf118b4e...`), obtain owner visual comparison decision, and remove the temporary `Ctrl+Alt+G` toggle before final Ready/merge; synchronize `docs/architecture/analysis-rendering.md` and `CHANGELOG.md`.
- [ ] Move this plan to `docs/plans/completed/` before final review and merge.

## Validation

- [x] `cargo fmt --all -- --check`
- [x] `cargo clippy --all-targets --locked` (warnings are denied in `[workspace.lints]`)
- [x] `cargo test --locked` (1052 passed, 0 failed, 0 ignored)
- [x] `cargo build --release --locked`, after the checks above pass (`target/release/argand` SHA-256 `cf118b4e94e923b0c288295340145dbc547e750bbca899d0c1748424a09a4032`)
- [ ] Complete UI acceptance on the current production binary (partial Xvfb A/B captures ran on pre-R2 binary `923af2f7...`; narrow-ruler clip stress, current-binary acceptance, and owner visual acceptance remain open).
- [x] Independent read-only review (`gpt-6.2-sol` high, 3 rounds; zero code findings in Round 3, single plan-wording P2 corrected above).

## Post-completion

- Squash-merge the accepted Pull Request into `main` and clean up remote and local `fix/273-rotated-ruler-text` branches safely after `ci/full` passes.
