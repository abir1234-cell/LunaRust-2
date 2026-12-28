pub fn blend_rgba(prev: &[u8], curr: &[u8], alpha: f32) -> Vec<u8> {
    let a = alpha.clamp(0.0, 1.0);
    let n = prev.len().min(curr.len());
    let mut out = vec![0u8; n];
    for i in 0..n {
        let p = prev[i] as f32;
        let c = curr[i] as f32;
        out[i] = (p + (c - p) * a).round().clamp(0.0, 255.0) as u8;
    }
    out
}

pub fn blend_rgba_motion(
    prev: &[u8],
    curr: &[u8],
    motion: &[u8],
    width: usize,
    height: usize,
    alpha: f32,
) -> Vec<u8> {
    let a = alpha.clamp(0.0, 1.0);
    let mut out = vec![0u8; width * height * 4];
    if prev.len() < width * height * 4 || curr.len() < width * height * 4 {
        return out;
    }
    for y in 0..height {
        for x in 0..width {
            let idx = (y * width + x) * 4;
            let mv_idx = (y * width + x) * 4;
            let dx = i16::from_le_bytes([motion[mv_idx], motion[mv_idx + 1]]) as f32 * a;
            let dy = i16::from_le_bytes([motion[mv_idx + 2], motion[mv_idx + 3]]) as f32 * a;
            let sx = (x as f32 + dx).round() as isize;
            let sy = (y as f32 + dy).round() as isize;
            if sx >= 0 && sx < width as isize && sy >= 0 && sy < height as isize {
                let p_idx = ((sy as usize) * width + sx as usize) * 4;
                for c in 0..4 {
                    let p = prev[p_idx + c] as f32;
                    let cc = curr[idx + c] as f32;
                    out[idx + c] = (p + (cc - p) * a).round().clamp(0.0, 255.0) as u8;
                }
            } else {
                for c in 0..4 {
                    out[idx + c] = curr[idx + c];
                }
            }
        }
    }
    out
}
