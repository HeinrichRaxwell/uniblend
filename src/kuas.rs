//! Alat lukis pintar untuk studio (`POST /api/paint`): bayangan, kuas bahan, perapian, dan usul
//! warna. Semuanya menghitung dari kiriman saja; tidak ada file yang dibaca atau ditulis.
//! Editor memakai hasilnya apa adanya, jadi yang tampil selalu sama dengan yang dibuat mesin.
use crate::bahan2d::{self, BAHAN, Pola, Tempat};
use crate::cahaya::{self, Palet, Rgb};
use crate::lukis::{dari_base64, kemas};
use crate::oklab;
use crate::rapi;
use crate::tabel::warna_sah;
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn warna(v: &Value) -> Result<Rgb, String> {
    let s = v.as_str().filter(|s| warna_sah(s));
    let s = s.ok_or_else(|| format!("warna {v} salah"))?;
    let b = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string());
    Ok([b(1)?, b(3)?, b(5)?])
}
fn angka(v: &Value, bawaan: f64, dari: f64, sampai: f64) -> f64 {
    v.as_f64()
        .filter(|x| x.is_finite())
        .unwrap_or(bawaan)
        .clamp(dari, sampai)
}
fn sisi(v: &Value, n: &str) -> Result<usize, String> {
    match v[n].as_u64() {
        Some(x) if (4..=512).contains(&x) => Ok(x as usize),
        _ => Err("ukuran gambar harus 4 sampai 512 piksel".into()),
    }
}
fn larik<'a>(v: &'a Value, n: &str) -> Result<&'a [Value], String> {
    v[n].as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| format!("'{n}' harus daftar"))
}

pub fn minta(b: &Value) -> Result<Value, String> {
    let daftar: Vec<Rgb> = match b["palette"].as_array() {
        Some(l) if l.len() <= 256 => l.iter().map(warna).collect::<Result<_, _>>()?,
        Some(_) => return Err("palet paling banyak 256 warna".into()),
        None => vec![],
    };
    let palet = Palet {
        warna: &daftar,
        ketat: b["strict"] == json!(true),
    };
    if b["action"] == json!("colors") {
        return Ok(usul_warna(warna(&b["color"])?, palet));
    }
    let (w, h) = (sisi(b, "width")?, sisi(b, "height")?);
    let cel = |v: &Value| match v.as_str() {
        None => Ok(vec![0u8; w * h * 4]),
        Some(s) => crate::ase::buka_zlib(&dari_base64(s)?, w * h * 4),
    };
    let a = cahaya::ARAH_BAWAAN;
    let sinar = (
        angka(&b["light"][0], a.0, -1., 1.),
        angka(&b["light"][1], a.1, -1., 1.),
    );
    match b["action"].as_str() {
        Some("shade") => {
            let l = larik(b, "layers")?;
            if l.len() > crate::seni::MAKS_LAPIS {
                return Err(format!("paling banyak {} layer", crate::seni::MAKS_LAPIS));
            }
            let asal = l
                .iter()
                .map(|l| cel(&l["cel"]))
                .collect::<Result<Vec<_>, _>>()?;
            let teduh = l
                .iter()
                .map(|l| l["shade"].as_str().map(cahaya::baca).transpose())
                .collect::<Result<Vec<_>, _>>()?;
            let mut jadi = asal.clone();
            let mut lapis: Vec<cahaya::Lapis> = jadi
                .iter_mut()
                .zip(&teduh)
                .zip(l)
                .map(|((cel, t), l)| cahaya::Lapis {
                    cel,
                    teduh: t.as_ref(),
                    tampak: l["visible"] != json!(false),
                })
                .collect();
            let ramai = cahaya::terapkan(&mut lapis, (w, h), sinar, palet);
            let cels = jadi
                .iter()
                .zip(&asal)
                // null: sama dengan kirimannya
                .map(|(j, a)| if j == a { Ok(Value::Null) } else { kemas(j) })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(json!({"cels": cels, "busy": ramai}))
        }
        Some("material") => bahan(b, (w, h), sinar, palet, &cel),
        Some("tidy") => {
            let asal = cel(&b["cel"])?;
            let (jadi, n) = rapi::rapikan(&asal, w, h);
            Ok(json!({
                "cel": kemas(&jadi)?,
                "stray": n.yatim,
                "jagged": n.gerigi,
                "corners": n.siku,
                "banding": n.pita,
            }))
        }
        _ => Err("'action' harus shade, material, tidy, atau colors".into()),
    }
}

/// Sapuan (`strokes`) atau isian daerah (`at`, atau `area`). Hasilnya tambalan seukuran gambar:
/// piksel bening berarti tidak disentuh.
fn bahan(
    b: &Value,
    (w, h): (usize, usize),
    cahaya: (f64, f64),
    palet: Palet,
    cel: &dyn Fn(&Value) -> Result<Vec<u8>, String>,
) -> Result<Value, String> {
    let nama = b["material"].as_str().unwrap_or("");
    if !BAHAN.contains(&nama) {
        return Err(format!("bahan '{nama}' tidak ada"));
    }
    let cat = match &b["color"] {
        Value::Null => None,
        c => Some(warna(c)?),
    };
    let skala = b["scale"].as_f64().map(|s| angka(&json!(s), 1., 0.5, 4.));
    let mut o = vec![0u8; w * h * 4];
    let mut tg = BTreeMap::new();
    let mut taruh = |tempat: &Tempat, asal: Option<&[u8]>| {
        let pola = Pola {
            bahan: nama,
            sudut: b["angle"].as_f64().filter(|a| a.is_finite()),
            skala: skala.unwrap_or_else(|| bahan2d::skala_wajar(tempat)),
            benih: b["seed"].as_u64().unwrap_or(1),
            cahaya,
        };
        for (i, n) in bahan2d::nada(tempat, &pola, w, h).into_iter().enumerate() {
            let lama = asal.map(|a| [a[i * 4], a[i * 4 + 1], a[i * 4 + 2]]);
            let (Some(n), Some(c)) = (n, cat.or(lama)) else {
                continue;
            };
            let t = tg.entry(c).or_insert_with(|| cahaya::tangga(c, 1., palet));
            let [r, g, b] = t.di(n);
            o[i * 4..i * 4 + 4].copy_from_slice(&[r, g, b, 255])
        }
    };
    if b["strokes"].is_array() {
        let l = larik(b, "strokes")?;
        let titik = l
            .iter()
            .map(|s| {
                s.as_array()
                    .filter(|s| !s.is_empty() && s.len() <= 4096)
                    .ok_or("sapuan harus 1 sampai 4096 titik")?
                    .iter()
                    .map(|t| match (t[0].as_f64(), t[1].as_f64()) {
                        (Some(x), Some(y)) if x.abs() < 4096. && y.abs() < 4096. => Ok((x, y)),
                        _ => Err("titik sapuan harus [x, y]"),
                    })
                    .collect::<Result<Vec<_>, _>>()
            })
            .collect::<Result<Vec<_>, _>>()?;
        if titik.len() > 36 || titik.iter().map(Vec::len).sum::<usize>() > 36_864 {
            return Err("sapuan terlalu banyak".into());
        }
        let lebar = angka(&b["size"], 8., 1., 64.);
        for t in &titik {
            taruh(&Tempat::Sapuan(t, lebar), None)
        }
    } else {
        let asal = cel(&b["cel"])?;
        let kunci: Vec<u32> = asal
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| if p[3] == 0 { 0 } else { u32::from_le_bytes(*p) })
            .collect();
        let mut daerah = match (b["at"][0].as_u64(), b["at"][1].as_u64()) {
            (Some(x), Some(y)) if x < w as u64 && y < h as u64 => {
                bahan2d::daerah(&kunci, y as usize * w + x as usize, w, h)
            }
            (None, None) => vec![true; w * h],
            _ => return Err("titik isian di luar gambar".into()),
        };
        if b["area"].is_array() {
            let a: Vec<usize> = (0..4)
                .map(|i| b["area"][i].as_u64().unwrap_or(0).min(512) as usize)
                .collect();
            for (i, d) in daerah.iter_mut().enumerate() {
                let (x, y) = (i % w, i / w);
                *d &= x >= a[0] && y >= a[1] && x < a[0] + a[2] && y < a[1] + a[3]
            }
        }
        if cat.is_none() {
            for (d, k) in daerah.iter_mut().zip(&kunci) {
                *d &= *k != 0
            }
        }
        taruh(&Tempat::Daerah(&daerah), Some(&asal))
    }
    Ok(json!({"cel": kemas(&o)?}))
}

/// Nada berikutnya dari warna ini, dan warna baru yang serasi dengan palet: ronanya diputar di
/// OKLab, terang dan jenuhnya mengikuti kebiasaan palet.
fn usul_warna(c: Rgb, palet: Palet) -> Value {
    let hex = |c: Rgb| oklab::hex(c);
    let lab = oklab::dari_rgb(c);
    let t = cahaya::tangga(c, 1., palet);
    let deret = |t: &cahaya::Tangga| {
        let mut o: Vec<Rgb> = (-2..=2).map(|k| t.di(k)).collect();
        o.dedup();
        o.into_iter().map(hex).collect::<Vec<_>>()
    };
    let isi: Vec<oklab::Lab> = palet.warna.iter().map(|c| oklab::dari_rgb(*c)).collect();
    let mut jenuh: Vec<f64> = isi
        .iter()
        .map(|c| oklab::jenuh(*c))
        .filter(|j| *j > 0.04)
        .collect();
    jenuh.sort_by(f64::total_cmp);
    let biasa = jenuh.get(jenuh.len() / 2).copied().unwrap_or(0.11);
    let mut serasi = vec![];
    if !palet.ketat {
        let asal = if oklab::jenuh(lab) < 0.03 {
            60.
        } else {
            oklab::rona(lab)
        };
        for (nama, putar) in [
            ("Tetangga hangat", -35.),
            ("Tetangga dingin", 35.),
            ("Lawan", 180.),
            ("Aksen", 125.),
        ] {
            let r = (asal + putar).to_radians();
            // tengah antara warna ini dan kebiasaan palet
            let j = ((oklab::jenuh(lab) + biasa) / 2.).clamp(0.05, 0.17);
            let l = (lab[0] * 0.7 + 0.6 * 0.3).clamp(0.4, 0.8);
            let calon = oklab::ke_rgb([l, j * r.cos(), j * r.sin()]);
            // warna yang sudah ada di palet tidak perlu diusulkan lagi
            let baru = oklab::dari_rgb(calon);
            if isi.iter().all(|c| oklab::jarak(*c, baru) > 0.06) {
                let t = cahaya::tangga(calon, 1., palet);
                serasi.push(json!({"name": nama, "color": hex(calon), "ramp": deret(&t)}))
            }
        }
    }
    json!({
        "darker": (t.di(-1) != c).then(|| hex(t.di(-1))),
        "lighter": (t.di(1) != c).then(|| hex(t.di(1))),
        "ramp": deret(&t),
        "harmony": serasi,
    })
}
