//! Runtime-dispatched SIMD primitives (AVX2, SSE2, ARM64 NEON, scalar) and SWAR digit parsers.

/// Returns `true` if all bytes in `bytes` are 7-bit ASCII (`< 0x80`).
#[inline]
pub fn is_all_ascii(bytes: &[u8]) -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        if is_x86_feature_detected!("avx2") {
            // SAFETY: CPUID check above confirmed AVX2 is supported on this CPU.
            return unsafe { is_all_ascii_avx2(bytes) };
        }
        // SAFETY: SSE2 is architecturally guaranteed on all x86_64 CPUs.
        unsafe { is_all_ascii_sse2(bytes) }
    }
    #[cfg(target_arch = "aarch64")]
    {
        // SAFETY: NEON is architecturally guaranteed on all aarch64 CPUs.
        return unsafe { is_all_ascii_neon(bytes) };
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        is_all_ascii_scalar(bytes)
    }
}

/// Scalar implementation of `is_all_ascii`.
#[inline]
pub fn is_all_ascii_scalar(bytes: &[u8]) -> bool {
    bytes.iter().all(|&b| b < 0x80)
}

/// Returns the index of the first byte in `bytes` that is not an ASCII digit (`b'0'..=b'9'`),
/// or `bytes.len()` if all bytes are ASCII digits.
#[inline]
pub fn find_non_digit(bytes: &[u8]) -> usize {
    #[cfg(target_arch = "x86_64")]
    {
        if is_x86_feature_detected!("avx2") {
            // SAFETY: CPUID check above confirmed AVX2 is supported on this CPU.
            return unsafe { find_non_digit_avx2(bytes) };
        }
        // SAFETY: SSE2 is architecturally guaranteed on all x86_64 CPUs.
        unsafe { find_non_digit_sse2(bytes) }
    }
    #[cfg(target_arch = "aarch64")]
    {
        // SAFETY: NEON is architecturally guaranteed on all aarch64 CPUs.
        return unsafe { find_non_digit_neon(bytes) };
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        find_non_digit_scalar(bytes)
    }
}

/// Scalar implementation of `find_non_digit`.
#[inline]
pub fn find_non_digit_scalar(bytes: &[u8]) -> usize {
    for (i, &b) in bytes.iter().enumerate() {
        if !b.is_ascii_digit() {
            return i;
        }
    }
    bytes.len()
}

/// Returns the index of the first occurrence of `needle` in `bytes`, or `bytes.len()` if absent.
#[inline]
pub fn find_byte(bytes: &[u8], needle: u8) -> usize {
    #[cfg(target_arch = "x86_64")]
    {
        if is_x86_feature_detected!("avx2") {
            // SAFETY: CPUID check above confirmed AVX2 is supported on this CPU.
            return unsafe { find_byte_avx2(bytes, needle) };
        }
        // SAFETY: SSE2 is architecturally guaranteed on all x86_64 CPUs.
        unsafe { find_byte_sse2(bytes, needle) }
    }
    #[cfg(target_arch = "aarch64")]
    {
        // SAFETY: NEON is architecturally guaranteed on all aarch64 CPUs.
        return unsafe { find_byte_neon(bytes, needle) };
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        find_byte_scalar(bytes, needle)
    }
}

/// Scalar implementation of `find_byte`.
#[inline]
pub fn find_byte_scalar(bytes: &[u8], needle: u8) -> usize {
    for (i, &b) in bytes.iter().enumerate() {
        if b == needle {
            return i;
        }
    }
    bytes.len()
}

/// Returns the index of the first ISO 8601 delimiter (`-`, `:`, `T`, `W`, `Z`, `+`, `.`, `,`)
/// in `bytes`, or `bytes.len()` if none is found.
#[inline]
pub fn find_iso_delim(bytes: &[u8]) -> usize {
    #[cfg(target_arch = "x86_64")]
    {
        if is_x86_feature_detected!("avx2") {
            // SAFETY: CPUID check above confirmed AVX2 is supported on this CPU.
            return unsafe { find_iso_delim_avx2(bytes) };
        }
        // SAFETY: SSE2 is architecturally guaranteed on all x86_64 CPUs.
        unsafe { find_iso_delim_sse2(bytes) }
    }
    #[cfg(target_arch = "aarch64")]
    {
        // SAFETY: NEON is architecturally guaranteed on all aarch64 CPUs.
        return unsafe { find_iso_delim_neon(bytes) };
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        find_iso_delim_scalar(bytes)
    }
}

/// Scalar implementation of `find_iso_delim`.
#[inline]
pub fn find_iso_delim_scalar(bytes: &[u8]) -> usize {
    for (i, &b) in bytes.iter().enumerate() {
        if matches!(b, b'-' | b':' | b'T' | b'W' | b'Z' | b'+' | b'.' | b',') {
            return i;
        }
    }
    bytes.len()
}

/// Parses 2 ASCII digits using branchless arithmetic.
#[inline]
pub fn parse_2d_swar(b: &[u8]) -> Option<u8> {
    if b.len() < 2 {
        return None;
    }
    let d0 = b[0].wrapping_sub(b'0');
    let d1 = b[1].wrapping_sub(b'0');
    if (d0 | d1) > 9 && (d0 > 9 || d1 > 9) {
        return None;
    }
    Some(d0 * 10 + d1)
}

/// Parses 4 ASCII digits using SWAR (SIMD Within A Register).
#[inline]
pub fn parse_4d_swar(b: &[u8]) -> Option<u32> {
    if b.len() < 4 {
        return None;
    }
    let v = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let high_nibble_err = (v & 0xF0F0_F0F0) ^ 0x3030_3030;
    let upper_bound_err = (v.wrapping_add(0x0606_0606) & 0xF0F0_F0F0) ^ 0x3030_3030;
    if (high_nibble_err | upper_bound_err) != 0 {
        return None;
    }
    let d = v & 0x0F0F_0F0F;
    let pairs = (d & 0x00FF_00FF)
        .wrapping_mul(10)
        .wrapping_add((d >> 8) & 0x00FF_00FF);
    Some((pairs & 0xFFFF) * 100 + (pairs >> 16))
}

/// Parses 8 ASCII digits using 64-bit SWAR.
#[inline]
pub fn parse_8d_swar(b: &[u8]) -> Option<u64> {
    if b.len() < 8 {
        return None;
    }
    let v = u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]);
    let high_nibble_err = (v & 0xF0F0_F0F0_F0F0_F0F0) ^ 0x3030_3030_3030_3030;
    let upper_bound_err =
        (v.wrapping_add(0x0606_0606_0606_0606) & 0xF0F0_F0F0_F0F0_F0F0) ^ 0x3030_3030_3030_3030;
    if (high_nibble_err | upper_bound_err) != 0 {
        return None;
    }
    let d = v & 0x0F0F_0F0F_0F0F_0F0F;
    let pairs = (d & 0x00FF_00FF_00FF_00FF)
        .wrapping_mul(10)
        .wrapping_add((d >> 8) & 0x00FF_00FF_00FF_00FF);
    let quads = (pairs & 0x0000_FFFF_0000_FFFF)
        .wrapping_mul(100)
        .wrapping_add((pairs >> 16) & 0x0000_FFFF_0000_FFFF);
    Some((quads & 0xFFFF_FFFF) * 10000 + (quads >> 32))
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn is_all_ascii_avx2(bytes: &[u8]) -> bool {
    use std::arch::x86_64::*;
    let len = bytes.len();
    let ptr = bytes.as_ptr();
    let mut i = 0usize;

    while i + 32 <= len {
        // SAFETY: `i + 32 <= len` ensures 32 readable bytes at `ptr.add(i)`.
        let v = unsafe { _mm256_loadu_si256(ptr.add(i) as *const __m256i) };
        if _mm256_movemask_epi8(v) != 0 {
            return false;
        }
        i += 32;
    }
    // SAFETY: SSE2 is baseline on x86_64; tail slice `&bytes[i..]` is valid.
    unsafe { is_all_ascii_sse2(&bytes[i..]) }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
unsafe fn is_all_ascii_sse2(bytes: &[u8]) -> bool {
    use std::arch::x86_64::*;
    let len = bytes.len();
    let ptr = bytes.as_ptr();
    let mut i = 0usize;

    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` ensures 16 readable bytes at `ptr.add(i)`.
        let v = unsafe { _mm_loadu_si128(ptr.add(i) as *const __m128i) };
        if _mm_movemask_epi8(v) != 0 {
            return false;
        }
        i += 16;
    }
    is_all_ascii_scalar(&bytes[i..])
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn find_non_digit_avx2(bytes: &[u8]) -> usize {
    use std::arch::x86_64::*;
    let len = bytes.len();
    let ptr = bytes.as_ptr();
    let mut i = 0usize;

    let zero = _mm256_set1_epi8(b'0' as i8);
    let bias = _mm256_set1_epi8(i8::MIN);
    let limit = _mm256_set1_epi8((9u8.wrapping_add(0x80)) as i8);

    while i + 32 <= len {
        // SAFETY: `i + 32 <= len` ensures 32 readable bytes at `ptr.add(i)`.
        let v = unsafe { _mm256_loadu_si256(ptr.add(i) as *const __m256i) };
        let sub = _mm256_sub_epi8(v, zero);
        let biased = _mm256_xor_si256(sub, bias);
        let non_digit = _mm256_cmpgt_epi8(biased, limit);
        let mask = _mm256_movemask_epi8(non_digit) as u32;
        if mask != 0 {
            return i + mask.trailing_zeros() as usize;
        }
        i += 32;
    }
    // SAFETY: SSE2 is baseline on x86_64; tail slice `&bytes[i..]` is valid.
    i + unsafe { find_non_digit_sse2(&bytes[i..]) }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
unsafe fn find_non_digit_sse2(bytes: &[u8]) -> usize {
    use std::arch::x86_64::*;
    let len = bytes.len();
    let ptr = bytes.as_ptr();
    let mut i = 0usize;

    let zero = _mm_set1_epi8(b'0' as i8);
    let bias = _mm_set1_epi8(i8::MIN);
    let limit = _mm_set1_epi8((9u8.wrapping_add(0x80)) as i8);

    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` ensures 16 readable bytes at `ptr.add(i)`.
        let v = unsafe { _mm_loadu_si128(ptr.add(i) as *const __m128i) };
        let sub = _mm_sub_epi8(v, zero);
        let biased = _mm_xor_si128(sub, bias);
        let non_digit = _mm_cmpgt_epi8(biased, limit);
        let mask = _mm_movemask_epi8(non_digit) as u32;
        if mask != 0 {
            return i + mask.trailing_zeros() as usize;
        }
        i += 16;
    }
    i + find_non_digit_scalar(&bytes[i..])
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn find_byte_avx2(bytes: &[u8], needle: u8) -> usize {
    use std::arch::x86_64::*;
    let len = bytes.len();
    let ptr = bytes.as_ptr();
    let mut i = 0usize;
    let target = _mm256_set1_epi8(needle as i8);

    while i + 32 <= len {
        // SAFETY: `i + 32 <= len` ensures 32 readable bytes at `ptr.add(i)`.
        let v = unsafe { _mm256_loadu_si256(ptr.add(i) as *const __m256i) };
        let eq = _mm256_cmpeq_epi8(v, target);
        let mask = _mm256_movemask_epi8(eq) as u32;
        if mask != 0 {
            return i + mask.trailing_zeros() as usize;
        }
        i += 32;
    }
    // SAFETY: SSE2 is baseline on x86_64; tail slice `&bytes[i..]` is valid.
    i + unsafe { find_byte_sse2(&bytes[i..], needle) }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
unsafe fn find_byte_sse2(bytes: &[u8], needle: u8) -> usize {
    use std::arch::x86_64::*;
    let len = bytes.len();
    let ptr = bytes.as_ptr();
    let mut i = 0usize;
    let target = _mm_set1_epi8(needle as i8);

    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` ensures 16 readable bytes at `ptr.add(i)`.
        let v = unsafe { _mm_loadu_si128(ptr.add(i) as *const __m128i) };
        let eq = _mm_cmpeq_epi8(v, target);
        let mask = _mm_movemask_epi8(eq) as u32;
        if mask != 0 {
            return i + mask.trailing_zeros() as usize;
        }
        i += 16;
    }
    i + find_byte_scalar(&bytes[i..], needle)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn find_iso_delim_avx2(bytes: &[u8]) -> usize {
    use std::arch::x86_64::*;
    let len = bytes.len();
    let ptr = bytes.as_ptr();
    let mut i = 0usize;

    let d_dash = _mm256_set1_epi8(b'-' as i8);
    let d_colon = _mm256_set1_epi8(b':' as i8);
    let d_t = _mm256_set1_epi8(b'T' as i8);
    let d_w = _mm256_set1_epi8(b'W' as i8);
    let d_z = _mm256_set1_epi8(b'Z' as i8);
    let d_plus = _mm256_set1_epi8(b'+' as i8);
    let d_dot = _mm256_set1_epi8(b'.' as i8);
    let d_comma = _mm256_set1_epi8(b',' as i8);

    while i + 32 <= len {
        // SAFETY: `i + 32 <= len` ensures 32 readable bytes at `ptr.add(i)`.
        let v = unsafe { _mm256_loadu_si256(ptr.add(i) as *const __m256i) };
        let m1 = _mm256_or_si256(_mm256_cmpeq_epi8(v, d_dash), _mm256_cmpeq_epi8(v, d_colon));
        let m2 = _mm256_or_si256(_mm256_cmpeq_epi8(v, d_t), _mm256_cmpeq_epi8(v, d_w));
        let m3 = _mm256_or_si256(_mm256_cmpeq_epi8(v, d_z), _mm256_cmpeq_epi8(v, d_plus));
        let m4 = _mm256_or_si256(_mm256_cmpeq_epi8(v, d_dot), _mm256_cmpeq_epi8(v, d_comma));
        let hits = _mm256_or_si256(_mm256_or_si256(m1, m2), _mm256_or_si256(m3, m4));
        let mask = _mm256_movemask_epi8(hits) as u32;
        if mask != 0 {
            return i + mask.trailing_zeros() as usize;
        }
        i += 32;
    }
    // SAFETY: SSE2 is baseline on x86_64; tail slice `&bytes[i..]` is valid.
    i + unsafe { find_iso_delim_sse2(&bytes[i..]) }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
unsafe fn find_iso_delim_sse2(bytes: &[u8]) -> usize {
    use std::arch::x86_64::*;
    let len = bytes.len();
    let ptr = bytes.as_ptr();
    let mut i = 0usize;

    let d_dash = _mm_set1_epi8(b'-' as i8);
    let d_colon = _mm_set1_epi8(b':' as i8);
    let d_t = _mm_set1_epi8(b'T' as i8);
    let d_w = _mm_set1_epi8(b'W' as i8);
    let d_z = _mm_set1_epi8(b'Z' as i8);
    let d_plus = _mm_set1_epi8(b'+' as i8);
    let d_dot = _mm_set1_epi8(b'.' as i8);
    let d_comma = _mm_set1_epi8(b',' as i8);

    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` ensures 16 readable bytes at `ptr.add(i)`.
        let v = unsafe { _mm_loadu_si128(ptr.add(i) as *const __m128i) };
        let m1 = _mm_or_si128(_mm_cmpeq_epi8(v, d_dash), _mm_cmpeq_epi8(v, d_colon));
        let m2 = _mm_or_si128(_mm_cmpeq_epi8(v, d_t), _mm_cmpeq_epi8(v, d_w));
        let m3 = _mm_or_si128(_mm_cmpeq_epi8(v, d_z), _mm_cmpeq_epi8(v, d_plus));
        let m4 = _mm_or_si128(_mm_cmpeq_epi8(v, d_dot), _mm_cmpeq_epi8(v, d_comma));
        let hits = _mm_or_si128(_mm_or_si128(m1, m2), _mm_or_si128(m3, m4));
        let mask = _mm_movemask_epi8(hits) as u32;
        if mask != 0 {
            return i + mask.trailing_zeros() as usize;
        }
        i += 16;
    }
    i + find_iso_delim_scalar(&bytes[i..])
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn is_all_ascii_neon(bytes: &[u8]) -> bool {
    use std::arch::aarch64::*;
    let len = bytes.len();
    let ptr = bytes.as_ptr();
    let mut i = 0usize;

    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` ensures 16 readable bytes at `ptr.add(i)`.
        let v = unsafe { vld1q_u8(ptr.add(i)) };
        if vmaxvq_u8(v) >= 0x80 {
            return false;
        }
        i += 16;
    }
    is_all_ascii_scalar(&bytes[i..])
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn find_non_digit_neon(bytes: &[u8]) -> usize {
    use std::arch::aarch64::*;
    let len = bytes.len();
    let ptr = bytes.as_ptr();
    let mut i = 0usize;

    let lo = vdupq_n_u8(b'0');
    let hi = vdupq_n_u8(b'9');

    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` ensures 16 readable bytes at `ptr.add(i)`.
        let v = unsafe { vld1q_u8(ptr.add(i)) };
        let ge_lo = vcgeq_u8(v, lo);
        let le_hi = vcleq_u8(v, hi);
        let is_dig = vandq_u8(ge_lo, le_hi);
        if vminvq_u8(is_dig) == 0 {
            return i + find_non_digit_scalar(&bytes[i..i + 16]);
        }
        i += 16;
    }
    i + find_non_digit_scalar(&bytes[i..])
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn find_byte_neon(bytes: &[u8], needle: u8) -> usize {
    use std::arch::aarch64::*;
    let len = bytes.len();
    let ptr = bytes.as_ptr();
    let mut i = 0usize;
    let target = vdupq_n_u8(needle);

    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` ensures 16 readable bytes at `ptr.add(i)`.
        let v = unsafe { vld1q_u8(ptr.add(i)) };
        let eq = vceqq_u8(v, target);
        if vmaxvq_u8(eq) != 0 {
            return i + find_byte_scalar(&bytes[i..i + 16], needle);
        }
        i += 16;
    }
    i + find_byte_scalar(&bytes[i..], needle)
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn find_iso_delim_neon(bytes: &[u8]) -> usize {
    use std::arch::aarch64::*;
    let len = bytes.len();
    let ptr = bytes.as_ptr();
    let mut i = 0usize;

    let d_dash = vdupq_n_u8(b'-');
    let d_colon = vdupq_n_u8(b':');
    let d_t = vdupq_n_u8(b'T');
    let d_w = vdupq_n_u8(b'W');
    let d_z = vdupq_n_u8(b'Z');
    let d_plus = vdupq_n_u8(b'+');
    let d_dot = vdupq_n_u8(b'.');
    let d_comma = vdupq_n_u8(b',');

    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` ensures 16 readable bytes at `ptr.add(i)`.
        let v = unsafe { vld1q_u8(ptr.add(i)) };
        let m1 = vorrq_u8(vceqq_u8(v, d_dash), vceqq_u8(v, d_colon));
        let m2 = vorrq_u8(vceqq_u8(v, d_t), vceqq_u8(v, d_w));
        let m3 = vorrq_u8(vceqq_u8(v, d_z), vceqq_u8(v, d_plus));
        let m4 = vorrq_u8(vceqq_u8(v, d_dot), vceqq_u8(v, d_comma));
        let hits = vorrq_u8(vorrq_u8(m1, m2), vorrq_u8(m3, m4));
        if vmaxvq_u8(hits) != 0 {
            return i + find_iso_delim_scalar(&bytes[i..i + 16]);
        }
        i += 16;
    }
    i + find_iso_delim_scalar(&bytes[i..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simd_alignment_is_all_ascii() {
        let mut buf = [b'a'; 200];
        for offset in 0..32 {
            for len in 0..=128 {
                let slice = &mut buf[offset..offset + len];
                slice.fill(b'0');
                assert_eq!(is_all_ascii(slice), is_all_ascii_scalar(slice));
                assert!(is_all_ascii(slice));
                for pos in 0..len {
                    slice[pos] = 0x80;
                    assert_eq!(is_all_ascii(slice), is_all_ascii_scalar(slice));
                    assert!(!is_all_ascii(slice));
                    slice[pos] = b'0';
                }
            }
        }
    }

    #[test]
    fn test_simd_alignment_find_non_digit() {
        let mut buf = [b'5'; 200];
        for offset in 0..32 {
            for len in 0..=128 {
                let slice = &mut buf[offset..offset + len];
                slice.fill(b'9');
                assert_eq!(find_non_digit(slice), find_non_digit_scalar(slice));
                assert_eq!(find_non_digit(slice), len);
                for pos in 0..len {
                    for &bad in &[b'/', b':', b'-', b'T', b'0' - 1, b'9' + 1, 0xFF] {
                        slice[pos] = bad;
                        assert_eq!(
                            find_non_digit(slice),
                            find_non_digit_scalar(slice),
                            "offset={offset} len={len} pos={pos} bad={bad}"
                        );
                        assert_eq!(find_non_digit(slice), pos);
                    }
                    slice[pos] = b'9';
                }
            }
        }
    }

    #[test]
    fn test_simd_alignment_find_byte() {
        let mut buf = [b'0'; 200];
        for offset in 0..32 {
            for len in 0..=128 {
                let slice = &mut buf[offset..offset + len];
                slice.fill(b'0');
                assert_eq!(find_byte(slice, b'T'), find_byte_scalar(slice, b'T'));
                for pos in 0..len {
                    slice[pos] = b'T';
                    assert_eq!(find_byte(slice, b'T'), find_byte_scalar(slice, b'T'));
                    assert_eq!(find_byte(slice, b'T'), pos);
                    slice[pos] = b'0';
                }
            }
        }
    }

    #[test]
    fn test_simd_alignment_find_iso_delim() {
        let mut buf = [b'0'; 200];
        let delims = *b"-:TWZ+.,";
        for offset in 0..32 {
            for len in 0..=128 {
                let slice = &mut buf[offset..offset + len];
                slice.fill(b'1');
                assert_eq!(find_iso_delim(slice), find_iso_delim_scalar(slice));
                for pos in 0..len {
                    for &d in &delims {
                        slice[pos] = d;
                        assert_eq!(
                            find_iso_delim(slice),
                            find_iso_delim_scalar(slice),
                            "offset={offset} len={len} pos={pos} delim={d}"
                        );
                        assert_eq!(find_iso_delim(slice), pos);
                    }
                    slice[pos] = b'1';
                }
            }
        }
    }

    #[test]
    fn test_swar_digit_parsers() {
        assert_eq!(parse_2d_swar(b"00"), Some(0));
        assert_eq!(parse_2d_swar(b"59"), Some(59));
        assert_eq!(parse_2d_swar(b"9a"), None);
        assert_eq!(parse_2d_swar(b"/9"), None);
        assert_eq!(parse_4d_swar(b"1985"), Some(1985));
        assert_eq!(parse_4d_swar(b"0001"), Some(1));
        assert_eq!(parse_4d_swar(b"9999"), Some(9999));
        assert_eq!(parse_4d_swar(b"19:5"), None);
        assert_eq!(parse_4d_swar(b"19/5"), None);
        assert_eq!(parse_8d_swar(b"20240518"), Some(20240518));
        assert_eq!(parse_8d_swar(b"2024-518"), None);
    }
}
