# Issues #37 and #38: restore window placement and ordinary size

Resolves #38.

Related to #37. Only its macOS display-selection half is implemented here. Its
Wayland half remains blocked by missing `xdg-session-management-v1` support in
the locked toolkit, so the owner has directed that #37 be labelled `blocked` and
closed as not planned with a link to this work rather than resolved by it.

## Overview

A saved window can lose its pre-maximize rectangle when X11 minimizes a
maximized window or macOS reports intermediate maximize-animation frames as
ordinary. A macOS window saved on a secondary display also opens on the primary
display because no display identity is persisted or supplied to GPUI.

Persist the current display UUID with the rectangle and state, resolve it at
startup, and pass the matching display identifier to `WindowOptions`. Treat
ordinary rectangles as a short-lived report-sequence candidate so transient
backend reports cannot overwrite the size to restore to. Hidden reports do not
create candidates, and the first visible report at the maximized rectangle after
hiding is ignored. A visible display change commits its ordinary rectangle with
the new UUID before a later state change. Promote other stable candidates after
settling or during shutdown. Preserve existing Wayland behaviour.

## Roles and risk

- Class: A. This changes cross-platform window lifecycle handling, asynchronous
  settling/cancellation, and the versioned session format.
- Primary (coordinator and executor): `Gemini 4 Neon` high, owner communication,
  investigation, plan, implementation, validation, Pull Request operations and
  final assessment.
- Consultant: `gpt-6.2-astra` high via `codex exec -s read-only` only for a
  justified, targeted question; otherwise none.
- Reviewer: `gpt-6.2-sol` high via `codex exec -s read-only` in a fresh,
  separate context.

These defaults are owner-approved. The owner explicitly approved implementing
only the macOS half of #37, implementing #38 in the same Pull Request, and
archiving #37 as blocked rather than claiming that it is resolved.

## Context

`session.rs` owns toolkit-neutral geometry validation, placement and versioned
persistence. `Shell::remember` currently saves every ordinary rectangle
immediately. Locked GPUI exposes `Window::display`, stable display UUIDs and
`WindowOptions::display_id`. Its macOS backend reports zero display origins and
uses the primary display when no identifier is supplied. Its X11 backend treats
a hidden maximized window as ordinary; macOS determines maximization by exact
comparison with the visible frame.

No new UI control is introduced. Session version 14 must remain advisory and
versions 1–13 readable, with display identity merged atomically with geometry
and window state.

## Decisions

- Save the display UUID reported by the window together with its rectangle and
  state. At startup, select only an exactly matching connected display; older
  sessions and unavailable displays retain the existing placement fallback.
- Use a toolkit-neutral report-sequence state machine for #38. A visible normal
  rectangle is a candidate until a short settling interval expires. A following
  maximized/fullscreen report cancels the transient candidate. A hidden ordinary
  report does not create a candidate and preserves an existing ordinary candidate
  for settling or shutdown. After a maximized window was hidden, the first visible
  ordinary report at the same maximized rectangle is ignored because X11 can send
  it before restoring the maximized property. Other visible ordinary reports
  remain valid even when their rectangle equals the maximized rectangle, which
  preserves Wayland unmaximize and display-sized ordinary resizes.
- Observe visibility and display identity as well as bounds. A visible ordinary
  report with a new display UUID commits its rectangle and UUID immediately. This
  keeps the pair consistent if fullscreen or maximize follows before the ordinary
  settling interval expires. The display observer runs after GPUI updates its
  cached display ID, preventing new-screen coordinates from retaining the previous
  display UUID.
- Cancel stale settling callbacks by generation without letting one clear the
  newer timer handle. Flush a surviving candidate before the session writer's
  final shutdown flush.
- Keep Wayland's state and placement handling unchanged. Do not implement a
  compositor protocol in Argand or infer placement from display geometry.

## Rejected alternatives

- Reject rectangles that resemble a display. This loses legitimate ordinary
  resizes and does not match either backend failure mode; #38 explicitly rules
  it out.
- Treat each `Normal` report independently. That is the current data-loss path.
- Change toolkit/backend versions or add direct Wayland protocol integration.
  The agreed dependency graph is fixed and #37's Wayland half is upstream-blocked.
- Treat a genuine resize followed immediately by maximize differently from a
  maximize-animation burst. The sequence proposed by #38 deliberately discards
  both when maximized follows within the settling interval because the backend
  reports alone cannot distinguish them. This timing case remains a limitation
  of the agreed heuristic, not a claim that every possible resize is preserved.

## Acceptance criteria and evidence

| Criterion | Verification / scenario | Result | Limits or unperformed checks |
| --- | --- | --- | --- |
| X11 maximize, minimize and restart preserve the pre-maximize ordinary rectangle | Visibility/report-sequence tests plus isolated production X11/Xvfb restart scenario | Incomplete: repeated hidden-report, hidden-to-visible ordering and sequence tests pass; native maximize/minimize is unperformed | Xvfb has no X11 window manager; installed GNOME Shell has no `--x11` mode. Manual property injection did not establish the native transition and is not accepted as evidence |
| macOS maximize animation does not replace the ordinary rectangle | Synthetic ordinary-frame/maximized sequences and code-path review | Automated sequence tests pass | No local macOS host or maximize-animation acceptance is available. A genuine resize followed by maximize within the settling interval is indistinguishable from an animation frame and is discarded by the agreed burst policy |
| Ordinary resize survives, including display-sized geometry | Settling, shutdown-flush, visible same-rectangle and changed-rectangle tests; isolated X11 resize | Passed automated tests and production X11 `ConfigureNotify`, immediate-close flush and restart at `900×650` | X11 resize used `XMoveResizeWindow`, not a pointer drag; display-sized native resize was not separately exercised |
| Wayland behaviour is unchanged | Visible `Maximized(R) → Normal(R)` sequence tests and unchanged platform placement fallback | Automated fallback and sequence tests pass | No local Wayland native acceptance is available |
| A macOS secondary display is selected by persisted UUID | UUID resolution/window-options unit tests and display-observer source-path review | Positive UUID-selection tests are macOS-only and have not run locally; cross-platform stale-UUID fallback tests pass on Linux | No local macOS host, second-display acceptance or macOS CI run is available in Draft |
| Missing/stale UUIDs, old sessions and X11/Windows placement retain their fallbacks | Compatibility, merge and placement unit tests | Passed | Windows native acceptance is not available |
| Stale timer callbacks cannot publish an old candidate or clear a newer timer | Generation/cancellation tests and shutdown ordering review | Passed automated tests; production immediate-close flush confirms teardown ordering | Independent final-round review pending |

## Implementation steps

- [x] Add version-14 display identity persistence, atomic merge semantics and
  UUID-based startup display selection.
- [x] Add the toolkit-neutral report-sequence/settling model and focused tests.
- [x] Integrate cancellable settling and final candidate promotion into Shell.
- [x] Update architecture documentation and the user-visible changelog.
- ⚠️ Complete automated validation and isolated production X11 acceptance;
  record unavailable macOS and Wayland observations explicitly. Automated gate
  and ordinary resize/restart passed. Native maximize/minimize remains blocked
  by the absence of an X11 window manager; macOS and Wayland hosts are unavailable.
- [ ] Complete independent review of the exact revision.
- [ ] Move this plan to `docs/plans/completed/` before final review if all
  required acceptance evidence is available; otherwise keep the Pull Request in
  Draft and record the blocker.

## Validation

- [x] `cargo fmt --all -- --check`
- [x] `cargo clippy --all-targets --locked` (warnings are denied in `[workspace.lints]`)
- [x] `cargo test --locked`
- [x] `cargo build --release --locked`, after the checks above pass
- ⚠️ Isolated Xvfb/X11 production resize and maximize/minimize/restart checks.
  Ordinary resize, immediate-close flush and restart passed. Native
  maximize/minimize could not run without an X11 window manager.
- [ ] Independent review with exact base/head and current patch.

## Post-completion

- Close #38 through the Pull Request keyword after merge.
- Leave #37 closed as not planned unless its upstream Wayland prerequisite is
  addressed by separately approved future work.
