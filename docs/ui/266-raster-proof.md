# Issue #266: Same-platform glyph raster proof

This is a disposable native rendering proof, not production UI acceptance or a
Shell integration. The baseline is `6b90c052460bc3eb329ed305ed70f9913b1bd4da`.
At that proof stage, application product sources and the production release binary
were unchanged. The accepted proof precedes the separate Shell integration.

## Identity and method

The temporary example uses the existing single platform's `PlatformTextSystem`
handle and the window's ordinary shaped glyph runs, font IDs, fallback IDs,
positions, tabular features and 11px font size. It strictly accepts only non-emoji
one-channel glyph masks, uses the actual returned size/stride and bounds origin,
composes overlapping coverage with source-over, uploads straight BGRA, and maps
pixels and the line-origin anchor by exact −90° rotation. Local line phase is
fixed while internal glyph phases are retained. Images are placed at integer
device pixels at device scale, without stretching/resampling the text.

The three columns are stock shaped text, the same glyph masks without rotation,
and the same mask buffer rotated −90° bottom-to-top. Rows are negative fractional
frequency, UTC rollover, date+unit context, and Arabic digits that actually shape
through two font IDs. Reference lines mark the line origin/rotated origin. The
native date/unit proof uses one coherent `2026-11-23 UTC` run.

- Source: [archived temporary example](../../target/issue266-raster-proof/ruler_raster_proof.rs),
  SHA256 `33317ec015294993cca9fbe0ef4dbe09725372710c2e83e851867523cb56b5e8`.
- Binary: `target/debug/examples/ruler_raster_proof`, SHA256
  `cc7f2185ee0c238fc8a2ab369b415fe234de8196f5c2f98610ef205dd06b661e`.
- Existing/default/pinned Rust and Cargo 1.98.1 were verified before Rust commands.
  The immutable selected GPUI Kit 0.9.1 SDK is unchanged. Build artifacts are in
  the ordinary workspace-local target directory.
- [Identity manifest](../../target/issue266-raster-proof/identity.json) records
  source, binary, screenshots, raw logs and helper hashes with the exact SDK path.

## Results

`cargo test -p argand --example ruler_raster_proof --locked` passes three tests:
exact pixel/anchor rotation, negative-bearing placement and overlapping coverage,
and rejection of malformed masks/unbounded extents. The subsequent ordinary
`cargo build -p argand --example ruler_raster_proof --locked` passes. These are
proof-target checks, not the eventual full product gate or release build.

All six native launches used task-owned Xvfb `:166`, isolated XDG directories,
unset Wayland selection and the locked X11 backend's supported child-only
`GPUI_X11_SCALE_FACTOR`. The logs confirm actual window scale, not merely the
requested environment value. All six screenshots were visually inspected:

| Device scale | Dark | Light | Two sets of four BGRA images | Cold construction |
| --- | --- | --- | --- | --- |
| 1 | [capture](../../target/issue266-raster-proof/dark-1.png) | [capture](../../target/issue266-raster-proof/light-1.png) | 25,976 bytes | 47.428 / 15.288 ms |
| 1.25 | [capture](../../target/issue266-raster-proof/dark-1.25.png) | [capture](../../target/issue266-raster-proof/light-1.25.png) | 40,456 bytes | 17.989 / 10.521 ms |
| 1.5 | [capture](../../target/issue266-raster-proof/dark-1.5.png) | [capture](../../target/issue266-raster-proof/light-1.5.png) | 56,872 bytes | 13.830 / 15.002 ms |

Cold construction includes font/shaping/raster/image work, so these six samples
are not a steady-state benchmark. Each run rasterized 54 nonempty glyphs into
four line masks and created eight images. Six subsequent draws kept the counters
at 54 raster calls and eight images: zero additional adapter rasterizations or
RenderImage constructions. This proves reuse of this fixed proof state, not an
integration cache's hit/invalidation/eviction policy. Temporary masks, toolkit
caches and GPU atlas storage are additional to the listed image bytes.

The observed −90° direction, full runs, comma/minus/UTC/date/fallback content and
reference-origin placement are correct and unclipped in these generous proof
columns. Every observed fallback glyph passed the strict one-channel format
check. Unknown/emoji formats would produce an explicit diagnostic, not a guessed
mask. Synthetic negative bearings are covered by the pure test.

Image text is not pixel-identical to the stock text shader. The expected
coverage/gamma difference is visible in edge intensity, especially on dark
backgrounds. A coarse aligned first-line ink comparison gives mean absolute
channel differences about 18–22/255 in dark and 3/255 in light. This is a diagnostic,
not a calibrated quality threshold or proof of matching stroke weight. The
coordinator must assess the shown visual difference before integration. The proof
does not introduce a guessed gamma correction.

Every probe window exited normally with code 0 through `cx.quit`, and the verified
task-owned Xvfb was stopped. The owner's desktop and production sessions were not
used. [Raw run records](../../target/issue266-raster-proof/runs.json) and
[cleanup record](../../target/issue266-raster-proof/cleanup.txt) are preserved.

## Remaining conditions before production integration

- Coordinator assessment of the proof, including image/text edge quality.
- Shared axis geometry and rotated-context collision/density behavior at actual
  minimum 640×400 and normal 1280×800 application layouts. These proof columns
  deliberately do not claim those layouts are validated.
- Bounded Shell-owned cache, font/layout/scale/color invalidation, no stale draw
  closures, bounded pending-retirement storage and two-frame originating-window
  retirement without clearing spectral snapshots or requesting FFT work.
- Production pan/zoom/orientation and unchanged input/no-op behavior, full gate,
  final release build and isolated production UI acceptance after implementation.
- Windows/macOS native raster quality remains unverified. Source-level API/format
  inspection is not native acceptance on those platforms.

No product integration, commit, push or remote PR write is part of this proof.
