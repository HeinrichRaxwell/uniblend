//! Tekstur `tex=` di ukuran piksel. Serat dan pori hilang; yang tersisa motif yang terbaca:
//! garis antar papan, beberapa bata, retakan batu. Tiap motif membagi permukaan menjadi sel, dan
//! garisnya hanya ada di piksel yang selnya berbeda dari sel di bawah atau di kanannya, jadi
//! selalu tepat satu piksel dari arah mana pun dan berapa pun ukurannya.
use super::piksel::{Aturan, Kisi, PEKAT, TEDUH, gelapkan};
use super::raster::Model;
use crate::tekstur::JenisTekstur;
use glam::Vec3;

/// (baris, kolom), dan seberapa sering garisnya digambar
type Sel = (i32, i32);

fn acak(a: i32, b: i32, c: i32) -> f64 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1)
        ^ (b as u32).wrapping_mul(0x85EB_CA77)
        ^ (c as u32).wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) % 10_000) as f64 / 10_000.
}

/// perbesar ukuran asli dengan kelipatan bulat sampai cukup lebar untuk dibaca
fn muat(asli: f64, skala: f64, piksel: f64) -> f64 {
    asli * (piksel / (asli * skala)).ceil().max(1.)
}

fn sel(jenis: JenisTekstur, p: Vec3, n: Vec3, lingkar: Option<(f64, f64, f64)>, a: &Aturan) -> Sel {
    let (p, n) = (p.as_dvec3(), n.as_dvec3().abs());
    let (u, v) = if n.y > 0.7 {
        (p.x, p.z)
    } else if let Some((x, z, r)) = lingkar {
        ((p.x - x).atan2(p.z - z) * r, p.y)
    } else if n.x > n.z {
        (p.z, p.y)
    } else {
        (p.x, p.y)
    };
    let besar = a.w.min(a.h) as f64;
    let tinggi = if besar < 40. { 4. } else { 5. };
    let lantai = |x: f64| x.floor() as i32;
    match jenis {
        JenisTekstur::Bata => {
            let t = muat(0.397, a.skala, tinggi);
            let b = lantai(v / t);
            (b, lantai(u / (t * 2.) + (b & 1) as f64 * 0.5))
        }
        JenisTekstur::Kayu => {
            let t = muat(0.3, a.skala, tinggi);
            let b = lantai(v / t);
            (b, lantai(u / (t * 5.) + acak(b, 1, 7)))
        }
        JenisTekstur::Logam => {
            let t = muat(1.19, a.skala, tinggi * 2.);
            (lantai(v / t), lantai(u / t))
        }
        JenisTekstur::Beton => {
            let t = muat(1.19, a.skala, tinggi * 2.4);
            (lantai(v / t), lantai(u / (t * 1.5)))
        }
        JenisTekstur::Batu => {
            // titik acak terdekat: sel yang tidak beraturan seperti susunan batu
            let t = muat(0.476, a.skala, tinggi * 1.3);
            let (x, y) = (u / (t * 1.35), v / t);
            let (bx, by) = (lantai(x), lantai(y));
            let mut o = ((0, 0), f64::MAX);
            for j in by - 1..=by + 1 {
                for i in bx - 1..=bx + 1 {
                    let (cx, cy) = (
                        i as f64 + 0.15 + 0.7 * acak(i, j, 3),
                        j as f64 + 0.15 + 0.7 * acak(i, j, 5),
                    );
                    let d = (cx - x).powi(2) + (cy - y).powi(2);
                    if d < o.1 {
                        o = ((j, i), d)
                    }
                }
            }
            o.0
        }
    }
}

pub(super) fn bubuhkan(m: &Model, a: &Aturan, k: &mut Kisi) {
    let bahan = &m.adegan.bahan;
    if bahan.iter().all(|b| b.tekstur.is_none()) {
        return;
    }
    let petak: Vec<Option<(JenisTekstur, Sel)>> =
        k.t.iter()
            .map(|t| {
                let jenis = bahan[t.bahan as usize].tekstur.filter(|_| t.isi())?;
                let lingkar = m.bagian[t.bagian as usize].lingkar;
                Some((jenis, sel(jenis, t.p, t.asal, lingkar, a)))
            })
            .collect();
    // makin kecil gambarnya makin jarang garisnya: beberapa bata cukup untuk bercerita
    let sering = match a.w.min(a.h) {
        0..28 => 0.4,
        28..40 => 0.5,
        40..56 => 0.62,
        _ => 0.72,
    };
    let garis: Vec<usize> = (0..petak.len())
        .filter(|i| {
            let Some((jenis, s)) = petak[*i] else {
                return false;
            };
            let sama = |j: &usize| {
                let (t, o) = (&k.t[*i], &k.t[*j]);
                o.isi() && o.bagian == t.bagian && o.asal.dot(t.asal) > 0.8
            };
            let sebelah = |dx, dy| {
                let j = k.ke(*i, dx, dy).filter(sama)?;
                petak[j].map(|p| p.1)
            };
            let (bawah, kanan) = (sebelah(0, 1), sebelah(1, 0));
            // sepasang sel selalu memutuskan sama, jadi garisnya utuh sepanjang sel itu
            let jadi = |o: Option<Sel>, peluang: f64| {
                o.is_some_and(|o| {
                    let (a, b) = (s.min(o), s.max(o));
                    o != s && acak(a.0 * 31 + b.0, a.1 * 17 + b.1, 11) < peluang
                })
            };
            match jenis {
                JenisTekstur::Kayu => {
                    bawah.is_some_and(|o| o.0 != s.0) || jadi(kanan, sering * 0.5)
                }
                JenisTekstur::Beton => jadi(bawah, sering * 0.5) || jadi(kanan, sering * 0.3),
                _ => jadi(bawah, sering) || jadi(kanan, sering),
            }
        })
        .collect();
    for i in garis {
        gelapkan(&mut k.t[i], if a.nada >= 4 { PEKAT } else { TEDUH })
    }
}
