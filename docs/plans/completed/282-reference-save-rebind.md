# Issue #282: Fix save-rebind race in reference UI test

Resolves #282.

## Overview

The Windows CI run for #281 exposed a timing-sensitive panic in
`creation_default_is_clean_and_saved_clear_does_not_resurrect`. Its `wait_until`
predicate unwraps `shell.editing()` after `shell.saving` becomes `None`, although
the editing state can remain temporarily absent while the saved file is rebound.
Make the test wait through that transient state without changing production
behavior or weakening its saved metadata assertions.

## Roles and risk

- Class: A, because the change addresses concurrency and lifecycle timing in a
  save-rebind test, although it modifies no production code.
- Primary (coordinator and executor): `Gemini 4 Neon` high, owner communication,
  investigation, plan, implementation, validation, Pull Request operations and
  final assessment.
- Consultant: `gpt-6.2-astra` high via `codex exec -s read-only` only for a
  justified, targeted question; otherwise none.
- Reviewer: `gpt-6.2-sol` high via `codex exec -s read-only` in a fresh, separate
  context.

These defaults are owner-approved. No deviation is requested.

## Context

The failed Windows job observed `called Option::unwrap() on a None value` at
`crates/app/src/shell/reference_ui_test.rs:717`:
https://github.com/o-kos/argand/actions/runs/47823031947/job/146642138912

The predicate treats `shell.saving.is_none()` as proof that editing is already
available. The sibling reference-save predicate in the same file and other
save-rebind tests instead use `editing().is_some_and(...)` so a temporarily absent
editing state keeps the wait active. The final assertions after `wait_until` may
continue to require editing and verify the cleared recording timestamp.

## Decisions

- Change only the affected wait predicate to require both completed saving and a
  present, clean editing state.
- Preserve the existing post-wait assertions and production lifecycle.
- Do not add a changelog entry or running-application UI acceptance because this
  is a test-only correction with no user-visible behavior change.

## Rejected alternatives

- Unwrapping immediately after `shell.saving` becomes `None` would retain the
  observed race.
- Fixed sleeps would make the test slower without establishing the required
  lifecycle condition.
- Changing production save-rebind behavior is unsupported by this test-only
  failure and outside the Issue scope.

## Acceptance criteria and evidence

| Criterion | Verification / scenario | Result | Limits or unperformed checks |
| --- | --- | --- | --- |
| The clear-save wait tolerates temporarily absent editing state | Inspect the predicate and run `creation_default_is_clean_and_saved_clear_does_not_resurrect` | Focused test passed on Linux | Local Linux cannot reproduce the observed Windows timing deterministically |
| Completion still requires a present, clean rebound editing state | Predicate inspection and retained post-wait assertions | Observed in the final predicate and unchanged assertions | The original transient timing is covered by the condition, not a new deterministic scheduling hook |
| No regression in the Rust workspace | Full local gate and independent review | Full local gate passed with 1051 tests; `gpt-6.2-sol` high review returned no substantive findings | Windows and macOS require remote CI for platform-specific confirmation |

## Implementation steps

- [x] Confirm the Windows CI failure and compare sibling save-rebind predicates.
- [x] Make the affected wait tolerate the transient absent editing state.
- [x] Run the focused reference UI test.
- [x] Complete independent read-only review of the exact diff with no substantive findings.
- [x] Complete the full local validation gate.
- [x] Move this plan to `docs/plans/completed/` before final review.

## Validation

- [x] `cargo fmt --all -- --check`
- [x] `cargo clippy --all-targets --locked` (warnings are denied in `[workspace.lints]`)
- [x] `cargo test --locked` (1051 passed, 0 failed, 0 ignored)
- [x] `cargo build --release --locked`, after the checks above pass
- [x] Focused `creation_default_is_clean_and_saved_clear_does_not_resurrect` test (1 passed on Linux)
- [x] Independent `gpt-6.2-sol` high review with no unresolved substantive findings

## Post-completion

After acceptance and merge, delete the accepted branch remotely and locally using
the repository's conditional cleanup checks.
