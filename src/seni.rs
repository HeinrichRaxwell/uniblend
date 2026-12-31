//! Gambar 2D langsung dari bentuk: ikon, tombol, tile, dan animasi frame demi frame.
//! Koordinat piksel, (0,0) di kiri atas. Masukannya sudah diperiksa `tabel`.
use std::collections::BTreeMap;

const MAKS_KERJA: usize = 60_000_000;

enum Bentuk {
    Kotak {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        r: f64,
    },
    Bulat {
        x: f64,
        y: f64,
        rx: f64,
        ry: f64,
    },
    Poli(Vec<(f64, f64)>),
    Garis(Vec<(f64, f64)>, f64),
    Bintik {
        peluang: f64,
        seed: u64,
    },
}
struct Lapis {
    bentuk: Bentuk,
    warna: Option<[u8; 3]>,
    frame: Vec<usize>,
}

fn angka(s: &str) -> Vec<f64> {
    s.split(',').filter_map(|x| x.parse().ok()).collect()
}
fn warna(s: &str) -> Option<[u8; 3]> {
    let h = s.strip_prefix('#')?;
    let b = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
    Some([b(0)?, b(2)?, b(4)?])
}
fn titik(s: &str) -> Vec<(f64, f64)> {
    s.split(';')
        .map(|t| {
            let a = angka(t);
            (a[0], a[1])
        })
        .collect()
}

fn kena(b: &Bentuk, px: f64, py: f64) -> bool {
    match b {
        Bentuk::Kotak { x, y, w, h, r } => {
            if px < *x || py < *y || px > x + w || py > y + h {
                return false;
            }
            let r = r.min(w / 2.).min(h / 2.);
            let dx = (x + r - px).max(px - (x + w - r)).max(0.);
            let dy = (y + r - py).max(py - (y + h - r)).max(0.);
            dx * dx + dy * dy <= r * r
        }
        Bentuk::Bulat { x, y, rx, ry } => ((px - x) / rx).powi(2) + ((py - y) / ry).powi(2) <= 1.,
        Bentuk::Poli(p) => {
            let mut dalam = false;
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                if (a.1 > py) != (b.1 > py) && px < (b.0 - a.0) * (py - a.1) / (b.1 - a.1) + a.0 {
                    dalam = !dalam
                }
            }
            dalam
        }
        Bentuk::Garis(p, l) => p.windows(2).any(|s| {
            let (a, b) = (s[0], s[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let u =
                (((px - a.0) * dx + (py - a.1) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0., 1.);
            (px - a.0 - u * dx).hypot(py - a.1 - u * dy) <= l / 2.
        }),
        Bentuk::Bintik { peluang, seed } => {
            // acak tetap per piksel, jadi tile dan hasil ulangnya sama
            let mut h = (px.floor() as u64) << 32
                ^ (py.floor() as u64)
                ^ seed.wrapping_mul(0x9E3779B97F4A7C15);
            h = (h ^ (h >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            h = (h ^ (h >> 27)).wrapping_mul(0x94D049BB133111EB);
            ((h ^ (h >> 31)) % 10_000) as f64 / 10_000. < *peluang
        }
    }
}

/// kotak pembatas, supaya tiap bentuk hanya menghitung pikselnya sendiri
fn batas(b: &Bentuk, w: f64, h: f64) -> (usize, usize, usize, usize) {
    let dari = |p: &[(f64, f64)], tepi: f64| {
        let mut o = (w, h, 0f64, 0f64);
        for q in p {
            o = (
                o.0.min(q.0 - tepi),
                o.1.min(q.1 - tepi),
                o.2.max(q.0 + tepi),
                o.3.max(q.1 + tepi),
            )
        }
        o
    };
    let (x0, y0, x1, y1) = match b {
        Bentuk::Kotak { x, y, w, h, .. } => (*x, *y, x + w, y + h),
        Bentuk::Bulat { x, y, rx, ry } => (x - rx, y - ry, x + rx, y + ry),
        Bentuk::Poli(p) => dari(p, 0.),
        Bentuk::Garis(p, l) => dari(p, l / 2.),
        Bentuk::Bintik { .. } => (0., 0., w, h),
    };
    let jepit = |v: f64, m: f64| v.clamp(0., m) as usize;
    (
        jepit(x0.floor(), w),
        jepit(y0.floor(), h),
        jepit(x1.ceil(), w),
        jepit(y1.ceil(), h),
    )
}

/// hasil: (lebar satu frame, tinggi, jumlah frame, piksel RGBA lembar mendatar)
pub fn gambar(teks: &str) -> Result<(usize, usize, usize, Vec<u8>), String> {
    let (mut w, mut h, mut jumlah, mut tepi, mut halus) = (64usize, 64usize, 1usize, None, false);
    let mut lapis: Vec<Lapis> = vec![];
    for (no, baris) in teks.lines().enumerate() {
        let token: Vec<&str> = baris.split_whitespace().collect();
        let Some(perintah) = token.first() else {
            continue;
        };
        let k: BTreeMap<&str, &str> = token.iter().filter_map(|t| t.split_once('=')).collect();
        let n = |nama: &str, bawaan: &str| angka(k.get(nama).copied().unwrap_or(bawaan));
        let di = n("di", "0,0");
        let bentuk = match *perintah {
            "gambar" => {
                let s = n("s", "64,64");
                (w, h) = (s[0] as usize, *s.get(1).unwrap_or(&s[0]) as usize);
                jumlah = n("frame", "1")[0] as usize;
                tepi = k.get("tepi").and_then(|s| warna(s));
                halus = n("halus", "0")[0] >= 1.;
                continue;
            }
            "kotak" => {
                let s = n("s", "8,8");
                Bentuk::Kotak {
                    x: di[0],
                    y: di[1],
                    w: s[0],
                    h: *s.get(1).unwrap_or(&s[0]),
                    r: n("r", "0")[0],
                }
            }
            "bulat" => {
                let r = n("r", "8");
                Bentuk::Bulat {
                    x: di[0],
                    y: di[1],
                    rx: r[0],
                    ry: *r.get(1).unwrap_or(&r[0]),
                }
            }
            "poli" => Bentuk::Poli(titik(k.get("p").ok_or("'p=' belum ada")?)),
            "garis" => Bentuk::Garis(titik(k.get("p").ok_or("'p=' belum ada")?), n("l", "2")[0]),
            "bintik" => Bentuk::Bintik {
                peluang: n("peluang", "0.1")[0],
                seed: n("seed", "1")[0] as u64,
            },
            x => return Err(format!("baris {}: perintah '{x}' tidak dikenal", no + 1)),
        };
        let cat = k
            .get("warna")
            .ok_or(format!("baris {}: 'warna=' belum ada", no + 1))?;
        lapis.push(Lapis {
            bentuk,
            warna: warna(cat),
            frame: k
                .get("frame")
                .map_or(vec![], |s| angka(s).iter().map(|x| *x as usize).collect()),
        });
    }
    if lapis.is_empty() {
        return Err("gambar belum punya bentuk".into());
    }
    let sampel: usize = if halus { 4 } else { 1 };
    let kerja: usize = lapis
        .iter()
        .map(|l| {
            let (x0, y0, x1, y1) = batas(&l.bentuk, w as f64, h as f64);
            let titik = match &l.bentuk {
                Bentuk::Poli(p) | Bentuk::Garis(p, _) => p.len(),
                _ => 1,
            };
            x1.saturating_sub(x0) * y1.saturating_sub(y0) * titik.div_ceil(4)
        })
        .sum::<usize>()
        .saturating_mul(jumlah * sampel * sampel);
    if kerja > MAKS_KERJA {
        return Err("gambar terlalu berat: kecilkan size, frames, atau jumlah bentuk".into());
    }
    let mut hasil = vec![0u8; w * jumlah * h * 4];
    let (bw, bh) = (w * sampel, h * sampel);
    for f in 0..jumlah {
        let mut kanvas: Vec<Option<[u8; 3]>> = vec![None; bw * bh];
        for l in lapis
            .iter()
            .filter(|l| l.frame.is_empty() || l.frame.contains(&(f + 1)))
        {
            let (x0, y0, x1, y1) = batas(&l.bentuk, w as f64, h as f64);
            for y in y0 * sampel..y1 * sampel {
                for x in x0 * sampel..x1 * sampel {
                    let (px, py) = (
                        (x as f64 + 0.5) / sampel as f64,
                        (y as f64 + 0.5) / sampel as f64,
                    );
                    if kena(&l.bentuk, px, py) {
                        kanvas[y * bw + x] = l.warna
                    }
                }
            }
        }
        if let Some(t) = tepi {
            let isi = kanvas.clone();
            for y in 0..bh {
                for x in 0..bw {
                    let dekat = isi[y * bw + x].is_none()
                        && (1..=sampel).any(|d| {
                            (x >= d && isi[y * bw + x - d].is_some())
                                || (x + d < bw && isi[y * bw + x + d].is_some())
                                || (y >= d && isi[(y - d) * bw + x].is_some())
                                || (y + d < bh && isi[(y + d) * bw + x].is_some())
                        });
                    if dekat {
                        kanvas[y * bw + x] = Some(t)
                    }
                }
            }
        }
        for y in 0..h {
            for x in 0..w {
                let (mut c, mut n) = ([0u32; 3], 0u32);
                for sy in 0..sampel {
                    for sx in 0..sampel {
                        if let Some(p) = kanvas[(y * sampel + sy) * bw + x * sampel + sx] {
                            (0..3).for_each(|i| c[i] += p[i] as u32);
                            n += 1
                        }
                    }
                }
                if n > 0 {
                    let o = (y * w * jumlah + f * w + x) * 4;
                    (0..3).for_each(|i| hasil[o + i] = (c[i] / n) as u8);
                    hasil[o + 3] = (n * 255 / (sampel * sampel) as u32) as u8;
                }
            }
        }
    }
    Ok((w, h, jumlah, hasil))
}

pub fn png(lebar: usize, tinggi: usize, piksel: &[u8]) -> Result<Vec<u8>, String> {
    let mut o = vec![];
    let mut e = ::png::Encoder::new(&mut o, lebar as u32, tinggi as u32);
    e.set_color(::png::ColorType::Rgba);
    e.set_depth(::png::BitDepth::Eight);
    e.write_header()
        .and_then(|mut w| w.write_image_data(piksel))
        .map_err(|e| e.to_string())?;
    Ok(o)
}
