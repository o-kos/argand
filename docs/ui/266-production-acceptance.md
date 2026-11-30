# Vertical ruler production acceptance

## Owner feedback supersedes affected appearance claims

After this run, the owner rejected unequal ruler thickness, inconsistent caption
containment, insufficient date-to-UTC separation, rotated-text readability and
R/A control alignment/overlap. The earlier table records what was observed during
that run, not current owner acceptance. These appearance criteria are reopened in
the active plan. Supported16px minimap reproduction also exposes actual control
overflow that the earlier default-size evidence did not cover. Historical gate
and source-review results remain attached to their exact revision.

## Recorded identity and scope

This is production application evidence for the local Issue 266 integration, not
the earlier HTML simulation or disposable raster proof. The source base is
`6b90c052460bc3eb329ed305ed70f9913b1bd4da`, with the committed Class A plan at
`eb5bc7625f03a815a3ac608665a0cc6952ffa11e` and the exact local source snapshot in
the external R1 packet. Its patch SHA-256 is
`877318045517e3ed054239db9268452a837dcbe12afdf29d3ebfe4432b50a5e9`.
The demonstrated workspace-local release binary SHA-256 is
`6ce73b1618259bb7e178f7aca922dcf5c5bb15b7c0f0b663aa3f6b0d187fd25c`.
No product code changed between the gate, final build and these captures.

The installed Rust 1.98.1 and immutable GPUI Kit 0.9.1 SDK/backend graph were
preserved. `cargo fmt --all --check`, workspace/all-target Clippy with `-D warnings`
and all 991 workspace tests passed. `cargo build --release --locked` completed
successfully afterward, last. Raw logs and full source manifests accompany R1.

## Isolated native procedure

Only the task-owned Xvfb display :167 was used, with verified process identity and
readiness, no Wayland display and unique supported XDG config/state/cache/data/tmp
directories per case. The disposable 1 MHz complex WAVE has two million samples,
a 100 MHz RF reference and start `2026-11-23T23:59:59.900Z`. The locale is ru-RU.
Cases use the locked backend's supported `GPUI_X11_SCALE_FACTOR` values 1, 1.25
and 1.5. Native xwininfo dimensions are respectively 640×400, 800×500 and 960×600
for the logical minimum. The 125% wide case is 1600×1000 for logical1280×800.
The final normal quit also saved logical640×400 in the session.

Input uses XTest with distinct 120 ms press/release events. Initial focus and
batched trigger attempts were discarded. Settled selection interaction uses
Ctrl+E to reopen the panel after Enter. Clicks outside on the plot change the
selection and are not used to dismiss the panel in the accepted no-op sequence.

## Observed outcomes

| Scenario | Result and evidence |
| --- | --- |
| Dark100%,1280×800, both orientations | −90° complete runs, including date/unit; upright horizontal ruler/date before UTC and corner control. [Frequency](266-vertical-labels/evidence/01-dark100-horizontal1280.png), [UTC](266-vertical-labels/evidence/02-dark100-vertical1280.png). |
| Dark100%,640×400, relative negative frequency and UTC rollover | Both rulers/context fit. Long rollover prefixes reduce label density rather than overlap. One UTC label remains at the full2s view. [Vertical](266-vertical-labels/evidence/03-dark100-vertical640.png), [horizontal](266-vertical-labels/evidence/04-dark100-horizontal640.png). |
| Exact samples and unchanged rounded UTC drafts | Enter `#1001` start and `#8002` inclusive end, reopening with Ctrl+E between commits. Rounded UTC fields show `.901` and `.908`. Leave drafts unchanged with Tab/Tab/Enter, switch Relative/Samples, reopen: exact `#1 001`, `#8 002`, count7002 survive. [UTC drafts](266-vertical-labels/evidence/06-dark100-rounded-drafts.png), [samples](266-vertical-labels/evidence/07-dark100-exact-after-noop.png). |
| Canonical UTC edit and stepping | Return to Absolute, replace end with `2026-11-24 00:00:00.001Z`, press Up then Enter, reopen: localized end `2026-11-24 00:00:00,002Z`. Start remains rounded `.901`; inclusive sample count100999. Fields and badges remain upright and fully readable. [Step](266-vertical-labels/evidence/08-dark100-utc-step.png). |
| Light125%, minimum and wide | Both minimum orientations and wide vertical UTC retain readable direction/context, no clipping and upright corner controls. [Minimum UTC](266-vertical-labels/evidence/09-light125-vertical640.png), [minimum frequency](266-vertical-labels/evidence/10-light125-horizontal640.png), [wide](266-vertical-labels/evidence/11-light125-vertical1280.png). |
| Dark150%, minimum, zoom and pan | Full view retains a rollover label. Time zoom produces two shorter labels; wheel pan moves the view with spacing/context clearance retained. Further zoom shows comma three-digit fractions. [Full](266-vertical-labels/evidence/12-dark150-vertical640.png), [zoom](266-vertical-labels/evidence/13-dark150-vertical-zoom.png), [pan](266-vertical-labels/evidence/14-dark150-vertical-pan.png), [milliseconds](266-vertical-labels/evidence/17-dark150-vertical-fraction3.png), [horizontal](266-vertical-labels/evidence/16-dark150-horizontal640.png). |

## Resources and limits

Actual cache-path tests establish unchanged-batch reuse, invalidated captured-batch
rejection, pending-capacity backpressure/retry and originating-window two-frame
release. The boundary trace admits1MiB active +1MiB stale +2MiB pending at4MiB,
rejects one additional byte, and the actual-path test retains1MiB pending through
the first callback then releases it after the intervening rendered frame. These
are test-path observations, not production allocation counters.

Production external idle observations at150% each measured6 CPU ticks over3s
at100ticks/s (about2% of one core), with unchanged resident pages in each sample.
No runaway repaint behavior or ruler diagnostics appeared. This does not prove
zero raster calls or zero allocations in the production process. The earlier
fixed-state proof and current cache tests establish reuse separately. User pan,
zoom and orientation can legitimately change analysis geometry and request analysis;
label-only cache publication uses a distinct event path and its test preserves the
spectral snapshot. No permanent monitoring/instrumentation was added.

All captures were visually inspected. This bounded matrix is not every combination
of scale/theme/format. Native Windows/macOS rendering and the owner's own manual
acceptance remain unverified. The image/text shader edge difference documented by
the earlier proof remains and was subsequently rejected by the owner; no guessed gamma correction is applied. No toolkit,
font loader or dependency graph was changed.

The final application exited normally with Ctrl+Q; earlier two task applications
were stopped by verified task-only SIGTERM. The task Xvfb was then terminated.
Raw logs, geometry, isolated-state manifests, helpers, idle observations and cleanup
record are preserved under ignored `target/issue266-production-ui/` and copied to
the external evidence packet. No desktop session or owner configuration was used.
No push or remote PR update is authorized.

Independent R1 source and native-evidence review by the assigned `gpt-6.1-sol`
high reviewer completed with no substantive findings or declines. Coordinator
assessment covered the exact source, resource/geometry invariants and native
evidence. This permits a local implementation commit, not remote publication or
completion of owner/platform acceptance.
