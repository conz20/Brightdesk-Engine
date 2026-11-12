//! Platform-neutral audio data types shared by Brightdesk desktop products.
//!
//! This crate validates normalized f32 PCM samples in interleaved buffers. It
//! does not access audio devices, encode or decode files, perform network
//! requests, or load voice models. Those responsibilities belong in separately
//! reviewed adapters and product features.

use std::error::Error;
use std::fmt;

pub const MIN_SAMPLE_RATE_HZ: u32 = 8_000;
pub const MAX_SAMPLE_RATE_HZ: u32 = 192_000;
pub const MAX_CHANNELS: u16 = 8;

/// A validated PCM sample format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AudioFormat {
    sample_rate_hz: u32,
    channels: u16,
}

impl AudioFormat {
    /// Creates a format for common speech and consumer-audio sample rates.
    ///
    /// The supported range is 8,000–192,000 samples per second and one to
    /// eight interleaved channels.
    pub fn new(sample_rate_hz: u32, channels: u16) -> Result<Self, AudioFormatError> {
        if !(MIN_SAMPLE_RATE_HZ..=MAX_SAMPLE_RATE_HZ).contains(&sample_rate_hz) {
            return Err(AudioFormatError::SampleRateOutOfRange { sample_rate_hz });
        }

        if !(1..=MAX_CHANNELS).contains(&channels) {
            return Err(AudioFormatError::ChannelCountOutOfRange { channels });
        }

        Ok(Self {
            sample_rate_hz,
            channels,
        })
    }

    pub const fn sample_rate_hz(self) -> u32 {
        self.sample_rate_hz
    }

    pub const fn channels(self) -> u16 {
        self.channels
    }
}

/// An invalid sample rate or channel count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioFormatError {
    SampleRateOutOfRange { sample_rate_hz: u32 },
    ChannelCountOutOfRange { channels: u16 },
}

impl fmt::Display for AudioFormatError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SampleRateOutOfRange { sample_rate_hz } => write!(
                formatter,
                "sample rate must be between {MIN_SAMPLE_RATE_HZ} and {MAX_SAMPLE_RATE_HZ} Hz; received {sample_rate_hz} Hz"
            ),
            Self::ChannelCountOutOfRange { channels } => write!(
                formatter,
                "channel count must be between 1 and {MAX_CHANNELS}; received {channels}"
            ),
        }
    }
}

impl Error for AudioFormatError {}

/// A validated, interleaved buffer of normalized linear PCM samples.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioBuffer {
    format: AudioFormat,
    interleaved_samples: Vec<f32>,
}

impl AudioBuffer {
    /// Creates an audio buffer after checking frame alignment and sample values.
    ///
    /// Samples must be finite and in the inclusive range [-1.0, 1.0].
    /// An empty buffer is valid and can represent an empty stream boundary.
    pub fn new(
        format: AudioFormat,
        interleaved_samples: Vec<f32>,
    ) -> Result<Self, AudioBufferError> {
        let channels = usize::from(format.channels());

        if !interleaved_samples.len().is_multiple_of(channels) {
            return Err(AudioBufferError::MisalignedSampleCount {
                sample_count: interleaved_samples.len(),
                channels: format.channels(),
            });
        }

        for (index, sample) in interleaved_samples.iter().copied().enumerate() {
            if !sample.is_finite() {
                return Err(AudioBufferError::NonFiniteSample { index });
            }

            if !(-1.0..=1.0).contains(&sample) {
                return Err(AudioBufferError::SampleOutOfRange {
                    index,
                    value: sample,
                });
            }
        }

        Ok(Self {
            format,
            interleaved_samples,
        })
    }

    pub const fn format(&self) -> AudioFormat {
        self.format
    }

    pub fn interleaved_samples(&self) -> &[f32] {
        &self.interleaved_samples
    }

    pub fn into_interleaved_samples(self) -> Vec<f32> {
        self.interleaved_samples
    }

    pub fn sample_count(&self) -> usize {
        self.interleaved_samples.len()
    }

    /// Returns the number of complete frames, where one frame contains one
    /// sample for every channel.
    pub fn frame_count(&self) -> usize {
        self.interleaved_samples.len() / usize::from(self.format.channels())
    }

    pub fn duration_seconds(&self) -> f64 {
        self.frame_count() as f64 / f64::from(self.format.sample_rate_hz())
    }
}

/// An invalid PCM buffer.
#[derive(Debug, Clone, PartialEq)]
pub enum AudioBufferError {
    MisalignedSampleCount { sample_count: usize, channels: u16 },
    NonFiniteSample { index: usize },
    SampleOutOfRange { index: usize, value: f32 },
}

impl fmt::Display for AudioBufferError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MisalignedSampleCount {
                sample_count,
                channels,
            } => write!(
                formatter,
                "{sample_count} interleaved samples do not form complete {channels}-channel frames"
            ),
            Self::NonFiniteSample { index } => {
                write!(formatter, "sample at index {index} is not finite")
            }
            Self::SampleOutOfRange { index, value } => write!(
                formatter,
                "sample at index {index} is outside the normalized PCM range [-1.0, 1.0]: {value}"
            ),
        }
    }
}

impl Error for AudioBufferError {}
