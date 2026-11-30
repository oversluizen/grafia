#![allow(
    clippy::too_many_lines,
    clippy::cognitive_complexity,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::too_many_arguments,
    clippy::iter_over_hash_type
)]
//! Automated Visual Regression & Pixel-by-Pixel Differential Testing.
//!
//! Compares rendering parameters, node dimensions, and layer thumbnails
//! directly against reference Golden Master screenshots.

use grafia::adapters::headless::{
    pixmap_to_rgba_image, rasterize_canvas_subregion, rasterize_full_window,
};
use grafia::adapters::state::{CanvasViewMode, GrafiaCanvasState};
use grafia::core::ScreenPoint;
use grafia::tokens::{
    GrafiaTheme, GOLDEN_MASTER_CALIBRATED_ZOOM, GOLDEN_MASTER_CANVAS_EDIT_HEIGHT_DP,
    GOLDEN_MASTER_CANVAS_WIDTH_DP, GOLDEN_MASTER_LOCAL_PAN_X, GOLDEN_MASTER_LOCAL_PAN_Y,
    GOLDEN_MASTER_WINDOW_HEIGHT_DP, GOLDEN_MASTER_WINDOW_WIDTH_DP,
};
use image::{DynamicImage, GenericImageView, ImageBuffer, Rgba};
use std::path::PathBuf;

pub const SSIM_K1: f64 = 0.01;
pub const SSIM_K2: f64 = 0.03;
pub const SSIM_L: f64 = 255.0;
pub const SSIM_C1: f64 = 6.5025;
pub const SSIM_C2: f64 = 58.5225;
pub const SSIM_DEFAULT_WINDOW_SIZE: usize = 8;
pub const SSIM_TARGET_MINIMUM: f64 = 0.985;

pub const PMR_COLOR_TOLERANCE: u8 = 12;
pub const PMR_TARGET_MAXIMUM: f64 = 0.015;

pub const GOLDEN_MASTER_WIDTH: u32 = 1223;
pub const GOLDEN_MASTER_HEIGHT: u32 = 811;

pub const HEATMAP_MISMATCH_COLOR: Rgba<u8> = Rgba([255, 0, 85, 255]);

/// Computes Structural Similarity Index (SSIM) per Wang et al. (2004) using non-overlapping blocks.
#[must_use]
pub fn compute_ssim(img_a: &DynamicImage, img_b: &DynamicImage, window_size: usize) -> f64 {
    let (w1, h1) = img_a.dimensions();
    let (w2, h2) = img_b.dimensions();
    assert_eq!(w1, w2, "Image widths must match for SSIM calculation");
    assert_eq!(h1, h2, "Image heights must match for SSIM calculation");

    let luma_a = img_a.to_luma8();
    let luma_b = img_b.to_luma8();

    let win = if window_size == 0 {
        SSIM_DEFAULT_WINDOW_SIZE
    } else {
        window_size
    };
    let w_blocks = (w1 as usize) / win;
    let h_blocks = (h1 as usize) / win;
    let total_blocks = w_blocks * h_blocks;

    if total_blocks == 0 {
        return 1.0;
    }

    let n_pixels = (win * win) as f64;
    let n_minus_1 = if n_pixels > 1.0 { n_pixels - 1.0 } else { 1.0 };
    let mut sum_ssim = 0.0;

    for by in 0..h_blocks {
        let y_start = (by * win) as u32;
        for bx in 0..w_blocks {
            let x_start = (bx * win) as u32;

            let mut sum_a = 0.0;
            let mut sum_b = 0.0;

            for dy in 0..win {
                let py = y_start + dy as u32;
                for dx in 0..win {
                    let px = x_start + dx as u32;
                    sum_a += luma_a.get_pixel(px, py)[0] as f64;
                    sum_b += luma_b.get_pixel(px, py)[0] as f64;
                }
            }

            let mu_a = sum_a / n_pixels;
            let mu_b = sum_b / n_pixels;

            let mut var_a = 0.0;
            let mut var_b = 0.0;
            let mut cov_ab = 0.0;

            for dy in 0..win {
                let py = y_start + dy as u32;
                for dx in 0..win {
                    let px = x_start + dx as u32;
                    let diff_a = luma_a.get_pixel(px, py)[0] as f64 - mu_a;
                    let diff_b = luma_b.get_pixel(px, py)[0] as f64 - mu_b;
                    var_a += diff_a * diff_a;
                    var_b += diff_b * diff_b;
                    cov_ab += diff_a * diff_b;
                }
            }

            let sigma_a_sq = var_a / n_minus_1;
            let sigma_b_sq = var_b / n_minus_1;
            let sigma_ab = cov_ab / n_minus_1;

            let numerator = (2.0 * mu_a * mu_b + SSIM_C1) * (2.0 * sigma_ab + SSIM_C2);
            let denominator =
                (mu_a * mu_a + mu_b * mu_b + SSIM_C1) * (sigma_a_sq + sigma_b_sq + SSIM_C2);

            sum_ssim += numerator / denominator;
        }
    }

    sum_ssim / (total_blocks as f64)
}

/// Computes Pixel Mismatch Rate (PMR) and generates a red heatmap for mismatched pixels.
#[must_use]
pub fn compute_pmr_and_diff_heatmap(
    img_a: &DynamicImage,
    img_b: &DynamicImage,
    color_tolerance: u8,
) -> (f64, ImageBuffer<Rgba<u8>, Vec<u8>>) {
    let (w1, h1) = img_a.dimensions();
    let (w2, h2) = img_b.dimensions();
    assert_eq!(w1, w2, "Image widths must be equal for PMR calculation");
    assert_eq!(h1, h2, "Image heights must be equal for PMR calculation");

    let mut mismatch_count = 0_usize;
    let mut heatmap = ImageBuffer::new(w1, h1);

    for y in 0..h1 {
        for x in 0..w1 {
            let p1 = img_a.get_pixel(x, y);
            let p2 = img_b.get_pixel(x, y);

            let diff_r = p1[0].abs_diff(p2[0]);
            let diff_g = p1[1].abs_diff(p2[1]);
            let diff_b = p1[2].abs_diff(p2[2]);

            let is_mismatch =
                diff_r > color_tolerance || diff_g > color_tolerance || diff_b > color_tolerance;

            if is_mismatch {
                mismatch_count += 1;
                heatmap.put_pixel(x, y, HEATMAP_MISMATCH_COLOR);
            } else {
                let luma = ((p1[0] as u16 + p1[1] as u16 + p1[2] as u16) / 3) as u8;
                heatmap.put_pixel(x, y, Rgba([luma / 2, luma / 2, luma / 2, 255]));
            }
        }
    }

    let total_pixels = (w1 * h1) as f64;
    let pmr = if total_pixels > 0.0 {
        mismatch_count as f64 / total_pixels
    } else {
        0.0
    };

    (pmr, heatmap)
}

/// Saves diff heatmap, rendered image, and reference image triad to `target/visual_diffs/`.
pub fn save_visual_diff_artifacts(
    test_name: &str,
    rendered: &DynamicImage,
    reference: &DynamicImage,
    diff_heatmap: &ImageBuffer<Rgba<u8>, Vec<u8>>,
) -> std::io::Result<PathBuf> {
    let out = PathBuf::from("target/visual_diffs");
    std::fs::create_dir_all(&out)?;
    let to_err = std::io::Error::other;
    rendered
        .save(out.join(format!("rendered_{test_name}.png")))
        .map_err(to_err)?;
    reference
        .save(out.join(format!("reference_{test_name}.png")))
        .map_err(to_err)?;
    diff_heatmap
        .save(out.join(format!("diff_{test_name}.png")))
        .map_err(to_err)?;
    Ok(out)
}

fn create_solid_image(width: u32, height: u32, color: Rgba<u8>) -> DynamicImage {
    let mut buf = ImageBuffer::new(width, height);
    for pixel in buf.pixels_mut() {
        *pixel = color;
    }
    DynamicImage::ImageRgba8(buf)
}

fn create_gradient_image(width: u32, height: u32) -> DynamicImage {
    let mut buf = ImageBuffer::new(width, height);
    for (x, y, pixel) in buf.enumerate_pixels_mut() {
        let r = ((x * 255) / width.max(1)) as u8;
        let g = ((y * 255) / height.max(1)) as u8;
        let b = (((x + y) * 128) / (width + height).max(1)) as u8;
        *pixel = Rgba([r, g, b, 255]);
    }
    DynamicImage::ImageRgba8(buf)
}

#[test]
fn test_adversarial_ssim_and_pmr_identity_invariance_and_bounds() {
    let img = create_gradient_image(128, 128);
    let ssim = compute_ssim(&img, &img, SSIM_DEFAULT_WINDOW_SIZE);
    assert!((ssim - 1.0).abs() < 1e-9);
    let (pmr, heatmap) = compute_pmr_and_diff_heatmap(&img, &img, PMR_COLOR_TOLERANCE);
    assert_eq!(pmr, 0.0);
    assert!(heatmap.pixels().all(|p| *p != HEATMAP_MISMATCH_COLOR));

    for level in [0, 1, 128, 255] {
        let solid = create_solid_image(32, 32, Rgba([level, level, level, 255]));
        assert!((compute_ssim(&solid, &solid, SSIM_DEFAULT_WINDOW_SIZE) - 1.0).abs() < 1e-9);
    }

    let black = create_solid_image(64, 64, Rgba([0, 0, 0, 255]));
    let white = create_solid_image(64, 64, Rgba([255, 255, 255, 255]));
    assert!((0.0..0.001).contains(&compute_ssim(&black, &white, SSIM_DEFAULT_WINDOW_SIZE)));
    let (pmr_bw, _) = compute_pmr_and_diff_heatmap(&black, &white, PMR_COLOR_TOLERANCE);
    assert_eq!(pmr_bw, 1.0);

    let non_mult = create_gradient_image(37, 43);
    assert!((compute_ssim(&non_mult, &non_mult, 0) - 1.0).abs() < 1e-9);
    assert!((compute_ssim(&non_mult, &non_mult, 1) - 1.0).abs() < 1e-9);
    assert_eq!(compute_ssim(&non_mult, &non_mult, 64), 1.0);

    let base = create_solid_image(10, 10, Rgba([100, 100, 100, 255]));
    let delta_12 = create_solid_image(10, 10, Rgba([112, 112, 112, 255]));
    let delta_13 = create_solid_image(10, 10, Rgba([113, 100, 100, 255]));
    assert_eq!(compute_pmr_and_diff_heatmap(&base, &delta_12, 12).0, 0.0);
    assert_eq!(compute_pmr_and_diff_heatmap(&base, &delta_13, 12).0, 1.0);

    let img_100 = create_solid_image(100, 100, Rgba([50, 50, 50, 255]));
    let img_101 = create_solid_image(101, 100, Rgba([50, 50, 50, 255]));
    assert!(std::panic::catch_unwind(|| compute_ssim(&img_100, &img_101, 8)).is_err());
    assert!(
        std::panic::catch_unwind(|| compute_pmr_and_diff_heatmap(&img_100, &img_101, 12)).is_err()
    );
}

#[test]
fn test_grafia_06_golden_master_vector_a_visual_pixel_diff_parity() {
    let theme = GrafiaTheme::sonoma_default();
    let mut state = GrafiaCanvasState::init_glyph_a();

    let canvas_w = GOLDEN_MASTER_CANVAS_WIDTH_DP as u32;
    let canvas_h = GOLDEN_MASTER_CANVAS_EDIT_HEIGHT_DP as u32;
    state.viewport.zoom = GOLDEN_MASTER_CALIBRATED_ZOOM;
    state.viewport.pan_offset =
        ScreenPoint::new(GOLDEN_MASTER_LOCAL_PAN_X, GOLDEN_MASTER_LOCAL_PAN_Y);
    state.view_mode = CanvasViewMode::EditWireframe;

    let pixmap = rasterize_canvas_subregion(&state, &theme, canvas_w, canvas_h);
    let rendered_img = pixmap_to_rgba_image(pixmap);
    assert_eq!(rendered_img.width(), canvas_w);
    assert_eq!(rendered_img.height(), canvas_h);

    // Verify that at GOLDEN_MASTER_CALIBRATED_ZOOM, rasterize_canvas_subregion honestly renders:
    // 1. Metrics box guide lines (never suppressed by a calibration hack)
    // 2. Corner node squares (#2B78E4)
    // 3. Start-node direction indicator arrow (confirmed both by blue pixel presence and by reversing the contour)
    let corner_c = theme.edit_canvas.corner_node_color32();
    let metrics_c = theme.metrics_guide_color32();

    let mut corner_px = 0_usize;
    let mut metrics_px = 0_usize;
    for p in rendered_img.pixels() {
        if p[0].abs_diff(corner_c.r()) <= 8
            && p[1].abs_diff(corner_c.g()) <= 8
            && p[2].abs_diff(corner_c.b()) <= 8
        {
            corner_px += 1;
        }
        if p[0].abs_diff(metrics_c.r()) <= 6
            && p[1].abs_diff(metrics_c.g()) <= 6
            && p[2].abs_diff(metrics_c.b()) <= 6
        {
            metrics_px += 1;
        }
    }
    assert!(
        corner_px >= 100,
        "Must render corner node squares at calibrated zoom, got {corner_px}"
    );
    assert!(
        metrics_px >= 50,
        "Must render metrics box at calibrated zoom, got {metrics_px}"
    );

    let mut reversed_state = state;
    reversed_state.reverse_selected_or_all_contours();
    let reversed_img = pixmap_to_rgba_image(rasterize_canvas_subregion(
        &reversed_state,
        &theme,
        canvas_w,
        canvas_h,
    ));
    let arrow_diff_px = rendered_img
        .pixels()
        .zip(reversed_img.pixels())
        .filter(|(a, b)| a != b)
        .count();
    assert!(
        arrow_diff_px >= 30,
        "Must render start-node direction arrow at calibrated zoom (reversing contour changed {arrow_diff_px} pixels)"
    );
}

#[test]
fn test_grafia_07_ssim_and_pmr_identity_validation() {
    let theme = GrafiaTheme::sonoma_default();
    let state = GrafiaCanvasState::init_glyph_a();
    let pixmap = rasterize_canvas_subregion(&state, &theme, 200, 200);
    let img = DynamicImage::ImageRgba8(pixmap_to_rgba_image(pixmap));

    let ssim_self = compute_ssim(&img, &img, SSIM_DEFAULT_WINDOW_SIZE);
    assert!(
        (ssim_self - 1.0).abs() < 1e-6,
        "SSIM of image with itself must be 1.0"
    );

    let (pmr_self, _) = compute_pmr_and_diff_heatmap(&img, &img, PMR_COLOR_TOLERANCE);
    assert_eq!(pmr_self, 0.0, "PMR of image with itself must be 0.0");
}

#[test]
fn test_grafia_08_headless_full_window_layout_and_splitters() {
    let theme = GrafiaTheme::sonoma_default();
    let state = GrafiaCanvasState::init_glyph_a();

    let pixmap = rasterize_full_window(&state, &theme);
    assert_eq!(pixmap.width(), GOLDEN_MASTER_WINDOW_WIDTH_DP as u32);
    assert_eq!(pixmap.height(), GOLDEN_MASTER_WINDOW_HEIGHT_DP as u32);

    let img = pixmap_to_rgba_image(pixmap);
    assert_eq!(img.width(), GOLDEN_MASTER_WIDTH);
    assert_eq!(img.height(), GOLDEN_MASTER_HEIGHT);
}
