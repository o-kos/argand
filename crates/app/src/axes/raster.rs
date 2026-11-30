//! CPU-only adapter for glyphs shaped by the window's existing text service.
//! GPU images and retirement belong exclusively to Shell.
use super::{Frame, LABEL_SIZE, LINE_HEIGHT, Labels};
use gpui_kit::{Hsla, LineLayout, PlatformTextSystem, RenderGlyphParams, TextRun, point, px};
use std::sync::Arc;
const MAX_PIXELS: usize = 262_144;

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
    pub coverage: Vec<u8>,
}

fn compose(masks: &[Mask]) -> anyhow::Result<Bitmap> {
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
    let mut coverage = vec![0u8; count];
    for mask in masks {
        anyhow::ensure!(
            mask.bytes.len() == mask.width.checked_mul(mask.height).unwrap_or(0),
            "not a one-channel mask"
        );
        for row in 0..mask.height {
            for col in 0..mask.width {
                let target =
                    (mask.y - y) as usize * width + row * width + (mask.x - x) as usize + col;
                let src = u16::from(mask.bytes[row * mask.width + col]);
                let dst = u16::from(coverage[target]);
                coverage[target] = (src + (dst * (255 - src) + 127) / 255) as u8;
            }
        }
    }
    Ok(Bitmap {
        x,
        y,
        width,
        height,
        coverage,
    })
}

pub(crate) fn rotate(bitmap: &Bitmap) -> Bitmap {
    let mut coverage = vec![0; bitmap.coverage.len()];
    for y in 0..bitmap.height {
        for x in 0..bitmap.width {
            coverage[(bitmap.width - 1 - x) * bitmap.height + y] =
                bitmap.coverage[y * bitmap.width + x];
        }
    }
    // Pixel-center anchor transformed with the bitmap, not just its dimensions.
    Bitmap {
        x: bitmap.y,
        y: -bitmap.x - bitmap.width as i32,
        width: bitmap.height,
        height: bitmap.width,
        coverage,
    }
}

pub(crate) fn raster(
    line: &LineLayout,
    platform: &dyn PlatformTextSystem,
    scale: f32,
    color: Hsla,
) -> anyhow::Result<Bitmap> {
    anyhow::ensure!(
        scale.is_finite() && scale > 0. && scale <= 8.,
        "invalid ruler scale"
    );
    let baseline = (LINE_HEIGHT + f32::from(line.ascent) - f32::from(line.descent)) / 2.;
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
            let params = RenderGlyphParams {
                font_id: run.font_id,
                glyph_id: glyph.id,
                font_size: line.font_size,
                subpixel_variant: point(((qx - ix) * 4.) as u8, 0),
                scale_factor: scale,
                is_emoji: false,
                subpixel_rendering: false,
                dilation: platform.glyph_dilation_for_color(color),
            };
            let bounds = platform
                .glyph_raster_bounds(&params)
                .map_err(|e| anyhow::anyhow!("{e:#}"))?;
            if bounds.size.width.0 == 0 || bounds.size.height.0 == 0 {
                continue;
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
                .rasterize_glyph(&params, bounds)
                .map_err(|e| anyhow::anyhow!("{e:#}"))?;
            let width = usize::try_from(actual.width.0)?;
            let height = usize::try_from(actual.height.0)?;
            anyhow::ensure!(
                bytes.len() == width.checked_mul(height).unwrap_or(0),
                "unsupported raster format font {:?} glyph {:?}: {} bytes for {}x{}",
                run.font_id,
                glyph.id,
                bytes.len(),
                width,
                height
            );
            mask_bytes = mask_bytes
                .checked_add(bytes.len())
                .filter(|n| *n <= MAX_PIXELS)
                .ok_or_else(|| anyhow::anyhow!("glyph coverage exceeds line bound"))?;
            masks.push(Mask {
                x: ix as i32 + bounds.origin.x.0,
                y: iy as i32 + bounds.origin.y.0,
                width,
                height,
                bytes,
            });
        }
    }
    compose(&masks)
}

#[cfg(test)]
#[path = "raster_test.rs"]
mod tests;
