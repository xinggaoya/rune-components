//! QR code rendering: a byte-mode ISO/IEC 18004 encoder (ECC L/M/Q/H, versions 1–40) drawn as
//! crisp vector modules.

use rune::shape::Shape;
use rune::{Color, El, el, text};
use rune_tokens::Theme;

use crate::style::fill_template;

/// Modules of quiet zone on each side of the code.
const QUIET_ZONE: usize = 4;

/// Error correction level of a QR code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum QrEcc {
    /// Recovers about 7% of codewords (largest byte capacity).
    #[default]
    Low,
    /// Recovers about 15% of codewords.
    Medium,
    /// Recovers about 25% of codewords.
    Quartile,
    /// Recovers about 30% of codewords.
    High,
}

impl QrEcc {
    fn ordinal(self) -> usize {
        match self {
            QrEcc::Low => 0,
            QrEcc::Medium => 1,
            QrEcc::Quartile => 2,
            QrEcc::High => 3,
        }
    }

    fn format_bits(self) -> u32 {
        match self {
            QrEcc::Low => 1,
            QrEcc::Medium => 0,
            QrEcc::Quartile => 3,
            QrEcc::High => 2,
        }
    }

    /// Single-letter level label (L, M, Q, H).
    pub fn label(self) -> &'static str {
        match self {
            QrEcc::Low => "L",
            QrEcc::Medium => "M",
            QrEcc::Quartile => "Q",
            QrEcc::High => "H",
        }
    }
}

/// Encoded QR matrix (true = dark module), with a standard 4-module quiet zone on every side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QrMatrix {
    size: usize,
    modules: Vec<bool>,
    version: usize,
    ecc: QrEcc,
}

impl QrMatrix {
    /// Side length in modules, including the 4-module quiet zone on each side.
    pub fn size(&self) -> usize {
        self.size + QUIET_ZONE * 2
    }

    /// Whether the module at (x, y) is dark (x/y include the quiet zone).
    pub fn is_dark(&self, x: usize, y: usize) -> bool {
        let (qx, qy) = (x as isize - QUIET_ZONE as isize, y as isize - QUIET_ZONE as isize);
        if qx < 0 || qy < 0 || qx >= self.size as isize || qy >= self.size as isize {
            return false;
        }
        self.modules[qy as usize * self.size + qx as usize]
    }

    /// Symbol version, 1..=40.
    pub fn version(&self) -> usize {
        self.version
    }

    /// Error correction level used.
    pub fn ecc(&self) -> QrEcc {
        self.ecc
    }
}

// Error-correction codewords per block for each level (L/M/Q/H) and version (index 0 is padding).
const ECC_PER_BLOCK: [[i8; 41]; 4] = [
    [-1, 7, 10, 15, 20, 26, 18, 20, 24, 30, 18, 20, 24, 26, 30, 22, 24, 28, 30, 28, 28, 28, 28, 30, 30, 26, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
    [-1, 10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28],
    [-1, 13, 22, 18, 26, 18, 24, 18, 22, 20, 24, 28, 26, 24, 20, 30, 24, 28, 28, 26, 30, 28, 30, 30, 30, 30, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
    [-1, 17, 28, 22, 16, 22, 28, 26, 26, 24, 28, 24, 28, 22, 24, 24, 30, 28, 28, 26, 28, 30, 24, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
];

// Number of RS blocks for each level (L/M/Q/H) and version.
const NUM_BLOCKS: [[i8; 41]; 4] = [
    [-1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 6, 6, 6, 7, 8, 8, 9, 9, 10, 12, 12, 12, 13, 14, 15, 16, 17, 18, 19, 19, 20, 21, 22, 24, 25],
    [-1, 1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23, 25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49],
    [-1, 1, 1, 2, 2, 4, 4, 6, 6, 8, 8, 8, 10, 12, 16, 12, 17, 16, 18, 21, 20, 23, 23, 25, 27, 29, 34, 34, 35, 38, 40, 43, 45, 48, 51, 53, 56, 59, 62, 65, 68],
    [-1, 1, 1, 2, 4, 4, 4, 5, 6, 8, 8, 11, 11, 16, 16, 18, 16, 19, 21, 25, 25, 25, 34, 30, 32, 35, 37, 40, 42, 45, 48, 51, 54, 57, 60, 63, 66, 70, 74, 77, 81],
];

fn alignment_positions(version: usize, size: usize) -> Vec<usize> {
    if version == 1 {
        return Vec::new();
    }
    let count = version / 7 + 2;
    let step = ((version * 8 + count * 3 + 5) / (count * 4 - 4)) * 2;
    let mut out: Vec<usize> = (0..count - 1).map(|i| size - 7 - i * step).collect();
    out.push(6);
    out.sort_unstable();
    out
}

fn raw_data_modules(version: usize) -> usize {
    let mut result = (16 * version + 128) * version + 64;
    if version >= 2 {
        let count = version / 7 + 2;
        result -= (25 * count - 10) * count - 55;
        if version >= 7 {
            result -= 36;
        }
    }
    result
}

fn data_codewords(version: usize, ecc: QrEcc) -> usize {
    let raw = raw_data_modules(version) / 8;
    raw - ECC_PER_BLOCK[ecc.ordinal()][version] as usize * NUM_BLOCKS[ecc.ordinal()][version] as usize
}

fn byte_count_bits(version: usize) -> usize {
    if version <= 9 { 8 } else { 16 }
}

fn mask_bit(mask: usize, x: usize, y: usize) -> bool {
    match mask {
        0 => (x + y) % 2 == 0,
        1 => y % 2 == 0,
        2 => x % 3 == 0,
        3 => (x + y) % 3 == 0,
        4 => (x / 3 + y / 2) % 2 == 0,
        5 => (x * y) % 2 + (x * y) % 3 == 0,
        6 => ((x * y) % 2 + (x * y) % 3) % 2 == 0,
        7 => ((x + y) % 2 + (x * y) % 3) % 2 == 0,
        _ => false,
    }
}

fn format_bits(ecc: QrEcc, mask: usize) -> u32 {
    let data = ecc.format_bits() << 3 | mask as u32;
    let mut rem = data;
    for _ in 0..10 {
        rem = (rem << 1) ^ ((rem >> 9) * 0x537);
    }
    ((data << 10) | (rem & 0x3FF)) ^ 0x5412
}

fn version_bits(version: usize) -> u32 {
    let data = version as u32;
    let mut rem = data;
    for _ in 0..12 {
        rem = (rem << 1) ^ ((rem >> 11) * 0x1F25);
    }
    (data << 12) | (rem & 0xFFF)
}

fn finder_pattern_at(modules: &[bool], size: usize, row: usize, col: usize, vertical: bool) -> bool {
    const A: [bool; 11] = [true, false, true, true, true, false, true, false, false, false, false];
    const B: [bool; 11] = [false, false, false, false, true, false, true, true, true, false, true];
    let at = |k: usize| if vertical { modules[(row + k) * size + col] } else { modules[row * size + col + k] };
    (0..11).all(|k| at(k) == A[k]) || (0..11).all(|k| at(k) == B[k])
}

fn penalty(modules: &[bool], size: usize) -> i32 {
    let mut score = 0i32;
    for row in 0..size {
        let mut run = 1usize;
        let mut prev = modules[row * size];
        for col in 1..size {
            let cur = modules[row * size + col];
            if cur == prev {
                run += 1;
            } else {
                if run >= 5 {
                    score += 3 + (run - 5) as i32;
                }
                prev = cur;
                run = 1;
            }
        }
        if run >= 5 {
            score += 3 + (run - 5) as i32;
        }
        if size >= 11 {
            for col in 0..=size - 11 {
                if finder_pattern_at(modules, size, row, col, false) {
                    score += 40;
                }
            }
        }
    }
    for col in 0..size {
        let mut run = 1usize;
        let mut prev = modules[col];
        for row in 1..size {
            let cur = modules[row * size + col];
            if cur == prev {
                run += 1;
            } else {
                if run >= 5 {
                    score += 3 + (run - 5) as i32;
                }
                prev = cur;
                run = 1;
            }
        }
        if run >= 5 {
            score += 3 + (run - 5) as i32;
        }
        if size >= 11 {
            for row in 0..=size - 11 {
                if finder_pattern_at(modules, size, row, col, true) {
                    score += 40;
                }
            }
        }
    }
    for row in 0..size.saturating_sub(1) {
        for col in 0..size.saturating_sub(1) {
            let p = modules[row * size + col];
            if modules[row * size + col + 1] == p
                && modules[(row + 1) * size + col] == p
                && modules[(row + 1) * size + col + 1] == p
            {
                score += 3;
            }
        }
    }
    let dark = modules.iter().filter(|m| **m).count() as i32;
    let total = (size * size) as i32;
    score += ((dark * 20 - total * 10).abs() / total) * 10;
    score
}

fn add_ecc_interleave(data: &[u8], version: usize, ecc: QrEcc) -> Vec<u8> {
    let blocks = NUM_BLOCKS[ecc.ordinal()][version] as usize;
    let ecc_len = ECC_PER_BLOCK[ecc.ordinal()][version] as usize;
    let raw_codewords = raw_data_modules(version) / 8;
    let num_short = blocks - raw_codewords % blocks;
    let short_len = raw_codewords / blocks;
    let mut padded: Vec<Vec<u8>> = Vec::with_capacity(blocks);
    let mut offset = 0usize;
    for i in 0..blocks {
        let dat_len = short_len - ecc_len + usize::from(i >= num_short);
        let dat = &data[offset..offset + dat_len];
        offset += dat_len;
        let e = reed_solomon(dat, ecc_len);
        let mut block = dat.to_vec();
        if i < num_short {
            block.push(0);
        }
        block.extend_from_slice(&e);
        padded.push(block);
    }
    let mut out = Vec::with_capacity(raw_data_modules(version) / 8);
    for i in 0..=short_len {
        for (j, block) in padded.iter().enumerate() {
            if i == short_len - ecc_len && j < num_short {
                continue;
            }
            out.push(block[i]);
        }
    }
    out
}

fn build_matrix(version: usize, ecc: QrEcc, codewords: &[u8], mask: usize) -> Vec<bool> {
    let size = 17 + 4 * version;
    let mut grid: Vec<Option<bool>> = vec![None; size * size];
    let set = |grid: &mut Vec<Option<bool>>, x: usize, y: usize, dark: bool| {
        if x < size && y < size {
            grid[y * size + x] = Some(dark);
        }
    };
    for &(cx, cy) in &[(3usize, 3usize), (size - 4, 3), (3, size - 4)] {
        for dy in -4isize..=4 {
            for dx in -4isize..=4 {
                let xx = cx as isize + dx;
                let yy = cy as isize + dy;
                if xx < 0 || yy < 0 || xx >= size as isize || yy >= size as isize {
                    continue;
                }
                let d = dx.abs().max(dy.abs());
                set(&mut grid, xx as usize, yy as usize, d != 2 && d != 4);
            }
        }
    }
    for i in 8..size - 8 {
        let dark = i % 2 == 0;
        set(&mut grid, 6, i, dark);
        set(&mut grid, i, 6, dark);
    }
    let align = alignment_positions(version, size);
    for &ay in &align {
        for &ax in &align {
            if (ax == 6 && ay == 6) || (ax == 6 && ay == size - 7) || (ax == size - 7 && ay == 6) {
                continue;
            }
            for dy in -2isize..=2 {
                for dx in -2isize..=2 {
                    let dark = dx.abs().max(dy.abs()) != 1;
                    set(&mut grid, (ax as isize + dx) as usize, (ay as isize + dy) as usize, dark);
                }
            }
        }
    }
    set(&mut grid, 8, size - 8, true);

    let fmt = format_bits(ecc, mask);
    for i in 0..15usize {
        let bit = (fmt >> i) & 1 == 1;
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
    if version >= 7 {
        let vb = version_bits(version);
        for i in 0..18usize {
            let bit = (vb >> i) & 1 == 1;
            let a = size - 11 + i % 3;
            let b = i / 3;
            grid[b * size + a] = Some(bit);
            grid[a * size + b] = Some(bit);
        }
    }

    let total_bits = codewords.len() * 8;
    let mut bit_index = 0usize;
    let mut col = size as isize - 1;
    let mut upward = true;
    while col > 0 {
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
                let mut dark = if bit_index < total_bits {
                    (codewords[bit_index / 8] >> (7 - bit_index % 8)) & 1 == 1
                } else {
                    false
                };
                bit_index += 1;
                if mask_bit(mask, x, y) {
                    dark = !dark;
                }
                grid[y * size + x] = Some(dark);
            }
        }
        upward = !upward;
        col -= 2;
    }
    grid.into_iter().map(|m| m.unwrap_or(false)).collect()
}

/// Encodes text as a QR matrix with the default ECC level L. Returns None when the text does not
/// fit any version (2953 bytes at level L).
pub fn encode_qr(text: &str) -> Option<QrMatrix> {
    encode_qr_with(text, QrEcc::Low)
}

/// Encodes text as a QR matrix with the requested QrEcc level, automatically choosing the smallest
/// version (1–40) that fits and the lowest-penalty mask. Returns None when the text exceeds the
/// level's capacity.
pub fn encode_qr_with(text: &str, ecc: QrEcc) -> Option<QrMatrix> {
    let bytes = text.as_bytes();
    let mut version = None;
    for candidate in 1..=40usize {
        let needed = 4 + byte_count_bits(candidate) + bytes.len() * 8;
        if needed <= data_codewords(candidate, ecc) * 8 {
            version = Some(candidate);
            break;
        }
    }
    let version = version?;
    let count_bits = byte_count_bits(version);
    let capacity_bits = data_codewords(version, ecc) * 8;
    let mut bits: Vec<bool> = Vec::new();
    let push_bits = |value: u32, count: usize, bits: &mut Vec<bool>| {
        for i in (0..count).rev() {
            bits.push((value >> i) & 1 == 1);
        }
    };
    push_bits(0b0100, 4, &mut bits);
    push_bits(bytes.len() as u32, count_bits, &mut bits);
    for &b in bytes {
        push_bits(b as u32, 8, &mut bits);
    }
    let terminator = (capacity_bits - bits.len()).min(4);
    let target = (bits.len() + terminator).div_ceil(8) * 8;
    bits.resize(target.min(capacity_bits), false);
    let mut data: Vec<u8> = bits
        .chunks(8)
        .map(|chunk| chunk.iter().fold(0u8, |acc, b| (acc << 1) | u8::from(*b)))
        .collect();
    let needed = data_codewords(version, ecc);
    let mut pad = [0xECu8, 0x11].into_iter().cycle();
    while data.len() < needed {
        data.push(pad.next().unwrap_or(0xEC));
    }
    let codewords = add_ecc_interleave(&data, version, ecc);
    let size = 17 + 4 * version;
    let mut best_modules = Vec::new();
    let mut best_score = i32::MAX;
    for mask in 0..8 {
        let modules = build_matrix(version, ecc, &codewords, mask);
        let score = penalty(&modules, size);
        if score < best_score {
            best_score = score;
            best_modules = modules;
        }
    }
    Some(QrMatrix { size, modules: best_modules, version, ecc })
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
pub struct QRCode {
    data: String,
    size: f32,
    padding: f32,
    rounded: bool,
    color: Option<Color>,
    ecc: QrEcc,
    key: Option<String>,
}

impl QRCode {
    /// Data is encoded as UTF-8 bytes in byte mode.
    pub fn new(data: impl Into<String>) -> Self {
        Self { data: data.into(), size: 180.0, padding: 8.0, rounded: true, color: None, ecc: QrEcc::Low, key: None }
    }

    /// Error correction level (default QrEcc::Low); higher levels add redundancy but reduce
    /// capacity.
    pub fn ecc(mut self, ecc: QrEcc) -> Self {
        self.ecc = ecc;
        self
    }

    /// Outer edge length in points (default 180).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(24.0);
        self
    }

    /// Inner quiet-zone padding in points (default 8).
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
        let Some(matrix) = encode_qr_with(&self.data, self.ecc) else {
            return el()
                .key(self.key.unwrap_or_else(|| "qrcode".to_owned()))
                .size(self.size, self.size)
                .center()
                .radius(t.radius.md)
                .fill(t.colors.surface)
                .border(1.0, t.colors.border)
                .child(text(t.labels.qr_too_long.clone()).font(t.typography.caption).color(t.colors.text_muted));
        };
        let ink = self.color.map(|c| c.alpha(1.0)).unwrap_or(t.colors.text);
        let n = matrix.size();
        let radius = if self.rounded { self.size * 0.08 } else { 0.0 };
        let padding = self.padding.min((self.size - 8.0).max(0.0) * 0.5);
        let inner = (self.size - padding * 2.0).max(1.0);

        el()
            .key(self.key.unwrap_or_else(|| "qrcode".to_owned()))
            .size(self.size, self.size)
            .padding(padding)
            .radius(radius)
            .fill(t.colors.surface)
            .role("img")
            .label(fill_template(&t.labels.qr_code, &[("{data}", &self.data)]))
            .shape_with(move |[w, h], _scale| {
                let side = w.min(h);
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
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_short_text_with_finder_patterns() {
        let m = encode_qr("hello").expect("fits version 1");
        assert_eq!(m.version(), 1);
        assert_eq!(m.size(), 21 + 8);
        assert_eq!(m.ecc(), QrEcc::Low);
        assert!(m.is_dark(4, 4));
        assert!(m.is_dark(7, 7));
        assert!(!m.is_dark(5, 5));
        assert!(!m.is_dark(0, 0));
        assert!(!m.is_dark(3, 3));
        assert!(!m.is_dark(m.size() - 1, m.size() - 1));
        let medium = encode_qr(&"a".repeat(60)).unwrap();
        assert!(medium.version() >= 4, "60 bytes needs at least version 4: {}", medium.version());
        let long = encode_qr(&"a".repeat(200)).expect("full range supports 200 bytes");
        assert!(long.version() > medium.version());
        assert!(encode_qr(&"a".repeat(3000)).is_none());
    }

    #[test]
    fn error_correction_levels_trade_capacity_for_redundancy() {
        let payload = "a".repeat(80);
        let low = encode_qr_with(&payload, QrEcc::Low).unwrap();
        let medium = encode_qr_with(&payload, QrEcc::Medium).unwrap();
        let quartile = encode_qr_with(&payload, QrEcc::Quartile).unwrap();
        let high = encode_qr_with(&payload, QrEcc::High).unwrap();
        assert!(low.version() <= medium.version());
        assert!(medium.version() <= quartile.version());
        assert!(quartile.version() <= high.version());
        assert!(high.version() > low.version(), "80 bytes needs more versions at high ECC");
        assert_eq!(low.ecc(), QrEcc::Low);
        assert_eq!(high.ecc(), QrEcc::High);
        assert_eq!((QrEcc::Low.label(), QrEcc::Medium.label(), QrEcc::Quartile.label(), QrEcc::High.label()), ("L", "M", "Q", "H"));
    }

    #[test]
    fn format_information_copies_match_and_leave_room_for_all_data_modules() {
        let m = encode_qr("hello").unwrap();
        let n = m.size;
        let at = |x: usize, y: usize| m.is_dark(x + 4, y + 4);
        let mut format_cells = std::collections::HashSet::new();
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

    #[test]
    fn high_versions_draw_matching_version_information_and_alignment_patterns() {
        let m = encode_qr(&"a".repeat(150)).expect("version 7 fits 150 bytes at L");
        assert_eq!(m.version(), 7);
        assert_eq!(m.size(), 45 + 8);
        let n = m.size;
        let at = |x: usize, y: usize| m.is_dark(x + 4, y + 4);
        let bits = version_bits(7);
        for i in 0..18usize {
            let bit = (bits >> i) & 1 == 1;
            let a = n - 11 + i % 3;
            let b = i / 3;
            assert_eq!(at(a, b), bit, "version info copy A bit {i}");
            assert_eq!(at(b, a), bit, "version info copy B bit {i}");
        }
        let align = alignment_positions(7, n);
        assert_eq!(align, vec![6, 22, 38]);
        for &cy in &align {
            for &cx in &align {
                if (cx == 6 && cy == 6) || (cx == 6 && cy == n - 7) || (cx == n - 7 && cy == 6) {
                    continue;
                }
                assert!(at(cx, cy), "alignment centre ({cx}, {cy}) is dark");
                assert!(!at(cx + 1, cy), "alignment ring is light");
                assert!(at(cx + 2, cy), "alignment outer ring is dark");
            }
        }
    }
}
