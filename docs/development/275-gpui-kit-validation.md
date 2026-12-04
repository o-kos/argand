# GPUI Kit 0.12.0 migration validation

Issue #275, Linux x86-64, 2026-12-04. These are executed local observations,
not Windows/macOS/Wayland acceptance or a fix for the deferred #273 readability issue.

## Initial migration build and SDK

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
  This identifies the initial migration UI run. The later owner-approved focus
  follow-up changes product code and has separate current evidence below.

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

## Owner-approved focus-delegation follow-up

Scope is limited to redundant `keeps_focus` capture. The enabled stock Button now owns
focus prevention for its own pixels. Existing wrapper layout/IDs and left/double
press barriers are preserved. A demonstrated structural exception is retained:
Middle over the bare orientation group frame loses real Plot focus without a
fallback. Orientation/selection group frames keep a late non-left fallback.
The third review also identified disabled leaves: a real busy-conversion fixture
lost Plot focus on Application/Grid Middle and File/Analysis Right and Middle.
Only those controls retain a disabled-state fallback. Both fallback cases act
only when the default was not already prevented by a child.
No menu, Advice, numeric, shortcut, title-bar or corner redesign is included.

### Pre-third-review identity and automated evidence (superseded)

- Launch revision: follow-up plan commit
  `ca5d61f4d33ef79ed1b6f8fad4d9948a0bf28d7d`, dirty patch SHA-256
  `8980d5924e82007b12bc3949622ff5ffcbeac1b0f86ea5e68e1f4ca95301bbd4`.
  Later evidence/architecture/plan updates are documentation-only.
- Earlier production binary: `target/release/argand`, SHA-256
  `9728dc56dd3f2f5bd240a0eb972039888ab14bb3fabda9c37ac7ceda4f1f8089`.
  It uses the same explicitly selected immutable SDK identified above.
- `cargo fmt --all -- --check`, ordinary all-target Clippy and all 1,046 tests
  (640 application tests) plus doc-tests passed. `cargo build --release --locked`
  passed last. No SDK dependency was rebuilt.
- Focused tests preserve real Plot focus for status controls and group-frame
  points outside Button bounds. Replacement-disabled and re-enabled Reference
  paths are covered. A separate positive control proves ordinary focusable Div
  still takes focus on Right/Middle. The earlier disabled Button assertion was
  invalid because origin and ancestor shared a focus handle. The corrected probe
  uses an independent sibling origin and demonstrates disabled stock leaves lose
  that focus, while enabled/re-enabled leaves preserve it. Left clicks activate once or not at all
  when disabled. Existing toolbar-gap/title, popup and command tests passed.
- Raw logs: `/tmp/argand-275-focus-{baseline,focused,structure,clippy,tests,release}.log`.
  The retained `structure` log is the failing no-fallback experiment; `focused`
  and the final full gate are passing. Right on About invokes the existing native
  window-menu route, which TestWindow does not implement, so that target is
  covered natively rather than bypassing its platform callback in a test.

### Pre-third-review enabled production Xvfb evidence (superseded)

Evidence is under `target/ui-acceptance-275-focus/`, with the same isolation
contract as above: explicit Xvfb `:275`, no Wayland selector, private XDG directories,
unchanged HOME, and only disposable recording data. A quiet amplitude-8 PCM16 tone
was used to expose the actual actionable Range control. The driver recorded child
PIDs/environment/source/binary identity. All task-owned app/Xvfb groups were stopped.

- `focus-matrix.json` and its log record 26 Right/Middle cases over application
  menu, orientation, Grid, all three selection segments, About, File information,
  Analysis settings, actionable Range, Reference, and the bare frames of both
  groups. After each non-left press, Plot-only Ctrl+T changed orientation and a
  second invocation restored it. A focus-stealing or popup-activating route would
  not retain that exact Plot key context. The positive single-left Grid click
  changed `show_grid` once; another restored it.
- Real X11 requests were observed with a SubstructureNotify listener on the
  isolated root, not a simulated application/window manager. Gap drag emitted
  `_NET_WM_MOVERESIZE` with move direction 8; gap double-click emitted
  `_NET_WM_STATE` for maximize toggling. Button and group-frame drag/double-click
  each emitted no move/zoom request. The six `*-move.json`/`*-zoom.json` records
  retain inputs and messages. Actual WM movement/maximization is not claimed.
- Captures `02`/`03` show the menu open on one left press and still open after
  release. `04` shows outside Right dismissed it without toggling the underlying
  Grid. `05`/`06` show settings left-open and outside Right dismissal without
  activating Reference. `07` shows one actionable Range click changing the
  displayed 110 dB warning to the corrected 71 dB range.

Disabled/busy focus transitions are automated evidence, not native busy-operation
acceptance. Native Wayland/Windows/macOS, actual WM dragging/maximization, hardware
acceleration and every intermediate frame remain unperformed. The existing broader
migration captures are earlier evidence, not a substitute for these current-code
interactions. The substantive third-review finding is accepted. No fourth review or code push
is authorized here; coordinator disposition and owner acceptance remain pending.

### Accepted third-review correction

A busy-conversion fixture installs the same `Converting` job state used by the
existing blocked-action test. Before each press it focuses the actual Plot and
asserts that handle differs from Shell's focus handle. Before the fix, it recorded
exactly six losses: Application menu and Grid on Middle, File and Analysis on
Right and Middle. Toolbar Right stops before Shell's focus binding, whereas
Middle reaches it. Status controls have no such stop. The conversion cover
protects the exercised Reference position; group wrappers already retain the
structural fallback. No additional fallback is added to those leaves.

The correction restores late default prevention only on conversion-disabled
Application/Grid wrappers and unavailable File/Analysis wrappers. Enabled leaves
still rely entirely on the stock Button. The corrected standalone probe focuses
a sibling, not the ancestor, and proves that disabled stock Buttons do not
preserve independent focus. This replaces the earlier incorrect disabled claim.

- Reproduction: `/tmp/argand-275-focus-conversion-before.log` (one failing test,
  six exact losses). After correction: `/tmp/argand-275-focus-conversion-after.log`
  (all 13 focus-filtered tests passed).
- Five-file code patch SHA-256:
  `28a869005927f156a9994382cbaa2bf3a13f6443bbc00be946aab5e1d2b31612`.
- Refreshed fmt, all-target Clippy and 1,047 workspace tests (641 application
  tests) plus doc-tests passed. Logs:
  `/tmp/argand-275-focus-final-{clippy,tests,release}.log`.
- Native busy-conversion interaction is not claimed. The exact automated fixture
  covers this disabled geometry, not every platform or busy-operation duration.
- The substantive third-round finding is accepted. No fourth review, push, Ready,
  merge, release or old-SDK cleanup follows automatically from these checks.

### Current production refresh after the correction

The release-last build passed in 1m12s. Current binary SHA-256:
`4e488218e1c88eb8a5b474adedd5a6ac01c7ca17d6748730108ef4998a567655`.
ELF still requires `libgpui_kit_sdk.so` and has the selected c2b91a… SDK RUNPATH.
No product code changed after the passing gate and build.

Fresh isolated evidence is under `target/ui-acceptance-275-focus-final/`. The
new driver record binds source/binary/environment and child PIDs. All 26 enabled
Right/Middle cases and the positive single Grid action passed again. All six
positive-gap/negative-Button/group-frame move/zoom request checks passed. Captures
`02`/`03` retain the application menu through left press and release; `04` dismisses
it with outside Right without changing Grid. `05` opens Analysis and `06` dismisses
it with outside Right without opening Reference. `07` shows one actionable Range
click applying the displayed 120 dB recommendation from the initial 110 dB warning.
These captures were inspected. Both task-owned process groups were stopped.

Busy-state protection is proved only by the real-Plot automated conversion
fixture above, not by these enabled native scenarios. The same native-platform,
actual-window-manager and intermediate-frame limits remain. The complete current
patch and neutral handoff are external artifacts for coordinator disposition, not
an authorization to push or start a fourth review.

### Review disposition and Draft handoff

The owner explicitly authorized one additional targeted review beyond the normal
three-round limit. The same independent reviewer checked complete snapshot
`b88140868eff868a2173999e7a424bd20e84985e0145c21baab70f04d0f34802`,
confirmed the accepted P2 focus finding resolved, and found no residual substantive
issues. The coordinator independently checked the working snapshot and local gate,
then authorized normal commit/push to Draft #280. Subsequent changes record this
disposition only; product/test code and the validated production binary are unchanged.
Native busy-conversion acceptance remains unperformed. Ready, merge, release and
conditioned old-SDK cleanup remain separate owner-controlled boundaries.
