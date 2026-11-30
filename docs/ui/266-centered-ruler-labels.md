# Centered horizontal ruler labels

## Scope and diagnosis

This correction starts from local product revision
`1a55f34c38f70051e86781a44792db50d772d142`, with the plan committed before code
in `075a5ea`. It changes numeric tick-label alignment only. R/A, ruler thickness,
units/date caption anchors, physical coordinates and rotated-text resources stay
unchanged. Rendering quality #273 and minor ticks #274 remain outside scope.

The report from the owner was reproduced in the production release, not a mockup.
Its SHA-256 was `a37e6908040e749d0cfc7c198ff339507611f662ca1098cf390f5eaf2b629301`.
Both orientations placed the bottom label origin five logical pixels after its
mark and painted the shaped line left-aligned. Quantitative before captures at
100% show a time tick center at x=128.5 with label ink x=135..213 (center 174),
and a frequency tick center at x=108.5 with ink x=113..134 (center 123.5).
Ink bounds use exclusive right edges and a documented RGB threshold inside an
isolated text region. Ink bearings need not equal shaped advance bounds.

The exact history distinguishes the cause from assumptions about when it broke:

- `a9528e3` (#58, September 8): time painting changed from
  `x - shaped.width / 2` to `x + LABEL_PAD`.
- `543a4b9` (#146, September 23): that existing after-tick offset changed
  from nine to five pixels. It did not first remove time centering.
- `3fe7af3` (#149, September 24): bottom frequency painting changed from
  `x - shaped.width / 2` to the same `x + BOTTOM_LABEL_START` used by time.
- `76cf884` (#266, November 24): the bottom origin stayed after-tick, while
  the new rotated adapter used a center anchor and half the shaped advance.

Thus sharing tick layout did not make the two paint-anchor conventions identical.
The correction gives numeric placements center semantics. Upright painting
subtracts half the actual shaped advance from the tick's one-pixel center.
The existing rotated mapping remains centered. Captions retain their own left
anchors. Collision checks use conservative centered widths; clipped edge/caption
labels disappear while their real marks remain in place. No public core API,
CLI layout, formatter, font size or spacing ladder changes are needed.

## Validation

The focused axes suite passed 16 tests, including production paint-origin checks
using actual window-shaped lines for both bottom-axis consumers, negative and
multidigit numbers and a long UTC rollover prefix. Bounds tests cover narrow
views and retained right-side caption space. Fmt, all-target Clippy and all 1020
workspace tests passed. The release build ran last and passed. Its SHA-256 is
`2bc98a426eb07be01eaf4f72ad3c86ce56163c7fa65d9123299b892440b005fb`.

Raw evidence is retained under `target/issue266-label-centering-ui`, including
before screenshots, application/config/session records, pixel measurements,
exact source identity and the relevant historical diffs. Gate logs are
`target/issue266-centering-{fmt,clippy,tests,release}.log`.

Independent exact-source/native review completed cleanly in R2. One accepted
P2 documentation finding corrected the overview setup claim: the captures show
the default 48 px fallback, and do not establish 16 px acceptance. No findings
remain and none were declined. Coordinator assessment completed for this bounded
centering scope. Owner acceptance remains pending. No publication is authorized. Native Windows/macOS behavior is not established by
isolated Linux/X11 observations.

## Final production observations

The final release ran in task-owned Xvfb `:170`, with isolated supported XDG
configuration/session/cache, ru-RU locale, light theme and 100% scale. Each window
was 1280×700 logical and physical pixels. All four isolated configurations used
invalid unitless `minimap_size = "16"`, so all four application logs report the
fallback to `Rem(3.0)`: the actual overview is the default 48 logical pixels.
The supported 16 px overview was not verified in this native run. This setup
error does not change the measured label/tick alignment.
The same 2 s, 1 MHz I/Q recording supplies UTC rollover labels; relative frequency
mode supplies negative, zero and positive multidigit labels. Before and after
cases use matching dimensions, input data and presentation settings.

| Numeric label | Tick center x | Before ink bounds / center x | After ink bounds / center x |
| --- | --- | --- | --- |
| UTC `11-24 00:00:00,1` | 128.5 | 135..213 / 174 | 89..167 / 128 |
| Frequency `-450` | 108.5 | 113..134 / 123.5 | 98..119 / 108.5 |

The remaining half-pixel difference in UTC ink bounds reflects glyph bearings
and raster coverage, not a shift of the shaped advance anchor. The production
paint-origin regression pins that advance center exactly to the tick center.
The captures retain the same true grid/tick coordinates. Edge labels that cannot
fit are absent without removing their marks. The final long UTC label clears
the date/unit caption. Right-ruler rotation and captions, R/A and band thickness
remain visibly unchanged. No metadata edit or new input interaction is claimed.

- [Before horizontal time](266-vertical-labels/centering/before-horizontal.png)
- [After horizontal time](266-vertical-labels/centering/after-horizontal.png)
- [Before bottom frequency](266-vertical-labels/centering/before-vertical.png)
- [After bottom frequency](266-vertical-labels/centering/after-vertical.png)

All four selected screenshots were inspected. Pixel measurement regions and
thresholds are retained in `before-measurements.json` and `after-measurements.json`.
The raw nested evidence includes application logs, supported isolated config and
session files, X11 geometry, source/binary identity and cleanup. Both applications
and the task-owned Xvfb were stopped. Narrow views/fractional-scale geometry are
established by automated tests, not an additional native matrix.
