//! QR code rendering: a compact byte-mode encoder (ECC level L, versions 1–6, up to 134 bytes)
//! drawn as crisp vector modules.

use rune::shape::Shape;
use rune::{Color, El, el, text};
use rune_tokens::Theme;

/// Modules of quiet zone on each side of the code.
const QUIET_ZONE: usize = 4;

/// Encoded QR matrix (true = dark module), with a standard 4-module quiet zone on every side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QrMatrix {
    size: usize,
    modules: Vec<bool>,
}

impl QrMatrix {
    /// Side length in modules, including the 4-module quiet zone on each side.
    pub fn size(&self) -> usize {
        self.size + QUIET_ZONE * 2
    }

    /// Whether the module at `(x, y)` is dark (`x`/`y` include the quiet zone).
    pub fn is_dark(&self, x: usize, y: usize) -> bool {
        let (qx, qy) = (x as isize - QUIET_ZONE as isize, y as isize - QUIET_ZONE as isize);
        if qx < 0 || qy < 0 || qx >= self.size as isize || qy >= self.size as isize {
            return false;
        }
        self.modules[qy as usize * self.size + qx as usize]
    }
}

struct Spec {
    version: usize,
    data: usize,
    ecc: usize,
    blocks: usize,
}

const SPECS: [Spec; 6] = [
    Spec { version: 1, data: 19, ecc: 7, blocks: 1 },
    Spec { version: 2, data: 34, ecc: 10, blocks: 1 },
    Spec { version: 3, data: 55, ecc: 15, blocks: 1 },
    Spec { version: 4, data: 80, ecc: 20, blocks: 1 },
    Spec { version: 5, data: 108, ecc: 26, blocks: 1 },
    Spec { version: 6, data: 136, ecc: 18, blocks: 2 },
];

/// Encodes `text` as a QR matrix. Returns `None` when the text is longer than 134 bytes.
pub fn encode_qr(text: &str) -> Option<QrMatrix> {
    let bytes = text.as_bytes();
    let spec = SPECS.iter().find(|s| bytes.len() + 2 <= s.data)?;
    let version = spec.version;
    let size = 17 + 4 * version;

    // ---- bit stream: mode 0100, 8-bit length, data, terminator, padding ----
    let mut bits: Vec<bool> = Vec::new();
    let push_bits = |value: u32, count: usize, bits: &mut Vec<bool>| {
        for i in (0..count).rev() {
            bits.push((value >> i) & 1 == 1);
        }
    };
    push_bits(0b0100, 4, &mut bits);
    push_bits(bytes.len() as u32, 8, &mut bits);
    for &b in bytes {
        push_bits(b as u32, 8, &mut bits);
    }
    let capacity_bits = spec.data * 8;
    let terminator = (capacity_bits - bits.len()).min(4);
    for _ in 0..terminator {
        bits.push(false);
    }
    while bits.len() % 8 != 0 {
        bits.push(false);
    }
    let mut data: Vec<u8> = bits.chunks(8).map(|chunk| chunk.iter().fold(0u8, |acc, b| (acc << 1) | u8::from(*b))).collect();
    let mut pad = [0xECu8, 0x11].into_iter().cycle();
    while data.len() < spec.data {
        data.push(pad.next().unwrap_or(0xEC));
    }

    // ---- Reed–Solomon ECC per block, then interleave ----
    let block_data = spec.data / spec.blocks;
    let mut data_blocks: Vec<Vec<u8>> = Vec::new();
    let mut ecc_blocks: Vec<Vec<u8>> = Vec::new();
    for b in 0..spec.blocks {
        let block = data[b * block_data..(b + 1) * block_data].to_vec();
        let ecc = reed_solomon(&block, spec.ecc);
        data_blocks.push(block);
        ecc_blocks.push(ecc);
    }
    let mut codewords: Vec<u8> = Vec::with_capacity(spec.data + spec.ecc * spec.blocks);
    for i in 0..block_data {
        for block in &data_blocks {
            codewords.push(block[i]);
        }
    }
    for i in 0..spec.ecc {
        for block in &ecc_blocks {
            codewords.push(block[i]);
        }
    }

    // ---- matrix: None = free, Some(dark) = function module ----
    let mut grid: Vec<Option<bool>> = vec![None; size * size];
    let set = |grid: &mut Vec<Option<bool>>, x: usize, y: usize, dark: bool| {
        if x < size && y < size {
            grid[y * size + x] = Some(dark);
        }
    };
    let finder = |grid: &mut Vec<Option<bool>>, cx: usize, cy: usize| {
        for dy in 0..7isize {
            for dx in 0..7isize {
                let x = cx as isize + dx;
                let y = cy as isize + dy;
                if x < 0 || y < 0 {
                    continue;
                }
                let ring = dx == 0 || dx == 6 || dy == 0 || dy == 6;
                let core = (2..=4).contains(&dx) && (2..=4).contains(&dy);
                set(grid, x as usize, y as usize, ring || core);
            }
        }
    };
    finder(&mut grid, 0, 0);
    finder(&mut grid, size - 7, 0);
    finder(&mut grid, 0, size - 7);
    // Separators and format-info reservation around the finders.
    for i in 0..8 {
        set(&mut grid, 7, i, false);
        set(&mut grid, i, 7, false);
        set(&mut grid, size - 8, i, false);
        set(&mut grid, size - 1 - i, 7, false);
        set(&mut grid, 7, size - 1 - i, false);
        set(&mut grid, i, size - 8, false);
    }
    // Timing patterns.
    for i in 8..size - 8 {
        let dark = i % 2 == 0;
        set(&mut grid, 6, i, dark);
        set(&mut grid, i, 6, dark);
    }
    // Dark module.
    set(&mut grid, 8, size - 8, true);
    // Alignment pattern (versions 2–6 have a single one at the bottom-right).
    if version >= 2 {
        let c = size - 7;
        for dy in -2isize..=2 {
            for dx in -2isize..=2 {
                let d = dx.abs().max(dy.abs());
                set(&mut grid, (c as isize + dx) as usize, (c as isize + dy) as usize, d != 1);
            }
        }
    }

    // ---- format information: ECC L (01), mask 0 (000) ----
    // Written before data placement so both copies are reserved and never overwritten by data.
    let data_format = (0b01 << 3) | 0b000;
    let mut rem = data_format << 10;
    for i in (10..=14).rev() {
        if (rem >> i) & 1 == 1 {
            rem ^= 0b10100110111 << (i - 10);
        }
    }
    let format_bits = ((data_format << 10) | rem) ^ 0b101010000010010;
    for i in 0..15usize {
        let bit = (format_bits >> i) & 1 == 1;
        let (x1, y1) = match i {
            0..=5 => (8, i),
            6 => (8, 7),
            7 => (8, 8),
            8 => (7, 8),
            _ => (14 - i, 8),
        };
        grid[y1 * size + x1] = Some(bit);
        let (x2, y2) = if i < 8 { (size - 1 - i, 8) } else { (8, size - 15 + i) };
        grid[y2 * size + x2] = Some(bit);
    }

    // ---- data placement with mask 0 ((row + col) % 2 == 0) ----
    let mut bit_index = 0usize;
    let total_bits = codewords.len() * 8;
    let mut col = size as isize - 1;
    let mut upward = true;
    while col > 0 && bit_index < total_bits {
        if col == 6 {
            col -= 1;
        }
        for step in 0..size {
            let y = if upward { size - 1 - step } else { step };
            for offset in 0..2 {
                let x = (col - offset) as usize;
                if grid[y * size + x].is_some() {
                    continue;
                }
                let mut bit = false;
                if bit_index < total_bits {
                    bit = (codewords[bit_index / 8] >> (7 - bit_index % 8)) & 1 == 1;
                    bit_index += 1;
                }
                if (x + y) % 2 == 0 {
                    bit = !bit;
                }
                grid[y * size + x] = Some(bit);
            }
        }
        upward = !upward;
        col -= 2;
    }

    let modules: Vec<bool> = grid.into_iter().map(|m| m.unwrap_or(false)).collect();
    Some(QrMatrix { size, modules })
}

fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    for _ in 0..8 {
        if b & 1 != 0 {
            p ^= a;
        }
        let high = a & 0x80 != 0;
        a <<= 1;
        if high {
            a ^= 0x1D;
        }
        b >>= 1;
    }
    p
}

fn rs_generator(degree: usize) -> Vec<u8> {
    let mut poly = vec![1u8];
    let mut root = 1u8;
    for _ in 0..degree {
        let mut next = vec![0u8; poly.len() + 1];
        for (i, &c) in poly.iter().enumerate() {
            next[i] ^= c;
            next[i + 1] ^= gf_mul(c, root);
        }
        poly = next;
        root = gf_mul(root, 2);
    }
    poly
}

fn reed_solomon(data: &[u8], ecc_len: usize) -> Vec<u8> {
    let poly = rs_generator(ecc_len);
    let mut rem = vec![0u8; ecc_len];
    for &byte in data {
        let factor = byte ^ rem[0];
        rem.rotate_left(1);
        rem[ecc_len - 1] = 0;
        for i in 0..ecc_len {
            rem[i] ^= gf_mul(poly[i + 1], factor);
        }
    }
    rem
}

/// QR code rendered as crisp vector modules on a light card.
///
/// ```ignore
/// QRCode::new("https://github.com/anomalyco/rune").size(180.0).build(&theme)
/// ```
pub struct QRCode {
    data: String,
    size: f32,
    padding: f32,
    rounded: bool,
    color: Option<Color>,
    key: Option<String>,
}

impl QRCode {
    /// `data` is encoded as UTF-8 bytes (up to 134 bytes).
    pub fn new(data: impl Into<String>) -> Self {
        Self { data: data.into(), size: 180.0, padding: 8.0, rounded: true, color: None, key: None }
    }

    /// Outer edge length in points (default 180).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.clamp(48.0, 1024.0);
        self
    }

    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding.max(0.0);
        self
    }

    pub fn rounded(mut self, rounded: bool) -> Self {
        self.rounded = rounded;
        self
    }

    /// Colour of dark modules (default near-black).
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let Some(matrix) = encode_qr(&self.data) else {
            return el()
                .key(self.key.unwrap_or_else(|| "qrcode".to_owned()))
                .size(self.size, self.size)
                .center()
                .radius(t.radius.md)
                .fill(t.colors.surface)
                .border(1.0, t.colors.border)
                .child(text("QR data too long").font(t.typography.caption).color(t.colors.text_muted));
        };
        let ink = self.color.map(|c| c.alpha(1.0)).unwrap_or_else(|| rune::hex("#0d0f17").unwrap_or(Color::BLACK));
        let n = matrix.size();
        let radius = if self.rounded { self.size * 0.08 } else { 0.0 };
        let padding = self.padding.min((self.size - 8.0).max(0.0) * 0.5);
        let inner = (self.size - padding * 2.0).max(1.0);
        let el = el()
            .key(self.key.unwrap_or_else(|| "qrcode".to_owned()))
            .size(self.size, self.size)
            .padding(padding)
            .radius(radius)
            .fill(Color::WHITE)
            .role("img")
            .label(format!("QR code: {}", self.data))
            .shape_with(move |[w, h], _scale| {
                let side = (w - 0.0).min(h) - 0.0;
                let module = (inner.min(side) / n as f32).max(0.01);
                let origin_x = (w - module * n as f32) * 0.5;
                let origin_y = (h - module * n as f32) * 0.5;
                let mut shape = Shape::new();
                for y in 0..n {
                    for x in 0..n {
                        if matrix.is_dark(x, y) {
                            shape = shape.rect(
                                [origin_x + x as f32 * module, origin_y + y as f32 * module, module * 1.02, module * 1.02],
                                ink,
                            );
                        }
                    }
                }
                shape
            });
        el
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_short_text_with_finder_patterns() {
        let m = encode_qr("hello").expect("fits version 1");
        assert_eq!(m.size(), 21 + 8);
        // Top-left finder corner (dark) and its inner ring (light), offset by the quiet zone.
        assert!(m.is_dark(4, 4));
        assert!(m.is_dark(7, 7));
        assert!(!m.is_dark(5, 5));
        // 4-module quiet zone is always light.
        assert!(!m.is_dark(0, 0));
        assert!(!m.is_dark(3, 3));
        assert!(!m.is_dark(m.size() - 1, m.size() - 1));
        // Medium text escalates to a larger version.
        let big = encode_qr(&"a".repeat(60)).unwrap();
        assert_eq!(big.size(), 33 + 8);
        assert!(encode_qr(&"a".repeat(200)).is_none());
    }

    #[test]
    fn format_information_copies_match_and_leave_room_for_all_data_modules() {
        let m = encode_qr("hello").unwrap();
        let n = m.size; // module grid without the quiet zone
        let at = |x: usize, y: usize| m.is_dark(x + 4, y + 4);
        let mut format_cells = std::collections::HashSet::new();
        // Both 15-bit format copies must carry identical bits.
        for i in 0..15usize {
            let (x1, y1) = match i {
                0..=5 => (8, i),
                6 => (8, 7),
                7 => (8, 8),
                8 => (7, 8),
                _ => (14 - i, 8),
            };
            let (x2, y2) = if i < 8 { (n - 1 - i, 8) } else { (8, n - 15 + i) };
            assert_eq!(at(x1, y1), at(x2, y2), "format bit {i} differs between copies");
            format_cells.insert((x1, y1));
            format_cells.insert((x2, y2));
        }
        // Function modules + format + dark module leave exactly 208 data modules for version 1-L
        // (26 codewords): no data bit may be overwritten by the format copies.
        let mut data_modules = 0usize;
        for y in 0..n {
            for x in 0..n {
                let finder = (x < 8 && y < 8) || (x >= n - 8 && y < 8) || (x < 8 && y >= n - 8);
                if finder || x == 6 || y == 6 || format_cells.contains(&(x, y)) || (x == 8 && y == n - 8) {
                    continue;
                }
                data_modules += 1;
            }
        }
        assert_eq!(data_modules, 208);
    }
}
