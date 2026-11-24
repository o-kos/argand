# Owner-feedback geometry correction

## Identity and validation

This is a partial production correction against local base
`76cf884ac7a62cf4ea8f5ef51f18dab0dee42f19`. The correction plan was committed before
product edits. The external review packet records the exact source snapshot, raw
logs and release identity. The demonstrated binary SHA-256 is
`a6fb745b912e22677083d34e06ff82e83c5f5bd6add8879e1fb0bee215b794ee`.
Installed Rust1.98.1, immutable GPUI Kit0.9.1 SDK and locked dependency graph were
preserved. No Rust changed after validation.

`cargo fmt --all -- --check`, `cargo clippy --all-targets --locked` and all992
workspace tests passed. `cargo build --release --locked` completed afterward, last.
Focused coverage includes25 axes tests and actual stock-control bounds at default
and16px overview sizes,640/800 widths and both orientations.

## Five owner criteria

| Criterion | Current result |
| --- | --- |
| Equal ruler thickness and ink offsets | Both bands use one measured cross-axis thickness and ink center. Native normalized bands are about31–32 logical pixels, with at most one device-pixel rounding difference between axes. |
| Caption containment | Both captions are inside their corresponding ruler bands. Complete caption ink bounds suppress colliding labels while retaining real marks/grid coordinates. |
| Date and UTC separation | Separate runs have an explicit measured9-logical-pixel gap. Horizontal date stays before UTC; vertical date and unit remain−90°. |
| Rotated-text readability | **Failed/pending owner SDK decision.** The app image/raster route is unchanged. Geometry evidence does not establish acceptance of text edges. |
| R/A alignment and waveform overlap | The stock upright outlined control is centered and contained in its own corner cell. A separate rail can enlarge, while configured overview thickness remains16px including its separator. The overview is centered in that rail and does not overlap the button. |

## Isolated native observations

Task-owned Xvfb:167 had verified identity/readiness. Every case used independent
supported XDG config/state/cache/data/tmp and no Wayland/desktop connection. The
ru-RU fixture is a2s1MHz complex WAVE, start2026-11-23T23:59:59.900Z, RF100MHz.
The supported backend scale setting produced640×400,800×500 and960×600 native
windows for logical640×400 at100/125/150%. Owner configuration was not changed.

- Default overview, dark100%, wide1280×800 and minimum640×400:
  [wide vertical](266-vertical-labels/geometry/04-default100-vertical1280.png),
  [minimum vertical](266-vertical-labels/geometry/05-default100-vertical640.png),
  [minimum horizontal](266-vertical-labels/geometry/06-default100-horizontal640.png).
- Supported16px overview, negative kHz, dark100%, minimum:
  [horizontal](266-vertical-labels/geometry/07-small100-horizontal640.png),
  [vertical](266-vertical-labels/geometry/08-small100-vertical640.png). Full outline
  borders remain visible, clear of waveform and tick ink. The actual-control test
  checks containment rather than only the parent rectangle.
- Light125%,16px overview, minimum:
  [vertical](266-vertical-labels/geometry/09-small125-vertical640.png),
  [horizontal](266-vertical-labels/geometry/10-small125-horizontal640.png).
- Dark150%,16px overview, minimum:
  [vertical full view](266-vertical-labels/geometry/11-small150-vertical640.png),
  [zoom and pan](266-vertical-labels/geometry/12-small150-vertical-zoom-pan.png),
  [horizontal](266-vertical-labels/geometry/13-small150-horizontal640.png).
  Useful UTC labels remain, with date/unit clearance and real viewport changes.
- Enter exact start#1001 and inclusive end#8002 in the standard panel. Reopen,
  leave rounded UTC drafts unchanged with Tab/Tab/Enter, choose Relative and
  Sample numbers in the standard ruler menu, reopen:
  [exact1001…8002 and count7002 survive](266-vertical-labels/geometry/17-small150-exact-after-noop.png).
  Return to Absolute, replace end with canonical `2026-11-24 00:00:00.001Z`,
  press Up/Enter and reopen:
  [localized end00:00:00,002Z](266-vertical-labels/geometry/18-small150-utc-step.png).
  These fields and badges remain upright.

Settled external idle observation measured6 CPU ticks over3.000s at100ticks/s
(about2% of one core), with RSS unchanged. This is not an exact raster-call or
allocation count. Current actual-cache tests cover reuse, transactional budgets,
stale captured-image rejection, originating-window two-frame retirement and
label-only events preserving the spectral snapshot. Those mechanisms are unchanged.

The initial startup capture and first unfocused shortcut attempt are excluded
from the evidence above. Earlier cases were stopped by verified task-only SIGTERM;
the final application exited normally with Ctrl+Q. Task Xvfb was terminated. Raw
helpers, geometry, logs, identity, isolated state and cleanup remain under ignored
`target/issue266-geometry-ui/` and in the external packet.

## Rendering decision and limits

Native glyph coverage receives renderer contrast/gamma correction; the app image
path does not. Placement quantization/phase and platform rendering-mode policy
also differ. Exact WGSL conversion in the focused consultation reduced saved
Linux proof error, but actual renderer parameters are private and platform policy
differs. No guessed gamma or copied backend-default policy was implemented.

Proposal only: expose a Window quarter-turn glyph draw around a line pivot, using
the native atlas, dilation, quantization and text shader, with transformed
destination AABBs for Scene clipping and ordering. Existing unrotated painting
stays unchanged. Argand could remove its CPU raster/image cache after migration,
without a second font service or CPU shader policy. SDK source/version, coordinated
consumer graph, producer build and selection require explicit owner approval under
the [SDK workflow](../development/gpui-sdk.md). None was performed here.

This bounded matrix is not complete owner acceptance. Criterion4, native
Windows/macOS quality and owner manual review remain open. No push, external PR
write, Ready or merge is authorized.

Independent scoped R1 source and evidence review by the assigned `gpt-6.1-sol` high
reviewer completed without substantive findings or declines. The coordinator
verified source/evidence identities, current binary and the critical common-band,
reserved-rail, actual-hitbox and coordinate-propagation invariants, and inspected
the recorded native geometry. This assessment covers corrections1/2/3/5; it does
not accept unresolved readability criterion4 or authorize publication.
