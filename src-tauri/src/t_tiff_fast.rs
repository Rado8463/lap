//! Fast path for ordinary TIFF pictures: 8-bit RGB / RGBA, stored in strips, LZW or uncompressed
//! (screenshots, exports of photo editors).
//!
//! The general decoder (`image` / `tiff` crates) unpacks LZW about half as fast and always builds the whole
//! picture; a thumbnail here is reduced row by row right after unpacking. Everything this module does not
//! understand gives `None` and the caller uses the general decoder, so no file is lost by it.

use image::RgbImage;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::sync::Mutex;

/// What the first directory of a TIFF says about the picture.
#[derive(Debug, Clone)]
struct Head {
    width: usize,
    height: usize,
    /// Bytes per pixel in the file (3 or 4).
    samples: usize,
    /// The fourth channel is transparency (otherwise it is ignored).
    alpha: bool,
    lzw: bool,
    predictor: bool,
    orientation: u16,
    rows_per_strip: usize,
    offsets: Vec<u64>,
    byte_counts: Vec<u64>,
}

/// Values of one directory entry (BYTE, SHORT or LONG).
struct Entry {
    kind: u16,
    count: usize,
    /// The four bytes of the value field: the value itself, or the place of the values in the file.
    field: [u8; 4],
}

struct Directory {
    little: bool,
    entries: Vec<(u16, Entry)>,
    /// Another picture follows (RAW files of some cameras keep the real picture there).
    more: bool,
}

/// Pictures above this size go to the general decoder (its limits are well tested).
const MAX_PIXELS: usize = 400_000_000;

impl Directory {
    fn read(file: &mut File) -> Option<Self> {
        let mut head = [0u8; 8];
        file.seek(SeekFrom::Start(0)).ok()?;
        file.read_exact(&mut head).ok()?;
        let little = match &head[..4] {
            b"II\x2a\x00" => true,
            b"MM\x00\x2a" => false,
            _ => return None,
        };
        let mut dir = Directory { little, entries: Vec::new(), more: false };
        let offset = dir.u32(&head[4..8]);
        file.seek(SeekFrom::Start(offset as u64)).ok()?;
        let mut count = [0u8; 2];
        file.read_exact(&mut count).ok()?;
        let count = dir.u16(&count) as usize;
        let mut raw = vec![0u8; count * 12 + 4];
        file.read_exact(&mut raw).ok()?;
        for item in raw[..count * 12].chunks_exact(12) {
            dir.entries.push((
                dir.u16(&item[..2]),
                Entry {
                    kind: dir.u16(&item[2..4]),
                    count: dir.u32(&item[4..8]) as usize,
                    field: item[8..12].try_into().ok()?,
                },
            ));
        }
        dir.more = dir.u32(&raw[count * 12..]) != 0;
        Some(dir)
    }

    fn u16(&self, b: &[u8]) -> u16 {
        let b = [b[0], b[1]];
        if self.little { u16::from_le_bytes(b) } else { u16::from_be_bytes(b) }
    }

    fn u32(&self, b: &[u8]) -> u32 {
        let b = [b[0], b[1], b[2], b[3]];
        if self.little { u32::from_le_bytes(b) } else { u32::from_be_bytes(b) }
    }

    fn has(&self, tag: u16) -> bool {
        self.entries.iter().any(|(t, _)| *t == tag)
    }

    /// All values of a tag; `Some(empty)` when the tag is missing, `None` when it cannot be read.
    fn values(&self, file: &mut File, tag: u16) -> Option<Vec<u64>> {
        let Some((_, entry)) = self.entries.iter().find(|(t, _)| *t == tag) else {
            return Some(Vec::new());
        };
        let size = match entry.kind {
            1 => 1,
            3 => 2,
            4 => 4,
            _ => return None,
        };
        if entry.count > 1_000_000 {
            return None;
        }
        let len = size * entry.count;
        let raw = if len <= 4 {
            entry.field[..len].to_vec()
        } else {
            let mut raw = vec![0u8; len];
            file.seek(SeekFrom::Start(self.u32(&entry.field) as u64)).ok()?;
            file.read_exact(&mut raw).ok()?;
            raw
        };
        Some(
            raw.chunks_exact(size)
                .map(|b| match size {
                    1 => b[0] as u64,
                    2 => self.u16(b) as u64,
                    _ => self.u32(b) as u64,
                })
                .collect(),
        )
    }

    fn value(&self, file: &mut File, tag: u16, default: u64) -> Option<u64> {
        Some(self.values(file, tag)?.first().copied().unwrap_or(default))
    }

    /// An ordinary picture and surely not the RAW file of a camera that uses the extension .tif (Canon 1D,
    /// Kodak DCS, Leaf...): those keep a small RGB preview first and the real data in another directory.
    fn is_plain(&self, file: &mut File) -> bool {
        const SUB_IFDS: u16 = 330;
        const DNG_VERSION: u16 = 50706;
        !self.more
            && !self.has(SUB_IFDS)
            && !self.has(DNG_VERSION)
            // RGB, or greyscale (0, 1); a colour filter array has its own number.
            && matches!(self.value(file, 262, u64::MAX), Some(0..=2))
            && matches!(self.value(file, 259, 1), Some(1 | 5 | 8 | 32946 | 32773))
            // Greyscale data of an unknown sensor could still be RAW: only RGB is certain.
            && self.value(file, 277, 1).is_some_and(|samples| samples >= 3)
    }
}

/// True for a TIFF that LibRaw has nothing to say about; false = not sure.
pub fn is_plain_tiff(file_path: &str) -> bool {
    let Ok(mut file) = File::open(file_path) else { return false };
    Directory::read(&mut file).is_some_and(|dir| dir.is_plain(&mut file))
}

fn read_head(file: &mut File) -> Option<Head> {
    let dir = Directory::read(file)?;
    if !dir.is_plain(file) || dir.has(322) {
        return None; // tiles
    }
    let width = dir.value(file, 256, 0)? as usize;
    let height = dir.value(file, 257, 0)? as usize;
    let samples = dir.value(file, 277, 1)? as usize;
    if width == 0 || height == 0 || width.checked_mul(height)? > MAX_PIXELS || !(3..=4).contains(&samples) {
        return None;
    }
    let bits = dir.values(file, 258)?;
    // 2 = RGB; chunky; bits in the normal order; whole numbers.
    if bits.is_empty()
        || bits.iter().any(|b| *b != 8)
        || dir.value(file, 262, 0)? != 2
        || dir.value(file, 284, 1)? != 1
        || dir.value(file, 266, 1)? != 1
        || dir.value(file, 339, 1)? != 1
    {
        return None;
    }
    let lzw = match dir.value(file, 259, 1)? {
        1 => false,
        5 => true,
        _ => return None,
    };
    let predictor = match dir.value(file, 317, 1)? {
        1 => false,
        2 => lzw, // means nothing without compression
        _ => return None,
    };
    let extra = dir.values(file, 338)?;
    // The same reading as the general decoder: a fourth channel without a description is transparency.
    let alpha = samples == 4 && (extra.is_empty() || matches!(extra[0], 1 | 2));
    let rows_per_strip = (dir.value(file, 278, height as u64)? as usize).clamp(1, height);
    let offsets = dir.values(file, 273)?;
    let byte_counts = dir.values(file, 279)?;
    let strips = height.div_ceil(rows_per_strip);
    if offsets.len() != strips || byte_counts.len() != strips {
        return None;
    }
    Some(Head {
        width,
        height,
        samples,
        alpha,
        lzw,
        predictor,
        orientation: dir.value(file, 274, 1)? as u16,
        rows_per_strip,
        offsets,
        byte_counts,
    })
}

/// Zero bytes behind the packed data: the bit reader takes eight bytes at a time.
const SOURCE_PADDING: usize = 16;
/// Free bytes behind the unpacked data: strings are copied sixteen bytes at a time.
const TARGET_PADDING: usize = 32;
/// The 256 one-byte strings stand in front of the unpacked data, so they need no special handling.
const LITERALS: usize = 256;

/// Unpacks TIFF LZW. `src` ends with `SOURCE_PADDING` zero bytes. The result is
/// `LITERALS` helper bytes, then `size` bytes of data (and padding).
///
/// Every string of the LZW dictionary is a piece of the already written output (the previous string and one
/// byte after it), so the dictionary keeps only its place and length and nothing is copied into it.
fn unpack_lzw(src: &[u8], size: usize) -> Option<Vec<u8>> {
    const CLEAR: usize = 256;
    const END: usize = 257;
    let src_len = src.len().checked_sub(SOURCE_PADDING)?;
    // The old bit order of the TIFF 5 era: left to the general decoder.
    if src_len < 2 || (src[0] == 0 && src[1] & 1 == 1) {
        return None;
    }
    let end = LITERALS + size;
    if end + TARGET_PADDING > u32::MAX as usize {
        return None;
    }
    let mut out = vec![0u8; end + TARGET_PADDING];
    // place | length << 32
    let mut table = [0u64; 4096];
    for i in 0..LITERALS {
        out[i] = i as u8;
        table[i] = i as u64 | 1 << 32;
    }

    let mut bits = 0u64; // unread bits, from the top
    let mut have = 0u32;
    let mut pos = 0usize;
    let mut next = END + 1;
    let mut width = 9u32;
    let mut at = LITERALS;
    let (mut last_at, mut last_len) = (0usize, 0usize);

    while at < end {
        if have < width {
            if pos >= src_len {
                return None; // cut off
            }
            let word = u64::from_be_bytes(src[pos..pos + 8].try_into().ok()?);
            bits |= word >> have;
            let bytes = (63 - have) >> 3;
            pos += bytes as usize;
            have += bytes * 8;
            // Bits of the byte that was taken only partly come again with the next word.
            bits &= !0u64 << (64 - have);
        }
        let code = (bits >> (64 - width)) as usize;
        bits <<= width;
        have -= width;

        if code & !1 == CLEAR {
            if code == END {
                return None; // the data end too early
            }
            next = END + 1;
            width = 9;
            last_len = 0;
            continue;
        }
        // The new string: the previous one and the first byte of this one (it stands right after it).
        let mut fresh = usize::MAX;
        if last_len > 0 && next < 4096 {
            fresh = next;
            table[next] = last_at as u64 | (last_len as u64 + 1) << 32;
            next += 1;
            width = if next >= 2047 { 12 } else if next >= 1023 { 11 } else if next >= 511 { 10 } else { 9 };
        }
        if code >= next {
            return None;
        }
        let entry = table[code];
        let from = entry as u32 as usize;
        let len = (entry >> 32) as usize;
        if at + len > end {
            return None;
        }
        // SAFETY: `from + len <= at + 1` (a string lies in the finished output; only the string made just now
        // ends with the first byte of the one being written) and `at + len <= end`. Whole blocks of 16 bytes
        // reach at most 15 bytes further, inside `TARGET_PADDING`. A block is read before it is written, and
        // blocks never write below `at`, so the bytes that count are never overwritten before they are read.
        unsafe {
            let base = out.as_mut_ptr();
            let mut done = 0;
            loop {
                let block = base.add(from + done).cast::<[u8; 16]>().read_unaligned();
                base.add(at + done).cast::<[u8; 16]>().write_unaligned(block);
                done += 16;
                if done >= len {
                    break;
                }
            }
        }
        if code == fresh {
            out[at + len - 1] = out[at];
        }
        last_at = at;
        last_len = len;
        at += len;
    }
    Some(out)
}

/// Every pixel is stored as the difference from its left neighbour: adds them up.
fn undo_predictor(row: &mut [u8], samples: usize) {
    if samples == 3 {
        let (mut r, mut g, mut b) = (0u8, 0u8, 0u8);
        for px in row.chunks_exact_mut(3) {
            r = r.wrapping_add(px[0]);
            g = g.wrapping_add(px[1]);
            b = b.wrapping_add(px[2]);
            px.copy_from_slice(&[r, g, b]);
        }
        return;
    }
    #[cfg(not(target_arch = "x86_64"))]
    let mut left = [0u8; 4];
    #[cfg(target_arch = "x86_64")]
    let (row, mut left) = {
        use std::arch::x86_64::*;
        let whole = row.len() / 16 * 16;
        let (blocks, rest) = row.split_at_mut(whole);
        // SAFETY: SSE2 is part of every x86-64 processor; each access is one 16-byte block of `blocks`.
        unsafe {
            let mut carry = _mm_setzero_si128();
            for block in blocks.chunks_exact_mut(16) {
                let place = block.as_mut_ptr().cast::<__m128i>();
                let mut x = _mm_loadu_si128(place);
                x = _mm_add_epi8(x, _mm_slli_si128::<4>(x));
                x = _mm_add_epi8(x, _mm_slli_si128::<8>(x));
                x = _mm_add_epi8(x, carry);
                _mm_storeu_si128(place, x);
                carry = _mm_shuffle_epi32::<0xff>(x);
            }
            (rest, _mm_cvtsi128_si32(carry).to_le_bytes())
        }
    };
    for px in row.chunks_exact_mut(4) {
        for c in 0..4 {
            left[c] = left[c].wrapping_add(px[c]);
        }
        px.copy_from_slice(&left);
    }
}

#[inline]
fn blend(value: u8, alpha: u32, background: u32) -> u8 {
    ((value as u32 * alpha + background * (255 - alpha) + 127) / 255) as u8
}

fn is_opaque(row: &[u8]) -> bool {
    row.chunks_exact(4).fold(255u8, |all, px| all & px[3]) == 255
}

impl Head {
    fn row_len(&self) -> usize {
        self.width * self.samples
    }

    fn strip_rows(&self, strip: usize) -> usize {
        self.rows_per_strip.min(self.height - strip * self.rows_per_strip)
    }

    /// Unpacked rows of one strip (the predictor is still to be undone) and the place where they start.
    fn read_strip(&self, file: &mut File, strip: usize) -> Option<(Vec<u8>, usize)> {
        let size = self.strip_rows(strip) * self.row_len();
        let packed = self.byte_counts[strip] as usize;
        let limit = if self.lzw { size.saturating_mul(2) + 1024 } else { size };
        file.seek(SeekFrom::Start(self.offsets[strip])).ok()?;
        if !self.lzw {
            if packed < size {
                return None;
            }
            let mut data = vec![0u8; size];
            file.read_exact(&mut data).ok()?;
            return Some((data, 0));
        }
        if packed > limit {
            return None;
        }
        let mut src = vec![0u8; packed + SOURCE_PADDING];
        file.read_exact(&mut src[..packed]).ok()?;
        Some((unpack_lzw(&src, size)?, LITERALS))
    }

    /// Finishes one row of the file and writes it as RGB over `background` (0xRRGGBB).
    fn convert_row(&self, row: &mut [u8], target: &mut [u8], background: u32) {
        if self.predictor {
            undo_predictor(row, self.samples);
        }
        if self.samples == 3 {
            target.copy_from_slice(row);
            return;
        }
        if !self.alpha || is_opaque(row) {
            for (src, dst) in row.chunks_exact(4).zip(target.chunks_exact_mut(3)) {
                dst.copy_from_slice(&src[..3]);
            }
            return;
        }
        let back = [(background >> 16) & 255, (background >> 8) & 255, background & 255];
        for (src, dst) in row.chunks_exact(4).zip(target.chunks_exact_mut(3)) {
            for c in 0..3 {
                dst[c] = blend(src[c], src[3] as u32, back[c]);
            }
        }
    }
}

/// The whole picture over `background` (0xRRGGBB) and its orientation tag (not applied yet), on all cores.
/// `on_thread` runs first on every helper thread.
pub fn decode_rgb(file_path: &str, background: u32, on_thread: fn()) -> Option<(RgbImage, u16)> {
    let mut file = File::open(file_path).ok()?;
    let head = read_head(&mut file)?;
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 16);
    let row_in = head.row_len();
    let row_out = head.width * 3;
    let mut out = vec![0u8; row_out * head.height];
    let strips = head.offsets.len();

    if strips >= 4 && threads > 1 {
        // Many strips: each core takes the next one.
        let work = Mutex::new(out.chunks_mut(head.rows_per_strip * row_out).enumerate());
        let failed = std::sync::atomic::AtomicBool::new(false);
        std::thread::scope(|scope| {
            for _ in 0..threads.min(strips) {
                scope.spawn(|| {
                    on_thread();
                    let done = (|| -> Option<()> {
                        let mut file = File::open(file_path).ok()?;
                        loop {
                            if failed.load(std::sync::atomic::Ordering::Relaxed) {
                                return Some(());
                            }
                            let Some((strip, target)) = work.lock().ok()?.next() else { return Some(()) };
                            let (mut data, start) = head.read_strip(&mut file, strip)?;
                            let rows = data[start..].chunks_exact_mut(row_in);
                            for (row, target) in rows.zip(target.chunks_exact_mut(row_out)) {
                                head.convert_row(row, target, background);
                            }
                        }
                    })();
                    if done.is_none() {
                        failed.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                });
            }
        });
        if failed.into_inner() {
            return None;
        }
    } else {
        // One big strip: unpacking cannot be divided, the rest of the work can.
        for (strip, target) in out.chunks_mut(head.rows_per_strip * row_out).enumerate() {
            let (mut data, start) = head.read_strip(&mut file, strip)?;
            let rows = head.strip_rows(strip);
            let per_thread = rows.div_ceil(threads).max(1);
            let data = &mut data[start..start + rows * row_in];
            std::thread::scope(|scope| {
                for (data, target) in data.chunks_mut(per_thread * row_in).zip(target.chunks_mut(per_thread * row_out)) {
                    let head = &head;
                    scope.spawn(move || {
                        on_thread();
                        for (row, target) in data.chunks_exact_mut(row_in).zip(target.chunks_exact_mut(row_out)) {
                            head.convert_row(row, target, background);
                        }
                    });
                }
            });
        }
    }
    let picture = RgbImage::from_raw(head.width as u32, head.height as u32, out)?;
    Some((picture, head.orientation))
}

/// The picture made smaller by a whole number (averages of n x n pixels), at least twice as large as the
/// thumbnail that is made from it. Transparent places show the grey `background`. The orientation is not applied.
pub fn decode_reduced(file_path: &str, target: impl Fn(u32, u32) -> (u32, u32), background: u8) -> Option<RgbImage> {
    let mut file = File::open(file_path).ok()?;
    let head = read_head(&mut file)?;
    let (width, height, samples) = (head.width, head.height, head.samples);
    let (small_w, small_h) = target(width as u32, height as u32);
    let step = (width / (2 * small_w.max(1) as usize)).min(height / (2 * small_h.max(1) as usize)).clamp(1, 64);
    let (out_w, out_h) = (width.div_ceil(step), height.div_ceil(step));
    let mut out = vec![0u8; out_w * out_h * 3];
    let row_len = head.row_len();
    let mut sums = vec![0u16; row_len]; // 64 rows x 255 fit
    let mut summed = 0usize;
    let mut out_rows = out.chunks_exact_mut(out_w * 3);

    for strip in 0..head.offsets.len() {
        let (mut data, start) = head.read_strip(&mut file, strip)?;
        let last_strip = strip + 1 == head.offsets.len();
        let rows = head.strip_rows(strip);
        for (index, row) in data[start..start + rows * row_len].chunks_exact_mut(row_len).enumerate() {
            if head.predictor {
                undo_predictor(row, samples);
            }
            if head.alpha && !is_opaque(row) {
                for px in row.chunks_exact_mut(4) {
                    for c in 0..3 {
                        px[c] = blend(px[c], px[3] as u32, background as u32);
                    }
                }
            }
            for (sum, value) in sums.iter_mut().zip(row.iter()) {
                *sum += *value as u16;
            }
            summed += 1;
            if summed < step && !(last_strip && index + 1 == rows) {
                continue;
            }
            let target = out_rows.next()?;
            for (cells, dst) in sums.chunks(step * samples).zip(target.chunks_exact_mut(3)) {
                let mut total = [0u32; 3];
                for px in cells.chunks_exact(samples) {
                    for c in 0..3 {
                        total[c] += px[c] as u32;
                    }
                }
                let count = (cells.len() / samples * summed) as u32;
                for c in 0..3 {
                    dst[c] = ((total[c] + count / 2) / count) as u8;
                }
            }
            sums.fill(0);
            summed = 0;
        }
    }
    RgbImage::from_raw(out_w as u32, out_h as u32, out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::ImageEncoder;

    fn folder(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("lap-tiff-fast-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Flat areas, gradients and noise: long strings, strings that refer to themselves and a full dictionary.
    fn picture(width: usize, height: usize, samples: usize) -> Vec<u8> {
        let mut seed = 7u32;
        let mut out = Vec::with_capacity(width * height * samples);
        for y in 0..height {
            for x in 0..width {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let noise = (seed >> 24) as u8;
                let px = match (x * 4 / width, y * 2 / height) {
                    (0, _) => [40, 40, 40],
                    (1, _) => [x as u8, y as u8, (x + y) as u8],
                    (2, 0) => [noise, noise ^ 0x55, noise.wrapping_mul(3)],
                    _ => [200, (x / 9) as u8, 10],
                };
                out.extend_from_slice(&px);
                if samples == 4 {
                    out.push(if x % 97 == 0 && y > height / 2 { noise } else { 255 });
                }
            }
        }
        out
    }

    /// Plain TIFF LZW: 9 to 12 bits, the dictionary is cleared when it is full.
    fn pack_lzw(data: &[u8]) -> Vec<u8> {
        let (mut out, mut bits, mut have) = (Vec::new(), 0u32, 0u32);
        let mut put = |code: u16, width: u32, out: &mut Vec<u8>| {
            bits = bits << width | code as u32;
            have += width;
            while have >= 8 {
                have -= 8;
                out.push((bits >> have) as u8);
            }
            bits &= (1 << have) - 1;
        };
        let mut table = std::collections::HashMap::<(u16, u8), u16>::new();
        let (mut next, mut width) = (258u16, 9u32);
        put(256, 9, &mut out);
        let mut current = data[0] as u16;
        for &byte in &data[1..] {
            if let Some(&longer) = table.get(&(current, byte)) {
                current = longer;
                continue;
            }
            put(current, width, &mut out);
            table.insert((current, byte), next);
            next += 1;
            width = match next { 0..=511 => 9, 512..=1023 => 10, 1024..=2047 => 11, _ => 12 };
            if next == 4095 {
                put(256, 12, &mut out);
                table.clear();
                (next, width) = (258, 9);
            }
            current = byte as u16;
        }
        put(current, width, &mut out);
        // The reader has one string more by now, which may already mean a wider code.
        put(257, match next + 1 { 0..=511 => 9, 512..=1023 => 10, 1024..=2047 => 11, _ => 12 }, &mut out);
        put(0, 7, &mut out);
        out
    }

    /// A small TIFF writer: the encoders at hand cannot choose predictor and strip size freely.
    fn write_tiff(path: &std::path::Path, data: &[u8], w: usize, h: usize, samples: usize, rows: usize, lzw: bool, predictor: bool, extra_tags: &[(u16, u32)]) {
        let row_len = w * samples;
        let mut file = b"II\x2a\x00\0\0\0\0".to_vec();
        let (mut offsets, mut counts) = (vec![], vec![]);
        for strip in data.chunks(rows * row_len) {
            let mut strip = strip.to_vec();
            if predictor {
                for row in strip.chunks_exact_mut(row_len) {
                    for i in (samples..row_len).rev() {
                        row[i] = row[i].wrapping_sub(row[i - samples]);
                    }
                }
            }
            if lzw {
                strip = pack_lzw(&strip);
            }
            offsets.push(file.len() as u32);
            counts.push(strip.len() as u32);
            file.extend_from_slice(&strip);
        }
        let place = |list: &[u32], file: &mut Vec<u8>| -> u32 {
            if list.len() == 1 {
                return list[0];
            }
            let at = file.len() as u32;
            list.iter().for_each(|v| file.extend_from_slice(&v.to_le_bytes()));
            at
        };
        let count = offsets.len() as u32;
        let offsets = place(&offsets, &mut file);
        let counts = place(&counts, &mut file);
        let bits = file.len() as u32;
        (0..samples).for_each(|_| file.extend_from_slice(&8u16.to_le_bytes()));
        let mut tags = vec![
            (256u16, 4u16, 1u32, w as u32),
            (257, 4, 1, h as u32),
            (258, 3, samples as u32, bits),
            (259, 3, 1, if lzw { 5 } else { 1 }),
            (262, 3, 1, 2),
            (273, 4, count, offsets),
            (277, 3, 1, samples as u32),
            (278, 4, 1, rows as u32),
            (279, 4, count, counts),
            (317, 3, 1, if predictor { 2 } else { 1 }),
        ];
        if samples == 4 {
            tags.push((338, 3, 1, 2));
        }
        tags.extend(extra_tags.iter().map(|(tag, value)| (*tag, 4, 1, *value)));
        tags.sort();
        let ifd = file.len() as u32;
        file[4..8].copy_from_slice(&ifd.to_le_bytes());
        file.extend_from_slice(&(tags.len() as u16).to_le_bytes());
        for (tag, kind, count, value) in tags {
            file.extend_from_slice(&tag.to_le_bytes());
            file.extend_from_slice(&kind.to_le_bytes());
            file.extend_from_slice(&count.to_le_bytes());
            file.extend_from_slice(&value.to_le_bytes());
        }
        file.extend_from_slice(&[0; 4]);
        std::fs::write(path, file).unwrap();
    }

    fn general(path: &str, background: u32) -> RgbImage {
        let back = [(background >> 16) & 255, (background >> 8) & 255, background & 255];
        let img = image::ImageReader::open(path).unwrap().decode().unwrap().into_rgba8();
        RgbImage::from_fn(img.width(), img.height(), |x, y| {
            let p = img.get_pixel(x, y).0;
            image::Rgb([0, 1, 2].map(|c| blend(p[c], p[3] as u32, back[c])))
        })
    }

    #[test]
    fn whole_picture_equals_the_general_decoder() {
        let dir = folder("whole");
        for samples in [3, 4] {
            // 613 is not divisible by 4 pixels (the SSE2 block)
            let (w, h) = (613, 421);
            let data = picture(w, h, samples);
            for rows in [h, 200, 16, 1] {
                for (lzw, predictor) in [(true, true), (true, false), (false, false)] {
                    let path = dir.join("a.tif");
                    write_tiff(&path, &data, w, h, samples, rows, lzw, predictor, &[(274, 6)]);
                    let path = path.to_str().unwrap();
                    let (fast, orientation) = decode_rgb(path, 0x336699, || {}).expect("fast decoder");
                    assert_eq!(orientation, 6);
                    assert!(fast == general(path, 0x336699), "{samples} samples, {rows} rows, lzw {lzw}, predictor {predictor}");
                }
            }
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn reduced_picture_is_the_average_of_the_whole_one() {
        let dir = folder("reduced");
        let (w, h) = (1003, 502);
        for (samples, rows) in [(3, h), (4, h), (4, 7)] {
            let path = dir.join("a.tif");
            write_tiff(&path, &picture(w, h, samples), w, h, samples, rows, true, true, &[]);
            let path = path.to_str().unwrap();
            let small = decode_reduced(path, |_, _| (125, 62), 90).unwrap();
            assert_eq!(small.dimensions(), (251, 126)); // 4 x 4, the last column 3 and the last row 2 pixels
            let whole = general(path, 0x5a5a5a);
            for (x, y) in [(0, 0), (100, 50), (130, 20), (250, 125), (250, 3), (7, 125)] {
                let cells: Vec<_> = (y * 4..(y * 4 + 4).min(h as u32))
                    .flat_map(|yy| (x * 4..(x * 4 + 4).min(w as u32)).map(move |xx| (xx, yy)))
                    .map(|(xx, yy)| whole.get_pixel(xx, yy).0)
                    .collect();
                for c in 0..3 {
                    let n = cells.len() as u32;
                    let mean = (cells.iter().map(|p| p[c] as u32).sum::<u32>() + n / 2) / n;
                    assert_eq!(small.get_pixel(x, y).0[c] as u32, mean, "{x},{y}");
                }
            }
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn damaged_and_other_files_are_left_to_the_general_decoder() {
        let dir = folder("other");
        let (w, h) = (300, 200);
        let path = dir.join("a.tif");
        let file = path.to_str().unwrap();
        write_tiff(&path, &picture(w, h, 4), w, h, 4, h, true, true, &[]);
        let good = std::fs::read(&path).unwrap();
        // Damaged data must never panic or read outside the buffers.
        let mut seed = 1u32;
        for round in 0..300usize {
            let mut bad = good.clone();
            for _ in 0..=round % 5 {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let at = 8 + seed as usize % (bad.len() - 200);
                bad[at] = (seed >> 13) as u8;
            }
            std::fs::write(&path, &bad).unwrap();
            let _ = decode_rgb(file, 0, || {});
            let _ = decode_reduced(file, |_, _| (30, 20), 90);
        }
        std::fs::write(&path, &good[..good.len() / 2]).unwrap();
        assert!(decode_rgb(file, 0, || {}).is_none());

        // Signs of a RAW file: LibRaw must still see it.
        write_tiff(&path, &picture(w, h, 3), w, h, 3, h, false, false, &[(330, 8)]);
        assert!(!is_plain_tiff(file) && decode_rgb(file, 0, || {}).is_none());
        write_tiff(&path, &picture(w, h, 3), w, h, 3, h, false, false, &[(50706, 1)]);
        assert!(!is_plain_tiff(file));

        // 16 bits per channel: an ordinary picture, but not for this decoder.
        let deep: Vec<u8> = (0..30 * 20 * 6).map(|i| i as u8).collect();
        image::codecs::tiff::TiffEncoder::new(std::fs::File::create(&path).unwrap())
            .write_image(&deep, 30, 20, image::ExtendedColorType::Rgb16)
            .unwrap();
        assert!(is_plain_tiff(file) && decode_rgb(file, 0, || {}).is_none());
        let _ = std::fs::remove_dir_all(dir);
    }

    /// `LAP_TIFF_BENCH=folder cargo test tiff_bench -- --ignored --nocapture`: compares real files with the general decoder.
    #[test]
    #[ignore]
    fn tiff_bench() {
        let Ok(dir) = std::env::var("LAP_TIFF_BENCH") else { return };
        let time = |f: &mut dyn FnMut()| (0..3).map(|_| { let t = std::time::Instant::now(); f(); t.elapsed().as_secs_f64() * 1e3 }).fold(f64::MAX, f64::min);
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path().to_string_lossy().to_string();
            if !crate::t_libraw::is_tiff_path(&path) {
                continue;
            }
            let fast = decode_rgb(&path, 0x5a5a5a, || {});
            let same = fast.as_ref().map(|(img, _)| *img == general(&path, 0x5a5a5a));
            let full = time(&mut || { let _ = decode_rgb(&path, 0x5a5a5a, || {}); });
            let old_decode = time(&mut || { let _ = image::ImageReader::open(&path).unwrap().decode(); });
            let thumb = time(&mut || { let _ = crate::t_image::get_image_thumbnail(&path, 1, 512); });
            let dims = time(&mut || { let _ = crate::t_image::get_image_dimensions(&path); });
            println!("BENCH plain {} same {same:?} | old decode {old_decode:.1} | full {full:.1} | thumbnail {thumb:.1} | dims {dims:.2} | {:?}", is_plain_tiff(&path), entry.file_name());
        }
    }
}
