//! A transform's RGBA buffer as a texture the window can draw.
//!
//! `argand-dsp` produces row-major RGBA with row 0 at the *highest* frequency,
//! which is already the order a picture is drawn in, so nothing here flips or
//! resamples anything. The one thing that does have to change is the channel
//! order: gpui uploads a [`RenderImage`] byte for byte and its shader reads
//! those bytes as BGRA. Handing it RGBA costs nothing at the API and shows a
//! spectrogram with its reds and blues exchanged, which is a plausible enough
//! picture that it is worth naming here rather than discovering on screen.
//!
//! Alpha is left alone. gpui expects it premultiplied, and every pixel the
//! shading step writes is opaque, which premultiplication leaves untouched.

use std::sync::Arc;

use argand_core::SpectrogramImage;
use gpui_kit::{Bounds, Corners, Pixels, RenderImage, Window, point, size};

/// Bytes per pixel in both orders.
const CHANNELS: usize = 4;

/// Upload one spectrogram as a texture.
///
/// `None` for a picture with no pixels, which is what a transform over an
/// empty range produces: there is nothing to draw and nothing to upload.
pub fn texture(
    image: &SpectrogramImage,
    orientation: crate::navigation::orientation::Mode,
) -> Option<Arc<RenderImage>> {
    // A buffer of no bytes still satisfies the image crate, and an empty
    // texture reaches the atlas as a zero-sized allocation. Neither is a
    // picture, so the emptiness is answered here rather than passed on.
    if image.width == 0 || image.height == 0 {
        return None;
    }
    let (width, height) = orientation.axes(image.width, image.height);
    let width = u32::try_from(width).ok()?.checked_add(2)?;
    let height = u32::try_from(height).ok()?.checked_add(2)?;
    let buffer = image::RgbaImage::from_raw(width, height, padded_bgra(image, orientation)?)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}

/// Clip away replicated edge texels so linear atlas sampling never reads a neighbour.
pub fn paint(texture: Arc<RenderImage>, bounds: Bounds<Pixels>, window: &mut Window) {
    let dimensions = texture.size(0);
    let width = u32::from(dimensions.width).saturating_sub(2).max(1) as f32;
    let height = u32::from(dimensions.height).saturating_sub(2).max(1) as f32;
    let padding = point(bounds.size.width / width, bounds.size.height / height);
    let padded = Bounds {
        origin: bounds.origin - padding,
        size: size(
            bounds.size.width + padding.x * 2.0,
            bounds.size.height + padding.y * 2.0,
        ),
    };
    window.with_content_mask(Some(gpui_kit::ContentMask { bounds }), |window| {
        if let Err(error) =
            window.paint_image(padded, padded, Corners::default(), texture, 0, false)
        {
            tracing::warn!(%error, "cannot draw the spectrogram");
        }
    });
}

fn padded_bgra(
    image: &SpectrogramImage,
    orientation: crate::navigation::orientation::Mode,
) -> Option<Vec<u8>> {
    let (width, height) = orientation.axes(image.width, image.height);
    let stride = width.checked_mul(CHANNELS)?;
    if image.rgba.len() != stride.checked_mul(height)? || stride == 0 || height == 0 {
        return None;
    }
    let padded_stride = stride.checked_add(2 * CHANNELS)?;
    let mut padded = vec![0; padded_stride.checked_mul(height.checked_add(2)?)?];
    if orientation.vertical() {
        for (src_y, row) in image.rgba.chunks_exact(image.width * CHANNELS).enumerate() {
            let dst_x = image.height - 1 - src_y;
            for (src_x, pixel) in row.as_chunks::<CHANNELS>().0.iter().enumerate() {
                let dst = (src_x + 1) * padded_stride + (dst_x + 1) * CHANNELS;
                padded[dst..dst + CHANNELS]
                    .copy_from_slice(&[pixel[2], pixel[1], pixel[0], pixel[3]]);
            }
        }
    } else {
        for (y, row) in image.rgba.chunks_exact(stride).enumerate() {
            let start = (y + 1) * padded_stride + CHANNELS;
            for (dst, pixel) in padded[start..start + stride]
                .as_chunks_mut::<CHANNELS>()
                .0
                .iter_mut()
                .zip(row.as_chunks::<CHANNELS>().0)
            {
                *dst = [pixel[2], pixel[1], pixel[0], pixel[3]];
            }
        }
    }
    for y in 0..height {
        let start = (y + 1) * padded_stride;
        padded.copy_within(start + CHANNELS..start + 2 * CHANNELS, start);
        padded.copy_within(
            start + stride..start + stride + CHANNELS,
            start + CHANNELS + stride,
        );
    }
    padded.copy_within(padded_stride..2 * padded_stride, 0);
    padded.copy_within(
        height * padded_stride..(height + 1) * padded_stride,
        (height + 1) * padded_stride,
    );
    Some(padded)
}

/// A source column for a deeply zoomed placeholder. Copy only visible strips,
/// bounded by `ceil(image.width / 1024) + 1`, rather than a stretched image.
pub fn column_texture(
    image: &SpectrogramImage,
    column: usize,
    orientation: crate::navigation::orientation::Mode,
) -> Option<Arc<RenderImage>> {
    if column >= image.width {
        return None;
    }
    let mut strip = SpectrogramImage::new(1, image.height);
    for row in 0..image.height {
        let pixel = image.get(column, row)?;
        strip.rgba[row * CHANNELS..(row + 1) * CHANNELS].copy_from_slice(&pixel);
    }
    texture(&strip, orientation)
}

#[cfg(test)]
#[path = "spectrogram_test.rs"]
mod tests;
