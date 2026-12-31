//! Small SIMD helpers for hot byte-processing paths.
//!
//! SPDX-License-Identifier: MPL-2.0

/// Find the first occurrence of `needle` using SSE2 on x86_64.
#[cfg(target_arch = "x86_64")]
pub fn find_byte(haystack: &[u8], needle: u8) -> Option<usize> {
    use std::arch::x86_64::*;
    unsafe {
        let mut i = 0usize;
        let len = haystack.len();
        let n16 = _mm_set1_epi8(needle as i8);
        while i + 16 <= len {
            let v = _mm_loadu_si128(haystack.as_ptr().add(i) as *const __m128i);
            let eq = _mm_cmpeq_epi8(v, n16);
            let mask = _mm_movemask_epi8(eq) as u32;
            if mask != 0 {
                return Some(i + mask.trailing_zeros() as usize);
            }
            i += 16;
        }
        while i < len {
            if haystack[i] == needle {
                return Some(i);
            }
            i += 1;
        }
        None
    }
}

#[cfg(not(target_arch = "x86_64"))]
pub fn find_byte(haystack: &[u8], needle: u8) -> Option<usize> {
    haystack.iter().position(|&b| b == needle)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "ssse3")]
unsafe fn rgb_to_rgba_ssse3(src: &[u8], out: &mut [u8], pixels: usize) {
    use std::arch::x86_64::*;
    let shuf = _mm_setr_epi8(0, 1, 2, -1, 3, 4, 5, -1, 6, 7, 8, -1, 9, 10, 11, -1);
    let alpha = _mm_setr_epi8(0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1);
    let mut i = 0usize;
    while i + 4 <= pixels && i * 3 + 16 <= src.len() {
        let s = _mm_loadu_si128(src.as_ptr().add(i * 3) as *const __m128i);
        let v = _mm_or_si128(_mm_shuffle_epi8(s, shuf), alpha);
        _mm_storeu_si128(out.as_mut_ptr().add(i * 4) as *mut __m128i, v);
        i += 4;
    }
    while i < pixels {
        let s = i * 3;
        let o = i * 4;
        out[o] = src[s];
        out[o + 1] = src[s + 1];
        out[o + 2] = src[s + 2];
        out[o + 3] = 255;
        i += 1;
    }
}

/// Expand packed RGB8 into RGBA8 (alpha = 255), using SSSE3 when available.
pub fn rgb_to_rgba(src: &[u8], out: &mut [u8]) {
    let pixels = (src.len() / 3).min(out.len() / 4);
    #[cfg(target_arch = "x86_64")]
    {
        if pixels >= 4 && std::is_x86_feature_detected!("ssse3") {
            unsafe { rgb_to_rgba_ssse3(&src[..pixels * 3], &mut out[..pixels * 4], pixels) };
            return;
        }
    }
    for i in 0..pixels {
        let s = i * 3;
        let o = i * 4;
        out[o] = src[s];
        out[o + 1] = src[s + 1];
        out[o + 2] = src[s + 2];
        out[o + 3] = 255;
    }
}
