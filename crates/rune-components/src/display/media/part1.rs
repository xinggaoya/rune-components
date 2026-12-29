
use super::*;

/// Tiled, rotated, translucent text watermark over its content (or standalone).
///
/// ```ignore
/// Watermark::new("Confidential").content(page_body).build(&theme)
/// ```
pub struct Watermark {
    pub(super) key: Option<String>,
    pub(super) text: String,
    pub(super) color: Option<Color>,
    pub(super) opacity: f32,
    pub(super) font_size: f32,
    pub(super) gap_x: f32,
    pub(super) gap_y: f32,
    pub(super) angle: f32,
    pub(super) content: Option<El>,
    pub(super) cols: usize,
    pub(super) rows: usize,
}

impl Watermark {
    pub fn new(text: impl Into<String>) -> Self {
        Self { key: None, text: text.into(), color: None, opacity: 0.08, font_size: 14.0, gap_x: 140.0, gap_y: 96.0, angle: -0.35, content: None, cols: 4, rows: 4 }
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity.clamp(0.0, 1.0);
        self
    }

    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = size.clamp(8.0, 72.0);
        self
    }

    /// Horizontal and vertical tile spacing in points.
    pub fn gap(mut self, x: f32, y: f32) -> Self {
        self.gap_x = x.max(24.0);
        self.gap_y = y.max(24.0);
        self
    }

    /// Rotation in radians (default `-0.35`).
    pub fn angle(mut self, angle: f32) -> Self {
        self.angle = angle;
        self
    }

    /// Number of watermark tiles per row/column (default 4 × 4).
    pub fn tiles(mut self, cols: usize, rows: usize) -> Self {
        self.cols = cols.clamp(1, 16);
        self.rows = rows.clamp(1, 16);
        self
    }

    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let ink = self.color.unwrap_or(t.colors.text);
        let cols = self.cols;
        let rows = self.rows;
        let mut layer = col().key("watermark-layer").absolute(0.0, 0.0).w_full().h_full().gap(self.gap_y * 0.4).justify_center().a11y_hidden();
        for _ in 0..rows {
            let mut line = row().gap(self.gap_x).justify_center();
            for _ in 0..cols {
                line = line.child(
                    text(self.text.clone())
                        .font(TextStyle::new(self.font_size, 600.0))
                        .color(ink)
                        .opacity(self.opacity)
                        .rotate(self.angle),
                );
            }
            layer = layer.child(line);
        }
        let mut root = el().key(self.key.unwrap_or_else(|| "watermark".to_owned())).w_full().h_full();
        if let Some(content) = self.content {
            root = root.child(content).child(layer);
        } else {
            root = root.child(el().h(220.0).w_full().child(layer));
        }
        root
    }
}

// ============================================================================================
// CodeBlock
// ============================================================================================
