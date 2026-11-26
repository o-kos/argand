# Scale corner foreground correction

The owner requested status-summary foreground at rest and standard control hover
foreground for the scale symbols. Geometry, symbols, screen-axis mapping, tooltip,
focus and the existing panel workflow remain unchanged.

## Cause and bounded correction

All three ordinary triggers are standard toolkit Buttons. Their presentation was
selected differently: status summaries use the existing `ControlForegrounds`
content composition with muted resting ink and an intended midpoint group-hover
color. The About title Button uses Ghost styling, whose standard hover foreground
is `accent_foreground`. The About application-menu command is a standard
PopupMenuItem with the same accent-foreground hover policy. The scale Button uses
the default outlined variant, whose standard foreground does not change on hover.
Its canvas originally inherited that full foreground at rest as well.

In the production light baseline, File text included minimum RGB 115 pixels
both at rest and on hover while its background changed 243→229. About text changed
from its antialiased 121 minimum to 34, and the scale symbols remained 19 on both
backgrounds. These observations support the owner's reported difference rather
than claiming the intended status midpoint was visible. The locked toolkit resolves group hover from the ancestor hitbox while painting
and retained element hover state outside that scope. Without an element identity
the anonymous status content has no retained hover state. This source-supported
mechanism agrees with the observed status behavior. It was not changed or
independently instrumented in this correction. The existing editor pointer-ink
helper already uses a stable identity.

Only the scale content now reuses `ControlForegrounds.text` with explicit
`muted_foreground` and `accent_foreground`, plus a stable `reference-mode-ink` id.
The original outlined Button continues to own background, border, focus and
interaction. Open content uses active ink. Disabled content has no explicit ink
and inherits the standard disabled foreground. No status-summary, About, menu or
shared-helper behavior was changed.

## Validation and production evidence

Tested source is plan HEAD `62f8852` plus the single product-file diff identified
in [source/binary identity](corner-ink/identity.json). Formatting, all-target
Clippy and all 1021 workspace tests passed. The final production command
`cargo build --release --locked` passed in 3m 02s with the unchanged installed
Rust 1.98.1 and selected immutable SDK. No product source changed after the gate.
The tested release SHA-256 is
`ed810ef2c3cab4d2ed56a17129cb35f5c3ca22fab87d7ad8288b256fc72f6456`.
Its About metadata still names the plan revision because the product diff was
uncommitted during build. The source/binary hashes identify the tested state.

Production ran in verified task-owned Xvfb `:170`, X11, scale 1, ru-RU,
1280×700 windows in both light and dark themes, with supported isolated XDG
configuration/session/cache/data/temp paths and `WAYLAND_DISPLAY` unset only in
the task-owned child. The same synthetic 2s, 1MHz I/Q capture supplies known RF
reference and UTC start. Both configurations loaded supported `16 px` overview.

| Scenario | Observed result | Evidence |
| --- | --- | --- |
| Rest and hover match intended semantic roles | Light scale glyph crop minimum changes 120→31; dark maximum changes 158→242. Rest uses the status-muted token and hover the same accent-foreground token as standard About/menu hover. Different glyph coverage/backgrounds mean text and geometric pixels need not have identical extrema | [Comparison](corner-ink/comparison-contact.png), [pixel measurements](corner-ink/pixel-measurements.json) |
| Full Button hover area | Center hover and outer left-border hover produce the same symbol ink in both themes. Leaving restores the original rest crop extrema: 120 light and 158 dark | [Light before/after/leave/edge](corner-ink/after-light-contact.png), raw dark counterparts |
| Open and focus states | Pointer click opens the existing panel, active ink remains after the pointer leaves, Escape closes, Tab shows the stock focus treatment, Enter opens the same panel. Both themes exercised | [Focus](corner-ink/after-light-focus.png), [dark keyboard panel](corner-ink/after-dark-keyboard-open.png) |
| Geometry and mapping remain unchanged | Native glyph bounds before/after remain x 1260..1267, upper y 650..657 and lower y 661..668. Existing 24px button geometry and all-state orientation regression pass. No symbol, ruler or mapping implementation changed | Raw pixel measurements and full test log |
| Neighboring controls retain their presentation | Valid light-theme File and About title rest/hover captures remain visually unchanged from their baseline. Dark About hover is demonstrated only in the final run: the purported dark baseline hover capture still shows About at rest with the File tooltip, so a dark before/after hover comparison is not established. No About/status/menu implementation or shared helper was modified | Comparison and raw before/after captures |
| Disabled state | The disabled branch supplies no explicit content ink, preserving the locked Button's muted 50% foreground and disabled interaction. Existing availability/panel regression suite passed | Exact diff and full test log. Native busy color was not rerun |

Pixel measurements include every RGB pixel in the exact half-open upper
`[1260,650,1268,658)` and lower `[1260,661,1268,669)` regions, with no grayscale
filter. The JSON records per-channel extrema and capture hashes. Background,
antialiasing and slightly tinted pixels remain included, so these extrema are
not theme foreground values. Reproduce the selected JSON by running
`python3 target/issue265-corner-ink-ui/measure-pixels.py` against the retained
raw captures. Add `--check` to verify without writing any artifact. Upper dark center-hover and edge-hover minima are 28, including
RGB `(28,29,28)` at `(1263,651)`, with maxima 242.

The stable child identity makes the reused group-hover composition visibly work
for Scale without changing anonymous status content. Center, outer-border,
pointer-leave, focus and keyboard-panel captures were visually inspected.
The contact sheets magnify actual production pixels. The coordinator can inspect
full unmodified captures, configurations, logs, scripts, X11 bounds and identity
under `target/issue265-corner-ink-ui`. Gate logs are
`target/issue265-corner-ink-{fmt,clippy,tests,release}.log`.

All task-owned application and Xvfb processes were stopped after identity checks.
No owner desktop, settings, active application or original capture was changed.
Independent R1 review found no product defect. Two evidence findings were
accepted: P2 narrows the neighboring-control comparison to the valid light
baseline and identifies the unestablished dark About baseline hover. P3 replaces
the ambiguous grayscale-filtered extrema with reproducible unmasked RGB
measurements and explicit half-open regions. Product source, release binary
and executed UI scenarios are unchanged. Fresh read-only `gpt-6.1-sol` high R2 completed cleanly with no remaining
substantive or declined findings. The reviewer verified the exact packet/live
source and binary, reproduced every published ROI extremum and ran the
read-only measurement check. The coordinator assessed the final source, native
comparison evidence and exact source/binary identity.

## Limits

Owner manual acceptance remains pending. Xvfb does not establish native Wayland,
Windows or macOS behavior. No remote publication is authorized.
