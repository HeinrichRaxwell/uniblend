//! Generator Tekstur PBR Prosedural (Albedo + Normal Map) murni di Rust (tileable FBM + Voronoi).
use glam::DVec3;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum JenisTekstur {
    Beton,
    Logam,
    Kayu,
    Bata,
    Batu,
}

impl JenisTekstur {
    pub fn dari_str(s: &str) -> Option<Self> {
        match s {
            "concrete" | "beton" => Some(Self::Beton),
            "metal" | "logam" | "baja" => Some(Self::Logam),
            "wood" | "kayu" => Some(Self::Kayu),
            "brick" | "bata" => Some(Self::Bata),
            "stone" | "batu" => Some(Self::Batu),
            _ => None,
        }
    }
}

#[inline]
fn hash2(mut x: i32, mut y: i32, period: i32) -> f64 {
    x = x.rem_euclid(period);
    y = y.rem_euclid(period);
    let mut h = (x as u32)
        .wrapping_mul(374761393)
        .wrapping_add((y as u32).wrapping_mul(668265263));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    h as f64 / u32::MAX as f64
}

fn value_noise(u: f64, v: f64, period: i32) -> f64 {
    let x = u * period as f64;
    let y = v * period as f64;
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f64;
    let fy = y - iy as f64;
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let a = hash2(ix, iy, period);
    let b = hash2(ix + 1, iy, period);
    let c = hash2(ix, iy + 1, period);
    let d = hash2(ix + 1, iy + 1, period);
    (a + (b - a) * sx) + ((c + (d - c) * sx) - (a + (b - a) * sx)) * sy
}

fn fbm(u: f64, v: f64, base_p: i32) -> f64 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut p = base_p;
    for _ in 0..4 {
        sum += value_noise(u, v, p) * amp;
        p *= 2;
        amp *= 0.5;
    }
    sum
}

/// Voronoi tileable: mengembalikan (f1, f2 - f1) untuk retakan / batu / panel
fn voronoi(u: f64, v: f64, cells: i32) -> (f64, f64) {
    let x = u * cells as f64;
    let y = v * cells as f64;
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let mut f1 = 10.0f64;
    let mut f2 = 10.0f64;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let cx = ix + dx;
            let cy = iy + dy;
            let rx = cx as f64 + hash2(cx * 3 + 1, cy * 5 + 2, cells * 7);
            let ry = cy as f64 + hash2(cx * 7 + 3, cy * 11 + 4, cells * 7);
            let d = ((rx - x).powi(2) + (ry - y).powi(2)).sqrt();
            if d < f1 {
                f2 = f1;
                f1 = d;
            } else if d < f2 {
                f2 = d;
            }
        }
    }
    (f1, (f2 - f1).max(0.0))
}

/// Evaluasi warna linear + ketinggian (untuk normal map) pada koordinat UV tileable [0..1)
pub fn eval_uv(jenis: JenisTekstur, wear: f64, base: [f64; 3], u: f64, v: f64) -> ([f64; 3], f64) {
    let u = u.rem_euclid(1.0);
    let v = v.rem_euclid(1.0);
    let w = wear.clamp(0.0, 1.0);

    match jenis {
        JenisTekstur::Beton => {
            let n = fbm(u, v, 8);
            let fine = value_noise(u, v, 32);
            let (_, edge) = voronoi(u, v, 6);
            let crack = if edge < 0.045 * (0.4 + w) {
                1.0 - edge / (0.045 * (0.4 + w))
            } else {
                0.0
            };
            // garis sambungan panel beton halus
            let seam = if u < 0.015 || v < 0.015 { 0.35 } else { 0.0 };
            let shade = (0.86 + 0.28 * n + (fine - 0.5) * 0.14 - crack * 0.32 - seam * 0.25)
                .clamp(0.35, 1.25);
            let height = 0.5 + (n - 0.5) * 0.35 + (fine - 0.5) * 0.15 - crack * 0.45 - seam * 0.3;
            ([base[0] * shade, base[1] * shade, base[2] * shade], height)
        }
        JenisTekstur::Logam => {
            // goresan brushed horizontal + panel + sedikit karat/wear
            let brush = value_noise(u * 0.25, v, 32) * 0.6 + value_noise(u * 0.5, v, 64) * 0.4;
            let n = fbm(u, v, 6);
            let panel_edge = (u.min(1.0 - u)).min(v.min(1.0 - v));
            let seam = if panel_edge < 0.025 {
                1.0 - panel_edge / 0.025
            } else {
                0.0
            };
            let edge_bright = if (0.025..0.055).contains(&panel_edge) {
                w * 0.25
            } else {
                0.0
            };
            let rust = ((n - 0.58) * 3.0 * w).clamp(0.0, 0.65);
            let shade = (0.88 + (brush - 0.5) * 0.22 - seam * 0.38 + edge_bright).clamp(0.35, 1.3);
            let rust_col = [0.22, 0.07, 0.02];
            let col = [
                base[0] * shade * (1.0 - rust) + rust_col[0] * rust,
                base[1] * shade * (1.0 - rust) + rust_col[1] * rust,
                base[2] * shade * (1.0 - rust) + rust_col[2] * rust,
            ];
            let height = 0.5 + (brush - 0.5) * 0.18 - seam * 0.45 + rust * 0.15;
            (col, height)
        }
        JenisTekstur::Kayu => {
            // papan kayu + serat memanjang
            let plank = (v * 4.0).floor() as i32;
            let plank_f = (v * 4.0).fract();
            let gap = if plank_f < 0.04 || plank_f > 0.96 {
                0.55
            } else {
                0.0
            };
            let grain = ((u * 2.0 + fbm(u, v * 0.5, 4) * 1.4) * 18.0).sin() * 0.5 + 0.5;
            let p_var = 0.90 + 0.20 * hash2(plank, 3, 17);
            let shade = (p_var * (0.82 + 0.30 * grain) - gap * 0.45).clamp(0.25, 1.25);
            let height = 0.5 + (grain - 0.5) * 0.22 - gap * 0.5;
            ([base[0] * shade, base[1] * shade, base[2] * shade], height)
        }
        JenisTekstur::Bata => {
            let rows = 6.0;
            let cols = 3.0;
            let ry = v * rows;
            let row = ry.floor() as i32;
            let rx = u * cols + if row % 2 == 0 { 0.0 } else { 0.5 };
            let col_i = rx.floor() as i32;
            let fx = rx.fract();
            let fy = ry.fract();
            let mortar = fx < 0.06 || fx > 0.94 || fy < 0.10 || fy > 0.90;
            let n = fbm(u, v, 8);
            if mortar {
                let m = 0.35 + 0.12 * n;
                ([m * 0.45, m * 0.44, m * 0.42], 0.18 + 0.1 * n)
            } else {
                let b_var = 0.82 + 0.36 * hash2(col_i, row, 19);
                let shade = (b_var * (0.88 + 0.24 * n) - w * 0.12 * (1.0 - n)).clamp(0.3, 1.3);
                (
                    [base[0] * shade, base[1] * shade, base[2] * shade],
                    0.72 + 0.20 * n,
                )
            }
        }
        JenisTekstur::Batu => {
            let (f1, edge) = voronoi(u, v, 5);
            let n = fbm(u, v, 8);
            let seam = if edge < 0.08 { 1.0 - edge / 0.08 } else { 0.0 };
            let shade =
                (0.78 + 0.35 * n + (0.4 - f1).max(0.0) * 0.25 - seam * 0.45).clamp(0.25, 1.25);
            let height = 0.65 + (n - 0.5) * 0.3 - seam * 0.55;
            ([base[0] * shade, base[1] * shade, base[2] * shade], height)
        }
    }
}

/// Sampling triplanar untuk previewer CPU: kembalikan (warna_linear, normal_terganggu)
pub fn sample_triplanar(
    jenis: JenisTekstur,
    wear: f64,
    base: [f64; 3],
    pos: DVec3,
    nrm: DVec3,
) -> ([f64; 3], DVec3) {
    let sc = 0.42; // 1 tile per ~2.4 meter
    let an = nrm.abs();
    let (u, v) = if an.x > an.y && an.x > an.z {
        (pos.z * sc, pos.y * sc)
    } else if an.y > an.z {
        (pos.x * sc, pos.z * sc)
    } else {
        (pos.x * sc, pos.y * sc)
    };
    let eps = 0.008;
    let (col, h0) = eval_uv(jenis, wear, base, u, v);
    let (_, hx) = eval_uv(jenis, wear, base, u + eps, v);
    let (_, hy) = eval_uv(jenis, wear, base, u, v + eps);
    let bump = 0.55;
    let dx = (hx - h0) / eps * bump;
    let dy = (hy - h0) / eps * bump;
    let pert = if an.x > an.y && an.x > an.z {
        DVec3::new(0.0, -dy, -dx)
    } else if an.y > an.z {
        DVec3::new(-dx, 0.0, -dy)
    } else {
        DVec3::new(-dx, -dy, 0.0)
    };
    (col, (nrm + pert * 0.08).normalize_or(nrm))
}

/// Bake pasangan PNG (albedo_png, normal_png) berukuran size x size untuk ditanam langsung ke GLB
pub fn bake_pbr_png(
    jenis: JenisTekstur,
    wear: f64,
    base: [f64; 3],
    size: usize,
) -> (Vec<u8>, Vec<u8>) {
    let mut albedo = vec![0u8; size * size * 4];
    let mut heights = vec![0.0f64; size * size];
    for y in 0..size {
        let v = y as f64 / size as f64;
        for x in 0..size {
            let u = x as f64 / size as f64;
            let (col, h) = eval_uv(jenis, wear, base, u, v);
            heights[y * size + x] = h;
            let o = (y * size + x) * 4;
            albedo[o] = (col[0].clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;
            albedo[o + 1] = (col[1].clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;
            albedo[o + 2] = (col[2].clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;
            albedo[o + 3] = 255;
        }
    }
    let mut normal = vec![0u8; size * size * 4];
    let strength = 2.6;
    for y in 0..size {
        let ym = (y + size - 1) % size;
        let yp = (y + 1) % size;
        for x in 0..size {
            let xm = (x + size - 1) % size;
            let xp = (x + 1) % size;
            let dx = (heights[y * size + xp] - heights[y * size + xm]) * strength;
            let dy = (heights[yp * size + x] - heights[ym * size + x]) * strength;
            let n = DVec3::new(-dx, -dy, 1.0).normalize();
            let o = (y * size + x) * 4;
            normal[o] = ((n.x * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
            normal[o + 1] = ((n.y * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
            normal[o + 2] = ((n.z * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
            normal[o + 3] = 255;
        }
    }

    let encode = |px: &[u8]| -> Vec<u8> {
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, size as u32, size as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(px).unwrap();
        out
    };
    (encode(&albedo), encode(&normal))
}
