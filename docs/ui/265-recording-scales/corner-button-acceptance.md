# Geometric scale corner button: local acceptance

The approved symbolic content replaces the R/A text inside the existing standard
outlined Button. Upper is the vertical axis and lower the horizontal axis.
Concentric circles show Absolute and a starting-bar arrow shows Relative. The
horizontal divider and both symbols are geometric, without font glyphs or assets.
Button interaction, focus, hover, disabled state and the pinned panel remain with
the existing toolkit composition.

## Exact source and validation

Tested source is plan HEAD `15d44b9491074f3da1db0ba879b8311ac8f264ae` plus the
uncommitted product changes identified by [source identity](corner/identity.json).
No product source changed after the gate. The production SDK-mode build command
was `cargo build --release --locked`, after successful formatting, all-target
Clippy and all 1021 workspace tests. The release build passed in 2m 31s.
Binary SHA-256: `bdda5710fb4435a878bc987c3f740d5164018f21b83e29841873d900e85cf246`.
This hash identifies the tested binary despite its pre-product-commit About hash.

The added mode-order regression covers all four combinations in both orientations.
The existing production-view geometry test now requires exactly 24×24px in both
orientations, 640/800px windows and the default/supported 16px overview. It retains
centering, cell containment and overview separation assertions. Existing panel,
shortcut, focus, disabled/busy and tooltip regressions passed with the full suite.
Logs are `target/issue265-corner-{fmt,clippy,tests,release}.log`.

## Executed production scenarios

Linux production rendering used verified task-owned Xvfb `:170`, X11 selection,
unset child `WAYLAND_DISPLAY`, scale 1, ru-RU numbers and isolated supported XDG
configuration/session/cache/data/temp paths. The synthetic 2s 1MHz I/Q fixture
includes reference and UTC start metadata. Both configurations use the supported
`minimap_size = "16 px"`; no fallback warning is present. Light windows were
1280×700 and dark windows 640×400. Application settings, logs and X11 window
geometry are retained under `target/issue265-corner-ui`.

| Criterion | Actual observation | Evidence |
| --- | --- | --- |
| All effective states follow screen order | All four combinations rendered in each orientation after actual shortcut/radio changes. The sheet labels name frequency then time, while the button rows name vertical then horizontal | [Eight states](corner/states-contact.png) |
| Fixed size, stable placement and centered symbols | Outer button raster is 24×24px at `[1252,648,1276,672)` in the 1280×700 captures. The unchanged 32px logical cell reconstructs to `[1248,644,1280,676)`, giving 4px logical margins. Painted ruler baselines are inset and do not define the logical cell boundary. Circles and arrows are centered in each half with a visible divider. No ruler, plot padding or label-placement code changed | Eight states and raw `measurements.json`; exact logical size/centering are separately checked by the production-view geometry test |
| Dynamic hover text and symbol color | Light horizontal Relative frequency/Absolute time says Vertical: Relative, Horizontal: Absolute. Vertical Relative/Relative says both Relative. Dark vertical Absolute/Absolute says both Absolute. Symbols and divider remain visible | [Light hover](corner/horizontal-RA-hover.png), [dark narrow hover](corner/dark-vertical-AA-hover.png), raw `vertical-RR-hover.png` |
| Pointer activation and radio change | Clicking the corner opens the existing panel in both orientations and themes. Frequency Absolute radio changes the effective frequency mode and button content. Escape dismisses the panel | Raw `vertical-RR-panel.png`, `vertical-AR-panel.png`, `horizontal-RA-panel.png`, `dark-vertical-AA-panel.png` |
| Keyboard focus and activation | After Escape, Tab reaches the outlined Button and shows the stock focus treatment. Enter opens the same panel with the same effective modes | [Focus](corner/horizontal-RA-focus.png), [keyboard panel](corner/horizontal-RA-keyboard-panel.png) |
| Minimum window and dark theme | Both orientations render the complete button without clipping at 640×400, supported16px overview. Dark hover and panel remain legible | Dark narrow hover and raw dark horizontal/vertical screenshots |

The first capture attempt raced initial X11 mapping and produced a black image
and failed focus request. It was replaced after verified mapping/focus. An early
rapid shortcut series captured unsettled states; those images were replaced by
settled captures. Every final eight-state crop, light hover/focus/keyboard panel
and dark narrow hover was visually inspected. The final contact sheet magnifies
actual production pixels, not a mockup.

Task-owned application and Xvfb processes were stopped after checking their
identities. Raw `cleanup.json` records the owned processes. No desktop environment,
owner settings, active owner application or source capture was changed.

## Limits

Local scenarios pass. Owner manual acceptance remains pending. Xvfb does not
establish native Wayland, Windows or macOS behavior. Fractional-scale appearance and disabled/busy native scenarios were not rerun
in this bounded follow-up. Existing disabled/busy panel tests passed. Independent read-only `gpt-6.1-sol` high review completed cleanly in R1, with
no substantive findings or declined findings. The reviewer checked the exact
source/binary identity, locked toolkit composition and native screenshots. The
coordinator independently checked source/binary identity and inspected all eight
states, full horizontal rendering, focus and the narrow dark hover evidence. No push, remote PR change, merge, release or publication is authorized.
