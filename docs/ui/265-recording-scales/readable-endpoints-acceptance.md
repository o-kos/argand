# Complete UTC endpoints and horizontal date placement

The owner authorized correcting the clipped selection-panel UTC endpoints and moving
the horizontal ruler date to the bottom right, immediately before UTC. This report
supersedes the failed panel-readability criterion in the earlier
[acceptance report](followup-acceptance.md#follow-up-millisecond-human-presentation).
Owner manual acceptance remains pending. The PR remains Draft.

## Current production identity and validation

Base HEAD: `420bb4aa25549f2a43399a22bc47735a1e3cd5d0`, plus the submitted local
follow-up. SHA256 of the exact four-file Rust patch: `b8ff569015612d412f87adf3abf45adac51986edfaf86540767cb9034a7b0382`.
The handoff packet includes the full file manifest and exact patch. Production
`target/release/argand` is 7,052,160 bytes, SHA256
`0ef5f38f42778edd13880dec945f9cbb10418a42bfb4c3f46dd840512b2280b3`.

Using the existing approved Rust 1.98.1, immutable GPUI Kit 0.9.1 SDK and local
`target/`, these checks passed:

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo test --workspace --locked`: 982 tests, including 595 application tests,
  plus doctests.
- Final `cargo build --release --locked`, after all the checks passed: successful.

An earlier package-only release build overlapped tests. It was followed by the
ordered final build above before any production application launch. Raw final
logs are `target/issue265-readable-{fmt,clippy,tests,release-final}.log`.
New regressions check measured endpoint widths, panel chrome and viewport margins
against 640px, field separation, tail bases inside frames, restored left ticks and
right-side label ink clearance for normal/midnight dates and narrow rulers.

Independent review of the exact final source and evidence returned a clean first
round with no substantive findings or declined findings. The coordinator assessed
the source invariants, current binary identity, gate logs and actual normal/minimum
window captures. Product sources stayed unchanged throughout that assessment.

## Bounded production run

The current production binary ran on verified task-owned Xvfb `:3`, X11,
1280x800x24, with WAYLAND_DISPLAY unset and supported isolated XDG config, state,
cache, data and TMPDIR. Window identity `_NET_WM_PID` matched application PID
1712582. The disposable two-second 1MHz I/Q WAVE starts at
`2026-11-23T23:59:59.900Z`. Configuration used ru-RU and dark theme. Only this
verified application window was resized to 640x600 and the official minimum
640x400. XTest supplied actual pointer and keyboard events.

| Criterion | Observed result | Evidence |
| --- | --- | --- |
| Full UTC endpoints at rest and during focus in horizontal orientation | Pass at 1280x800 and 640x400: complete date, time, comma milliseconds and Z are readable. The endpoints extend into the free lower corners, frames match Inputs, and tails still point at their original time edges. | [1280 panel](evidence/readable-horizontal-panel-1280.png), [minimum panel and focused end](evidence/readable-horizontal-panel-640.png) |
| Full UTC endpoints in vertical orientation | Pass at 1280x800 and 640x400: the measured left column shows complete timestamps without overlapping neighboring fields, units or the selection diagram. | [1280 panel](evidence/readable-vertical-panel-1280.png), [minimum panel](evidence/readable-vertical-panel-640.png) |
| Horizontal date directly before UTC | Pass: the date is at the bottom right with a clear gap before UTC. Leftmost time labels are restored. Last tick labels leave the measured date area clear, including rollover prefixes. | [Horizontal ruler](evidence/readable-horizontal-axis-1280.png), [minimum ruler](evidence/readable-horizontal-panel-640.png) |
| Preserve vertical date and frequency precision | Pass: date remains below UTC at the upper right, rollover prefixes stay on right-axis ticks, and the frequency extent can retain four digits. | [Vertical ruler and panel](evidence/readable-vertical-panel-1280.png) |
| Actual edits and unchanged high-rate drafts | Pass: pointer-focus start and enter `#1001`, then focus end and enter `#8002`, committing each. Reopen UTC panel, leave its rounded drafts unchanged with Tab, Tab, Enter, select Relative and Sample numbers, then reopen. Exact values remain `#1 001`, `#8 002`, count `7 002`. | [Rounded UTC drafts](evidence/readable-rounded-utc-drafts.png), [exact samples after no-op](evidence/readable-samples-after-noop.png) |
| Actual UTC edit and 1ms step | Pass: return to Absolute UTC/hms, pointer-focus end, replace with canonical `2026-11-24 00:00:00.001Z`, press Up. The field shows localized `2026-11-24 00:00:00,002Z`, start `2026-11-23 23:59:59,901Z`, duration `0:00,101`. The complete focused endpoint remains readable at 640x400. | [Minimum panel after step](evidence/readable-horizontal-panel-640.png) |

Initial chained keyboard attempts after resize did not establish the intended edit
and are excluded from outcome evidence. Explicit pointer focus and separate settled
interactions established the results above. These attempts did not change product
code or expected behavior.

The application exited normally with Ctrl+Q. Only the verified task-owned Xvfb
server was then stopped. Launch/display/binary/resize/cleanup records and disposable
helpers remain in `target/issue265-readable-ui/`.

All criteria scoped to this bounded run passed. No product defect remains from the
previous endpoint-clipping observation. This run does not establish native Wayland,
Windows or macOS behavior, light theme acceptance, or a separate localized-comma
paste scenario. Automated locale parsing regressions are separate evidence. Owner
manual acceptance remains outstanding.
