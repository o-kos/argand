//! Domain types shared by every part of argand.
//!
//! This crate knows about signals, sample formats and render outputs. It does
//! not know about file containers, transforms or any GUI toolkit -- that
//! separation is what keeps the render seam replaceable.

pub mod adjustment;
pub mod axis;
pub mod colormap;
pub mod fmt;
pub mod frequency;
pub mod recording_time;
pub mod sample;
pub mod selection;
pub mod signal;
pub mod view;

#[cfg(any(test, feature = "testutil"))]
pub mod testutil;

pub use adjustment::Adjustment;
pub use axis::{Axis, AxisKind, LabelMeasure, LabelMetrics, LabelRun, Tick};
pub use colormap::{COLORMAP_NAMES, Colormap, GRADIENT_SIZE, Gradient, gradient_index};
pub use fmt::{format_bytes, format_duration, format_hz, format_samples};
pub use recording_time::RecordingTime;
pub use sample::{Domain, ParseSampleTypeError, SAMPLE_TYPE_TOKENS, SampleFormat, SampleType};
pub use selection::{FrequencyBand, SampleSpan, Selection};
pub use signal::{AccessPattern, SampleRange, SampleSource, SignalMeta, SourceError};
pub use view::{DbGrid, Psd, SpectrogramImage, SpectrumPeak, WaveformEnvelope};
