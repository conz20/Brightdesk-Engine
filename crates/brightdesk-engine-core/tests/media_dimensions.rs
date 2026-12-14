use brightdesk_engine_core::media_dimensions::{fit_dimensions, MediaDimensionError, PixelDimensions};

#[test]
fn fits_landscape_image_inside_square_bounds_without_distortion() {
    assert_eq!(
        fit_dimensions(4000, 3000, 800, 800).unwrap(),
        PixelDimensions { width: 800, height: 600 }
    );
}

#[test]
fn fits_portrait_image_inside_square_bounds_without_distortion() {
    assert_eq!(
        fit_dimensions(3000, 4000, 800, 800).unwrap(),
        PixelDimensions { width: 600, height: 800 }
    );
}

#[test]
fn does_not_upscale_an_image_that_already_fits() {
    assert_eq!(
        fit_dimensions(320, 240, 800, 600).unwrap(),
        PixelDimensions { width: 320, height: 240 }
    );
}

#[test]
fn fits_extremely_wide_images_inside_the_bounds() {
    assert_eq!(
        fit_dimensions(10_000, 1_000, 500, 500).unwrap(),
        PixelDimensions { width: 500, height: 50 }
    );
}

#[test]
fn rejects_zero_source_dimensions() {
    assert_eq!(
        fit_dimensions(0, 100, 100, 100),
        Err(MediaDimensionError::ZeroSourceDimension)
    );
}

#[test]
fn rejects_zero_target_bounds() {
    assert_eq!(
        fit_dimensions(100, 100, 100, 0),
        Err(MediaDimensionError::ZeroTargetBound)
    );
}

#[test]
fn handles_integer_rounding_without_exceeding_bounds() {
    let dimensions = fit_dimensions(753, 1000, 500, 500).unwrap();
    assert_eq!(dimensions.width, 377);
    assert_eq!(dimensions.height, 500);
    assert!(dimensions.width <= 500);
    assert!(dimensions.height <= 500);
}
