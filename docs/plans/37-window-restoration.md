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
create candidates. On X11, visible reports at the maximized rectangle remain
ignored after hiding until the maximized property returns or the rectangle
changes. Other backends commit a hidden change to ordinary state without
replacing its rectangle. A display UUID changes only with a settled ordinary
rectangle. Promote surviving candidates after settling or during shutdown.
Preserve existing Wayland behaviour.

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
  for settling or shutdown. The actual backend comes from GPUI's compositor name.
  On X11, visible ordinary reports at the maximized rectangle remain ignored
  after hiding until a maximized report arrives or the rectangle changes. This
  also rejects repeated configure reports between `MapNotify` and the restored
  maximized property. Other visible ordinary reports remain valid even when their
  rectangle equals the maximized rectangle, which preserves Wayland unmaximize
  and display-sized ordinary resizes.
- Outside X11, a hidden ordinary report after maximize or fullscreen commits the
  ordinary state without replacing the rectangle. This preserves Wayland state
  changes delivered while suspended without mistaking X11 minimization for an
  ordinary window.
- Observe visibility and display identity as well as bounds. A new display UUID
  becomes settled only when its ordinary rectangle settles. If maximize or
  fullscreen cancels that candidate first, retain the previous settled UUID and
  ordinary rectangle rather than pairing the new UUID with the old rectangle. An
  immediate display move followed by maximize can therefore retain the previous
  display until an ordinary report on the new display settles. The display
  observer runs after GPUI updates its cached display ID.
- Cancel stale settling callbacks by generation without letting one clear the
  newer timer handle. Flush a surviving candidate before the session writer's
  final shutdown flush.
- Keep Wayland's placement handling unchanged. Do not implement a compositor
  protocol in Argand or infer placement from display geometry.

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
- Commit a new display UUID immediately with its first ordinary rectangle. A
  delayed display callback can deliver that rectangle during a maximize
  animation, so the immediate commit bypasses the same transient-report
  protection. Settling the complete rectangle/UUID pair is required instead.

## Acceptance criteria and evidence

| Criterion | Verification / scenario | Result | Limits or unperformed checks |
| --- | --- | --- | --- |
| X11 maximize, minimize and restart preserve the pre-maximize ordinary rectangle | Visibility/report-sequence tests plus native owner acceptance | The owner's native X11 scenario passed before the third-round fixes; repeated visible-report and state-restoration tests pass on the current code | Native acceptance needs refreshing after the third-round fixes. The agent's Xvfb run had no window manager |
| macOS maximize animation does not replace the ordinary rectangle | Synthetic same-display and changed-UUID ordinary-frame/maximized sequences and code-path review | Automated sequence tests pass; the owner accepts the behavior without native verification | No macOS host or maximize-animation observation is available. A genuine resize followed by maximize within the settling interval is indistinguishable from an animation frame and is discarded by the agreed burst policy |
| Ordinary resize survives, including display-sized geometry | Settling, shutdown-flush, visible same-rectangle and changed-rectangle tests; isolated and native X11 resize | Current automated tests pass. Production immediate-close flush/restart and the owner's native display-sized scenario passed before the third-round fixes | The agent's isolated resize used `XMoveResizeWindow`, not a pointer drag. Current native evidence needs refreshing |
| Wayland behaviour is unchanged | Visible and hidden `Maximized(R) → Normal(R)` sequence tests, unchanged platform placement fallback and owner acceptance | Current visible/hidden sequence tests pass. The owner's native size/state scenario passed before the third-round fixes | Window position remains unrestored as the known upstream toolkit limitation. Current native evidence needs refreshing |
| A macOS secondary display is selected by persisted UUID | UUID resolution/window-options unit tests, settled display-change tests and display-observer source-path review | The owner accepts the behavior without native verification; cross-platform stale-UUID fallback and settled-pair tests pass on Linux | No macOS host, second-display observation or macOS CI run is available in Draft. Positive UUID-selection tests are macOS-only and have not run locally. An immediate move followed by maximize retains the previous settled pair |
| Missing/stale UUIDs, old sessions and X11/Windows placement retain their fallbacks | Compatibility, merge and placement unit tests | Passed | Windows native acceptance is not available |
| Stale timer callbacks cannot publish an old candidate or clear a newer timer | Generation/cancellation tests and shutdown ordering review | Passed automated tests; production immediate-close flush confirms teardown ordering | The third independent review found no defect in this category |
| Third-round X11, macOS and Wayland findings | Focused repeated-report, changed-UUID, nonnormal-display and hidden-Wayland sequences | All four findings have corrections and passing focused tests on the current code | The three-round review limit is exhausted, so these corrections have no fourth independent review |

## Implementation steps

- [x] Add version-14 display identity persistence, atomic merge semantics and
  UUID-based startup display selection.
- [x] Add the toolkit-neutral report-sequence/settling model and focused tests.
- [x] Integrate cancellable settling and final candidate promotion into Shell.
- [x] Update architecture documentation and the user-visible changelog.
- ⚠️ Complete automated validation and X11 acceptance; record macOS and Wayland
  observations explicitly. The automated gate, isolated production checks and
  owner-provided native observations passed before the third-round fixes. The
  current focused tests and full gate pass, while native evidence needs
  refreshing. The owner accepts the unobserved macOS behavior without native
  verification.
- [x] Complete three independent review rounds and address the third-round
  findings with focused corrections and tests. The third round was not clean;
  the review-policy limit prevents a fourth round on these corrections.
- [ ] Move this plan to `docs/plans/completed/` before final review if all
  required acceptance evidence is available; otherwise keep the Pull Request in
  Draft and record the blocker.

## Validation

- [x] `cargo fmt --all -- --check`
- [x] `cargo clippy --all-targets --locked` (warnings are denied in `[workspace.lints]`)
- [x] `cargo test --locked`
- [x] `cargo build --release --locked`, after the checks above pass
- [ ] Refresh isolated Xvfb/X11 production resize checks and owner-provided
  native acceptance after the third-round fixes. The previous isolated ordinary
  resize, immediate-close flush and restart passed, as did the owner's native
  X11 display-sized resize and Wayland size/state checks. Wayland position
  remains unrestored by design, and macOS remains unobserved but accepted by the
  owner.
- [x] Three independent review rounds with exact base/head and patches. The
  third-round findings have focused corrections and tests, with no fourth round
  permitted by the review policy.

## Post-completion

- Close #38 through the Pull Request keyword after merge.
- Leave #37 closed as not planned unless its upstream Wayland prerequisite is
  addressed by separately approved future work.
