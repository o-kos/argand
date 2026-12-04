# Issue #275: Migrate Argand to GPUI Kit 0.12.0

Resolves #275.

## Overview

Upgrade Argand's source toolkit and standalone SDK producer from GPUI Kit 0.9.1
to 0.12.0, using its ordinary default gpui-pre 0.3.15 backend with X11 and Wayland.
Preserve recording-start UTC, precision, clearing and commit semantics. Retain the
current renderer workarounds and application controls unless compilation proves a
migration is necessary. No DSP, session-schema or optional UI redesign is in scope.

## Roles and risk

- Class A: toolkit/backend/renderer graph and SDK integration across multiple files.
- Coordinator: `gpt-6.1-sol` medium, owner communication and exact-result assessment.
- Executor: `gpt-6.1-sol` medium, investigation, implementation, validation and Draft PR.
- Reviewer: `gpt-6.1-sol` high, fresh read-only context, coordinated separately.
- Consultant: `gpt-6.2-astra` high through read-only Codex CLI only if needed.

## Decisions and boundaries

- Owner-approved scope supersedes the original Issue's 0.11.0/shared-project target:
  migrate Argand only to 0.12.0. Wireroom is frozen and must not be changed.
- Use the clean main checkout on a normal Issue branch. No additional worktree.
- Retain installed Rust 1.98.1, pins, features outside the agreed graph, ordinary
  workspace-local target paths and the current machine-local SDK selection.
- Leave the installed 0.9.1 SDK immutable. Building, installing and selecting a new
  SDK requires the owner's explicit authorization after independent preparation.
- The portable source path may be built now. Do not remove SDK selection merely
  to exercise source mode, which bypasses the selected SDK by feature.
- Keep chrono/jiff conversion at the standard DatePicker string boundary without
  adding an application jiff dependency if the toolkit API permits it.
- Apply the project UI acceptance workflow. Native runs use isolated Xvfb, never
  the owner's desktop. X11 evidence does not establish native Wayland behavior.
- No Ready transition, merge or release in the present authorization.

## Context

The source app aliases GPUI Kit in `crates/app/Cargo.toml`. The standalone producer
has its own lock and exact toolkit pin. SDK identity creation, verification and
the app build guard must agree with that version. Release notice collection also
checks the exact assets version. The standard DatePicker now uses jiff rather
than chrono. Existing menu/Element/Path APIs need an exact-source audit, not
speculative replacements. Relevant architecture remains in the overview and UI
documents, with SDK integration in `docs/development/gpui-sdk.md`.

## Acceptance criteria and evidence

| Criterion | Verification / scenario | Result | Limits |
| --- | --- | --- | --- |
| Reproducible 0.12.0/default 0.3.15 graph with X11 and Wayland | Both locks, feature tree, source build | Pending | No Fast or registry patch |
| Recording start retains UTC, original fractional precision, clear/commit behavior | Existing and focused DatePicker tests plus production interaction | Pending | Headless tests are not native UI acceptance |
| SDK producer and consumers agree and reject stale installations | SDK safety tests, build guard and explicit new-SDK validation | Pending | New SDK authorization still required |
| UI and renderer regression checks | Tooltips, buttons, menus, popup focus, gestures, #273 rulers and #278 zoom/resize in production Xvfb | Pending | Native Wayland, Windows and macOS remain separate evidence |
| Correct release notices | Packaging policy tests and current-graph notice collection | Pending | No publication |

## Implementation steps

- [x] Inspect clean checkout, workflow, installed compiler, current SDK selection and published target APIs.
- [ ] Update app/SDK manifests and reproducible lock files on the agreed graph.
- [ ] Adapt DatePicker boundary only where required and preserve precision semantics.
- [ ] Update SDK identity/verification/build guards, release notice fixtures and docs/changelog.
- [ ] Run affected policy tests and the portable source local gate.
- [ ] Obtain explicit authorization before building/installing/selecting a new SDK.
- [ ] Validate the explicitly selected new SDK with the ordinary local gate.
- [ ] Exercise current production UI on isolated Xvfb and record limitations.
- [ ] Complete independent review and current-revision assessment.
- [ ] Move this plan to completed only when all required work is accepted.

## Validation

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets --locked --features source-toolkit,toolkit-test-support`
- [ ] `cargo test --locked --features source-toolkit,toolkit-test-support`
- [ ] `cargo build --release --locked --features source-toolkit` after previous checks
- [ ] SDK and packaging Python tests, lock-graph inclusion and feature inspection
- [ ] Ordinary SDK Clippy/tests/release gate after authorization and explicit selection
- [ ] Production Xvfb interactions after required checks and current release build

Initial plan-only push skips the code hook and full build gate: it changes only
this plan and does not claim source or SDK validation. Every later code push
requires the full applicable local gate. Draft CI is quick-only, not full validation.

## Post-completion

Merge, branch cleanup and release require the normal workflow and authorization.
Retain the previous immutable SDK while any other application uses it.
