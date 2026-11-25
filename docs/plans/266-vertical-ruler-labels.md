# Issue #266: Evaluate vertically oriented labels on the vertical ruler

Resolves #266 if the owner accepts the evaluation and its outcome.

## Scope and roles

Current phase: Class A production implementation, because rotated text introduces
bounded image caching and GPU-resource retirement. The owner selected −90°
bottom-to-top text for both vertical rulers, including date/unit context. Badges
and standard editors remain upright. Coordinator and executor: `gpt-6.1-sol`
medium. Independent reviewer: `gpt-6.1-sol` high. A focused read-only consultation
used `gpt-6.2-astra` high through the installed CLI. The coordinator assessed the
source advice and narrow native proof and authorized the first integration. The
owner subsequently rejected its cross-axis geometry, caption containment/spacing,
raster readability and reference-control alignment. The earlier coordinator
assessment does not establish owner acceptance; those criteria are reopened.

Work stays on the existing #265 branch/PR scope because ruler geometry and UTC
context are coupled. Only local commits are authorized. No push, remote PR writes,
Ready transition or merge before owner review and separate explicit permission.
Keep the agreed Rust/toolkit/SDK/dependency graph and workspace-local target.
Full local gate, final release build after all checks, independent exact-revision
review and isolated production acceptance are required for the implementation.

## Evaluation

- [x] Compare current horizontal glyph runs against 90-degree bottom-to-top and
  top-to-bottom rotation. Stacked upright characters are a separate rejected
  candidate, not a meaning of rotation.
- [x] Show both vertical frequency and vertical time rulers, 1280px and 640px
  windows, fractional/negative frequency, relative seconds/hms/samples and long
  UTC rollover labels. Include a larger text-scale stress view.
- [x] Measure the prototype width/density tradeoff and show label-to-tick association,
  clipping, units, UTC/date context and neighboring upright selection badges.
- [x] Check rotation feasibility in the currently locked toolkit read-only.
- [x] Present a concrete recommendation and implementation acceptance criteria.
- [x] Obtain the owner's choice: replace vertical ruler text with −90° rotation,
  including date and units. Keep badges/editors upright.
- [x] Assess the native rendering approach before writing product code.
- [ ] Implement, independently review and validate the approved approach locally.
  Publication remains prohibited before owner review and explicit authorization.

## Invariants and constraints

Use the #265 human-time contract: locale fraction separator, at most three time
fraction digits, space-separated UTC dates/times, concise rollover prefixes,
exact sample coordinates and unchanged-draft behavior. Horizontal ruler date stays
at the bottom right before UTC. On a vertical time ruler, date and UTC rotate
with the numeric runs, and their along-axis reservation replaces the old
horizontal date-width floor. Preserve useful numeric-label density at minimum size.

Keep coordinate/selection badges and standard editors upright. Rotate whole
shaped runs, never stack characters or rotate the whole application.

## Evidence and limits

The prototype is `target/visualizations/issue266/preview.html`, based on saved
production evidence from #265. Current native screenshots are references. Every
alternative is labelled a mockup, not production evidence. Measurements describe
prototype geometry, not an unbuilt native implementation.

Evaluation: [comparison report](../ui/266-vertical-label-evaluation.md). The HTML
prototype and synthetic geometry checks are complete. Coordinator browser visual
QA initially found narrow-card clipping, now corrected and verified by reload
and capture. The default comparison and rotated-context 150% state were visually
checked, not the entire control matrix. The latter 640px model hides all five
long UTC labels, exposing the context/density tradeoff. See the report for both
PNG captures. The owner subsequently selected −90° and rotated date/unit context.

## Approved direction and architecture investigation

The owner selected −90° rotation for both frequency and time on the right-hand
vertical ruler, including its date and unit. Horizontal ruler text is unchanged.
Use one tick/formatting/collision/placement pipeline, with a small orientation
adapter for along-axis/cross-axis dimensions and painting. `LabelRun::Across`
already measures string width and can describe a rotated vertical run's along-axis
extent without changing the toolkit-neutral public API or introducing a new ladder.
Actual sample/tick/grid coordinates and held navigation schemes remain real.

The locked GPUI shaped-text painter has no public transform. The assessed implementation approach is to retain the existing platform's public
`PlatformTextSystem` handle during startup, shape through the window's normal text
system, rasterize those same glyph/font IDs at device scale into grayscale masks,
compose the shaped run, and rotate it by exact integer 90-degree pixel mapping.
This avoids a second font loader, per-character shaping, new dependencies, SDK
changes or bitmap resampling. Raster formats, bounds, same-font/fallback identity
and scaling were checked in the narrow native proof. A bounded cache and any resulting
GPU image ownership/retirement must follow Shell's existing originating-window and
intervening-frame contract, making that implementation Class A. No offscreen
window readback or test-only rendering API is a production solution.

Required implementation evidence includes shared geometry tests, actual localized
font rendering and −90° direction, rotated date/unit collision space, high-rate
millisecond/no-op behavior unchanged, both orientations at 640×400 and 1280×800,
text/device scaling and bounded resource lifetime during pan/zoom/orientation.
The coordinator assessed the focused consultation and proof before product
implementation. The prototype/proof are historical evidence, not a replacement
for current production acceptance.

## Narrow native proof before integration

The coordinator accepted the same-platform glyph-raster approach for a temporary
native proof only after focused read-only consultation. RenderImage pixels must be
straight BGRA, not premultiplied. Verify normal stock text, unrotated mask image
and −90° mask image in one window, negative frequency/minus/comma, UTC rollover,
date/unit and localized fallback digits. Reject unknown masks with a diagnostic.
Use returned raster size/stride with bounds origin, actual shaped glyph positions,
source-over coverage and exact device-pixel rotation/anchor mapping.

The disposable example owns its fixed images until normal window close. It does
not integrate a cache, image eviction or Shell. Test pure coverage/bearing/rotation
and bounds first, then compare dark/light at actual window device scales 1, 1.25
and 1.5 in isolated Xvfb. Record cold counters and repeated draws with no further
raster/image allocation. This is proof evidence, not production acceptance.
Windows/macOS native quality remains unverified. Obtain coordinator assessment
before Shell integration, whose two-frame retirement/no-FFT criteria still apply.

The narrow proof is complete: [proof report](../ui/266-raster-proof.md), three pure
tests, ordinary example build and six isolated native captures (dark/light ×
actual device scales1/1.25/1.5). Same-font/fallback masks and −90° direction work.
Repeated fixed-state draws allocate no additional adapter rasters/images. The
image/text shader coverage difference remains explicit for coordinator assessment.
This does not validate Shell cache/retirement, production density or other native
platforms. The coordinator accepted the proof for integration. No publication is authorized.

## Production implementation and acceptance

- [x] Shared ruler text placement: along-axis intervals and cross-axis ink size,
  existing tick ladder/formatter with `LabelRun::Across`, independent value-growth
  direction and −90° reading direction, rotated date/unit reservation and tooltips.
- [x] Small app-local glyph-mask adapter with strict format/bounds diagnostics,
  exact device-pixel rotation/anchor, straight BGRA and unchanged font shaping.
- [x] Shell-only cache and publication. Current actual layout identity plus
  font/color/dilation/scale key, bounded entries/bytes including pending two-frame
  retirement, no stale painted images, no label-only spectral clear/FFT request.
- [x] Meaningful geometry, alpha/rotation, invalidation/limits and retirement tests.
- [x] Full fmt, all-target Clippy and workspace tests. Final release build last.
- [x] Production Xvfb acceptance: both rulers/orientations at 640×400 and1280×800,
  dark/light and actual scales1/1.25/1.5, UTC rollover/useful density, negative and
  fractional frequency, rotated context, upright badges/editors, pan/zoom/orientation,
  cache reuse/bounds/retirement, unchanged sample-exact input/no-op behavior.
- [x] Exact independent review packet, findings disposition and coordinator assessment.
- [x] Local implementation commit for owner review, with no remote publication.

Archive the temporary proof source under ignored target and remove its Cargo
example from the shipping diff. Native Windows/macOS acceptance remains separately
unverified unless actually performed. Synchronize navigation/rendering architecture
and changelog with the implemented ownership/layout invariants.

Current production evidence: [acceptance report](../ui/266-production-acceptance.md).
Full gate passed991 tests and release was built last. Native Linux evidence is
bounded to the recorded cases; Windows/macOS and owner manual acceptance remain
open. Independent R1 source and native-evidence review by the assigned `gpt-6.1-sol`
high reviewer reported no substantive findings or declines. The coordinator
assessed the exact source, critical invariants and recorded native evidence. No remote publication is authorized.

## Owner feedback correction: common ruler bands and native text quality

Class A and the recorded roles remain unchanged. Before product corrections, the
coordinator accepted focused diagnosis of five owner-reported failures. The
current production report is historical evidence for the first integration, with
its affected appearance claims superseded by this feedback. No publication is
authorized. Geometry corrections can proceed independently; rendering changes wait
for the coordinator's focused consultation assessment.

- [x] Use common measured cross-axis band thickness and ink offsets for both
  rulers, including device-pixel rounding. Show resulting native dimensions.
- [x] Keep both caption blocks inside their corresponding ruler band and reserve
  their actual along-axis ink bounds. Keep horizontal date before UTC, with an
  explicit measured gap between date and unit; rotate both vertical items−90°.
- [x] Reserve a corner cell that contains the actual stock upright outline R/A
  control at default and supported16px minimap sizes. Preserve configured actual
  overview thickness; if the containing rail must grow, account for that separate
  rail in plot geometry and document its effect. Do not overlay the waveform or
  first/last tick ink. Preserve focus, action, outline and corner location.
- [ ] Assess and correct rendering quality against stock text without guessed
  gamma, duplicated unassessed backend policy, toolkit/SDK changes, another font
  loader or a new dependency graph. Check actual mask, phase, color/alpha and
  native shader behavior. Keep bounded Shell ownership and originating-window
  retirement. Geometry work does not authorize a rendering-route change.
- [ ] Add focused geometry/caption/actual-control-bound tests, rendering tests for
  the assessed route, then run the full gate and release last once code is stable.
- [ ] Run isolated production acceptance on both rulers,640×400/wide,100/125/150%,
  dark/light, default/16px minimap, rollover/fractions and pan/zoom. Recheck exact
  sample no-op/step, density, resource bounds and label-only no-FFT behavior.
- [ ] Submit a fresh exact review snapshot for all five owner criteria, obtain
  coordinator assessment, then create a local correction commit for owner review.

Owner manual acceptance and native Windows/macOS quality remain open. Do not infer
acceptance from the first integration's tests, screenshots or clean code review.

### Rendering decision still reserved for the owner

The focused consultation explains the dominant Linux discrepancy: native glyph
coverage receives renderer contrast/gamma correction; app images do not. Exact
WGSL conversion of the saved proof reduced dark-theme channel error21.85 to0.49
without fitting coefficients, but the actual renderer parameters are private and
platform policy differs. No CPU shader-policy copy is authorized.

Proposed SDK capability, not an implementation authorization: a public Window
method drawing an already-shaped monochrome glyph at a quarter turn around a
common line pivot, reusing native atlas, dilation, quantization and text shader.
It must supply the transformed destination AABB to Scene clipping/ordering, not
merely replace an identity sprite matrix. Existing normal painting stays unchanged.
Argand could then remove its CPU raster/image-cache adapter without another font
service or CPU shader policy. SDK source/version, coordinated consumer graph,
producer build and application selection require explicit owner approval under the
[SDK workflow](../development/gpui-sdk.md). None is changed by this geometry work.
Geometry fixes may be checked, built and demonstrated while readability criterion4
remains explicitly failed/pending that owner decision.

### Geometry correction validation

The geometry-only correction passed fmt, all-target Clippy and992 workspace tests;
release was built last. Current isolated native evidence covers both orientations,
minimum/wide, default/16px overview, dark100/150% and light125%, negative frequency,
UTC rollover, zoom/pan, exact-sample no-op and1ms stepping. See the
[partial correction report](../ui/266-geometry-correction.md). The rotated-text
readability item remains failed/pending owner SDK decision. Independent scoped R1 source/evidence review by the assigned `gpt-6.1-sol` high
reviewer completed without substantive findings or declines. Coordinator assessment
verified the exact source, common bands, reserved rail, actual hitboxes, coordinate
propagation and native geometry evidence. This assessment covers fixes1/2/3/5,
not acceptance of unresolved readability criterion4. No publication is
authorized.

- [x] Complete fresh scoped source/evidence review and coordinator assessment of
  geometry corrections1/2/3/5 for the exact current snapshot.
- [ ] Obtain owner acceptance of the remaining in-scope UI work. Rotated-text
  readability is deferred by the owner as recorded below, not accepted as fixed.

### Owner scope decision: rendering follow-up

The owner declined the proposed shared SDK extension/rebuild and explicitly moved
further rotated-text rendering investigation out of PR #269 into
[Issue #273](https://github.com/o-kos/argand/issues/273). The follow-up starts with
the upstream Zed #66840 diff and assesses ideas usable through the current public
SDK APIs. If those APIs are insufficient, it records the limitation and the
upstream capability needed. No SDK change is authorized.

The unfinished rendering-route assessment, rendering tests and complete
readability acceptance listed above belong to #273. Geometry corrections1/2/3/5
remain in #269. Existing test/review evidence stays scoped to those corrections;
this deferral does not establish acceptance of rendering-quality criterion4.

## Post-main integration: cursor formatting and UTC context

Owner-approved scope follows the local merge of main (#256 precision-aware
frequency formatting and #271 tooltip anchors). Class A applies because the
existing bounded Shell image cache will also serve transient cursor text and the
shared core tick formatter becomes public. Roles remain coordinator/executor
`gpt-6.1-sol` medium and independent reviewer `gpt-6.1-sol` high. No new
consultation is needed for this existing rendering route. Rendering quality is
separately deferred to #273. Minor ticks belong to #274 and are excluded.

- [x] Preserve the unrelated #273 scope decision in its own local documentation
  commit, then merge origin/main without rebasing or publishing. Resolve frequency
  unit/editor and UTC/ms/no-op contracts together and run focused merge checks.
- [x] Extract the selected tick scheme's formatter for both tick and cursor
  values. Keep metadata/status and endpoint editor presentation unchanged.
- [x] Rotate only the right/vertical cursor badge −90°, using the same along/cross
  placement as the bottom counterpart. Keep guide coordinates device aligned and
  clip text/background to the panel. Use the existing approved domain painting.
- [x] Reuse Shell's bounded image cache for dynamic cursor text. Match exact
  shape/font/color/scale requests, reuse static entries during cursor churn, admit
  complete batches transactionally, and retire stale images after the intervening
  originating-window frame. Never clear spectral snapshots or request FFT work.
- [x] Remove dates from vertical UTC ticks and the vertical caption. Keep the
  horizontal date and rollover prefixes. Add the current visible UTC date or
  inclusive date range as a separate line in the existing passive UTC hint,
  preserving resolution, current-view updates and right-click behavior.
- [x] Test shared formatting/precision, locale, both orientations, rollover date
  range, current-request matching, bounded churn and two-frame retirement. Run
  fmt, all-target Clippy and full workspace tests before the final release build.
- [x] Validate the exact release in isolated task-owned Xvfb: both orientations,
  minimum/wide, cursor alignment/rotation/precision, UTC hints, rollover, frequency
  units, exact sample no-op and interactions. Preserve Windows/macOS limits.
- [x] Submit neutral exact merge-resolution and post-merge source/evidence packet
  for independent review and coordinator assessment before the product commit.

Only local commits are authorized. Do not push or write remote PR metadata.
Owner manual acceptance remains pending. The selected SDK/toolchain/graph and
workspace-local target layout remain unchanged.

### Independent R1 disposition

The exact source R1 review accepted one P2: cursor badge clamping used panel edges
without reserving unit/date caption ink. The correction reserves measured caption
intervals including the badge ring on both axes. Displaced badges connect back to the true guide's ruler baseline anchor. Physical pointer/readout values and guide coordinates do not move.
Focused production geometry covers both orientations, end positions and100/125/150%
scales. R2 accepted one further P2: an acute filled triangle could produce an
unbounded outer-ring miter. R3 removes that triangle and uses bounded axis-aligned
leader strokes (the same3px paper/1px ink treatment as guides). The actual painted
stroke rectangles, including end caps, are tested against caption bounds. Guide
coordinates remain unchanged. Final R3 source and native evidence review completed cleanly. Both accepted P2 findings are resolved, with no declined findings.


### Current validation evidence

The final R3 source passed fmt, all-target Clippy with warnings denied and all
1015 workspace tests. Release was built afterward, last. Linux/X11 production
acceptance covers wide and minimum 640×400 views, 100/125/150% scales, both
orientations, dark/light themes, continuous Alt movement, caption-safe leaders,
visible UTC date ranges, standard-control suffixes and unchanged selection Enter.
The [current report](../ui/266-main-hover-acceptance.md) binds each observation to
its binary and identifies reused unaffected R2 observations, inactive captures,
exact automated sample/no-op coverage and native platform limits. Both task-owned
application and Xvfb were stopped.

Final independent source/native review by the assigned `gpt-6.1-sol` high reviewer
and coordinator assessment completed without further findings. Both accepted P2
findings are resolved, with no declines. The assessment is scoped to the exact
validated source and bounded Linux/X11 evidence. Owner manual acceptance remains
pending. Rendering quality remains deferred to #273 and minor ticks to #274.
Publication is not authorized and the PR remains Draft.

## Recording/reference hints and stable corner/status layout

The owner approved a fresh scoped UI correction. Class A applies because the
cross-orientation geometry and shared hint/status presentation span more than five
code files. Roles remain coordinator/executor `gpt-6.1-sol` medium and independent
reviewer `gpt-6.1-sol` high. The preceding review cycle is complete. A new exact
source/native review is required before the local product commit. No publication,
SDK changes, rotated-text quality work (#273) or minor ticks (#274) are authorized.

- [x] Keep the standard passive caption Tooltip. UTC shows `Recording start (UTC)`,
  the full recording-start timestamp with a space, localized fractions and at most
  millisecond precision, then adaptive physical time resolution per device pixel.
  Horizontal dates/ticks and exact sample/editor semantics remain unchanged.
- [x] Frequency captions show `Reference frequency` and the actual metadata
  reference in the document unit, including zero. This describes the reference
  used for coordinate conversion, not whether the current axis is absolute.
  Resolution uses canonical physical Hz/pixel independently of the document unit.
- [x] Store canonical seconds/hertz per device pixel. Select ns/µs/ms/s below
  1 µs/1 ms/1 s and at or above 1 s, and Hz/kHz/MHz/GHz at powers of 1000.
  Format at most three fractional digits, trim trailing zeros and use the locale.
  Tiny positive values below the smallest unit's displayed range retain a
  scientific representation rather than becoming a misleading zero.
- [x] Center the existing outlined R/A control in the bottom-right intersection
  of the ruler bands in both orientations. Remove the obsolete overview-rail
  control floor while retaining configured overview thickness. Verify actual
  button/outline bounds, focus/action, no waveform overlap and minimum640×400.
- [x] Reserve one fixed measured dBFS status slot, right-aligned with existing
  one-decimal formatting. Measure a compact `-999.9 dBFS`-sized field with the
  current font, locale and widest digit. Extreme text may ellipsize inside that
  slot without moving adjacent content. Do not change signal-level values.
- [x] Add meaningful formatting and real geometry/status regressions. Synchronize
  architecture/changelog, run fmt, all-target Clippy, workspace tests and release
  last, then bounded isolated-Xvfb native checks for both orientations, hints,
  corner button and moving dBFS. Bind evidence to the exact source/binary.
- [x] Submit a neutral exact review packet for independent review and coordinator
  assessment before a local atomic product commit. Owner acceptance remains open.


Current scoped evidence: [recording/reference hints](../ui/266-recording-reference-hints.md).
Fmt, all-target Clippy and 1018 workspace tests passed, with release built last.
Bounded Linux/X11 production checks used minimum 640×400 at 125%, both
orientations, the supported 16 px overview, both hints, physical-resolution zoom,
stock panel open/re-click and moving dBFS. Both task-owned processes were stopped.
Independent exact-source/native review by the assigned `gpt-6.1-sol` high reviewer
and coordinator assessment completed cleanly for this exact scope, with no findings
or declines.
Owner manual acceptance and native Windows/macOS remain open. No publication.

## Hint precision, live reference and shared editor appearance

Owner feedback opens a new scoped cycle from `06307a6`. Class A applies because
formatting, current-history presentation and shared editor styling/tests span
more than five code files. Coordinator and executor remain `gpt-6.1-sol` medium,
with fresh independent `gpt-6.1-sol` high review. The preceding cycle's evidence
was bounded and did not exercise editing the reference before hovering its hint.
Owner acceptance is open. No publication, SDK changes, #273 or #274 work is allowed.

- [x] For time resolution at or above 1 ms, round to whole milliseconds before
  formatting. Millisecond units have no fraction, seconds retain at most three
  fractional digits. Only submillisecond resolution uses finer µs/ns precision.
- [x] Reproduce the same-file reference edit/commit/hover scenario. Supply hint
  context from the current editing-history reference rather than immutable source
  metadata. Preserve zero, relative/absolute modes, held units and undo/redo.
  Do not add an invalidation cache or request analysis for this presentation fix.
- [x] Use the existing underlined NumericEditor presentation for Reference, as in
  Analysis/File/Conversion. Keep the standard DatePicker with appearance(false)
  and the existing shared editable underline/focus mark. Remove unused outlined
  NumericEditor presentation without weakening step/unit/edit tests.
- [x] Keep R/A geometry unchanged while the separate button-variant proposal awaits
  the owner's choice. A proposal does not authorize implementation.
- [x] Add actual current-history/snapshot regressions and boundary/locale precision
  tests. Run fmt, all-target Clippy and all workspace tests, then release last.
  Validate exact same-file reference edits and standard editor appearance in
  task-owned isolated Xvfb, binding native observations to the final binary.
- [x] Synchronize current architecture/changelog and prepare an exact independent
  source/native review before a normal local commit. Do not push or update PR state.


Current-cycle evidence: [live-reference/style report](../ui/266-live-reference-hints.md).
Fmt, all-target Clippy, 1019 tests and release-last passed. Bounded final Linux/X11
native checks exercised the same-file reference Input→Enter→hover, absolute mode,
actual undo, whole-ms hints in both orientations and standard picker/Analysis
appearance. Independent exact-source/native review by the assigned
`gpt-6.1-sol` high reviewer completed cleanly, with no findings or declines.
Coordinator assessment completed for these bounded criteria. Owner acceptance
remains pending. R/A variant remains proposed, not implemented. No publication.

## Center horizontal labels on their ticks

Owner feedback requests centered horizontal labels for both time and frequency.
History establishes the paint-origin changes: #58 replaced horizontal time
centering with an after-tick origin, #149 extended that origin to bottom frequency
labels, and #266 retained it while introducing a center-based rotated adapter.
This task restores centered bottom labels, without attributing the defect to a
recent change unsupported by those diffs. Class B: local
axis placement/collision and paint-anchor tests, without resource, core API or
navigation changes. Coordinator/executor remain `gpt-6.1-sol` medium and the
independent reviewer `gpt-6.1-sol` high. Only local commits are authorized.

- [x] Capture the current production behavior in both orientations and bind it to
  the existing release. Compare the actual label bounds with the one-pixel tick.
- [x] Center each bottom tick label on the physical tick center using its actual
  shaped advance. Use centered collision bounds, suppress labels that cannot fit
  at edges or captions, and retain all real tick/grid coordinates. Captions keep
  their existing anchors. Vertical rotation, caches and R/A geometry stay unchanged.
- [x] Add actual shaped-line paint-origin regressions for horizontal time and
  frequency, including negative/multidigit values and UTC rollover prefixes.
  Synchronize current architecture and changelog.
- [x] Run fmt, all-target Clippy, workspace tests and release last. Check both
  horizontal consumers in isolated production Xvfb and bind before/after evidence.
- [x] Complete exact independent review and coordinator assessment before the
  local product commit. Owner acceptance remains open. No push or PR writes.

Current scoped evidence: [centered-ruler report](../ui/266-centered-ruler-labels.md).
Fmt, all-target Clippy, 1020 workspace tests and release-last passed. Matching
before/after Linux/X11 captures establish centered horizontal time/frequency
labels in both orientations, including UTC rollover and negative frequencies.
Exact-source/native review completed cleanly in R2 and coordinator assessment
completed for this bounded scope. The accepted P2 report correction records the
actual 48 px overview fallback, with no 16 px native claim. No findings remain
and none were declined. Owner acceptance remains open. No publication.
