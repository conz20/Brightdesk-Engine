//! Aspect-preserving output dimension planning for local media previews.
//!
//! This module plans pixel dimensions only. It does not inspect, decode, resize,
//! encode or write image data. Callers must validate source bytes and decoded
//! pixel limits with a format-aware local media pipeline before allocation.
//!
//! The fit calculation is adapted from an upstream aspect-preserving resize
//! helper. Attribution and the selected MIT licence are recorded in
//! THIRD_PARTY_NOTICES.md.

use std::error::Error;
use std::fmt;

/// Pixel dimensions selected for an output preview.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PixelDimensions {
    pub width: u32,
    pub height: u32,
}

/// Invalid source or target dimensions supplied to fit_dimensions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MediaDimensionError {
    ZeroSourceDimension,
    ZeroTargetBound,
}

impl fmt::Display for MediaDimensionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::ZeroSourceDimension => "source image dimensions must be greater than zero",
            Self::ZeroTargetBound => "target image bounds must be greater than zero",
        };
        formatter.write_str(message)
    }
}

impl Error for MediaDimensionError {}

/// Calculates dimensions that fit a source image inside a target bounding box.
///
/// The complete source image is retained: the aspect ratio is preserved as
/// closely as integer pixel dimensions permit, and neither output dimension
/// exceeds its corresponding bound. Images that already fit are returned
/// unchanged; this function never upscales.
///
/// This function performs dimension arithmetic only. It does not decode image
/// bytes or enforce a maximum decoded-pixel count.
pub fn fit_dimensions(
    source_width: u32,
    source_height: u32,
    max_width: u32,
    max_height: u32,
) -> Result<PixelDimensions, MediaDimensionError> {
    if source_width == 0 || source_height == 0 {
        return Err(MediaDimensionError::ZeroSourceDimension);
    }
    if max_width == 0 || max_height == 0 {
        return Err(MediaDimensionError::ZeroTargetBound);
    }

    if source_width <= max_width && source_height <= max_height {
        return Ok(PixelDimensions {
            width: source_width,
            height: source_height,
        });
    }

    // Compare scale factors without floating-point rounding.
    let width_limited = u128::from(max_width) * u128::from(source_height)
        <= u128::from(max_height) * u128::from(source_width);

    let dimensions = if width_limited {
        PixelDimensions {
            width: max_width,
            height: round_ratio(
                u128::from(source_height) * u128::from(max_width),
                u128::from(source_width),
            )
            .min(max_height)
            .max(1),
        }
    } else {
        PixelDimensions {
            width: round_ratio(
                u128::from(source_width) * u128::from(max_height),
                u128::from(source_height),
            )
            .min(max_width)
            .max(1),
            height: max_height,
        }
    };

    Ok(dimensions)
}

fn round_ratio(numerator: u128, denominator: u128) -> u32 {
    // The caller validates non-zero source dimensions and target bounds.
    let rounded = (numerator + denominator / 2) / denominator;
    rounded.clamp(1, u128::from(u32::MAX)) as u32
}
