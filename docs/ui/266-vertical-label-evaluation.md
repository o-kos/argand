# Issue #266: Vertical ruler label evaluation

Status: evaluation complete. The owner selected −90° bottom-to-top rotation,
including date and units, for the vertical ruler. Native rendering architecture
is being assessed before implementation. No product change or publication.
Baseline: `6b90c052460bc3eb329ed305ed70f9913b1bd4da`.

Open [the local comparison](../../target/visualizations/issue266/preview.html).
It contains six focused ruler strips: frequency/time × horizontal/−90°/+90°.
Controls select 640×400 or 1280×800 window geometry, 100/125/150% text scale,
negative fractional frequency and UTC rollover, RF frequency and relative hms,
relative seconds, or exact samples. The actual production references are in a
separate expandable section. All alternative strips are simulations, not captures
of an implemented native renderer. Stacked characters are not proposed.

## Findings and recommendation

| Candidate | Width and density | Reading and context |
| --- | --- | --- |
| Current horizontal runs | Label length consumes gutter width. Compact height permits denser labels. | Upright numbers, sign, decimal comma, date and badges can be read together. |
| −90°, bottom to top | Label length consumes along-axis height. Long UTC runs require fewer visible labels. | Reads upward like increasing frequency on the vertical frequency ruler, but against increasing time on the vertical time ruler. |
| +90°, top to bottom | Same geometric cost as −90°. | Reads downward like increasing time on the vertical time ruler. On the right edge, this gives one consistent reading direction for both ruler kinds, although frequency increases upward. |

The prototype keeps all tick positions and marks. Its simple collision model
suppresses label boxes that overlap their predecessor or the strip boundary.
This is an illustration of density cost, not an implementation of the production
TickScheme. A production choice would need a rotation-aware along-axis label
measure instead of the current vertical ruler's digit-height assumption. Rotating
glyph positions alone would produce collisions. Tick/grid coordinates, navigation
step and held scheme must not be replaced with a fictitious larger span.

The horizontal `YYYY-MM-DD` below UTC is a width floor. Keeping that context upright
makes tick-only rotation save little or no width on common UTC views. The context
control also shows a rotated date+UTC block: it can narrow the gutter, but reserves
roughly the date/unit run length vertically before ticks begin. That loss competes
with the already lower rotated-label density at 640×400 and enlarged text sizes.
The same tradeoff applies to long unit captions. Selection badges and standard
editors stay upright in every candidate. This is a proposed context policy, not an
approved behavior change.

Recommendation: retain horizontal text as the default for this iteration. It
preserves UTC readability and density, and avoids paying a rendering cost for an
uncertain gutter improvement. If the owner prefers a rotated version for further
implementation, use +90° top-to-bottom consistently on right-side rulers, keep
badges/editors upright, and decide the date/unit context policy explicitly. −90°
is a viable alternative if alignment with increasing frequency is more important
than a common reading direction. No setting is proposed without that decision.

## Locked-toolkit feasibility

Read-only inspection used the locked gpui-kit 0.9.1 graph, including gpui-pre 0.3.12.
`ShapedLine::paint` in `text_system/line.rs` accepts placement/alignment but no text
rotation. `Window::paint_glyph` in `window.rs` inserts glyph sprites with the unit
transformation. `Svg::with_transformation` and `Transformation::rotate` in
`elements/svg.rs` support SVG rotation, not rotation of a shaped text run. Therefore
this HTML/SVG comparison does not establish a ready stock shaped-text rotation
path. A native implementation needs a separately assessed rendering approach and,
if it requires a new nonstandard element, owner approval under the component
policy. No toolkit/dependency changes or custom glyph renderer were attempted.

## Validation and limits

- JavaScript syntax compiled successfully in the available JavaScript runtime.
- A synthetic DOM smoke check exercised 64 combinations (two widths, two text
  scales, two context policies and four value sets), producing six strips each
  without missing cards or NaN geometry. It does not verify browser font metrics.
- Both production-reference image paths exist. The referenced captures remain
  bound to the earlier validated production binary and commit.
- The in-app browser route was unavailable. The coordinator opened the prototype
  through the browser tooling and captured a PNG. Initial visual QA found card
  clipping at a 934px viewport. The prototype now keeps three minimum-380px cards
  side by side, allowing page overflow instead of clipping individual strips.
  The coordinator reloaded, captured and visually inspected two corrected states:
  [default comparison](../../target/visualizations/issue266/comparison.png), with
  all six strips visible and no internal clipping, and
  [rotated context at 150%](../../target/visualizations/issue266/rotated-context-150.png).
  In the latter 640px simulation, the 146px context reservation and long rotated
  UTC labels leave 0/5 UTC labels visible. This is a negative result of the model,
  not a production result. Browser visual QA covers these two states only,
  separately from the 64 synthetic combinations.
  The self-contained HTML is viewable locally without network.
- No Rust commands, rebuild, native-app launch, production/session edits or remote
  writes were performed for this evaluation.

## Implementation criteria after an owner choice

1. Establish rotation direction and date/unit context policy, and whether this is
   a replacement or a setting. Keep whole numeric runs intact, including minus
   signs, grouped digits and localized fractional separators.
2. Resolve the native text rendering path using the existing locked graph before
   product implementation. Do not silently replace shaping with per-character SVG.
3. Measure actual rotated ink along and across the axis. Preserve tick/grid/sample
   coordinates and all #265 formatting/edit/no-op contracts.
4. Check both ruler kinds at 640×400 and 1280×800, 100/125/150% scaling, negative
   and fractional frequency, UTC rollover, relative time and exact samples.
5. Verify label association, collision suppression, edge clipping, date/units,
   upright badges/editors and neighboring plot area in the production application.

The owner selected −90° rotation with rotated date/unit context. The recommendation
above is the historical evaluation recommendation, not the selected outcome.
Native rendering architecture, implementation and acceptance remain open.
