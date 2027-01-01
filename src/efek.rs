//! Efek suara pendek: tumpukan bunyi dengan nada yang meluncur. Masukannya sudah diperiksa `tabel`.
use std::collections::BTreeMap;
use std::f64::consts::TAU;

use crate::lagu;

const SR: f64 = lagu::SR as f64;

/// Koreksi PolyBLEP di sekitar lompatan gelombang. Tanpa ini square dan saw punya nada palsu
/// (aliasing) yang terdengar kasar di nada tinggi.
fn halus(fasa: f64, langkah: f64) -> f64 {
    if fasa < langkah {
        let t = fasa / langkah;
        2. * t - t * t - 1.
    } else if fasa > 1. - langkah {
        let t = (fasa - 1.) / langkah;
        t * t + 2. * t + 1.
    } else {
        0.
    }
}

pub fn buat(teks: &str) -> Result<(f64, Vec<u8>), String> {
    let suara = bunyikan(teks)?;
    let puncak = lagu::puncak(&suara);
    let g = if puncak > 0.89 { 0.89 / puncak } else { 1. };
    Ok((suara.len() as f64 / SR, lagu::wav(&suara, g)))
}

/// jumlah semua `tone`, sebelum dikecilkan kalau terlalu keras
pub fn bunyikan(teks: &str) -> Result<Vec<f64>, String> {
    let mut suara: Vec<f64> = vec![];
    for baris in teks.lines() {
        let token: Vec<&str> = baris.split_whitespace().collect();
        if token.first() != Some(&"bunyi") {
            continue;
        }
        let k: BTreeMap<&str, &str> = token.iter().filter_map(|t| t.split_once('=')).collect();
        let n =
            |nama: &str, bawaan: f64| k.get(nama).and_then(|s| s.parse().ok()).unwrap_or(bawaan);
        let frek: Vec<f64> = k.get("frek").map_or(vec![440.], |s| {
            s.split(',').filter_map(|x| x.parse().ok()).collect()
        });
        let (lama, keras, mulai, luruh) = (
            n("lama", 0.2),
            n("keras", 0.6),
            n("mulai", 0.),
            n("luruh", 6.),
        );
        let gelombang = k.get("gelombang").copied().unwrap_or("square");
        let awal = (mulai * SR) as usize;
        let panjang = (lama * SR) as usize;
        if suara.len() < awal + panjang {
            suara.resize(awal + panjang, 0.)
        }
        let (mut fasa, mut acak, mut tahan) = (0f64, 22222u32, 0f64);
        for i in 0..panjang {
            let u = i as f64 / panjang as f64;
            // nada bergerak melewati semua angka di frek=
            let s = u * (frek.len() - 1) as f64;
            let j = (s as usize).min(frek.len().saturating_sub(2));
            let f = if frek.len() == 1 {
                frek[0]
            } else {
                frek[j] + (frek[j + 1] - frek[j]) * (s - j as f64)
            };
            let sebelum = fasa;
            fasa = (fasa + f / SR).fract();
            let v = match gelombang {
                "sine" => (TAU * fasa).sin(),
                "triangle" => 1. - 4. * (fasa - 0.5).abs(),
                "saw" => 2. * fasa - 1. - halus(fasa, f / SR),
                "noise" => {
                    if fasa < sebelum || i == 0 {
                        acak ^= acak << 13;
                        acak ^= acak >> 17;
                        acak ^= acak << 5;
                        tahan = acak as f64 / u32::MAX as f64 * 2. - 1.
                    }
                    tahan
                }
                _ => {
                    let kotak = if fasa < 0.5 { 1. } else { -1. };
                    let d = f / SR;
                    0.7 * (kotak + halus(fasa, d) - halus((fasa + 0.5).fract(), d))
                }
            };
            let t = i as f64 / SR;
            let amplop =
                (t / 0.002).min(1.) * ((lama - t) / 0.01).clamp(0., 1.) * (-luruh * u).exp();
            suara[awal + i] += v * keras * amplop;
        }
    }
    if suara.is_empty() {
        return Err("efek belum punya bunyi".into());
    }
    Ok(suara)
}
