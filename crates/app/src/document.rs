//! One open file, and everything the window says about it.
//!
//! A document is where the file came from, how it was opened, what it turned
//! out to be, and the last analysis produced for it. Everything the window
//! draws hangs off this rather than off the shell, so the sequence a file goes
//! through -- opening, analysing, shown, or failed -- is one state machine in
//! [`Document::apply`] that can be driven without a thread or a toolkit.
//!
//! The samples themselves are not here. They belong to the thread in
//! [`crate::analysis`], which is the only thing that ever touches them.

use std::path::PathBuf;
use std::time::Duration;

use argand_core::{SampleFormat, SampleType, SignalMeta};
use argand_dsp::Analysis;
use argand_io::OpenHints;

use crate::analysis::{FileInfo, Update};
use crate::numbers;
use crate::settings::DisplayedRange;

fn format_hz(value: f64) -> String {
    numbers::text(&argand_core::format_hz(value))
}
fn format_duration(value: f64) -> String {
    numbers::text(&argand_core::format_duration(value))
}

/// Where a document came from, and how it was read.
///
/// These two together are what it takes to open the same file the same way
/// again, which is what the recent list has to remember: a headerless capture
/// is not openable at all without the hints it was opened with the first time.
#[derive(Debug, Clone)]
pub struct Origin {
    pub path: PathBuf,
    pub hints: OpenHints,
}

impl Origin {
    /// A file opened on whatever it says about itself.
    ///
    /// What a menu and a drop can offer: a path and nothing else. A headerless
    /// capture opened this way fails and says what it needs, which is why the
    /// recent list remembers hints.
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            hints: OpenHints::default(),
        }
    }

    /// The name to put in a title bar or a recent list.
    ///
    /// The whole path is what identifies the file, and the whole path is also
    /// what nobody can read at a glance.
    pub fn name(&self) -> String {
        self.path
            .file_name()
            .unwrap_or(self.path.as_os_str())
            .to_string_lossy()
            .into_owned()
    }
}

/// Where a document is in the sequence open, analyse, show.
///
/// The picture on screen and this are deliberately independent: a re-analysis
/// puts the document back into [`Status::Analyzing`] while the previous
/// picture is still up, because a window that blanks itself on every settings change is
/// harder to use than one that shows a slightly stale spectrogram.
/// The status and requested range of a document, carried across a new reader of the same samples.
#[derive(Debug, Clone)]
pub struct Shown {
    status: Status,
    requested_range: Option<argand_core::SampleRange>,
}

impl Shown {
    /// Whether the picture shown was finished, so nothing more needs to be asked for.
    pub const fn is_ready(&self) -> bool {
        matches!(self.status, Status::Ready { .. })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    /// Reading the header, and the level scan a normalized capture needs.
    Opening,
    /// A transform is running. `total` is zero until the first report.
    Analyzing { done: u64, total: u64 },
    /// What is on screen is current.
    Ready { elapsed: Duration },
    /// Nothing came of it, and this is what to tell the person.
    Failed(String),
}

impl Status {
    pub fn presentation(&self, dismissed: bool) -> Option<(String, Option<MetadataHint>)> {
        if dismissed && matches!(self, Self::Ready { .. }) {
            return None;
        }
        Some((self.message(), self.hint()))
    }

    pub fn hint(&self) -> Option<MetadataHint> {
        let Self::Ready { elapsed } = self else {
            return None;
        };
        Some(MetadataHint::new(
            "Analysis time",
            numbers::text(&format!("{:.3} s", elapsed.as_secs_f64())),
            "Includes sample reading, transforms and image preparation, excluding file opening and window drawing",
        ))
    }

    /// What the status bar says about the work, as opposed to the file.
    ///
    /// A failure is named rather than quoted here: the reason can be a
    /// sentence with a path in it, and the status bar is one line at the foot
    /// of the window. Whatever went wrong is shown in full where the picture
    /// would have been.
    pub fn message(&self) -> String {
        match self {
            Self::Opening => "opening...".to_owned(),
            Self::Analyzing { done, total } => match percent(*done, *total) {
                Some(percent) => format!("analysing... {}%", numbers::number(percent)),
                None => "analysing...".to_owned(),
            },
            Self::Ready { elapsed } => {
                format!("ready in {}", format_duration(elapsed.as_secs_f64()))
            }
            Self::Failed(_) => "cannot be read".to_owned(),
        }
    }
}

/// How far a transform has got, or `None` before it has said.
///
/// The total arrives with the first report rather than in advance, so a run
/// that has not reported yet has no fraction to show -- and one that reports a
/// total of zero has nothing to divide by.
fn percent(done: u64, total: u64) -> Option<u64> {
    (total > 0).then(|| (done.min(total) * 100) / total)
}

/// What the window has to do about an update, beyond drawing again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// Only what the status bar says has changed.
    Status,
    /// The file's own description arrived, so a request can now be built for
    /// it: the span to analyse is the length it just reported.
    Opened,
    /// A new picture replaced whatever was on screen.
    Analysis,
}

/// The column of a picture spanning `t0` to `t1` that showed each column's samples before an edit.
fn source_columns(
    t0: f64,
    t1: f64,
    width: usize,
    rate: f64,
    before: impl Fn(u64) -> Option<u64>,
) -> Vec<Option<usize>> {
    let span = t1 - t0;
    (0..width)
        .map(|column| {
            let time = t0 + (column as f64 + 0.5) / width as f64 * span;
            let sample = (time * rate).floor();
            if !(sample >= 0.0 && span > 0.0) {
                return None;
            }
            let old = before(sample as u64)?;
            let position = ((old as f64 + 0.5) / rate - t0) / span * width as f64;
            (0.0..width as f64)
                .contains(&position)
                .then_some(position as usize)
        })
        .collect()
}

struct AnalysisSnapshot {
    result: Box<Analysis>,
    range: DisplayedRange,
}

impl AnalysisSnapshot {
    fn new(result: Box<Analysis>) -> Self {
        let range = DisplayedRange::from_analysis(&result);
        Self { result, range }
    }
}

/// Seven significant figures for measurements; editable frequencies keep full precision.
fn amplitude(value: f64) -> String {
    let magnitude = value.abs();
    if magnitude >= 1e7 || (magnitude > 0. && magnitude < 1e-4) {
        return numbers::number(format!("{value:.6e}"));
    }
    let decimals = if magnitude == 0. {
        0
    } else {
        (6. - magnitude.log10().floor()).max(0.) as usize
    };
    let value = format!("{value:.decimals$}");
    let value = if value.contains('.') {
        value.trim_end_matches('0').trim_end_matches('.')
    } else {
        &value
    };
    numbers::number(value)
}

/// One open file.
pub struct Document {
    frequency_unit: Option<argand_core::frequency::FrequencyUnit>,
    origin: Origin,
    /// What the file says about itself, once it has been opened.
    meta: Option<SignalMeta>,
    /// The last analysis produced for it, kept across a re-analysis so the
    /// window has something to draw while the next one runs.
    analysis: Option<AnalysisSnapshot>,
    requested_range: Option<argand_core::SampleRange>,
    status: Status,
    file_info: FileInfo,
    statistics: Option<Result<crate::sample_statistics::Metrics, String>>,
    minimap_error: Option<String>,
    /// Set once a file the capture reads is no longer the one opened, naming it when known.
    changed: Option<Option<std::path::PathBuf>>,
}

impl Document {
    pub fn set_frequency_unit(&mut self, unit: argand_core::frequency::FrequencyUnit) {
        self.frequency_unit = Some(unit);
    }

    fn frequency_text(&self, value: f64) -> String {
        match self.frequency_unit {
            Some(unit) => numbers::text(
                &argand_core::frequency::FrequencyFormat::exact(unit, value).with_unit(value),
            ),
            None => format_hz(value),
        }
    }

    /// A document for a file whose thread has been started but has not
    /// reported yet.
    pub fn opening(origin: Origin) -> Self {
        Self {
            frequency_unit: None,
            origin,
            meta: None,
            analysis: None,
            requested_range: None,
            status: Status::Opening,
            file_info: FileInfo::default(),
            statistics: None,
            minimap_error: None,
            changed: None,
        }
    }

    /// Whether a file the capture reads changed on disk since it was opened.
    pub fn is_changed(&self) -> bool {
        self.changed.is_some()
    }

    /// The file that changed on disk, when it is known which one.
    pub fn changed_file(&self) -> Option<&std::path::Path> {
        self.changed.as_ref()?.as_deref()
    }

    /// Note that a file changed on disk, `path` when known; a file named later names it.
    pub fn mark_changed(&mut self, path: Option<std::path::PathBuf>) {
        if !matches!(self.changed, Some(Some(_))) {
            self.changed = Some(path);
        }
    }

    /// Forget a change to files the capture no longer reads.
    pub fn clear_changed(&mut self) {
        self.changed = None;
    }

    /// Note a failed read, remembering the file when the failure says it changed on disk.
    pub fn note_failure(&mut self, error: &anyhow::Error) {
        if let Some(path) = crate::disk_change::changed_file(error) {
            self.mark_changed(path);
        }
    }

    /// Name the file the same samples are now read from, a saved copy of them.
    pub fn set_origin(&mut self, origin: Origin) {
        self.origin = origin;
    }

    pub const fn origin(&self) -> &Origin {
        &self.origin
    }

    pub const fn meta(&self) -> Option<&SignalMeta> {
        self.meta.as_ref()
    }

    /// The file's stamp as the analysis thread took it when it opened the file.
    pub fn stamp(&self) -> Option<argand_io::write::SourceStamp> {
        self.file_info.stamp
    }

    /// Creation timestamp captured from the stable opened source.
    pub fn created(&self) -> Option<argand_core::RecordingTime> {
        self.file_info.created
    }

    /// How the file's reader maps read values back to stored ones, as `value * factor + offset`.
    pub fn sample_units(&self) -> Option<(f64, f64)> {
        self.file_info.sample_units
    }

    /// Move the picture's columns to where an edit put their samples, emptying the columns of samples it never showed.
    ///
    /// `before` answers where the version pictured held a sample of the current one.
    pub fn follow_edit(&mut self, before: impl Fn(u64) -> Option<u64>) {
        let Some(rate) = self.meta.as_ref().map(|meta| meta.sample_rate) else {
            return;
        };
        let Some(snapshot) = &mut self.analysis else {
            return;
        };
        let analysis = &mut snapshot.result;
        let db = &mut analysis.db;
        let columns = source_columns(db.t0, db.t1, db.width, rate, &before);
        let height = db.height;
        let mut values = vec![f32::NAN; db.values.len()];
        for (to, from) in columns.iter().enumerate() {
            let (Some(from), Some(target)) = (from, values.get_mut(to * height..(to + 1) * height))
            else {
                continue;
            };
            if let Some(source) = db.values.get(from * height..(from + 1) * height) {
                target.copy_from_slice(source);
            }
        }
        db.values = values;
        let image = &mut analysis.spectrogram;
        let columns = source_columns(image.t0, image.t1, image.width, rate, &before);
        let mut rgba = vec![0; image.rgba.len()];
        for row in 0..image.height {
            for (to, from) in columns.iter().enumerate() {
                let Some(from) = from else { continue };
                let at = |column: usize| (row * image.width + column) * 4;
                if let (Some(target), Some(source)) = (
                    rgba.get_mut(at(to)..at(to) + 4),
                    image.rgba.get(at(*from)..at(*from) + 4),
                ) {
                    target.copy_from_slice(source);
                }
            }
        }
        image.rgba = rgba;
        analysis.waveform = None;
    }

    /// What the window shows of the work on the file, to keep while the same samples are read from a new one.
    pub fn shown(&self) -> Shown {
        Shown {
            status: self.status.clone(),
            requested_range: self.requested_range,
        }
    }

    /// Show again what was shown before the same samples were read from a new file.
    pub fn keep_shown(&mut self, shown: Shown) {
        self.status = shown.status;
        self.requested_range = shown.requested_range;
    }

    /// Follow an edit that made the capture this long.
    pub fn set_len(&mut self, len: u64) {
        if let Some(meta) = &mut self.meta {
            meta.len_samples = len;
        }
    }

    /// Rebase a retained picture when the same samples acquire a new file reference.
    pub fn shift_frequency_basis(&mut self, offset: f64) {
        let Some(snapshot) = self.analysis.as_mut() else {
            return;
        };
        let result = &mut snapshot.result;
        result.db.f0 += offset;
        result.db.f1 += offset;
        result.spectrogram.f0 += offset;
        result.spectrogram.f1 += offset;
    }

    pub fn analysis(&self) -> Option<&Analysis> {
        self.analysis
            .as_ref()
            .map(|snapshot| snapshot.result.as_ref())
    }

    pub(crate) fn displayed_range(&self) -> Option<DisplayedRange> {
        self.analysis.as_ref().map(|snapshot| snapshot.range)
    }

    /// Set before the worker request; the shell rejects obsolete generations
    /// before applying their replies, so the accepted result has this range.
    pub fn requested_range(&mut self, range: argand_core::SampleRange) {
        self.requested_range = Some(range);
    }

    pub const fn status(&self) -> &Status {
        &self.status
    }

    /// Fold one update from the analysis thread into the document.
    ///
    /// This is the whole sequence a file goes through, in one place and with
    /// no toolkit in sight, so what the window shows at each step is decided
    /// here and merely drawn there.
    pub fn apply(&mut self, update: Update) -> Effect {
        match update {
            Update::Opened(meta, info) => {
                self.file_info = info;
                self.requested_range = Some(argand_core::SampleRange::new(0, meta.len_samples));
                self.meta = Some(*meta);
                // Nothing has been asked for yet; the window builds the first
                // request from the length this update just brought.
                self.status = Status::Analyzing { done: 0, total: 0 };
                Effect::Opened
            }
            Update::Progress { done, total } => {
                self.status = Status::Analyzing { done, total };
                Effect::Status
            }
            Update::Snapshot { analysis, coverage } => {
                self.analysis = Some(AnalysisSnapshot::new(analysis));
                self.status = Status::Analyzing {
                    done: coverage.refined_columns as u64,
                    total: coverage.width as u64,
                };
                Effect::Analysis
            }
            Update::Ready { analysis, elapsed } => {
                self.analysis = Some(AnalysisSnapshot::new(analysis));
                self.status = Status::Ready { elapsed };
                Effect::Analysis
            }
            Update::Failed(error) => {
                self.note_failure(&error);
                // The chain, because the outer message names the step and the
                // inner one says what actually went wrong.
                self.status = Status::Failed(format!("{error:#}"));
                Effect::Status
            }
        }
    }

    pub fn minimap_ready(&mut self, _snapshot: &crate::minimap::Snapshot) {
        self.minimap_error = None;
    }

    pub fn minimap_failed(&mut self, error: String) {
        self.minimap_error = Some(error);
        self.set_statistics(Some(Err("Unavailable".into())));
    }

    pub fn file_summary(&self) -> Option<MetadataField> {
        self.file_summary_for_container(None)
    }

    pub fn file_summary_for_container(&self, container: Option<&str>) -> Option<MetadataField> {
        let meta = self.meta()?;
        let value = format!(
            "{} · {} {} · {} · {}",
            container.unwrap_or(meta.container),
            if meta.is_iq() { "iq" } else { "real" },
            meta.sample_type.format.as_str(),
            self.frequency_text(meta.sample_rate),
            compact_capture_duration(meta.duration_seconds())
        );
        let mut rows = self
            .summary()?
            .into_iter()
            .map(|field| {
                let label = match field.hint.title {
                    "File container type" => "Container",
                    "Samples format" => "Sample format",
                    "Signal sample rate" => "Sample rate",
                    "Signal duration" => "Duration",
                    _ => "Reference frequency",
                };
                (label.to_owned(), field.hint.value)
            })
            .collect::<Vec<_>>();
        if let Some(start) = meta.recording_start {
            rows.push((
                "Recording start UTC".into(),
                crate::numbers::current().utc(start, 3),
            ));
        }
        rows.push((
            "Total samples".into(),
            group_integer(&meta.len_samples.to_string()),
        ));
        rows.push((
            "File size".into(),
            self.file_info
                .bytes
                .map_or_else(|| "Unavailable".into(), file_size),
        ));
        let values = match &self.statistics {
            Some(Ok(metrics)) => (amplitude(metrics.peak), amplitude(metrics.rms)),
            Some(Err(error)) => (error.clone(), error.clone()),
            None => ("Calculating…".into(), "Calculating…".into()),
        };
        rows.push(("Peak".into(), values.0));
        rows.push(("RMS".into(), values.1));
        if let Some(error) = &self.minimap_error {
            rows.push(("Waveform unavailable".into(), error.clone()));
        }
        let value_text = rows
            .iter()
            .map(|(label, value)| format!("{label}: {value}"))
            .collect::<Vec<_>>()
            .join("\n");
        Some(MetadataField::new(
            value,
            MetadataHint {
                rows,
                ..MetadataHint::new(
                    "File details",
                    value_text,
                    if meta.is_iq() {
                        "Rate and count refer to I/Q pairs; Peak and RMS use centered stored amplitude"
                    } else {
                        "Peak and RMS include current capture gain in centered stored amplitude"
                    },
                )
            },
        ))
    }

    pub fn set_statistics(
        &mut self,
        statistics: Option<Result<crate::sample_statistics::Metrics, String>>,
    ) {
        self.statistics = statistics;
    }

    pub fn summary(&self) -> Option<Vec<MetadataField>> {
        let meta = self.meta.as_ref()?;
        let domain = if meta.is_iq() { "iq" } else { "real" };
        let mut fields = vec![
            MetadataField::new(meta.container, MetadataHint::container(meta.container)),
            MetadataField::new(
                format!("{domain} · {}", meta.sample_type.format.as_str()),
                MetadataHint::samples(meta.sample_type),
            ),
            MetadataField::new(
                self.frequency_text(meta.sample_rate),
                MetadataHint::new(
                    "Signal sample rate",
                    self.frequency_text(meta.sample_rate),
                    if meta.is_iq() {
                        "The rate counts I/Q pairs per second"
                    } else {
                        "The rate counts real samples per second"
                    },
                ),
            ),
            MetadataField::new(
                compact_capture_duration(meta.duration_seconds()),
                MetadataHint::new(
                    "Signal duration",
                    capture_duration(meta.duration_seconds()),
                    "hms.ms",
                ),
            ),
        ];
        if let Some(reference) = self.file_info.declared_reference_freq {
            fields.push(MetadataField::new(
                self.frequency_text(reference),
                MetadataHint::new(
                    "Signal reference frequency",
                    self.frequency_text(reference),
                    "This is the frequency represented by zero in the baseband signal",
                ),
            ));
        }
        Some(fields)
    }
}

pub struct MetadataField {
    pub value: String,
    pub hint: MetadataHint,
}

impl MetadataField {
    fn new(value: impl Into<String>, hint: MetadataHint) -> Self {
        Self {
            value: value.into(),
            hint,
        }
    }
}

#[derive(Clone)]
pub struct MetadataHint {
    pub title: &'static str,
    pub value: String,
    pub explanation: String,
    pub rows: Vec<(String, String)>,
}

impl MetadataHint {
    fn new(title: &'static str, value: impl Into<String>, explanation: impl Into<String>) -> Self {
        Self {
            title,
            value: value.into(),
            explanation: explanation.into(),
            rows: Vec::new(),
        }
    }

    fn container(container: &str) -> Self {
        let explanation = match container {
            "wav" => "The WAVE container stores samples and their format metadata",
            "rf64" => "The RF64 container extends WAVE for captures larger than 4 GiB",
            "bw64" => "The BW64 container extends broadcast WAVE for captures larger than 4 GiB",
            "flac" => "The FLAC container compresses samples losslessly and stores their format",
            "raw" => "Headerless samples use the format and rate supplied when opening the file",
            _ => "The container defines how samples and metadata are stored in the file",
        };
        Self::new(
            "File container type",
            container,
            explanation.replace("4 GiB", &numbers::text("4 GiB")),
        )
    }

    fn samples(sample_type: SampleType) -> Self {
        let (domain, explanation) = if sample_type.is_iq() {
            ("iq", "Each sample stores interleaved I and Q components")
        } else {
            ("real", "Each sample stores one scalar value")
        };
        let storage = match sample_type.format {
            SampleFormat::U8 => "unsigned 8-bit integers, with zero stored as 128",
            SampleFormat::I16 => "signed 16-bit integers",
            SampleFormat::I24 => "signed 24-bit integers",
            SampleFormat::I32 => "signed 32-bit integers",
            SampleFormat::F32 => "32-bit floating point with nominal full scale -1 to +1",
            SampleFormat::F16x8 => "32-bit floating point with arbitrary scale (CoolEdit 16x8)",
        };
        Self::new(
            "Samples format",
            format!("{domain} · {}", sample_type.format.as_str()),
            format!("{explanation} as {}", numbers::text(storage)),
        )
    }
}

fn duration_millis(seconds: f64) -> u64 {
    (seconds * 1000.0).round() as u64
}

fn capture_duration(seconds: f64) -> String {
    let millis = duration_millis(seconds);
    numbers::clock(&format!(
        "{}:{:02}:{:02}.{:03}",
        millis / 3_600_000,
        millis / 60_000 % 60,
        millis / 1000 % 60,
        millis % 1000
    ))
}

fn compact_capture_duration(seconds: f64) -> String {
    let millis = duration_millis(seconds);
    let hours = millis / 3_600_000;
    let minutes = millis / 60_000 % 60;
    let seconds = millis / 1000 % 60;
    let fraction = millis % 1000;
    let hours = if hours > 0 {
        format!("{hours}h")
    } else {
        String::new()
    };
    let minutes = if minutes > 0 {
        format!("{minutes}m")
    } else {
        String::new()
    };
    let seconds = match (seconds, fraction) {
        (_, 1..) => {
            format!("{seconds}.{fraction:03}")
                .trim_end_matches('0')
                .to_owned()
                + "s"
        }
        (0, 0) if millis > 0 => String::new(),
        _ => format!("{seconds}s"),
    };
    numbers::text(&format!("{hours}{minutes}{seconds}"))
}

fn group_integer(value: &str) -> String {
    numbers::number(value)
}

fn file_size(bytes: u64) -> String {
    let exact = group_integer(&bytes.to_string());
    let (divisor, unit) = match bytes {
        n if n >= 1 << 30 => ((1u64 << 30) as f64, "GiB"),
        n if n >= 1 << 20 => ((1u64 << 20) as f64, "MiB"),
        n if n >= 1 << 10 => ((1u64 << 10) as f64, "KiB"),
        _ => return format!("{exact} B"),
    };
    format!(
        "{} {unit} · {exact} B",
        numbers::number(format!("{:.2}", bytes as f64 / divisor))
    )
}

#[cfg(test)]
#[path = "document_test.rs"]
mod tests;
