# GPUI Kit 0.12 stock-component experiments (#275)

**Current disposition:** the stock normal-row implementation below is a historical
tested alternative, explicitly withdrawn by the owner for consistent framed File/Edit
keycaps. All command rows use the existing Argand renderer again. The styled
Popover substitution remains rejected for passive-focus incompatibility.

## Scope and baseline

The owner authorized the two remaining audit attempts after focus delegation:
normal command rows and native property-advice rendering. NumericEditor,
CurrentCornerControl and Linux TitleBar replacement remain HOLD. All work stays
initially local pending coordinator review routing. The owner subsequently chose
all changes within PR #280 and explicitly authorized the narrow same-PR review
exception recorded below. Ready, merge and SDK cleanup are not implied.

The baseline is the clean pushed focus-delegation revision. Its production binary
SHA-256 is `4e488218e1c88eb8a5b474adedd5a6ac01c7ca17d6748730108ef4998a567655`.
The plan-first local commit precedes these experiments. The approved toolchain,
Kit 0.12.0 / ordinary gpui-pre 0.3.15 graph and selected immutable SDK are unchanged.

## Normal command rows

Exact published Component source metadata identifies upstream revision
`7fa360ad951364126c9d76b4842e2765b054c19f`, path `crates/component`.
[PopupMenuItem and PopupMenu](https://github.com/longbridge/gpui-kit/blob/7fa360ad951364126c9d76b4842e2765b054c19f/crates/component/src/menu/popup_menu.rs)
expose `PopupMenuItem::new`, `action`, `checked`, `disabled` and the menu-level
`action_context`. Stock rendering resolves bindings through explicit action,
trigger, previous and menu focus handles, then a global binding. It applies
transparent background, zero border and zero padding to its private keycap
renderer; there is no exposed per-row keycap-style hook.

The bounded candidate replaces only `command_row` calls without an explicit
shortcut-context override with `PopupMenuItem::new(...).checked(...)`, passed
through the existing typed `Availability::item` dispatch/disabled policy. The
existing menus already set the exact action-context handle. Native keycap styling
is the explicitly disclosed visual experiment, not a reason to recreate the row.

Retained cases:

- Explicit registered Plot-context rendering: disabled Edit rows must still show
  registered shortcuts when an empty document or another focus owner provides no
  Plot dispatch path. Stock focus-path lookup is not that same operation.
- Rows whose direct action differs from the displayed shortcut action, including
  time/frequency origin choices and their conditional shortcuts.
- Recent-file digit labels, custom recent-name truncation and native submenu
  composition. No new digit/shortcut machinery is introduced.

The existing keycap-width test now names the stock keycap but retains its positive
width-change and exactly-once Enter assertions. Existing empty-menu, disabled,
checked, navigation, mouse/keyboard, panel-focus and menu-boundary tests remain.

## Property-advice rendering

[Component Popover](https://github.com/longbridge/gpui-kit/blob/7fa360ad951364126c9d76b4842e2765b054c19f/crates/component/src/popover.rs)
provides `anchor`, `offset`, `boundary`, `arrow`, controlled `open`,
`on_open_change`, `appearance` and `overlay_closable`. Its styled content is a
modal-like popover, not passive advice. It delegates to
[Base Popover](https://github.com/longbridge/gpui-kit/blob/7fa360ad951364126c9d76b4842e2765b054c19f/crates/base/src/popover.rs):
`sync_open` calls `transition_to`, which calls or defers `move_focus` on opening.
`track_focus` chooses the target handle but does not disable focus movement.
No tracked handle means a new internal handle is focused. `overlay_closable(false)`
only affects outside dismissal. The renderer also supplies a dialog role, key
context, Cancel handling and a tab group.

A minimal actual toolkit experiment rendered controlled `.open(true)`, LeftCenter
anchor, arrow and `.overlay_closable(false)`. It started with an independent sibling
focus handle, then observed focus move to the stock popup. The targeted test passes
by asserting that incompatibility. Exact harness and raw result are retained at
`/tmp/argand-275-stock-popover-experiment.rs` and
`/tmp/argand-275-stock-popover-experiment.log`. Temporary experiment code was removed
from the product/test tree. The no-focus case is also structurally incompatible:
there is no handle to pass to `track_focus`, and omission focuses the internal one.
Restoring focus after opening would be additional behavior and a potential transient
focus/key-context change, not passive rendering.

The exported [Base Popup](https://github.com/longbridge/gpui-kit/blob/7fa360ad951364126c9d76b4842e2765b054c19f/crates/base/src/popup.rs)
is a useful unstyled geometry primitive without that focus lifecycle. It does not
supply an arrow or advice hover/close/action behavior. Its deferred priority is
fixed at `POPUP_PRIORITY`; the existing advice paints above its parent popover at
`POPUP_PRIORITY + 1`. It measures the trigger's edges, whereas left-side advice is
anchored to the sheet edge with a pointer reaching the readout. Readable-side
selection, constrained widths, Select suppression, hover bridge, fresh-hover
reopening, close X and Range action/keycap would still be application-owned.
Wrapping these back around Popup would not be the requested stock balloon
replacement and would require extra machinery for the layering/anchor contract.

Existing PropertyAdvice product code is therefore unchanged. No focus/lifecycle
or layout rule was relaxed to make a replacement appear to fit.

## Validation and native comparison

The stock-row candidate passed `cargo fmt --all --check`,
`cargo clippy --workspace --all-targets --locked -- -D warnings`, all 1,047 workspace
tests (641 app tests) plus doc-tests, then `cargo build --release --locked` last
(1m07s). Raw logs: `/tmp/argand-275-stock-menu-{clippy,tests,release}.log`.
Two pre-existing unused-workspace-dependency warnings remain, with no suppression.

- Two-file product/test patch SHA-256:
  `4e016f8c1c9f9c75fcce57f74a3cf1aff7b4dc8c92d5ae04e953d490468b9b4b`.
- Tested stock-alternative production binary SHA-256:
  `a4ee42a8a310572c140e8e321687ddba8eda814f574f83d3f98d72d538957625`.
- Before: `target/ui-acceptance-275-stock-before/evidence/01-file-before.png`
  and `02-edit-before.png`, using the unchanged baseline binary named above.
  Driver launch-time dirty-source data is not a claim that baseline binary
  contained the candidate; its exact binary identity distinguishes it.
- After: `target/ui-acceptance-275-stock-after/evidence/01-file-after.png`,
  `02-edit-after.png`, `03-view-after.png`, `05-disabled-save-after.png`.
  Normal native keycaps remove framed backgrounds and shrink menu width modestly.
  Labels/shortcuts/checks remain readable and unclipped. Edit concretely mixes
  stock Recording metadata with framed registered-Plot rows; this disclosed
  presentation difference was inspected by the coordinator, who found it subtle
  and legible, with no basis to block the disclosed stock-keycap implementation.
- `semantics.json`/log proves one Grid mouse click and one focused-submenu Enter
  each toggled once; after each, Plot-only Ctrl+T still worked and restored the
  original orientation. Disabled Save left the session unchanged and the menu
  open. The first Enter attempt had not entered child-menu keyboard focus:
  it did not dispatch, as expected for the parent menu. The retained
  `04-enter-before-child-focus.png` is not disabled-Save evidence. The repeated
  scenario explicitly uses Right to enter the child, then Enter; no product
  workaround was added for the input mistake.
- `target/ui-acceptance-275-stock-light/evidence/01-file-light-small.png` and
  `02-edit-light-small.png` verify 125% light at 650x500. All rows fit; labels,
  disabled states and both keycap treatments remain readable. Captures inspected.

All runs used explicit isolated Xvfb :275, private XDG directories, Wayland unset,
unchanged HOME and disposable recordings. All task-owned app/Xvfb process groups
were stopped. No live user desktop or SDK was changed. Native Wayland/Windows/macOS,
every keyboard route and continuous layout frames were not exercised. Native
styled-Popover substitution is not claimed: the smaller actual-toolkit focus
experiment already contradicts the passive-advice contract. No platform/lifecycle
acceptance is inferred from upstream version notes. Ready, merge and SDK cleanup
remain separate owner-controlled steps.

## Same-PR review disposition

The owner explicitly chose all changes within PR #280 and authorized a narrow
review exception for these remaining attempts. The same independent reviewer
verified the complete tracked-plus-report snapshot
`d17fe64456748948b2207c1bd4be1cc3d44d73996d154cd047bb20c509868c85`
and found no substantive issues. The coordinator independently verified the code
hash and complete patch, including the report, and inspected matched Edit/View
captures. Normal commit/push to the existing Draft is authorized. Only factual
disposition documentation changed after review; product/test code is unchanged.
This scope/review choice is not final acceptance, Ready, merge, release or old-SDK
removal authority. The Popover experiment remains a rejected substitution with
PropertyAdvice product behavior unchanged, not a claim of native balloon migration.

## Owner decision: restore uniform framed command rows

After discussing the visible File/Edit difference and preserving Ctrl+X on disabled
Cut, the owner explicitly chose the existing Argand renderer for all command rows.
The two affected product/test files were restored byte-for-byte from the previously
reviewed focus-delegation revision. A complete tracked non-documentation comparison
to that revision passes, not just a comparison of the two touched files. There is
no new product/test graph difference relative to that reviewed state. Typed actions,
contexts, disabled/checked semantics, stock menu dispatch/focus infrastructure,
separators/submenus and specialized recent rows are unchanged.

The clean narrow stock-row review above remains a factual historical result, not
acceptance of that appearance after the owner's reversal. The earlier mixed native
File/Edit captures are the before comparison. Refreshed current gate and framed
production evidence follow below. Coordinator assesses this exact restoration and
its documentation/evidence without assuming another product-review exception.
The subsequent coordinator assessment below authorizes normal Draft commit/push. Ready, merge, release and SDK cleanup
remain outside this step.

### Current uniform-renderer evidence

- Entire tracked non-documentation graph compares equal to reviewed revision
  `0588edce5a6881098ef77b4248109c8f81c125d4`. Both restored source files are
  byte-identical. This is restoration of previously reviewed product behavior,
  not a new renderer. The normal-row experiment is withdrawn for visual consistency.
- Current `cargo fmt --all --check`, all-target workspace Clippy with `-D warnings`,
  all 1,047 workspace tests (641 app) plus doc-tests pass, followed by release-last
  in 1m22s. Raw logs: `/tmp/argand-275-uniform-{clippy,tests,release}.log`.
- Current binary SHA-256:
  `4ff49968a61bff69af54b9862834540b17be9abb5fa8376c96b50f2a7b9007b8`.
  ELF requires the same immutable selected SDK and retains its c2b91a… RUNPATH.
- `target/ui-acceptance-275-uniform/evidence/01-file-framed.png`,
  `02-edit-framed-idle.png`, `03-view-framed.png` show matched current menu rows
  with uniformly framed shortcuts. `04-edit-selection.png` shows a complete
  released time selection enabling Cut/Copy; `05-copy-restored-plot.png` shows
  Copy dismissing the menu while preserving the selection. `semantics.json` and
  its log assert Grid mouse and focused-submenu Enter each toggle once, and
  subsequent Plot-only Ctrl+T works/restores orientation after each and after Copy.
- `target/ui-acceptance-275-uniform-empty/evidence/01-empty-edit-cut-shortcut.png`
  shows disabled Cut retaining framed Ctrl+X with no file loaded. Its
  `02-empty-cut-stays-disabled.png` shows an actual Cut click leaves the empty
  window unchanged and the menu open.
- `target/ui-acceptance-275-uniform-light/evidence/01-file-light-small.png` and
  `02-edit-light-small.png` show matched framed File/Edit rows at 125% light and
  800x500 physical (640x400 logical). Every row fits and remains readable.
- All nine current captures were inspected. Driver process records bind exact
  source/binary/environment and child PIDs. Explicit isolated Xvfb :275, private
  XDG directories, unset Wayland/DBus and unchanged HOME protect the user's session.
  All task-owned application/Xvfb groups were stopped. No SDK change occurred.

Earlier ignored target screenshot/driver directories from the stock comparison
were absent during this restoration. Their paths above describe historical
observations, not currently guaranteed retained artifacts. No withdrawn-stock
version was rebuilt and no old screenshots were reconstructed. Current conclusions
use fresh uniform-renderer evidence plus exact reviewed-source equality. Native
Wayland/Windows/macOS, busy conversion and every input route/intermediate frame
remain unperformed in this refresh. Earlier platform limits are not promoted to
passing results. Coordinator assessment of this restoration's documentation and
evidence is complete: the coordinator independently confirmed full tracked
non-documentation graph equality, the exact restoration patch and matched File/Edit
captures. This restores previously approved/reviewed product/test source, with only
documentation/evidence updates beyond that state. It is not new substantive code,
a new reviewer round or final owner acceptance. Normal Draft commit/push is
authorized; Ready, merge, release and SDK removal remain separate.

## Final owner acceptance

The owner accepted the exact current uniform command-renderer restoration and
authorized the remaining standard #275 workflow. The coordinator had independently
confirmed the restored reviewed source graph and current evidence. The
[completed plan](../plans/completed/275-gpui-kit-012.md) records that acceptance
and the full-CI/merge/cleanup boundaries. No source change or new reviewer round
is introduced by completion documentation. Historical stock-row and passive-Popover
experiment outcomes and the explicit native acceptance limits remain unchanged.
Release/tag creation is not authorized; executor finalization does not remove SDKs.
