//! Engine Sprite & Animasi 2D Vector/Cel-Shaded (2x SSAA + ink outline + 2-tone cel shading + smear slash).
use std::f64::consts::TAU;

fn parse_hex(s: &str) -> Result<[u8; 3], String> {
    let c = s.trim_start_matches('#');
    let b = |i: usize| {
        u8::from_str_radix(c.get(i..i + 2).unwrap_or("x"), 16)
            .map_err(|_| format!("warna '{s}' salah"))
    };
    Ok([b(0)?, b(2)?, b(4)?])
}

fn parse_pair(s: &str) -> Result<(f64, f64), String> {
    let mut it = s.split(',');
    let a: f64 = it
        .next()
        .ok_or("butuh 2 angka")?
        .parse()
        .map_err(|_| format!("'{s}' bukan angka"))?;
    let b: f64 = it
        .next()
        .ok_or("butuh 2 angka")?
        .parse()
        .map_err(|_| format!("'{s}' bukan angka"))?;
    Ok((a, b))
}

fn parse_quad(s: &str) -> Result<(f64, f64, f64, f64), String> {
    let v: Vec<f64> = s
        .split(',')
        .map(|x| x.parse::<f64>().map_err(|_| format!("'{x}' bukan angka")))
        .collect::<Result<_, _>>()?;
    if v.len() != 4 {
        return Err(format!("'{s}' harus 4 angka"));
    }
    Ok((v[0], v[1], v[2], v[3]))
}

/// piksel yang dihitung untuk semua bentuk di semua frame
const MAKS_KERJA: usize = 400_000_000;

enum Bentuk {
    Oval {
        cx: f64,
        cy: f64,
        rx: f64,
        ry: f64,
        rot: f64,
    },
    Kapsul {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        r1: f64,
        r2: f64,
    },
    Poli {
        pts: Vec<(f64, f64)>,
        wave: (f64, f64),
    },
    Tebas {
        cx: f64,
        cy: f64,
        r_out: f64,
        r_in: f64,
        a0: f64,
        a1: f64,
    },
}

struct Lapis {
    bentuk: Bentuk,
    warna: [u8; 3],
    bayang: Option<[u8; 3]>,
    pijar: bool,
    garis: bool,
    bob: (f64, f64),
    sway: (f64, f64),
    vis: Option<(usize, usize)>,
}

type Titik = (f64, f64);

fn sd_oval((px, py): Titik, (cx, cy): Titik, (rx, ry): Titik, rot: f64) -> f64 {
    let dx = px - cx;
    let dy = py - cy;
    let (s, c) = rot.to_radians().sin_cos();
    let lx = dx * c + dy * s;
    let ly = -dx * s + dy * c;
    let k0 = ((lx / rx).powi(2) + (ly / ry).powi(2)).sqrt();
    if k0 < 1e-6 {
        return -rx.min(ry);
    }
    let k1 = ((lx / (rx * rx)).powi(2) + (ly / (ry * ry)).powi(2)).sqrt();
    k0 * (k0 - 1.0) / k1.max(1e-6)
}

fn sd_kapsul((px, py): Titik, (x1, y1): Titik, (x2, y2): Titik, (r1, r2): Titik) -> f64 {
    let pax = px - x1;
    let pay = py - y1;
    let bax = x2 - x1;
    let bay = y2 - y1;
    let l2 = (bax * bax + bay * bay).max(1e-9);
    let h = ((pax * bax + pay * bay) / l2).clamp(0.0, 1.0);
    let dx = pax - bax * h;
    let dy = pay - bay * h;
    (dx * dx + dy * dy).sqrt() - (r1 + (r2 - r1) * h)
}

fn sd_poli(px: f64, py: f64, pts: &[(f64, f64)]) -> f64 {
    let n = pts.len();
    if n < 3 {
        return 1e6;
    }
    let mut d = (px - pts[0].0).powi(2) + (py - pts[0].1).powi(2);
    let mut s = 1.0f64;
    for i in 0..n {
        let j = if i == 0 { n - 1 } else { i - 1 };
        let ex = pts[j].0 - pts[i].0;
        let ey = pts[j].1 - pts[i].1;
        let wx = px - pts[i].0;
        let wy = py - pts[i].1;
        let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey).max(1e-9)).clamp(0.0, 1.0);
        let bx = wx - ex * t;
        let by = wy - ey * t;
        d = d.min(bx * bx + by * by);
        let c1 = py >= pts[i].1;
        let c2 = py < pts[j].1;
        let c3 = ex * wy > ey * wx;
        if (c1 && c2 && c3) || (!c1 && !c2 && !c3) {
            s = -s;
        }
    }
    s * d.sqrt()
}

fn sd_tebas((px, py): Titik, (cx, cy): Titik, (r_out, r_in): Titik, (a0, a1): Titik) -> f64 {
    let dx = px - cx;
    let dy = py - cy;
    let dist = (dx * dx + dy * dy).sqrt();
    let mut ang = dy.atan2(dx).to_degrees();
    // normalisasi sudut ke jangkauan a0..a1
    let mid = (a0 + a1) * 0.5;
    while ang - mid > 180.0 {
        ang -= 360.0;
    }
    while ang - mid < -180.0 {
        ang += 360.0;
    }
    let span = ((a1 - a0).abs() * 0.5).max(1.0);
    let norm = ((ang - mid).abs() / span).clamp(0.0, 2.0);
    if norm >= 1.0 {
        // jarak di luar sudut sapuan
        let edge_rad = (norm - 1.0) * span.to_radians() * dist;
        return edge_rad.max(dist - r_out).max(r_in - dist).max(0.5);
    }
    // menipis tajam ke kedua ujung (crescent smear ala Hollow Knight)
    let taper = (1.0 - norm * norm).powf(0.75);
    let thick = (r_out - r_in).max(1.0) * taper;
    let r_mid = r_out - thick * 0.5;
    (dist - r_mid).abs() - thick * 0.5
}

pub fn buat(
    teks: &str,
    nama: &str,
    png_ke: &str,
    json_ke: &str,
) -> Result<(String, usize), String> {
    let mut ukuran = 128usize;
    let mut frame = 8usize;
    let mut fps = 12usize;
    let mut tinta = [14u8, 16, 26];
    let mut tebal_garis = 2.6f64;
    let mut lapis: Vec<Lapis> = vec![];

    for baris in teks.lines() {
        let w: Vec<&str> = baris.split_whitespace().collect();
        if w.is_empty() {
            continue;
        }
        let mut kv = std::collections::BTreeMap::new();
        let mut pos = vec![];
        for &tok in &w[1..] {
            if let Some((k, v)) = tok.split_once('=') {
                kv.insert(k, v);
            } else {
                pos.push(tok);
            }
        }
        match w[0] {
            "cel2d" => {
                if let Some(&v) = kv.get("ukuran") {
                    ukuran = v.parse::<f64>().map_err(|_| "ukuran salah")? as usize;
                }
                if let Some(&v) = kv.get("frame") {
                    frame = v.parse::<f64>().map_err(|_| "frame salah")? as usize;
                }
                if let Some(&v) = kv.get("fps") {
                    fps = v.parse::<f64>().map_err(|_| "fps salah")? as usize;
                }
                if let Some(&v) = kv.get("garis") {
                    tinta = parse_hex(v)?;
                }
                if let Some(&v) = kv.get("tebal") {
                    tebal_garis = v.parse().map_err(|_| "tebal salah")?;
                }
            }
            "oval" | "kapsul" | "poli" | "tebas" => {
                let warna = parse_hex(pos.get(1).ok_or("warna belum ada")?)?;
                let bayang = kv.get("bayang").map(|s| parse_hex(s)).transpose()?;
                let bob = kv
                    .get("bob")
                    .map(|s| parse_pair(s))
                    .transpose()?
                    .unwrap_or((0.0, 0.0));
                let sway = kv
                    .get("sway")
                    .map(|s| parse_pair(s))
                    .transpose()?
                    .unwrap_or((0.0, 0.0));
                let vis = kv
                    .get("vis")
                    .map(|s| {
                        let (a, b) = parse_pair(s)?;
                        Ok::<_, String>((a as usize, b as usize))
                    })
                    .transpose()?;
                let nyala = |n: &str| kv.get(n).is_some_and(|v| v.parse() == Ok(1.0f64));
                let garis = !nyala("tanpa_garis") && w[0] != "tebas";
                let pijar = w[0] == "tebas" || nyala("pijar");

                let bentuk = match w[0] {
                    "oval" => {
                        let (cx, cy) = parse_pair(kv.get("di").ok_or("oval butuh at=x,y")?)?;
                        let (rx, ry) = parse_pair(kv.get("r").ok_or("oval butuh r=rx,ry")?)?;
                        let rot = kv
                            .get("putar")
                            .map_or(Ok(0.0), |s| s.parse().map_err(|_| "rot salah"))?;
                        Bentuk::Oval {
                            cx,
                            cy,
                            rx,
                            ry,
                            rot,
                        }
                    }
                    "kapsul" => {
                        let (x1, y1, x2, y2) =
                            parse_quad(kv.get("p").ok_or("kapsul butuh p=x1,y1,x2,y2")?)?;
                        let (r1, r2) = parse_pair(kv.get("r").ok_or("kapsul butuh r=r1,r2")?)?;
                        Bentuk::Kapsul {
                            x1,
                            y1,
                            x2,
                            y2,
                            r1,
                            r2,
                        }
                    }
                    "poli" => {
                        let raw = kv.get("p").ok_or("poli butuh p=x,y;x,y;...")?;
                        let pts: Vec<(f64, f64)> =
                            raw.split(';').map(parse_pair).collect::<Result<_, _>>()?;
                        let wave = kv
                            .get("ombak")
                            .map(|s| parse_pair(s))
                            .transpose()?
                            .unwrap_or((0.0, 0.0));
                        Bentuk::Poli { pts, wave }
                    }
                    "tebas" => {
                        let (cx, cy) = parse_pair(kv.get("di").ok_or("tebas butuh at=x,y")?)?;
                        let (r_out, r_in) =
                            parse_pair(kv.get("r").ok_or("tebas butuh r=luar,dalam")?)?;
                        let (a0, a1) = parse_pair(kv.get("busur").ok_or("tebas butuh arc=a0,a1")?)?;
                        Bentuk::Tebas {
                            cx,
                            cy,
                            r_out,
                            r_in,
                            a0,
                            a1,
                        }
                    }
                    _ => unreachable!(),
                };
                lapis.push(Lapis {
                    bentuk,
                    warna,
                    bayang,
                    pijar,
                    garis,
                    bob,
                    sway,
                    vis,
                });
            }
            _ => {}
        }
    }

    let fw = ukuran.clamp(32, 512);
    let n = frame.clamp(1, 32);
    let rn = fw * 2; // 2x SSAA
    let sc = rn as f64 / 100.0; // koordinat resep normalisasi 0..100
    let ol = tebal_garis * (rn as f64 / 256.0);
    let total_w = fw * n;
    if lapis.is_empty() {
        return Err("cel2d belum punya bentuk".into());
    }
    // poligon dihitung per sisi, jadi lebih berat dari bentuk lain
    let beban: usize = lapis
        .iter()
        .map(|l| match &l.bentuk {
            Bentuk::Poli { pts, .. } => 1 + pts.len() / 4,
            _ => 1,
        })
        .sum();
    if beban * n * rn * rn > MAKS_KERJA {
        return Err("cel2d terlalu berat: kecilkan size, frames, atau jumlah bentuk".into());
    }
    let mut sheet = vec![0u8; total_w * fw * 4];

    for fi in 0..n {
        let t = fi as f64 / n.max(1) as f64;
        let mut hi = vec![0.0f64; rn * rn * 4];

        let over = |hi: &mut [f64], idx: usize, rgb: [u8; 3], a: f64, additive: bool| {
            if a <= 0.002 {
                return;
            }
            let sa = a.clamp(0.0, 1.0);
            if additive {
                hi[idx] = (hi[idx] + rgb[0] as f64 / 255.0 * sa).min(1.0);
                hi[idx + 1] = (hi[idx + 1] + rgb[1] as f64 / 255.0 * sa).min(1.0);
                hi[idx + 2] = (hi[idx + 2] + rgb[2] as f64 / 255.0 * sa).min(1.0);
                hi[idx + 3] = (hi[idx + 3] + sa).min(1.0);
                return;
            }
            let da = hi[idx + 3];
            let oa = sa + da * (1.0 - sa);
            if oa > 1e-6 {
                for c in 0..3 {
                    let s = (rgb[c] as f64 / 255.0) * sa + hi[idx + c] * da * (1.0 - sa);
                    hi[idx + c] = s / oa;
                }
                hi[idx + 3] = oa;
            }
        };

        for lp in &lapis {
            if lp.vis.is_some_and(|(f0, f1)| fi < f0 || fi > f1) {
                continue;
            }
            let dy = (t * TAU + lp.bob.1).sin() * lp.bob.0 * sc;
            let dx = (t * TAU + lp.sway.1).sin() * lp.sway.0 * sc;

            // siapkan titik poli teranimasi (wave pada bagian bawah kain/jubah!)
            let anim_pts: Vec<(f64, f64)> = match &lp.bentuk {
                Bentuk::Poli { pts, wave } => {
                    let y_min = pts.iter().map(|p| p.1).fold(f64::MAX, f64::min);
                    let y_max = pts.iter().map(|p| p.1).fold(f64::MIN, f64::max);
                    let y_span = (y_max - y_min).max(1.0);
                    pts.iter()
                        .enumerate()
                        .map(|(i, &(px, py))| {
                            let frac = ((py - y_min) / y_span).clamp(0.0, 1.0);
                            let wx = (t * TAU + wave.1 + i as f64 * 0.9).sin() * wave.0 * frac * sc;
                            let wy = (t * TAU + wave.1 + i as f64 * 0.9).cos()
                                * wave.0
                                * 0.35
                                * frac
                                * sc;
                            (px * sc + dx + wx, py * sc + dy + wy)
                        })
                        .collect()
                }
                _ => vec![],
            };

            for yy in 0..rn {
                let py = yy as f64 + 0.5;
                for xx in 0..rn {
                    let px = xx as f64 + 0.5;
                    let (d, shade_val) = match &lp.bentuk {
                        Bentuk::Oval {
                            cx,
                            cy,
                            rx,
                            ry,
                            rot,
                        } => {
                            let ecx = cx * sc + dx;
                            let ecy = cy * sc + dy;
                            let d = sd_oval((px, py), (ecx, ecy), (rx * sc, ry * sc), *rot);
                            let sv = ((px - ecx) / (rx * sc).max(1.0)) * 0.65
                                + ((py - ecy) / (ry * sc).max(1.0)) * 0.75;
                            (d, sv)
                        }
                        Bentuk::Kapsul {
                            x1,
                            y1,
                            x2,
                            y2,
                            r1,
                            r2,
                        } => {
                            let d = sd_kapsul(
                                (px, py),
                                (x1 * sc + dx, y1 * sc + dy),
                                (x2 * sc + dx, y2 * sc + dy),
                                (r1 * sc, r2 * sc),
                            );
                            let sv =
                                ((px - (x1 + x2) * 0.5 * sc) / ((r1 + r2) * sc).max(1.0)) * 0.6;
                            (d, sv)
                        }
                        Bentuk::Poli { .. } => {
                            let d = sd_poli(px, py, &anim_pts);
                            let sv = (px / rn as f64 - 0.5) * 1.8 + (py / rn as f64 - 0.5) * 0.9;
                            (d, sv)
                        }
                        Bentuk::Tebas {
                            cx,
                            cy,
                            r_out,
                            r_in,
                            a0,
                            a1,
                        } => {
                            let d = sd_tebas(
                                (px, py),
                                (cx * sc + dx, cy * sc + dy),
                                (r_out * sc, r_in * sc),
                                (*a0, *a1),
                            );
                            (d, 0.0)
                        }
                    };

                    let idx = (yy * rn + xx) * 4;
                    if lp.pijar {
                        // efek smear / glow ala Hollow Knight (inti putih terang + halo lembut)
                        let core = (0.8 - d).clamp(0.0, 1.0);
                        let halo = (1.0 - (d / (6.0 * sc)).clamp(0.0, 1.0)).powi(2) * 0.55;
                        if halo > 0.01 {
                            over(&mut hi, idx, lp.warna, halo, true);
                        }
                        if core > 0.01 {
                            let inti = lp.bayang.unwrap_or([255, 255, 255]);
                            over(&mut hi, idx, inti, core * 0.95, false);
                        }
                        continue;
                    }

                    // Garis tinta gelap di tepi luar (0..ol)
                    if lp.garis && d < ol + 1.0 {
                        let ink_a = (ol + 0.5 - d).clamp(0.0, 1.0);
                        over(&mut hi, idx, tinta, ink_a, false);
                    }
                    // Isi cel-shaded 2-nada di dalam (d < 0)
                    if d < 1.0 {
                        let fill_a = (0.5 - d).clamp(0.0, 1.0);
                        let col = match lp.bayang {
                            Some(sh) if shade_val > 0.28 => sh,
                            _ => lp.warna,
                        };
                        over(&mut hi, idx, col, fill_a, false);
                    }
                }
            }
        }

        // 2x2 SSAA downsample ke sprite sheet
        for yy in 0..fw {
            for xx in 0..fw {
                let mut acc = [0.0f64; 4];
                for sy in 0..2 {
                    for sx in 0..2 {
                        let si = ((yy * 2 + sy) * rn + (xx * 2 + sx)) * 4;
                        let a = hi[si + 3];
                        acc[0] += hi[si] * a;
                        acc[1] += hi[si + 1] * a;
                        acc[2] += hi[si + 2] * a;
                        acc[3] += a;
                    }
                }
                let o = (yy * total_w + fi * fw + xx) * 4;
                let a = acc[3] / 4.0;
                if a > 1e-4 {
                    sheet[o] = ((acc[0] / acc[3]).clamp(0.0, 1.0) * 255.0) as u8;
                    sheet[o + 1] = ((acc[1] / acc[3]).clamp(0.0, 1.0) * 255.0) as u8;
                    sheet[o + 2] = ((acc[2] / acc[3]).clamp(0.0, 1.0) * 255.0) as u8;
                    sheet[o + 3] = (a.clamp(0.0, 1.0) * 255.0) as u8;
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
        w.write_image_data(&sheet).map_err(|e| e.to_string())?;
    }
    std::fs::write(png_ke, &out).map_err(|e| format!("tidak bisa menulis {png_ke}: {e}"))?;

    let meta = serde_json::json!({
        "image": format!("{nama}.png"),
        "frames": n,
        "frame_width": fw,
        "frame_height": fw,
        "fps": fps,
        "columns": n,
        "rows": 1
    });
    let jtxt = serde_json::to_string_pretty(&meta).map_err(|e| e.to_string())?;
    std::fs::write(json_ke, jtxt).map_err(|e| format!("tidak bisa menulis {json_ke}: {e}"))?;

    Ok((
        format!("OK cel2d {nama}: {fw}x{fw} piksel, {n} frame ({fps} fps)"),
        n,
    ))
}
