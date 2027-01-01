//! Gerak model 3D: jalur keyframe yang sama untuk engsel benda dan tulang karakter,
//! dan jembatan antara baris `anim`/`hinge` di resep dengan editor animasi.
use crate::dna::{self, Dna};
use crate::lukis::{self, pasang};
use crate::orang;
use crate::resep::{self, Adegan};
use crate::suara::rapi;
use crate::tabel::{self, Macam, Perintah};
use glam::{DQuat, DVec3};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

pub const SUMBU: [&str; 3] = ["x", "y", "z"];
const KURVA: [&str; 5] = ["linear", "in", "out", "inout", "snap"];
const BOM: char = '\u{feff}';
const MAKS_KUNCI: usize = 128;
const MAKS_JALUR: usize = 400;

/// satu baris `anim`: satu sumbu dari satu engsel atau tulang
#[derive(Clone, Debug, PartialEq)]
pub struct Jalur {
    pub sasaran: usize,
    /// 0 x, 1 y, 2 z
    pub sumbu: usize,
    /// true: nilai kunci adalah meter di sepanjang sumbu, bukan derajat
    pub geser: bool,
    pub kunci: Vec<(f64, f64)>,
    pub kurva: String,
}

fn lengkung(kurva: &str, u: f64) -> f64 {
    match kurva {
        "in" => u.powi(3),
        "out" => 1. - (1. - u).powi(3),
        "inout" if u < 0.5 => 4. * u.powi(3),
        "inout" => 1. - (2. - 2. * u).powi(3) / 2.,
        "snap" if u < 0.15 => u * 0.2,
        "snap" => 1. - (1. - (u - 0.15) / 0.85).powi(4),
        _ => u,
    }
}

impl Jalur {
    /// dari baris yang sudah seragam. `sasaran` dan `sumbu` bawaan ditentukan pemanggil
    pub fn baca(
        sasaran: usize,
        sumbu: usize,
        k: &BTreeMap<&str, &str>,
        kunci: &[&str],
    ) -> Result<Jalur, String> {
        let ang = |s: &str| -> Result<f64, String> {
            s.parse().map_err(|_| format!("'{s}' bukan angka"))
        };
        let kunci = kunci
            .iter()
            .map(|t| {
                let (x, y) = t
                    .split_once(':')
                    .ok_or(format!("'{t}' harus detik:sudut"))?;
                Ok((ang(x)?, ang(y)?))
            })
            .collect::<Result<Vec<_>, String>>()?;
        if kunci.len() < 2 || !kunci.windows(2).all(|w| w[0].0 < w[1].0) {
            return Err("waktu harus naik".into());
        }
        if kunci.len() > MAKS_KUNCI {
            return Err(format!("paling banyak {MAKS_KUNCI} kunci per baris"));
        }
        Ok(Jalur {
            sasaran,
            sumbu: k
                .get("sumbu")
                .and_then(|s| SUMBU.iter().position(|x| x == s))
                .unwrap_or(sumbu),
            geser: matches!(k.get("jenis"), Some(&"geser" | &"move")),
            kunci,
            kurva: k.get("kurva").copied().unwrap_or("linear").into(),
        })
    }
    pub fn akhir(&self) -> f64 {
        self.kunci.last().map_or(0., |k| k.0)
    }
    /// nilai pada waktu `t`; sebelum kunci pertama dan sesudah yang terakhir ditahan
    pub fn nilai(&self, t: f64) -> f64 {
        let i = self
            .kunci
            .windows(2)
            .position(|w| t <= w[1].0 + 1e-9)
            .unwrap_or(self.kunci.len() - 2);
        let (p, q) = (self.kunci[i], self.kunci[i + 1]);
        let u = ((t - p.0) / (q.0 - p.0)).clamp(0., 1.);
        p.1 + (q.1 - p.1) * lengkung(&self.kurva, u)
    }
    /// waktu yang harus ditulis, karena glTF hanya menyambung lurus antar kunci
    fn waktu(&self, rapat: bool) -> Vec<f64> {
        let mut o = vec![self.kunci[0].0];
        for w in self.kunci.windows(2) {
            let ((t0, v0), (t1, v1)) = (w[0], w[1]);
            // putaran besar akan diambil jalan pendeknya kalau tidak dicacah
            let beda = if self.geser { 0. } else { (v1 - v0).abs() };
            let n = if self.kurva != "linear" || rapat {
                // paling jauh kira-kira 6 derajat per ruas, supaya kurvanya tidak patah-patah
                8.max((beda / 6.).ceil() as usize).min(64)
            } else if beda >= 170. {
                (beda / 45.).ceil().min(64.) as usize
            } else {
                1
            };
            o.extend((1..=n).map(|i| {
                if i == n {
                    t1
                } else {
                    t0 + (t1 - t0) * (i as f64 / n as f64)
                }
            }))
        }
        o
    }
}

/// putaran gabungan: sumbu x dulu, lalu y, lalu z, sama dengan `rotate=`
pub fn putaran<'a>(j: impl Iterator<Item = &'a Jalur>, t: f64) -> DQuat {
    let mut l: Vec<&Jalur> = j.filter(|j| !j.geser).collect();
    l.sort_by_key(|j| j.sumbu);
    l.iter()
        .map(|j| DQuat::from_axis_angle(DVec3::AXES[j.sumbu], j.nilai(t).to_radians()))
        .reduce(|a, b| b * a)
        .unwrap_or(DQuat::IDENTITY)
}
pub fn geseran<'a>(j: impl Iterator<Item = &'a Jalur>, t: f64) -> DVec3 {
    j.filter(|j| j.geser)
        .map(|j| DVec3::AXES[j.sumbu] * j.nilai(t))
        .sum()
}
/// semua waktu yang perlu ditulis untuk jalur-jalur satu sasaran
pub fn cacah(j: &[&Jalur]) -> Vec<f64> {
    let rapat = j.len() > 1 && !j[0].geser;
    let mut o: Vec<f64> = j.iter().flat_map(|j| j.waktu(rapat)).collect();
    o.sort_by(f64::total_cmp);
    o.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    o
}

/// nama tulang karakter: Indonesia, Inggris, dan yang ditampilkan
pub const TULANG: [(&str, &str, &str); 19] = [
    ("pinggul", "hips", "Pinggul"),
    ("perut", "spine", "Perut"),
    ("dada", "chest", "Dada"),
    ("leher", "neck", "Leher"),
    ("kepala", "head", "Kepala"),
    ("bahu_ki", "shoulder_l", "Bahu kiri"),
    ("lengan_ki", "arm_l", "Lengan atas kiri"),
    ("siku_ki", "forearm_l", "Lengan bawah kiri"),
    ("tangan_ki", "hand_l", "Tangan kiri"),
    ("bahu_ka", "shoulder_r", "Bahu kanan"),
    ("lengan_ka", "arm_r", "Lengan atas kanan"),
    ("siku_ka", "forearm_r", "Lengan bawah kanan"),
    ("tangan_ka", "hand_r", "Tangan kanan"),
    ("paha_ki", "thigh_l", "Paha kiri"),
    ("betis_ki", "shin_l", "Betis kiri"),
    ("kaki_ki", "foot_l", "Telapak kaki kiri"),
    ("paha_ka", "thigh_r", "Paha kanan"),
    ("betis_ka", "shin_r", "Betis kanan"),
    ("kaki_ka", "foot_r", "Telapak kaki kanan"),
];
pub const NAMA_TULANG: &[&str] = &{
    let mut o = [""; 38];
    let mut i = 0;
    while i < 19 {
        o[i] = TULANG[i].1;
        o[19 + i] = TULANG[i].0;
        i += 1;
    }
    o
};
pub fn tulang(n: &str) -> Option<usize> {
    TULANG.iter().position(|t| t.0 == n || t.1 == n)
}

// ---------------------------------------------------------------- editor

fn perintah(baris: &str, m: Macam) -> Option<&'static Perintah> {
    let p = tabel::tanpa_komentar(baris).split_whitespace().next()?;
    tabel::daftar_perintah(m)
        .iter()
        .find(|x| x.id == p || x.en == p)
}
fn kata(baris: &str, i: usize) -> Option<&str> {
    tabel::tanpa_komentar(baris)
        .split_whitespace()
        .filter(|t| !t.contains('='))
        .nth(i)
}
fn bulat(x: f64) -> f64 {
    (x * 1000.).round() / 1000.
}
fn jalur_json(j: &Jalur, baris: Option<usize>, sasaran: &str) -> Value {
    json!({
        "line": baris,
        "target": sasaran,
        "axis": SUMBU[j.sumbu],
        "move": j.geser,
        "ease": j.kurva,
        "keys": j.kunci.iter().map(|k| json!([k.0, k.1])).collect::<Vec<_>>(),
    })
}

/// dokumen untuk editor animasi
pub fn buka(resep: &str, sumber: &Path) -> Result<Value, String> {
    let m = tabel::macam(resep);
    let jadi = dna::terapkan(resep, sumber)?;
    let seragam = tabel::seragamkan(&jadi)?;
    let (sasaran, bagian, jalur, bawaan): (Vec<Value>, Vec<Value>, Vec<(String, Jalur)>, Value) =
        match m {
            Macam::Benda => {
                let d = resep::baca(&seragam)?;
                (
                    d.engsel
                        .iter()
                        .map(|e| {
                            json!({
                                "name": e.nama,
                                "label": e.nama,
                                "at": e.di.to_array(),
                                "axis": SUMBU[sumbu_ke(e.sumbu)],
                                "parent": e.induk.map(|i| &d.engsel[i].nama),
                                "parts": d.bagian.iter().filter(|b| b.engsel.is_some_and(|i| d.engsel[i].nama == e.nama)).map(|b| &b.nama).collect::<Vec<_>>(),
                            })
                        })
                        .collect(),
                    bagian_json(&d),
                    d.anim
                        .iter()
                        .map(|a| (a.nama.clone(), a.jalur.clone()))
                        .collect(),
                    json!({}),
                )
            }
            Macam::Orang => {
                let (_, s) = orang::baca(&seragam)?;
                let sendi = orang::sendi(&s);
                (
                    (0..19)
                        .map(|i| {
                            json!({
                                "name": TULANG[i].1,
                                "label": TULANG[i].2,
                                "at": sendi[i].to_array(),
                                "axis": "x",
                                "parent": orang::induk(i).map(|p| TULANG[p].1),
                                "parts": [],
                            })
                        })
                        .collect(),
                    vec![],
                    s.klip
                        .iter()
                        .flat_map(|(n, l)| l.iter().map(|j| (n.clone(), j.clone())))
                        .collect(),
                    orang::GERAK
                        .iter()
                        .map(|g| {
                            let l: Vec<Value> = orang::jadi_jalur(g)
                                .iter()
                                .map(|j| jalur_json(j, None, TULANG[j.sasaran].1))
                                .collect();
                            (g.to_string(), json!(l))
                        })
                        .collect(),
                )
            }
            _ => return Err("aset ini bukan model 3D".into()),
        };
    // nomor baris tiap jalur, menurut urutan `anim` di resep
    let baris: Vec<usize> = seragam
        .lines()
        .enumerate()
        .filter(|(_, b)| b.split_whitespace().next() == Some("anim"))
        .map(|(i, _)| i)
        .collect();
    let mut klip: Vec<(String, Vec<Value>)> = vec![];
    if m == Macam::Orang {
        // jalur karakter dikelompokkan per klip, jadi nomornya dicari dari barisnya sendiri
        let semua: Vec<&str> = seragam.lines().collect();
        for i in &baris {
            let b = semua[*i];
            let (n, j) = orang::baca_anim(b)?;
            let v = jalur_json(&j, Some(*i), TULANG[j.sasaran].1);
            match klip.iter_mut().find(|k| k.0 == n) {
                Some(k) => k.1.push(v),
                None => klip.push((n, vec![v])),
            }
        }
    } else {
        for ((n, j), i) in jalur.iter().zip(&baris) {
            let nama = sasaran[j.sasaran]["name"].as_str().unwrap_or("");
            let v = jalur_json(j, Some(*i), nama);
            match klip.iter_mut().find(|k| k.0 == *n) {
                Some(k) => k.1.push(v),
                None => klip.push((n.clone(), vec![v])),
            }
        }
    }
    let pakai: Vec<&str> = seragam
        .lines()
        .filter(|b| b.split_whitespace().next() == Some("gerak"))
        .flat_map(|b| b.split_whitespace().skip(1))
        .collect();
    Ok(json!({
        "recipe": resep,
        "version": lukis::versi(resep, sumber),
        "kind": m.nama(),
        "targets": sasaran,
        "parts": bagian,
        "clips": klip.into_iter().map(|(n, t)| json!({"name": n, "tracks": t})).collect::<Vec<_>>(),
        "motions": pakai,
        "presets": bawaan,
    }))
}
fn sumbu_ke(a: DVec3) -> usize {
    (0..3).find(|i| a[*i] > 0.5).unwrap_or(0)
}
fn bagian_json(d: &Adegan) -> Vec<Value> {
    d.bagian
        .iter()
        .map(|b| {
            let (mut lo, mut hi) = (DVec3::MAX, DVec3::MIN);
            for p in &b.mesh.v {
                lo = lo.min(*p);
                hi = hi.max(*p);
            }
            json!({
                "name": b.nama,
                "hinge": b.engsel.map(|i| &d.engsel[i].nama),
                "min": lo.to_array(),
                "max": hi.to_array(),
            })
        })
        .collect()
}

fn larik<'a>(v: &'a Value, n: &str) -> Result<&'a Vec<Value>, String> {
    v[n].as_array().ok_or_else(|| format!("'{n}' harus daftar"))
}
fn angka(v: &Value, batas: f64) -> Result<f64, String> {
    v.as_f64()
        .filter(|x| x.is_finite() && x.abs() <= batas)
        .map(bulat)
        .ok_or_else(|| format!("angka {v} di luar batas"))
}
fn teks<'a>(v: &'a Value, n: &str) -> Result<&'a str, String> {
    v[n].as_str().ok_or_else(|| format!("'{n}' belum ada"))
}
fn nama_sah(n: &str) -> Result<&str, String> {
    if crate::bangun::nama_sah(n) {
        Ok(n)
    } else {
        Err(format!("nama '{n}' hanya boleh a-z, 0-9, dan _"))
    }
}

struct Tulis {
    sasaran: String,
    sumbu: usize,
    geser: bool,
    kurva: String,
    kunci: Vec<(f64, f64)>,
}
fn baca_jalur(v: &Value) -> Result<Tulis, String> {
    let sumbu = teks(v, "axis")?;
    let kurva = v["ease"].as_str().unwrap_or("linear");
    let mut kunci = larik(v, "keys")?
        .iter()
        .map(|k| Ok((angka(&k[0], 600.)?, angka(&k[1], 36_000.)?)))
        .collect::<Result<Vec<_>, String>>()?;
    kunci.sort_by(|a, b| a.0.total_cmp(&b.0));
    if kunci.len() < 2 || kunci.len() > MAKS_KUNCI {
        return Err(format!("tiap jalur butuh 2 sampai {MAKS_KUNCI} kunci"));
    }
    if kunci.windows(2).any(|w| w[0].0 >= w[1].0) || kunci[0].0 < 0. {
        return Err("dua kunci berada di waktu yang sama".into());
    }
    Ok(Tulis {
        sasaran: teks(v, "target")?.into(),
        sumbu: SUMBU
            .iter()
            .position(|s| *s == sumbu)
            .ok_or("sumbu harus x, y, atau z")?,
        geser: v["move"] == json!(true),
        kurva: KURVA
            .iter()
            .find(|k| **k == kurva)
            .ok_or("ease tidak dikenal")?
            .to_string(),
        kunci,
    })
}
fn kunci_teks(k: &[(f64, f64)]) -> String {
    let l: Vec<String> = k
        .iter()
        .map(|(t, v)| format!("{}:{}", rapi(*t), rapi(*v)))
        .collect();
    l.join(" ")
}

/// Dokumen editor menjadi resep. Hanya baris `anim`, `hinge`, dan nama klip di `sprite` atau
/// `motion` yang bisa berubah; `source` adalah resep asal dokumen itu.
pub fn susun(d: &Value, sumber: &Path) -> Result<String, String> {
    let utuh = teks(d, "source")?;
    let asal = utuh.trim_start_matches(BOM);
    let m = tabel::macam(asal);
    if !matches!(m, Macam::Benda | Macam::Orang) {
        return Err("resep asal bukan model 3D".into());
    }
    let dna = Dna::buka(asal, sumber)?;
    let lama = buka(asal, sumber)?;
    let orang = m == Macam::Orang;
    let panim = tabel::daftar_perintah(m)
        .iter()
        .find(|p| p.id == "anim")
        .ok_or("perintah anim tidak ada")?;
    let mut baris: Vec<Option<String>> = asal.lines().map(|b| Some(b.to_string())).collect();

    // engsel: letak dan sumbu boleh diubah, yang baru ditulis sesudah bentuk terakhir
    let mut sumbu_engsel: BTreeMap<String, usize> = BTreeMap::new();
    let mut engsel_baru = vec![];
    for t in if orang { &[][..] } else { larik(d, "targets")? } {
        let n = nama_sah(teks(t, "name")?)?;
        let s = teks(t, "axis")?;
        let si = SUMBU
            .iter()
            .position(|x| *x == s)
            .ok_or("sumbu harus x, y, atau z")?;
        let di = larik(t, "at")?
            .iter()
            .map(|v| angka(v, 100.))
            .collect::<Result<Vec<_>, _>>()?;
        if di.len() != 3 || sumbu_engsel.insert(n.into(), si).is_some() {
            return Err(format!("engsel '{n}' kembar atau letaknya salah"));
        }
        let di_teks = || {
            let l: Vec<String> = di.iter().map(|x| rapi(*x)).collect();
            l.join(",")
        };
        let dulu = larik(&lama, "targets")?.iter().find(|x| x["name"] == n);
        let Some(dulu) = dulu else {
            let b = larik(t, "parts")?
                .iter()
                .map(|p| nama_bagian(p.as_str().unwrap_or("")))
                .collect::<Result<Vec<_>, _>>()?;
            if b.is_empty() {
                return Err(format!("engsel '{n}' belum punya bagian"));
            }
            let induk = match t["parent"].as_str() {
                Some(p) => format!(" parent={}", nama_sah(p)?),
                None => String::new(),
            };
            engsel_baru.push(format!(
                "hinge {n} at={} axis={s} parts={}{induk}",
                di_teks(),
                b.join(",")
            ));
            continue;
        };
        for b in baris.iter_mut().flatten() {
            let Some(p) = perintah(b, m).filter(|p| p.id == "engsel") else {
                continue;
            };
            if kata(&dna.baris(b), 1) != Some(n) {
                continue;
            }
            let sama = larik(dulu, "at")?
                .iter()
                .zip(&di)
                .all(|(a, b)| a.as_f64().is_some_and(|a| (a - b).abs() < 6e-4));
            if !sama {
                *b = pasang(b, p, "di", Some(di_teks()), &dna)
            }
            if dulu["axis"] != s {
                *b = pasang(b, p, "sumbu", Some(s.into()), &dna)
            }
        }
    }

    // jalur: yang dibuka dari baris lama ditulis di tempatnya, sisanya ditambahkan
    let mut milik_lama: BTreeMap<usize, (String, Value)> = BTreeMap::new();
    for k in larik(&lama, "clips")? {
        for t in larik(k, "tracks")? {
            if let Some(i) = t["line"].as_u64() {
                milik_lama.insert(i as usize, (teks(k, "name")?.into(), t.clone()));
            }
        }
    }
    let mut dipakai = vec![];
    let mut baru = vec![];
    let mut ganti_nama: Vec<(String, String)> = vec![];
    let mut nama_klip = vec![];
    for k in larik(d, "clips")? {
        let n = nama_sah(teks(k, "name")?)?;
        if nama_klip.contains(&n) {
            return Err(format!("ada dua animasi bernama '{n}'"));
        }
        nama_klip.push(n);
        for t in larik(k, "tracks")? {
            let j = baca_jalur(t)?;
            let sumbu_bawaan = if orang {
                tulang(&j.sasaran).ok_or(format!("tulang '{}' tidak ada", j.sasaran))?;
                0
            } else {
                *sumbu_engsel
                    .get(&j.sasaran)
                    .ok_or(format!("engsel '{}' tidak ada", j.sasaran))?
            };
            let i = t["line"]
                .as_u64()
                .map(|i| i as usize)
                .filter(|i| milik_lama.contains_key(i) && !dipakai.contains(i));
            let Some(i) = i else {
                let mut b = format!(
                    "anim {n} {}={}",
                    if orang { "bone" } else { "hinge" },
                    j.sasaran
                );
                if orang || j.sumbu != sumbu_bawaan {
                    b += &format!(" axis={}", SUMBU[j.sumbu])
                }
                if j.geser {
                    b += " type=move"
                }
                if j.kurva != "linear" {
                    b += &format!(" ease={}", j.kurva)
                }
                baru.push(format!("{b} {}", kunci_teks(&j.kunci)));
                continue;
            };
            dipakai.push(i);
            let (klip_lama, l) = &milik_lama[&i];
            if klip_lama != n {
                ganti_nama.push((klip_lama.clone(), n.into()))
            }
            let b = baris[i].as_mut().ok_or("baris anim hilang")?;
            if klip_lama != n {
                *b = ganti_kata(b, 1, n)
            }
            if l["axis"] != SUMBU[j.sumbu] || (!orang && sumbu_bawaan != j.sumbu) {
                *b = pasang(b, panim, "sumbu", Some(SUMBU[j.sumbu].into()), &dna)
            }
            if l["ease"] != j.kurva {
                let v = (j.kurva != "linear").then(|| j.kurva.clone());
                *b = pasang(b, panim, "kurva", v, &dna)
            }
            let sama = larik(l, "keys")?.len() == j.kunci.len()
                && larik(l, "keys")?.iter().zip(&j.kunci).all(|(a, b)| {
                    let beda = |v: &Value, x: f64| v.as_f64().is_none_or(|v| (v - x).abs() > 6e-4);
                    !beda(&a[0], b.0) && !beda(&a[1], b.1)
                });
            if !sama {
                *b = ganti_kunci(b, &kunci_teks(&j.kunci))
            }
        }
    }
    if dipakai.len() + baru.len() > MAKS_JALUR {
        return Err(format!("paling banyak {MAKS_JALUR} jalur animasi"));
    }
    for i in milik_lama.keys().filter(|i| !dipakai.contains(i)) {
        baris[*i] = None
    }
    // gerakan jadi karakter, dan sprite yang memakai klip yang berganti nama atau dihapus
    let gerak: Option<Vec<&str>> = if orang {
        Some(
            larik(d, "motions")?
                .iter()
                .filter_map(Value::as_str)
                .collect(),
        )
    } else {
        None
    };
    for (i, slot) in baris.iter_mut().enumerate() {
        let Some(b) = slot else { continue };
        match perintah(b, m).map(|p| p.id) {
            Some("sprite") => {
                let n = kata(&dna.baris(b), 1).unwrap_or("").to_string();
                let ada = nama_klip.contains(&n.as_str())
                    || gerak
                        .as_ref()
                        .is_some_and(|g| g.iter().any(|x| orang::sama_gerak(x, &n)));
                if let Some((_, k)) = ganti_nama.iter().find(|g| g.0 == n).filter(|_| !ada) {
                    *b = ganti_kata(b, 1, k)
                } else if !ada && milik_lama.values().any(|l| l.0 == n) {
                    *slot = None
                }
            }
            Some("gerak") => {
                if let Some(g) = &gerak {
                    let isi = dna.baris(b);
                    let isi = tabel::tanpa_komentar(&isi);
                    let w: Vec<&str> = isi.split_whitespace().collect();
                    let sisa: Vec<&str> =
                        w[1..].iter().filter(|x| g.contains(x)).copied().collect();
                    if sisa.len() == w.len() - 1 {
                        continue;
                    }
                    *slot = (!sisa.is_empty()).then(|| format!("{} {}", w[0], sisa.join(" ")));
                }
            }
            _ => {}
        }
        let _ = i;
    }
    if let Some(g) = gerak {
        for x in g {
            if !orang::GERAK.iter().any(|y| orang::sama_gerak(x, y)) {
                return Err(format!("gerak '{x}' tidak ada"));
            }
        }
    }

    // baris baru: engsel sesudah bentuk atau engsel terakhir, anim sesudah anim atau engsel terakhir
    let terakhir = |baris: &[Option<String>], id: &[&str]| {
        baris.iter().rposition(|b| {
            b.as_ref()
                .is_some_and(|b| perintah(b, m).is_some_and(|p| id.contains(&p.id)))
        })
    };
    let mut o = baris.clone();
    if !engsel_baru.is_empty() {
        let i = baris
            .iter()
            .rposition(|b| {
                b.as_ref().is_some_and(|b| {
                    perintah(b, m).is_some_and(|p| !["anim", "sprite"].contains(&p.id))
                })
            })
            .map_or(0, |i| i + 1);
        o.splice(i..i, engsel_baru.into_iter().map(Some));
    }
    if !baru.is_empty() {
        let i = terakhir(&o, &["anim"])
            .or_else(|| {
                o.iter().rposition(|b| {
                    b.as_ref()
                        .is_some_and(|b| perintah(b, m).is_some_and(|p| p.id != "sprite"))
                })
            })
            .map_or(0, |i| i + 1);
        o.splice(i..i, baru.into_iter().map(Some));
    }
    // tanda awal berkas dan jenis ganti baris dipertahankan
    let baris_baru = if asal.contains("\r\n") { "\r\n" } else { "\n" };
    let awal = if utuh.starts_with(BOM) {
        "\u{feff}"
    } else {
        ""
    };
    let o: Vec<String> = o.into_iter().flatten().collect();
    Ok(format!("{awal}{}{baris_baru}", o.join(baris_baru)))
}
/// nama bagian dari resep: satu kata tanpa tanda yang punya arti di resep
fn nama_bagian(n: &str) -> Result<&str, String> {
    let sah = !n.is_empty()
        && n.len() <= 64
        && !n.contains(|c: char| c.is_whitespace() || c.is_control() || ",=#$".contains(c));
    sah.then_some(n).ok_or(format!("nama bagian '{n}' salah"))
}
/// ganti kata ke-`i` yang bukan `kunci=nilai`, sisanya tetap
fn ganti_kata(baris: &str, i: usize, baru: &str) -> String {
    let isi = tabel::tanpa_komentar(baris);
    let mut w: Vec<&str> = isi.split_whitespace().collect();
    if let Some(p) = w.iter_mut().filter(|t| !t.contains('=')).nth(i) {
        *p = baru
    }
    sambung(&w, &baris[isi.len()..])
}
fn ganti_kunci(baris: &str, baru: &str) -> String {
    let isi = tabel::tanpa_komentar(baris);
    let mut w: Vec<&str> = isi
        .split_whitespace()
        .filter(|t| t.contains('=') || !t.contains(':'))
        .collect();
    w.push(baru);
    sambung(&w, &baris[isi.len()..])
}
fn sambung(w: &[&str], komentar: &str) -> String {
    format!("{} {}", w.join(" "), komentar.trim())
        .trim_end()
        .into()
}
