//! CPU-only adapter for glyphs shaped by the window's existing text service.
//! GPU images and retirement belong exclusively to Shell.
use super::{Frame, LABEL_SIZE, LINE_HEIGHT, Labels};
use gpui_kit::{
    Hsla, LineLayout, PlatformTextSystem, RenderGlyphParams, Rgba, TextRun,
    get_gamma_correction_ratios, point, px,
};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
const MAX_PIXELS: usize = 262_144;
const MAX_CACHED_GLYPHS: usize = 512;
const MAX_CACHED_GLYPH_BYTES: usize = 512 * 1024;
const DEFAULT_GAMMA: f32 = 1.8;
const DEFAULT_GRAYSCALE_ENHANCED_CONTRAST: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GammaParameters {
    gamma_ratios: [f32; 4],
    grayscale_enhanced_contrast: f32,
}

impl GammaParameters {
    pub(crate) fn from_settings(gamma: f32, grayscale_enhanced_contrast: f32) -> Self {
        let gamma = if gamma.is_finite() {
            gamma.clamp(1.0, 2.2)
        } else {
            DEFAULT_GAMMA
        };
        let contrast = if grayscale_enhanced_contrast.is_finite() {
            grayscale_enhanced_contrast.max(0.0)
        } else {
            DEFAULT_GRAYSCALE_ENHANCED_CONTRAST
        };
        Self {
            gamma_ratios: get_gamma_correction_ratios(gamma),
            grayscale_enhanced_contrast: contrast,
        }
    }

    pub(crate) fn platform_default() -> &'static Self {
        static PARAMS: OnceLock<GammaParameters> = OnceLock::new();
        PARAMS.get_or_init(Self::load_platform_default)
    }

    fn load_platform_default() -> Self {
        #[cfg(target_os = "linux")]
        {
            let gamma = std::env::var("GPUI_FONTS_GAMMA")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(DEFAULT_GAMMA);
            let contrast = std::env::var("GPUI_FONTS_GRAYSCALE_ENHANCED_CONTRAST")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(DEFAULT_GRAYSCALE_ENHANCED_CONTRAST);
            Self::from_settings(gamma, contrast)
        }
        #[cfg(not(target_os = "linux"))]
        {
            Self::from_settings(DEFAULT_GAMMA, DEFAULT_GRAYSCALE_ENHANCED_CONTRAST)
        }
    }
}

/// Perceptual contrast and gamma transfer matching GPUI's monochrome sprite shader
/// on wgpu (Linux) and DirectX (Windows).
pub(crate) fn apply_contrast_and_gamma(sample: f32, rgb: [f32; 3], params: GammaParameters) -> f32 {
    if sample <= 0.0 {
        return 0.0;
    }
    if sample >= 1.0 {
        return 1.0;
    }
    let brightness = 0.30 * rgb[0] + 0.59 * rgb[1] + 0.11 * rgb[2];
    let multiplier = (4.0 * (0.75 - brightness)).clamp(0.0, 1.0);
    let contrast = params.grayscale_enhanced_contrast * multiplier;
    let contrasted = if contrast == 0.0 {
        sample
    } else {
        let denom = sample * contrast + 1.0;
        if denom.is_finite() && (contrast + 1.0).is_finite() {
            sample * (contrast + 1.0) / denom
        } else {
            1.0
        }
    };
    let g = params.gamma_ratios;
    let brightness_adjustment = g[0] * brightness + g[1];
    let correction = brightness_adjustment * contrasted + (g[2] * brightness + g[3]);
    (contrasted + contrasted * (1.0 - contrasted) * correction).clamp(0.0, 1.0)
}

pub(crate) fn alpha_lut(color: Rgba, params: GammaParameters) -> [u8; 256] {
    // Metal's monochrome sprite shader applies no gamma/contrast correction;
    // CoreGraphics handles stroke weighting via `glyph_dilation_for_color`.
    alpha_lut_with_gamma(color, !cfg!(target_os = "macos"), params)
}

pub(crate) fn alpha_lut_with_gamma(
    color: Rgba,
    apply_gamma: bool,
    params: GammaParameters,
) -> [u8; 256] {
    let mut lut = [0u8; 256];
    for (index, slot) in lut.iter_mut().enumerate() {
        let sample = index as f32 / 255.0;
        let coverage = if apply_gamma {
            apply_contrast_and_gamma(sample, [color.r, color.g, color.b], params)
        } else {
            sample
        };
        *slot = (coverage * color.a * 255.0).clamp(0.0, 255.0).round() as u8;
    }
    lut
}

#[derive(Clone)]
pub(crate) struct Line {
    pub text: String,
    pub layout: Arc<LineLayout>,
    pub top: f32,
    pub style: Option<(Hsla, u8)>,
}
#[derive(Clone)]
pub(crate) struct Request {
    pub lines: Vec<Line>,
    pub scale: f32,
    pub color: Hsla,
    pub dilation: u8,
}
impl Request {
    pub fn new(frame: &Frame, labels: &Labels, scale: f32, color: Hsla, dilation: u8) -> Self {
        let mut lines = Vec::<Line>::new();
        for placed in frame
            .text_placements(labels)
            .into_iter()
            .filter(|p| p.rotated && !p.text.is_empty())
        {
            if lines.iter().any(|line| line.text == placed.text) {
                continue;
            }
            let run = TextRun {
                len: placed.text.len(),
                font: labels.font.clone(),
                color,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let layout = labels
                .text
                .layout_line(placed.text, px(LABEL_SIZE), &[run], None);
            let baseline =
                (LINE_HEIGHT + f32::from(layout.ascent) - f32::from(layout.descent)) / 2.;
            let cap = f32::from(labels.text.cap_height(labels.font_id, px(LABEL_SIZE)));
            lines.push(Line {
                text: placed.text.to_owned(),
                layout,
                top: cap / 2. - baseline,
                style: None,
            });
        }
        Self {
            lines,
            scale,
            color,
            dilation,
        }
    }
    pub fn push(&mut self, text: &str, labels: &Labels, color: Hsla, dilation: u8) {
        let layout = labels.text.layout_line(
            text,
            px(LABEL_SIZE),
            &[TextRun {
                len: text.len(),
                font: labels.font.clone(),
                color,
                background_color: None,
                underline: None,
                strikethrough: None,
            }],
            None,
        );
        let baseline = (LINE_HEIGHT + f32::from(layout.ascent) - f32::from(layout.descent)) / 2.;
        let cap = f32::from(labels.text.cap_height(labels.font_id, px(LABEL_SIZE)));
        self.lines.push(Line {
            text: text.to_owned(),
            layout,
            top: cap / 2. - baseline,
            style: Some((color, dilation)),
        });
    }
    pub fn style(&self, line: &Line) -> (Hsla, u8) {
        line.style.unwrap_or((self.color, self.dilation))
    }
    pub fn same(&self, other: &Self) -> bool {
        self.scale == other.scale
            && self.color == other.color
            && self.dilation == other.dilation
            && self.lines.len() == other.lines.len()
            && self.lines.iter().zip(&other.lines).all(|(a, b)| {
                a.text == b.text
                    && a.top == b.top
                    && a.style == b.style
                    && Arc::ptr_eq(&a.layout, &b.layout)
            })
    }
}

struct Mask {
    x: i32,
    y: i32,
    width: usize,
    height: usize,
    bytes: Vec<u8>,
}
pub(crate) struct Bitmap {
    pub x: i32,
    pub y: i32,
    pub width: usize,
    pub height: usize,
    pub alpha: Vec<u8>,
}

fn compose(masks: &[Mask], alpha_lut: &[u8; 256]) -> anyhow::Result<Bitmap> {
    anyhow::ensure!(!masks.is_empty(), "empty line ink");
    let x = masks.iter().map(|m| m.x).min().unwrap_or(0);
    let y = masks.iter().map(|m| m.y).min().unwrap_or(0);
    let right = masks
        .iter()
        .map(|m| i64::from(m.x) + m.width as i64)
        .max()
        .unwrap_or(0);
    let bottom = masks
        .iter()
        .map(|m| i64::from(m.y) + m.height as i64)
        .max()
        .unwrap_or(0);
    let width = usize::try_from(right - i64::from(x))?;
    let height = usize::try_from(bottom - i64::from(y))?;
    let count = width
        .checked_mul(height)
        .filter(|n| *n <= MAX_PIXELS)
        .ok_or_else(|| anyhow::anyhow!("line exceeds pixel bound"))?;
    let mut alpha = vec![0u8; count];
    for mask in masks {
        anyhow::ensure!(
            mask.bytes.len() == mask.width.checked_mul(mask.height).unwrap_or(0),
            "not a one-channel mask"
        );
        for row in 0..mask.height {
            for col in 0..mask.width {
                let target =
                    (mask.y - y) as usize * width + row * width + (mask.x - x) as usize + col;
                let raw = mask.bytes[row * mask.width + col];
                let src = u16::from(alpha_lut[usize::from(raw)]);
                let dst = u16::from(alpha[target]);
                alpha[target] = (src + (dst * (255 - src) + 127) / 255) as u8;
            }
        }
    }
    Ok(Bitmap {
        x,
        y,
        width,
        height,
        alpha,
    })
}

pub(crate) fn rotate(bitmap: &Bitmap) -> Bitmap {
    let mut alpha = vec![0; bitmap.alpha.len()];
    for y in 0..bitmap.height {
        for x in 0..bitmap.width {
            alpha[(bitmap.width - 1 - x) * bitmap.height + y] = bitmap.alpha[y * bitmap.width + x];
        }
    }
    // Pixel-center anchor transformed with the bitmap, not just its dimensions.
    Bitmap {
        x: bitmap.y,
        y: -bitmap.x - bitmap.width as i32,
        width: bitmap.height,
        height: bitmap.width,
        alpha,
    }
}

#[derive(Clone)]
struct CachedGlyph {
    origin_x: i32,
    origin_y: i32,
    width: usize,
    height: usize,
    bytes: Vec<u8>,
}

/// Strictly bounded CPU cache of rasterized grayscale glyph masks.
#[derive(Default)]
pub(crate) struct GlyphCache {
    entries: HashMap<RenderGlyphParams, Option<CachedGlyph>>,
    bytes: usize,
}

impl GlyphCache {
    fn get_or_rasterize(
        &mut self,
        params: &RenderGlyphParams,
        platform: &dyn PlatformTextSystem,
    ) -> anyhow::Result<Option<&CachedGlyph>> {
        if !self.entries.contains_key(params) {
            let entry = rasterize_one(params, platform)?;
            let added = entry.as_ref().map_or(0, |glyph| glyph.bytes.len());
            if self.entries.len() >= MAX_CACHED_GLYPHS
                || self.bytes.saturating_add(added) > MAX_CACHED_GLYPH_BYTES
            {
                self.entries.clear();
                self.bytes = 0;
            }
            self.bytes += added;
            self.entries.insert(params.clone(), entry);
        }
        Ok(self.entries.get(params).and_then(Option::as_ref))
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }
}

fn rasterize_one(
    params: &RenderGlyphParams,
    platform: &dyn PlatformTextSystem,
) -> anyhow::Result<Option<CachedGlyph>> {
    let bounds = platform
        .glyph_raster_bounds(params)
        .map_err(|e| anyhow::anyhow!("{e:#}"))?;
    if bounds.size.width.0 == 0 || bounds.size.height.0 == 0 {
        return Ok(None);
    }
    let bound_width = usize::try_from(bounds.size.width.0)?;
    let bound_height = usize::try_from(bounds.size.height.0)?;
    anyhow::ensure!(
        bound_width
            .checked_add(1)
            .and_then(|w| bound_height.checked_add(1).and_then(|h| w.checked_mul(h)))
            .is_some_and(|n| n <= MAX_PIXELS),
        "glyph exceeds pixel bound"
    );
    let (actual, bytes) = platform
        .rasterize_glyph(params, bounds)
        .map_err(|e| anyhow::anyhow!("{e:#}"))?;
    let width = usize::try_from(actual.width.0)?;
    let height = usize::try_from(actual.height.0)?;
    anyhow::ensure!(
        bytes.len() == width.checked_mul(height).unwrap_or(0),
        "unsupported raster format font {:?} glyph {:?}: {} bytes for {}x{}",
        params.font_id,
        params.glyph_id,
        bytes.len(),
        width,
        height
    );
    Ok(Some(CachedGlyph {
        origin_x: bounds.origin.x.0,
        origin_y: bounds.origin.y.0,
        width,
        height,
        bytes,
    }))
}

pub(crate) fn raster_with_cache(
    line: &LineLayout,
    platform: &dyn PlatformTextSystem,
    glyph_cache: &mut GlyphCache,
    scale: f32,
    color: Hsla,
    params: GammaParameters,
) -> anyhow::Result<Bitmap> {
    anyhow::ensure!(
        scale.is_finite() && scale > 0. && scale <= 8.,
        "invalid ruler scale"
    );
    let baseline = (LINE_HEIGHT + f32::from(line.ascent) - f32::from(line.descent)) / 2.;
    let dilation = platform.glyph_dilation_for_color(color);
    let mut masks = Vec::new();
    let mut mask_bytes = 0usize;
    for run in &line.runs {
        for glyph in &run.glyphs {
            anyhow::ensure!(
                !glyph.is_emoji,
                "unsupported emoji glyph {:?} font {:?}",
                glyph.id,
                run.font_id
            );
            let dx = f32::from(glyph.position.x) * scale;
            let dy = (baseline + f32::from(glyph.position.y)) * scale;
            // Fixed local line phase; preserve each shaped glyph's internal phase.
            let qx = (dx * 4.).round() / 4.;
            let qy = dy.round();
            let ix = qx.floor();
            let iy = qy.floor();
            let glyph_params = RenderGlyphParams {
                font_id: run.font_id,
                glyph_id: glyph.id,
                font_size: line.font_size,
                subpixel_variant: point(((qx - ix) * 4.) as u8, 0),
                scale_factor: scale,
                is_emoji: false,
                subpixel_rendering: false,
                dilation,
            };
            let Some(cached) = glyph_cache.get_or_rasterize(&glyph_params, platform)? else {
                continue;
            };
            mask_bytes = mask_bytes
                .checked_add(cached.bytes.len())
                .filter(|n| *n <= MAX_PIXELS)
                .ok_or_else(|| anyhow::anyhow!("glyph coverage exceeds line bound"))?;
            masks.push(Mask {
                x: ix as i32 + cached.origin_x,
                y: iy as i32 + cached.origin_y,
                width: cached.width,
                height: cached.height,
                bytes: cached.bytes.clone(),
            });
        }
    }
    let lut = alpha_lut(color.into(), params);
    compose(&masks, &lut)
}

#[cfg(test)]
#[path = "raster_test.rs"]
mod tests;
