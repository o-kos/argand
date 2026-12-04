# GPUI Kit 0.12.0 migration validation

Issue #275, Linux x86-64, 2026-12-04. These are executed local observations,
not Windows/macOS/Wayland acceptance or a fix for the deferred #273 readability issue.

## Exact build and SDK

- Rust 1.100.1 (`20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`), the sole
  installed toolchain, with the existing rustfmt/Clippy requirements.
- GPUI Kit 0.12.0, default gpui-pre 0.3.15, X11 and Wayland enabled. Fast is not
  enabled. Its optional upstream packages remain recorded in the locks.
- Explicit `python3 tools/gpui-sdk/sdk.py build-install`, then `select`:
  SDK ID `c2b91ab41e324fc02033b5de6831d0190783b8b2322b955e900d7bd7e3b55e46`.
- The old immutable 0.9.1 SDK remains present. Its owner-authorized removal is
  conditioned on issue completion and reference/running-consumer checks.
- Ordinary SDK-mode formatting, all-target Clippy and all 1,044 workspace tests
  (638 application tests) plus doc-tests passed. `cargo build --release --locked`
  passed last, without compiling the installed SDK again.
- Native acceptance used `target/release/argand`, SHA-256
  `3a492302a2bd9c49064e89ed209067b806937afd5eca04a4161f18f6c4656b92`.
  ELF `NEEDED` includes `libgpui_kit_sdk.so` and matching Rust standard library;
  `RUNPATH` names that exact SDK's `lib` directory.
- Launch source identity: plan commit
  `e7097e721fad748c500546d79bb2c2ac4979365a` plus local binary diff SHA-256
  `ea0cb264b2b8f86ae4c6da4f0b4e987468d4ee4a2a4507eab5b291b93f9952b9`.
  Later report/plan updates are documentation-only, not product changes.

Portable source formatting/Clippy/tests and final release build passed separately
before SDK selection. Both Linux archives packaged, reported version 0.3.0 and
passed the packaged aspec synthetic-FLAC render check. Those portable binaries had
no development SDK dependency or SDK runtime path. The source and SDK validation
paths must not be confused.

SDK safety tests (7), packaging policy tests (9), consumer build-support regressions
(6), the checkout-identity regression, real locked notice collection and SDK/root
external-lock graph inclusion passed. Cargo 1.100 emits two non-failing warnings
for existing unused workspace toolkit/image declarations consumed through aliases.
No lint suppression or registry patch was added.

## Native isolation and evidence

All production launches used verified task-owned Xvfb display `:275`. The child
received that explicit `DISPLAY`, no `WAYLAND_DISPLAY`, and private
`XDG_CONFIG_HOME`, `XDG_STATE_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME` and
`XDG_RUNTIME_DIR`. `HOME` was unchanged. Config lookup beside the executable was
checked for an override, and session lookup was verified to use the private state
directory. The owner's desktop/application was not used.

X11/XTest input and ImageMagick captures operated only on that display. The
disposable stereo PCM16 fixture has 16,000 complex samples at 8 kHz, a 1 kHz tone,
12,582,550 Hz reference and an `auxi` UTC start of
`2026-11-23T12:34:56.123Z`. No owner recording was edited.

Task-local driver, logs, run metadata and 34 PNGs are under
`target/ui-acceptance-275/`. The `scale-100/125/150*-processes.json` files record
actual child environment, PIDs, scale, binary/source identity. Only verified owned
application/Xvfb process groups were stopped. Xvfb emitted DRI3/software-rendering
warnings, but actual application rendering and input worked.

| Criterion | Executed scenario and observation | Evidence in `target/ui-acceptance-275/evidence/` |
| --- | --- | --- |
| UTC and standard DatePicker | Ctrl+Alt+M opened metadata showing 23 November 2026, 12:34:56. Calendar selected the same day and time. Escape dismissed the child popup while retaining the panel. Untouched save retained the original 123 ms in the fixture. | `02`, `03`, `04` |
| Actual edit and clearing | Clicked the seconds segment, Up changed 56 to 57, Enter dismissed the child popup. Outside close plus Save wrote 12:34:57.000 UTC. Clear displayed Select date, disabled Absolute UTC, and Save wrote zero start fields. PCM bytes remained identical. | `05`, `06`; retained `scale-100-capture.wav` is the cleared result |
| Tooltips, menus and entry points | Corner hover displayed metadata tooltip/keycap. F10, Down, Down, Right opened Edit with shortcuts and disabled actions. Clicking Recording metadata opened its panel. | `07`–`10` |
| Nested Select focus/transaction | Opened analysis settings, clicked FFT Select, chose 4096 using Down/Enter. Child closed and settings stayed open with 4096. Escape closed settings and restored 2048. | `11`–`14` |
| Complete ordinary pointer gesture | Left press at (400,300), move/release at (600,400) selected 0.744–1.119 seconds. Subsequent hover at (900,500) did not move the selection. | `15`, `16` |
| Layout, orientation and ruler controls | Grew/shrank settled X11 windows in both orientations: 650×480, 1100×750, 1450×950 at 100%; 1000×650, 1100×750, 1400×900 at 125% light; 1100×750 and 1500×1000 at 150% dark. Rulers, zoom pairs and metadata corner remained aligned in inspected frames. | `17`–`30`; first-resize-frame invariants also passed automated tests |
| Scaled metadata and click behavior | 125% light metadata fit and remained readable. At 150% the actual scaled corner coordinate (1072,690) opened metadata; outside click dismissed it. | `25`, `33`, `34` |

The intermediate 150% pointer attempt in captures `31`/`32` hit the time-label row,
not the button, and is not evidence of activation. The corrected scaled-coordinate
run is `33`/`34`. A temporary metadata verifier expected weekday zero incorrectly;
the observed saved weekday one is correct for Monday 23 November 2026. Neither
setup correction required product changes. Undo after in-place Save is not claimed
as native evidence here.

## Coverage boundaries

The declared local Xvfb scenarios above were executed and passed. No required local
interaction was blocked by an unavailable input route. Screenshots support those
executed transitions, not a claim that resting pictures alone establish behavior.

Native Wayland, Windows/macOS, compositor-consumed MouseUp, window-manager
continuous dragging, every intermediate resized frame, flicker absence, performance
and hardware-accelerated rendering were not exercised. These are unperformed
platform/extended scenarios, not passing results. The settled captures do not
replace automated first-frame positioning evidence. Existing #273 rotated text is
visible, but its owner-rejected readability remains deferred and is not declared
fixed by this migration. No workaround was removed proactively.

Independent review and coordinator/owner acceptance remain separate requirements.
Nothing in this report authorizes Ready, merge, release or early old-SDK deletion.
