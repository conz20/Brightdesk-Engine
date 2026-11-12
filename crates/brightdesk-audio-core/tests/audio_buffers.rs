use brightdesk_audio_core::{AudioBuffer, AudioBufferError, AudioFormat, AudioFormatError};

#[test]
fn accepts_supported_sample_rates_and_channel_counts() {
    assert!(AudioFormat::new(8_000, 1).is_ok());
    assert!(AudioFormat::new(48_000, 2).is_ok());
    assert!(AudioFormat::new(192_000, 8).is_ok());
}

#[test]
fn rejects_sample_rates_outside_the_supported_range() {
    assert!(matches!(
        AudioFormat::new(7_999, 1),
        Err(AudioFormatError::SampleRateOutOfRange {
            sample_rate_hz: 7_999
        })
    ));
    assert!(matches!(
        AudioFormat::new(192_001, 1),
        Err(AudioFormatError::SampleRateOutOfRange {
            sample_rate_hz: 192_001
        })
    ));
}

#[test]
fn rejects_invalid_channel_counts() {
    assert!(matches!(
        AudioFormat::new(48_000, 0),
        Err(AudioFormatError::ChannelCountOutOfRange { channels: 0 })
    ));
    assert!(matches!(
        AudioFormat::new(48_000, 9),
        Err(AudioFormatError::ChannelCountOutOfRange { channels: 9 })
    ));
}

#[test]
fn preserves_interleaved_samples_and_reports_frame_duration() {
    let format = AudioFormat::new(48_000, 2).unwrap();
    let audio = AudioBuffer::new(format, vec![-1.0, 1.0, 0.25, -0.25]).unwrap();

    assert_eq!(audio.format(), format);
    assert_eq!(audio.sample_count(), 4);
    assert_eq!(audio.frame_count(), 2);
    assert!((audio.duration_seconds() - (2.0 / 48_000.0)).abs() < f64::EPSILON);
    assert_eq!(audio.interleaved_samples(), &[-1.0, 1.0, 0.25, -0.25]);
}

#[test]
fn accepts_empty_audio_buffers_for_stream_boundaries() {
    let format = AudioFormat::new(44_100, 1).unwrap();
    let audio = AudioBuffer::new(format, Vec::new()).unwrap();

    assert_eq!(audio.frame_count(), 0);
    assert_eq!(audio.duration_seconds(), 0.0);
}

#[test]
fn rejects_sample_counts_that_do_not_fill_complete_frames() {
    let format = AudioFormat::new(48_000, 2).unwrap();

    assert!(matches!(
        AudioBuffer::new(format, vec![0.0, 0.5, -0.5]),
        Err(AudioBufferError::MisalignedSampleCount {
            sample_count: 3,
            channels: 2
        })
    ));
}

#[test]
fn rejects_non_finite_samples() {
    let format = AudioFormat::new(48_000, 1).unwrap();

    assert!(matches!(
        AudioBuffer::new(format, vec![0.0, f32::NAN]),
        Err(AudioBufferError::NonFiniteSample { index: 1 })
    ));
    assert!(matches!(
        AudioBuffer::new(format, vec![f32::INFINITY]),
        Err(AudioBufferError::NonFiniteSample { index: 0 })
    ));
}

#[test]
fn rejects_samples_outside_normalized_pcm_range() {
    let format = AudioFormat::new(48_000, 1).unwrap();

    assert!(matches!(
        AudioBuffer::new(format, vec![1.01]),
        Err(AudioBufferError::SampleOutOfRange { index: 0, .. })
    ));
    assert!(matches!(
        AudioBuffer::new(format, vec![-1.01]),
        Err(AudioBufferError::SampleOutOfRange { index: 0, .. })
    ));
}
