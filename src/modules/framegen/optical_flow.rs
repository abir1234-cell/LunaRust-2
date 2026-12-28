pub fn estimate_motion(prev: &[u8], curr: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut motion = vec![0u8; width * height * 4];
    if prev.len() < width * height * 4 || curr.len() < width * height * 4 {
        return motion;
    }
    let block = 8usize;
    let search = 4i32;

    for by in (0..height).step_by(block) {
        for bx in (0..width).step_by(block) {
            let mut best_dx = 0i32;
            let mut best_dy = 0i32;
            let mut best_err = i64::MAX;

            for dy in -search..=search {
                for dx in -search..=search {
                    let mut err = 0i64;
                    'inner: for oy in 0..block {
                        let py = by + oy;
                        if py >= height { break 'inner; }
                        for ox in 0..block {
                            let px = bx + ox;
                            if px >= width { break 'inner; }
                            let cx = px as i32 + dx;
                            let cy = py as i32 + dy;
                            if cx < 0 || cy < 0 || cx >= width as i32 || cy >= height as i32 {
                                continue;
                            }
                            let p_idx = (py * width + px) * 4;
                            let c_idx = ((cy as usize) * width + cx as usize) * 4;
                            for c in 0..3 {
                                let d = prev[p_idx + c] as i64 - curr[c_idx + c] as i64;
                                err += d * d;
                            }
                        }
                    }
                    if err < best_err {
                        best_err = err;
                        best_dx = dx;
                        best_dy = dy;
                    }
                }
            }

            for oy in 0..block {
                let py = by + oy;
                if py >= height { break; }
                for ox in 0..block {
                    let px = bx + ox;
                    if px >= width { break; }
                    let idx = (py * width + px) * 4;
                    let dxb = (best_dx as i16).to_le_bytes();
                    let dyb = (best_dy as i16).to_le_bytes();
                    motion[idx] = dxb[0];
                    motion[idx + 1] = dxb[1];
                    motion[idx + 2] = dyb[0];
                    motion[idx + 3] = dyb[1];
                }
            }
        }
    }
    motion
}
