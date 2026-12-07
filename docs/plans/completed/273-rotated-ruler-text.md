# Issue #273: Improve rotated ruler text rendering without changing the shared SDK

Resolves #273.

## Overview

Vertical ruler labels rotated by −90° are rasterized on CPU into `RenderImage`
textures and painted through GPUI's `PolychromeSprite` shader. On Linux (`wgpu`)
and Windows (`DirectX`), that path bypassed the perceptual contrast and gamma
correction that GPUI's native `MonochromeSprite` text shader applies, making
rotated labels visibly thinner and dimmer than normal toolkit text, especially
on dark backgrounds and at small sizes.

This task audited Zed PR #66840 and PR #37167 (plus open upstream PRs/issues in
`zed-industries/zed` and `longbridge/gpui-kit`) against the locked `gpui-kit`
0.12.0 (`gpui-pre` 0.3.15) public APIs without modifying the shared SDK or
dependency graph, implemented per-glyph CPU-side perceptual contrast/gamma
correction matching GPUI's monochrome text shader on Linux and Windows (while
preserving CoreGraphics dilation on macOS), validated live A/B comparison with
the owner via a temporary `Ctrl+Alt+G` shortcut, and removed the temporary
toggle after the owner accepted the corrected rendering.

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
| `ShapedLine::paint_transformed` / `Window::paint_glyph_transformed` | Absent. `Window::paint_glyph` hardcodes `TransformationMatrix::unit()`; `Window::next_frame.scene` is private, so application code cannot call `Scene::insert_primitive` on the current frame through `Window`'s public API. No open PR in `zed-industries/zed` or `longbridge/gpui-kit` as of 2026-12-07 (`#59413` and `#66840` closed unmerged). | Not usable without modifying `gpui` / the shared SDK. |
| Transformed culling/ordering bounds (`Primitive::clipped_bounds`) | Present in `gpui-pre` 0.3.15 for `MonochromeSprite` / `SubpixelSprite` (`scene.rs`), absent on `PolychromeSprite`. | Pre-rotated `RenderImage` bounds are already screen-aligned, so narrow-ruler clipping already works. |
| Device-pixel-snapped pivot & integer placement | N/A in public glyph API. | Already implemented in `shell::ruler_text` (1:1 device pixels, rounded origin) and `axes::raster` (`1/4` x, `1` y quantization). |
| Grayscale AA for rotated glyphs | `RenderGlyphParams::subpixel_rendering` is public. | Already implemented (`subpixel_rendering: false`) because horizontal RGB stripes break under −90° rotation. |
| Perceptual contrast & gamma correction (PR #37167) | `fs_mono_sprite` (`gpui-pre-wgpu`) and `monochrome_sprite_fragment` (`gpui-pre-windows`) run `apply_contrast_and_gamma_correction`; `gpui_kit::get_gamma_correction_ratios(f32)` is public. `gpui-pre-apple` Metal shader applies no gamma/contrast and relies on CoreGraphics `glyph_dilation_for_color`. | Usable on CPU per glyph before source-over composition for Linux and Windows; skipped on macOS so dilation is not doubled. |

## Context

- Affected application modules (final toggle-free diff vs `main`):
  - `crates/app/src/axes/raster.rs` & `raster_test.rs`: `GammaParameters`,
    `apply_contrast_and_gamma`, `alpha_lut`, and per-glyph LUT application in
    `compose` prior to source-over alpha composition (`Bitmap.alpha`).
  - `crates/app/src/shell/ruler_text.rs` & `ruler_text_test.rs`: `Cache.gamma`
    initialized from `GammaParameters::platform_default()` (with test helper
    `with_gamma` for deterministic tests), straight BGRA upload of composited
    alpha, and two-frame originating-window retirement coverage.
  - `docs/architecture/analysis-rendering.md` & `CHANGELOG.md`: synchronized
    with the implemented rotated ruler text contract and user-visible fix.
- Invariants preserved:
  - No shared SDK change, no `Cargo.toml` / `Cargo.lock` dependency change.
  - −90° vertical orientation, shared ruler geometry, upright editors/badges,
    and exact sample/UTC/locale formatting remain unchanged.
  - Bounded memory (`MAX_ENTRIES`, `MAX_ACTIVE_BYTES`, `MAX_TOTAL_BYTES`,
    `MAX_PIXELS`), two-frame originating-window retirement, and zero FFT
    invalidation on label-only updates.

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
- Precompute a 256-entry alpha lookup table per color before per-glyph
  composition, preserving exact `0 -> 0` and `255 -> round(color.a * 255)`
  endpoints and handling non-finite / extreme parameters without `NaN`.
- Owner live A/B comparison confirmed `Corrected` is clearly better than `Raw`;
  the temporary `Ctrl+Alt+G` comparison toggle was removed before final
  validation.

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
- **Keeping the temporary `Ctrl+Alt+G` toggle in production:** explicitly
  temporary per owner direction; removed after owner chose `Corrected`.

## Acceptance criteria and evidence

| Criterion | Verification / scenario | Result | Limits or unperformed checks |
| --- | --- | --- | --- |
| Audit Zed PR #66840 against locked `gpui-kit` 0.12.0 public APIs and report usable techniques / limitations | Exact source audit of `gpui-pre` 0.3.15, `gpui-pre-wgpu`, `gpui-pre-windows`, `gpui-pre-apple`, PR #66840 diff, and live GitHub search of `zed-industries/zed` and `longbridge/gpui-kit` | Completed (recorded above) | Upstream PR #66840 remains closed/unmerged; no open replacement PR upstream |
| Concrete API limitation documented if native GPU path is unavailable | Documented missing `Window::paint_glyph_transformed` / `ShapedLine::paint_transformed` and `paint_svg` atlas-leak limit | Completed | Native GPU path remains deferred to upstream GPUI |
| Compare normal toolkit text and rotated text in dark/light themes at 100%, 125%, and 150% scale, including narrow clips and device-pixel alignment | Automated transfer/overlap/cache tests + earlier 6-pair A/B Xvfb run on `923af2f7…` (`dark/light` × `100%/125%/150%`, ruler-crop diffs `460..933` px) + owner live comparison via temporary `Ctrl+Alt+G` + final toggle-free release binary (`6e9cb849…`) Xvfb runs on 4 pairs (`dark-100`, `light-100`, `dark-125`, `light-150`, both orientations) | Owner accepted `Corrected` in live app; final binary (`6e9cb849…`) renders crisp rotated labels matching bottom horizontal text across `dark-100`, `light-100`, `dark-125`, and `light-150` in both orientations, with removed `Ctrl+Alt+G` confirmed inert (`0` right-ruler diff pixels) | `light/125%` and `dark/150%` were captured only in the earlier A/B run (`923af2f7…`), not re-captured on `6e9cb849…`; Xvfb uses software EGL/llvmpipe and stayed `1536×1000`/`1600×1000`, so visual narrow-window (`640×400`) rotated-text clipping remains an unperformed visual scenario (not replaced by automated placement tests); Windows (`1.8 / 1.0` approximation vs live DirectWrite), macOS, and native Wayland visual checks remain unperformed |
| Validate in current production binary in both orientations, small overview rails, pan/zoom, and unchanged-frame reuse; obtain owner visual acceptance | Automated `Cache::update` reuse and two-frame retirement tests + final release binary (`6e9cb849…`) Xvfb runs (`dark-100` horizontal/vertical/zoom+pan, `16 px` minimap at 100%/125%/150%, clean `Ctrl+Q` exit) + owner live visual acceptance | Automated cache reuse/retirement tests pass (`1051` workspace tests); final Xvfb runs passed with exit 0; owner visually accepted `Corrected` | Unchanged-frame cache reuse proven by automated `Cache` tests; native Wayland, Windows, and macOS visual acceptance unperformed |

## Implementation steps

- [x] Audit Zed PR #66840, #37167, #59413, #53306, GPUI Kit #1512, and current upstream repos against locked `gpui-kit` 0.12.0 (`gpui-pre` 0.3.15).
- [x] Implement per-glyph perceptual contrast/gamma alpha transfer in `crates/app/src/axes/raster.rs` and `crates/app/src/shell/ruler_text.rs`, with platform-appropriate defaults and `0`/`255` endpoint preservation.
- [x] Provide temporary `Ctrl+Alt+G` A/B comparison, validate in isolated Xvfb and independent review (3 rounds, zero code findings in Round 3), and obtain owner's decision to keep `Corrected`.
- [x] Remove temporary `Ctrl+Alt+G` toggle and `TextCorrection::Raw`, keeping deterministic per-glyph/cache/retirement tests.
- [x] Synchronize `docs/architecture/analysis-rendering.md` and `CHANGELOG.md`.
- [x] Run full local gate (`fmt`, `clippy --all-targets --locked`, `test --locked`, `build --release --locked` last) and final isolated Xvfb check on `target/release/argand` (`6e9cb849…`).
- [x] Complete final independent read-only review (`gpt-6.2-sol` high) of the toggle-free final diff (zero code/test/architecture/changelog findings; two plan-wording clarifications applied above).
- [x] Move this plan to `docs/plans/completed/` before final merge.

## Validation

- [x] `cargo fmt --all -- --check`
- [x] `cargo clippy --all-targets --locked` (warnings are denied in `[workspace.lints]`)
- [x] `cargo test --locked` (1051 passed, 0 failed, 0 ignored)
- [x] `cargo build --release --locked`, after the checks above pass (`target/release/argand` SHA-256 `6e9cb8492bedcfd5af8ae37f0c8bcd4574a3076bfa025c7f7d12c43eb128efb3`)
- [x] Final isolated Xvfb verification on `6e9cb849…` (`dark-100`, `light-100`, `dark-125`, `light-150`, both orientations, `16 px` minimap, zoom/pan, inert `Ctrl+Alt+G`, exit 0) + earlier 6-pair A/B Xvfb run (`923af2f7…`) + owner live visual acceptance of `Corrected`.
- [x] Final independent read-only review (`gpt-6.2-sol` high) of the toggle-free diff (clean on code, tests, architecture doc and changelog; plan wording clarified).

## Post-completion

- Squash-merge the accepted Pull Request into `main` and clean up remote and local `fix/273-rotated-ruler-text` branches safely after `ci/full` passes.
