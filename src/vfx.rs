//! Generator flipbook VFX / partikel 2D (3 fase: Build-up -> Peak -> Dissipation).
use std::f64::consts::TAU;

fn parse_hex(s: &str) -> Result<[u8; 3], String> {
    let c = s.trim_start_matches('#');
    let b = |i: usize| {
        u8::from_str_radix(c.get(i..i + 2).unwrap_or("x"), 16)
            .map_err(|_| format!("warna '{s}' salah"))
    };
    Ok([b(0)?, b(2)?, b(4)?])
}

pub fn buat(
    teks: &str,
    nama: &str,
    png_ke: &str,
    json_ke: &str,
) -> Result<(String, usize), String> {
    let mut gaya = "burst";
    let mut warna = [255u8, 110, 30];
    let mut inti = [255u8, 245, 180];
    let mut frame = 8usize;
    let mut ukuran = 64usize;
    let mut seed = 1u32;

    for b in teks.lines() {
        let w: Vec<&str> = b.split_whitespace().collect();
        if w.first() != Some(&"vfx") {
            continue;
        }
        for tok in &w[1..] {
            if let Some((k, v)) = tok.split_once('=') {
                match k {
                    "gaya" => gaya = v,
                    "warna" => warna = parse_hex(v)?,
                    "inti" => inti = parse_hex(v)?,
                    "frame" => frame = v.parse::<f64>().map_err(|_| "frame salah")? as usize,
                    "ukuran" => ukuran = v.parse::<f64>().map_err(|_| "ukuran salah")? as usize,
                    "seed" => seed = v.parse::<f64>().map_err(|_| "seed salah")? as u32,
                    _ => {}
                }
            }
        }
    }

    let fw = ukuran.clamp(16, 256);
    let n = frame.clamp(1, 32);
    let total_w = fw * n;
    let mut buf = vec![0u8; total_w * fw * 4];

    let blend = |buf: &mut [u8], x: i32, y: i32, rgb: [u8; 3], a: f64| {
        if x < 0 || y < 0 || x >= total_w as i32 || y >= fw as i32 || a <= 0.01 {
            return;
        }
        let i = (y as usize * total_w + x as usize) * 4;
        let sa = a.clamp(0.0, 1.0);
        let da = buf[i + 3] as f64 / 255.0;
        let oa = sa + da * (1.0 - sa);
        if oa > 1e-6 {
            for c in 0..3 {
                let s = rgb[c] as f64 * sa + buf[i + c] as f64 * da * (1.0 - sa);
                buf[i + c] = (s / oa).clamp(0.0, 255.0) as u8;
            }
            buf[i + 3] = (oa * 255.0).clamp(0.0, 255.0) as u8;
        }
    };

    let draw_disc =
        |buf: &mut [u8], ox: f64, cx: f64, cy: f64, r: f64, rgb: [u8; 3], alpha: f64| {
            let ri = r.ceil() as i32 + 1;
            for dy in -ri..=ri {
                for dx in -ri..=ri {
                    let d = ((dx * dx + dy * dy) as f64).sqrt();
                    if d <= r {
                        let edge = ((r - d) / (r * 0.35).max(1.0)).clamp(0.0, 1.0);
                        blend(
                            buf,
                            (ox + cx) as i32 + dx,
                            cy as i32 + dy,
                            rgb,
                            alpha * edge,
                        );
                    }
                }
            }
        };

    // Deterministic particles
    let mut rng = seed.max(1);
    let mut next_f = || -> f64 {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        (rng as f64) / (u32::MAX as f64)
    };
    let parts: Vec<(f64, f64, f64)> = (0..18)
        .map(|_| {
            (
                next_f() * TAU,
                0.35 + next_f() * 0.65,
                0.06 + next_f() * 0.09,
            )
        })
        .collect();

    let half = fw as f64 * 0.5;
    for fi in 0..n {
        let t = if n == 1 {
            0.35
        } else {
            fi as f64 / (n - 1) as f64
        };
        let ox = (fi * fw) as f64;

        // 3-phase curve: Build-up (0..0.2) -> Peak (0.2..0.35) -> Dissipation (0.35..1.0)
        let energy = if t < 0.2 {
            t / 0.2
        } else if t < 0.35 {
            1.0
        } else {
            (1.0 - (t - 0.35) / 0.65).max(0.0)
        };

        match gaya {
            "fire" => {
                for (ang, spd, rad) in &parts {
                    let lift = (t * spd * 1.4 + ang / TAU) % 1.0;
                    let cx = half + (ang.sin() * 0.25 * (1.0 - lift)) * half;
                    let cy = fw as f64 * (0.85 - lift * 0.72);
                    let r = rad * fw as f64 * (1.1 - lift * 0.7);
                    let col = if lift < 0.35 { inti } else { warna };
                    draw_disc(&mut buf, ox, cx, cy, r, col, (1.0 - lift) * 0.9);
                }
            }
            "slash" => {
                let sweep = -0.8 + t * 1.8;
                for s in 0..24 {
                    let u = s as f64 / 23.0;
                    let a = sweep - u * 1.1;
                    let r_arc = half * 0.72;
                    let cx = half + a.cos() * r_arc;
                    let cy = half + a.sin() * r_arc;
                    let thick = (1.0 - u) * fw as f64 * 0.14 * energy;
                    let col = if u < 0.3 { inti } else { warna };
                    draw_disc(&mut buf, ox, cx, cy, thick, col, (1.0 - u) * energy);
                }
            }
            "aura" => {
                let r_ring = half * (0.45 + 0.35 * (t * TAU).sin().abs());
                for s in 0..28 {
                    let a = s as f64 / 28.0 * TAU + t * TAU * 0.5;
                    let cx = half + a.cos() * r_ring;
                    let cy = half + a.sin() * r_ring;
                    draw_disc(&mut buf, ox, cx, cy, fw as f64 * 0.09, warna, 0.75);
                    draw_disc(&mut buf, ox, cx, cy, fw as f64 * 0.04, inti, 0.95);
                }
            }
            _ => {
                // "burst": sharp flash peak + expanding shockwave + flying sparks
                if t < 0.45 {
                    let r_core = half * (0.2 + 0.65 * (t / 0.45));
                    draw_disc(&mut buf, ox, half, half, r_core, warna, energy * 0.85);
                    draw_disc(&mut buf, ox, half, half, r_core * 0.55, inti, energy);
                }
                for (ang, spd, rad) in &parts {
                    let dist = t * spd * half * 0.9;
                    let cx = half + ang.cos() * dist;
                    let cy = half + ang.sin() * dist;
                    let r = rad * fw as f64 * (1.0 - t * 0.75);
                    let col = if t < 0.35 { inti } else { warna };
                    draw_disc(&mut buf, ox, cx, cy, r, col, energy);
                }
            }
        }
    }

    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, total_w as u32, fw as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().map_err(|e| e.to_string())?;
        w.write_image_data(&buf).map_err(|e| e.to_string())?;
    }
    std::fs::write(png_ke, &out).map_err(|e| format!("tidak bisa menulis {png_ke}: {e}"))?;

    let meta = serde_json::json!({
        "image": format!("{nama}.png"),
        "style": gaya,
        "frames": n,
        "frame_width": fw,
        "frame_height": fw,
        "fps": 12,
        "columns": n,
        "rows": 1
    });
    let jtxt = serde_json::to_string_pretty(&meta).map_err(|e| e.to_string())?;
    std::fs::write(json_ke, jtxt).map_err(|e| format!("tidak bisa menulis {json_ke}: {e}"))?;

    Ok((
        format!("OK vfx {nama}: gaya {gaya}, {fw}x{fw} piksel, {n} frame"),
        n,
    ))
}
