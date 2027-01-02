//! Benda 3D yang dicetak menjadi layer pixel art: `layer badan render=peti clip=buka view=iso`.
//! Layer tetap tertaut ke bendanya. Pikselnya selalu dihitung di sini, untuk hasil akhir maupun
//! untuk editor, jadi keduanya tidak bisa berbeda.
mod motif;
mod piksel;
mod raster;
pub mod sprite;
mod tautan;

use crate::ase::Berkas;
use crate::bangun;
use crate::rangka::Jalur;
use crate::seni::{Campur, Layer};
use crate::tabel::{self, Macam};
use glam::{DMat4, DVec3};
use piksel::{Aturan, Garis, Jadi};
use raster::{Bayangan, Bingkai, KOSONG, Model, Sikap};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
use std::sync::{Arc, Mutex};
pub use tautan::{bawa, ganti as ganti_tautan};

/// awal nama semu yang dikenali `bangun::lukisan`: layer ini dicetak, bukan dibaca dari file
pub const TANDA: &str = "\u{1}cetak:";
/// kunci baris layer milik modul ini; ditulis dan dibaca editor apa adanya
pub const KUNCI: [(&str, &str); 11] = [
    ("cetak", "render"),
    ("klip", "clip"),
    ("pandang", "view"),
    ("arah", "turn"),
    ("bagian", "part"),
    ("utuh", "whole"),
    ("bayangan", "shadow"),
    ("nada", "tones"),
    ("garis", "line"),
    ("skala", "scale"),
    ("di", "at"),
];

// ---------------------------------------------------------------- pandangan dan arah

/// Sudutnya dipilih supaya rusuk kotak jatuh di kemiringan piksel yang rapi. Isometrik: dua
/// piksel mendatar tiap satu turun. Serong: satu sisi 4:1, sisi lain 1:1.
pub const PANDANG: [(&str, &str, f64, f64); 6] = [
    ("front", "Depan", 0., 0.),
    ("side", "Samping", 90., 0.),
    ("back", "Belakang", 180., 0.),
    ("three", "Serong", 26.565, 30.),
    ("iso", "Isometrik 2:1", 45., 30.),
    ("top", "Dari atas 3/4", 0., 45.),
];

pub fn baca_pandang(s: &str) -> Result<(f64, f64), String> {
    if let Some(p) = PANDANG.iter().find(|p| p.0 == s) {
        return Ok((p.2, p.3));
    }
    let a: Vec<f64> = s.split(',').filter_map(|x| x.parse().ok()).collect();
    match a[..] {
        [y, x] if s.split(',').count() == 2 && y.abs() <= 360. && x.abs() <= 90. => Ok((y, x)),
        _ => Err(format!(
            "pandangan '{s}' harus {}, atau dua sudut putar,tunduk seperti 30,25",
            PANDANG.map(|p| p.0).join(", ")
        )),
    }
}

/// ke mana muka benda (sumbu z+) menghadap di layar
const MATA_ANGIN: [&str; 8] = [
    "selatan",
    "barat_daya",
    "barat",
    "barat_laut",
    "utara",
    "timur_laut",
    "timur",
    "tenggara",
];
fn mata_angin(putar: f64) -> &'static str {
    MATA_ANGIN[((putar / 45.).round() as i64).rem_euclid(8) as usize]
}
/// arah berikutnya selalu seperempat atau seperdelapan putaran ke kiri benda
fn putar_ke(awal: f64, arah: usize, banyak: usize) -> f64 {
    awal - 360. * arah as f64 / banyak as f64
}

// ---------------------------------------------------------------- baris resep

#[derive(Clone, Debug, PartialEq)]
struct Klip {
    nama: String,
    /// berhenti di detik ini, bukan berjalan
    detik: Option<f64>,
    tag: Option<String>,
}
fn baca_klip(s: &str) -> Result<Vec<Klip>, String> {
    s.split(';')
        .map(|t| {
            let (isi, tag) = t.split_once('@').map_or((t, None), |(a, b)| (a, Some(b)));
            let (nama, detik) = isi
                .split_once(',')
                .map_or((isi, None), |(a, b)| (a, Some(b)));
            if nama.is_empty() || tag == Some("") {
                return Err(format!(
                    "clip '{t}' harus nama, nama,detik, atau nama@tag; gabung dengan ;"
                ));
            }
            let detik = detik
                .map(|d| {
                    let d = d.parse::<f64>().ok();
                    d.filter(|d| (0. ..=600.).contains(d))
                        .ok_or_else(|| format!("detik di clip '{t}' harus 0 sampai 600"))
                })
                .transpose()?;
            Ok(Klip {
                nama: nama.into(),
                detik,
                tag: tag.map(String::from),
            })
        })
        .collect()
}

pub fn periksa_klip(s: &str) -> Result<(), String> {
    baca_klip(s).map(|_| ())
}

#[derive(Clone, Debug)]
struct Lapis {
    nama: String,
    aset: String,
    klip: Vec<Klip>,
    pandang: (f64, f64),
    arah: usize,
    bagian: Option<String>,
    utuh: bool,
    bayangan: bool,
    nada: Option<usize>,
    garis: Option<Garis>,
    skala: Option<f64>,
    di: Option<(f64, f64)>,
}
type K<'a> = BTreeMap<&'a str, &'a str>;
impl Lapis {
    /// `k`: kunci baris layer yang sudah seragam
    fn baca(nama: &str, k: &K) -> Result<Option<Lapis>, String> {
        let Some(aset) = k.get("cetak") else {
            let lebih = KUNCI[1..].iter().find(|x| k.contains_key(x.0));
            return lebih.map_or(Ok(None), |x| {
                Err(format!("{}= hanya untuk layer dengan render=", x.1))
            });
        };
        if k.contains_key("berkas") {
            return Err("pakai salah satu: render= atau file=".into());
        }
        let angka = |n: &str| k.get(n).and_then(|s| s.parse::<f64>().ok());
        Ok(Some(Lapis {
            nama: nama.into(),
            aset: aset.to_string(),
            klip: k.get("klip").map_or(Ok(vec![]), |s| baca_klip(s))?,
            pandang: baca_pandang(k.get("pandang").unwrap_or(&"three"))?,
            arah: angka("arah").unwrap_or(1.) as usize,
            bagian: k.get("bagian").map(|s| s.to_string()),
            utuh: angka("utuh") == Some(1.),
            bayangan: angka("bayangan") == Some(1.),
            nada: angka("nada").map(|n| n as usize),
            garis: k.get("garis").map(|s| match *s {
                "none" => Garis::Tanpa,
                "inner" => Garis::Dalam,
                _ => Garis::Penuh,
            }),
            skala: angka("skala"),
            di: k.get("di").map(|s| {
                let a: Vec<f64> = s.split(',').filter_map(|x| x.parse().ok()).collect();
                (a[0], a[1])
            }),
        }))
    }
    /// layer dengan bingkai yang sama harus jatuh di tempat yang sama
    fn sebingkai(&self, o: &Lapis) -> bool {
        self.aset == o.aset
            && self.pandang == o.pandang
            && self.arah == o.arah
            && self.skala == o.skala
            && self.di == o.di
    }
}
fn kunci_baris(baris: &str) -> K<'_> {
    baris
        .split_whitespace()
        .filter_map(|t| t.split_once('='))
        .collect()
}

/// dipanggil `seni` untuk tiap baris layer: nama semu kalau layernya dicetak
pub fn nama_semu(nama: &str, k: &K, teks: &str) -> Result<Option<String>, String> {
    Ok(Lapis::baca(nama, k)?.map(|_| format!("{TANDA}{nama}\n{teks}")))
}
/// aset 3D yang dicetak resep ini; `teks` boleh resep asli atau yang sudah seragam
pub fn aset_dipakai(teks: &str) -> BTreeSet<String> {
    if tabel::macam(teks) != Macam::Gambar {
        return BTreeSet::new();
    }
    teks.lines()
        .map(tabel::tanpa_komentar)
        .filter(|b| matches!(b.split_whitespace().next(), Some("layer" | "lapis")))
        .filter_map(|b| {
            let k = kunci_baris(b);
            k.get("render").or(k.get("cetak")).map(|s| s.to_string())
        })
        .collect()
}

pub struct Tag {
    pub nama: String,
    pub dari: usize,
    pub sampai: usize,
}
/// Layer dengan turn=4 atau turn=8 di resep tanpa tag: tiap arah mendapat tagnya sendiri.
/// `lapis`: baris layer yang sudah seragam.
pub fn tag_otomatis<'a>(lapis: impl Iterator<Item = &'a str>, n: usize) -> Vec<Tag> {
    for b in lapis {
        let k = kunci_baris(b);
        let arah: f64 = k.get("arah").and_then(|s| s.parse().ok()).unwrap_or(1.);
        let arah = arah as usize;
        // satu arah dengan satu klip: animasinya bernama sama dengan klipnya
        if let (Some(klip), true, 1, 2..) = (k.get("klip"), k.contains_key("cetak"), arah, n)
            && !klip.contains([';', '@', ','])
        {
            return vec![Tag {
                nama: klip.to_string(),
                dari: 0,
                sampai: n - 1,
            }];
        }
        if !k.contains_key("cetak") || !matches!(arah, 4 | 8) || n < arah {
            continue;
        }
        let putar = baca_pandang(k.get("pandang").unwrap_or(&"three")).map_or(0., |p| p.0);
        let klip = k.get("klip").map_or("", |s| {
            let s = s.split(';').next().unwrap_or("");
            s.split(['@', ',']).next().unwrap_or("")
        });
        return (0..arah)
            .map(|d| {
                let m = mata_angin(putar_ke(putar, d, arah));
                Tag {
                    nama: if klip.is_empty() {
                        m.into()
                    } else {
                        format!("{klip}_{m}")
                    },
                    dari: (d * n).div_ceil(arah),
                    sampai: ((d + 1) * n).div_ceil(arah) - 1,
                }
            })
            .collect();
    }
    vec![]
}

/// yang perlu diketahui dari resep gambar untuk mencetak layernya
struct Latar {
    w: usize,
    h: usize,
    n: usize,
    tepi: bool,
    palet: Option<Vec<[u8; 3]>>,
    tag: Vec<Tag>,
    lapis: Vec<Lapis>,
}
impl Latar {
    fn baca(seragam: &str) -> Result<Latar, String> {
        let mut o = Latar {
            w: 64,
            h: 64,
            n: 1,
            tepi: false,
            palet: None,
            tag: vec![],
            lapis: vec![],
        };
        let dua = |s: &str| {
            let a: Vec<f64> = s.split(',').filter_map(|x| x.parse().ok()).collect();
            (a[0] as usize, *a.get(1).unwrap_or(&a[0]) as usize)
        };
        for b in seragam.lines() {
            let k = kunci_baris(b);
            let nama = b.split_whitespace().nth(1).unwrap_or("");
            match b.split_whitespace().next() {
                Some("gambar") => {
                    (o.w, o.h) = k.get("s").map_or((64, 64), |s| dua(s));
                    o.n = k.get("frame").map_or(1, |s| dua(s).0);
                    o.tepi = k.contains_key("tepi")
                }
                Some("palet") if k.get("ketat") == Some(&"1") => {
                    let s = k.get("daftar").unwrap_or(&"");
                    let c = |h: &str| {
                        let b = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
                        Some([b(1)?, b(3)?, b(5)?])
                    };
                    o.palet = Some(s.split(',').filter_map(c).collect())
                }
                Some("tag") => {
                    let (a, z) = k.get("frame").map_or((1, 1), |s| dua(s));
                    o.tag.push(Tag {
                        nama: nama.into(),
                        dari: a.max(1) - 1,
                        sampai: z.max(1) - 1,
                    })
                }
                Some("lapis") => o
                    .lapis
                    .extend(Lapis::baca(nama, &k).map_err(|e| format!("layer '{nama}': {e}"))?),
                _ => {}
            }
        }
        if o.tag.is_empty() {
            let b = seragam.lines().filter(|b| b.starts_with("lapis "));
            o.tag = tag_otomatis(b, o.n)
        }
        Ok(o)
    }
    /// frame yang menghadap ke arah yang sama dengan frame `f`: (arah, dari, sampai)
    fn blok(&self, l: &Lapis, f: usize) -> (usize, usize, usize) {
        if l.arah <= 1 {
            return (0, 0, self.n - 1);
        }
        // tag yang berurutan menutupi semua frame, satu per arah: panjangnya boleh berbeda
        let mut urut: Vec<&Tag> = self.tag.iter().collect();
        urut.sort_by_key(|t| t.dari);
        let rapat = urut.len() == l.arah
            && urut[0].dari == 0
            && urut[urut.len() - 1].sampai + 1 == self.n
            && urut.windows(2).all(|t| t[0].sampai + 1 == t[1].dari);
        if rapat && let Some(d) = urut.iter().position(|t| f <= t.sampai) {
            return (d, urut[d].dari, urut[d].sampai);
        }
        let d = f * l.arah / self.n;
        let awal = (d * self.n).div_ceil(l.arah);
        (d, awal, (((d + 1) * self.n).div_ceil(l.arah) - 1).max(awal))
    }
}

// ---------------------------------------------------------------- benda sumber

/// Resep benda 3D dari folder proyek, sudah diseragamkan.
fn resep_benda(aset: &str, sumber: &Path) -> Result<String, String> {
    if !bangun::nama_sah(aset) {
        return Err(format!("nama aset '{aset}' tidak sah"));
    }
    let p = sumber.join(format!("{aset}.resep"));
    let m = p.symlink_metadata().map_err(|_| {
        format!("benda 3D '{aset}' tidak ada di folder resep. Buat dulu, atau ganti render=")
    })?;
    if !m.is_file() || m.len() > tabel::MAKS_BYTE as u64 {
        return Err(format!("{aset}.resep bukan file biasa atau terlalu besar"));
    }
    let teks = std::fs::read_to_string(&p).map_err(|e| format!("{aset}.resep: {e}"))?;
    let macam = tabel::macam(&teks);
    if macam != Macam::Benda {
        return Err(format!(
            "aset '{aset}' berjenis {}, sedangkan render= hanya untuk benda 3D",
            macam.nama()
        ));
    }
    crate::dna::terapkan(&teks, sumber)
        .and_then(|t| tabel::seragamkan(&t))
        .map_err(|e| format!("benda '{aset}': {e}"))
}

/// yang terakhir dipakai disimpan; yang paling lama tidak dipakai dibuang lebih dulu
struct Ingatan<T> {
    isi: Vec<(u64, usize, Arc<T>)>,
    maks: usize,
}
impl<T> Ingatan<T> {
    const fn baru(maks: usize) -> Self {
        Ingatan { isi: vec![], maks }
    }
    fn ambil(&mut self, k: u64) -> Option<Arc<T>> {
        let i = self.isi.iter().position(|x| x.0 == k)?;
        let x = self.isi.remove(i);
        let o = x.2.clone();
        self.isi.push(x);
        Some(o)
    }
    fn simpan(&mut self, k: u64, berat: usize, v: Arc<T>) {
        self.isi.retain(|x| x.0 != k);
        self.isi.push((k, berat, v));
        while self.isi.len() > 1 && self.isi.iter().map(|x| x.1).sum::<usize>() > self.maks {
            self.isi.remove(0);
        }
    }
}
fn kunci<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
fn sidik(t: &impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}

fn model(aset: &str, seragam: &str) -> Result<Arc<Model>, String> {
    /// dihitung dalam segitiga
    static INGAT: Mutex<Ingatan<Model>> = Mutex::new(Ingatan::baru(400_000));
    let k = sidik(&seragam);
    if let Some(m) = kunci(&INGAT).ambil(k) {
        return Ok(m);
    }
    let d = crate::resep::baca(seragam).map_err(|e| format!("benda '{aset}': {e}"))?;
    let segitiga: usize = d.bagian.iter().map(|b| b.mesh.f.len() * 2).sum();
    let m = Arc::new(Model::baru(d));
    if m.kosong() {
        return Err(format!("benda '{aset}' belum punya bentuk"));
    }
    kunci(&INGAT).simpan(k, segitiga.max(1), m.clone());
    Ok(m)
}

/// bagian yang dipilih part=: nama bagian atau engsel, `-` di depan berarti selain itu
fn pilih_bagian(m: &Model, aset: &str, s: Option<&str>) -> Result<Vec<bool>, String> {
    let d = &m.adegan;
    let Some(s) = s else {
        return Ok(vec![true; d.bagian.len()]);
    };
    let (selain, daftar) = s.strip_prefix('-').map_or((false, s), |x| (true, x));
    let mut o = vec![false; d.bagian.len()];
    for n in daftar.split(',') {
        let engsel = d.engsel.iter().position(|e| e.nama == n);
        // engsel membawa semua engsel anaknya
        let ikut = |mut e: Option<usize>| {
            while let Some(i) = e {
                if Some(i) == engsel {
                    return true;
                }
                e = d.engsel[i].induk
            }
            false
        };
        let mut ada = false;
        for (i, b) in d.bagian.iter().enumerate() {
            if b.nama == n || (engsel.is_some() && ikut(b.engsel)) {
                o[i] = true;
                ada = true
            }
        }
        if !ada {
            let semua = d.bagian.iter().map(|b| &b.nama);
            let mut semua: Vec<&str> = semua
                .chain(d.engsel.iter().map(|e| &e.nama))
                .map(|s| &**s)
                .collect();
            semua.dedup();
            return Err(format!(
                "bagian '{n}' tidak ada di '{aset}'{}. Yang ada: {}",
                tabel::saran(n, semua.iter().copied()),
                semua.join(", ")
            ));
        }
    }
    if selain {
        o.iter_mut().for_each(|x| *x = !*x)
    }
    Ok(o)
}

/// klip yang berakhir di pose awalnya: frame terakhir tidak perlu mengulang frame pertama
fn menyambung(j: &[&Jalur], akhir: f64) -> bool {
    j.iter()
        .all(|j| (j.nilai(0.) - j.nilai(akhir)).abs() < if j.geser { 1e-3 } else { 0.1 })
}

/// (klip, detik, arah kamera) untuk satu frame
struct Saat<'a> {
    jalur: Vec<&'a Jalur>,
    detik: f64,
    putar: f64,
}
fn saat<'a>(m: &'a Model, l: &Lapis, latar: &Latar, f: usize) -> Result<Saat<'a>, String> {
    let (arah, dari, sampai) = latar.blok(l, f);
    let mut o = Saat {
        jalur: vec![],
        detik: 0.,
        putar: putar_ke(l.pandang.0, arah, l.arah.max(1)),
    };
    let mut pilih: Option<(&Klip, usize, usize)> = None;
    for k in &l.klip {
        let Some(t) = &k.tag else {
            pilih = pilih.or(Some((k, dari, sampai)));
            continue;
        };
        let t = latar.tag.iter().find(|x| x.nama == *t).ok_or_else(|| {
            format!(
                "tag '{t}' di clip= tidak ada{}",
                tabel::saran(t, latar.tag.iter().map(|t| t.nama.as_str()))
            )
        })?;
        if (t.dari..=t.sampai).contains(&f) {
            pilih = Some((k, t.dari.max(dari), t.sampai.min(sampai)));
            break;
        }
    }
    for k in &l.klip {
        if !m.adegan.anim.iter().any(|a| a.nama == k.nama) {
            let mut ada: Vec<&str> = m.adegan.anim.iter().map(|a| a.nama.as_str()).collect();
            ada.dedup();
            return Err(if ada.is_empty() {
                format!("benda '{}' belum punya gerakan, hapus clip=", l.aset)
            } else {
                format!(
                    "gerakan '{}' tidak ada di '{}', yang ada: {}",
                    k.nama,
                    l.aset,
                    ada.join(", ")
                )
            });
        }
    }
    if let Some((k, a, z)) = pilih {
        o.jalur = m.klip(&k.nama);
        let akhir = o.jalur.iter().map(|j| j.akhir()).fold(0., f64::max);
        let (i, n) = ((f - a) as f64, (z - a + 1) as f64);
        o.detik = match k.detik {
            Some(d) => d.min(akhir),
            None if n < 2. => 0.,
            None if menyambung(&o.jalur, akhir) => akhir * i / n,
            None => akhir * i / (n - 1.),
        }
    }
    Ok(o)
}

// ---------------------------------------------------------------- mencetak

/// satu layer jadi: warna dan arah permukaan per frame
pub struct Cetakan {
    warna: Vec<Vec<u8>>,
    normal: Vec<Vec<u8>>,
    bingkai: Bingkai,
}

const WARNA_BAYANGAN: [u8; 3] = [0x1d, 0x1b, 0x2a];
/// sampel di satu frame; gambar besar memakai sampel lebih jarang
const MAKS_SAMPEL: usize = 700_000;

/// Bingkai dihitung sekali untuk semua frame semua layer dari benda yang sama, jadi tidak ada
/// yang bergoyang: ukuran pasnya kelipatan piksel, dan kakinya tepat di garis piksel.
fn bingkai(m: &Model, kelompok: &[&Lapis], latar: &Latar) -> Result<Bingkai, String> {
    let l = kelompok[0];
    if let (Some(skala), Some((x, y))) = (l.skala, l.di) {
        return Ok(Bingkai { skala, x, y });
    }
    let (mut lo, mut hi) = (DVec3::MAX, DVec3::MIN);
    let semua = vec![true; m.bagian.len()];
    let mut sudah: BTreeSet<(u64, u64, bool, usize)> = BTreeSet::new();
    for (no, l) in kelompok.iter().enumerate() {
        for f in 0..latar.n {
            let s = saat(m, l, latar, f)?;
            let kunci = (s.detik.to_bits(), s.putar.to_bits(), l.bayangan, no);
            if !sudah.insert(kunci) {
                continue;
            }
            let pose = m.pose(&s.jalur, s.detik);
            let mut muat = |b: (DVec3, DVec3)| (lo, hi) = (lo.min(b.0), hi.max(b.1));
            muat(Sikap::baru(m, raster::kamera(s.putar, l.pandang.1), &pose).batas(m));
            if l.bayangan {
                muat(Bayangan::baru(m, s.putar, l.pandang.1).batas(m, &pose, &semua))
            }
        }
    }
    if l.arah > 1 {
        // benda berputar di tempat, jadi porosnya selalu di tengah
        let r = lo.x.abs().max(hi.x.abs());
        (lo.x, hi.x) = (-r, r)
    }
    let (w, h) = (latar.w as f64, latar.h as f64);
    let tepi = match latar.w.min(latar.h) {
        0..16 => 1.,
        _ => 2.,
    };
    let s = (hi - lo).max(DVec3::splat(1e-6));
    let skala = l
        .skala
        .unwrap_or(((w - 2. * tepi) / s.x).min((h - 2. * tepi) / s.y));
    let setengah = |v: f64| (v * 2.).round() / 2.;
    let (x, y) = l.di.unwrap_or((
        setengah(w / 2. - (lo.x + hi.x) / 2. * skala),
        h - tepi + lo.y * skala,
    ));
    Ok(Bingkai { skala, x, y })
}

/// Bagian yang hanya bergeser bergerak dalam piksel bulat, seperti digeser tangan. Tanpa ini
/// bentuknya berubah sedikit tiap frame karena jatuh di antara dua piksel.
fn kunci_ke_piksel(m: &Model, sikap: &mut [Sikap], putar: &[f64], skala: f64) {
    for f in 0..sikap.len() {
        let mut ini: Vec<DVec3> = vec![DVec3::ZERO; m.bagian.len()];
        for b in 0..m.bagian.len() {
            let t = sikap[f].letak[b];
            let acuan = (0..f).find(|g| putar[*g] == putar[f] && serupa(&sikap[*g].letak[b], &t));
            let Some(g) = acuan else { continue };
            // letak acuan sudah termasuk geserannya sendiri
            let beda = (t.w_axis - sikap[g].letak[b].w_axis).truncate() * skala;
            let tepat = DVec3::new(beda.x.round(), beda.y.round(), beda.z);
            ini[b] = (tepat - beda) / skala
        }
        for (t, g) in sikap[f].letak.iter_mut().zip(&ini) {
            *t = DMat4::from_translation(*g) * *t
        }
    }
}
fn serupa(a: &DMat4, b: &DMat4) -> bool {
    (0..3).all(|i| (a.col(i) - b.col(i)).abs().max_element() < 1e-6)
}

/// kerjakan tiap frame di benang sendiri
fn serentak<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let benang = std::thread::available_parallelism().map_or(1, |x| x.get());
    let benang = benang.min(8).min(n);
    if benang < 2 {
        return (0..n).map(f).collect();
    }
    let mut o: Vec<Option<T>> = (0..n).map(|_| None).collect();
    let bagi = n.div_ceil(benang);
    std::thread::scope(|s| {
        for (i, c) in o.chunks_mut(bagi).enumerate() {
            let f = &f;
            s.spawn(move || {
                for (j, x) in c.iter_mut().enumerate() {
                    *x = Some(f(i * bagi + j))
                }
            });
        }
    });
    o.into_iter().flatten().collect()
}

fn cetak(m: &Model, l: &Lapis, b: Bingkai, latar: &Latar) -> Result<Cetakan, String> {
    let (w, h, n) = (latar.w, latar.h, latar.n);
    let pakai = pilih_bagian(m, &l.aset, l.bagian.as_deref())?;
    let saat: Vec<Saat> = (0..n)
        .map(|f| saat(m, l, latar, f))
        .collect::<Result<_, _>>()?;
    let pose: Vec<Vec<DMat4>> = saat.iter().map(|s| m.pose(&s.jalur, s.detik)).collect();
    let rapat = [4, 3, 2]
        .into_iter()
        .find(|r| w * h * r * r <= MAKS_SAMPEL)
        .unwrap_or(1);
    // frame yang posenya sama persis cukup dihitung sekali
    let mut asal: Vec<usize> = vec![];
    for f in 0..n {
        let sama = (0..f).find(|g| saat[*g].putar == saat[f].putar && pose[*g] == pose[f]);
        asal.push(sama.unwrap_or(f))
    }
    let unik: Vec<usize> = (0..n).filter(|f| asal[*f] == *f).collect();

    let jadi: Vec<(Vec<u8>, Vec<u8>)> = if l.bayangan {
        let warna = match &latar.palet {
            Some(p) => p
                .iter()
                .copied()
                .min_by_key(|c| c.iter().map(|v| *v as u32).sum::<u32>())
                .unwrap_or(WARNA_BAYANGAN),
            None => WARNA_BAYANGAN,
        };
        serentak(unik.len(), |i| {
            let f = unik[i];
            let b = Bayangan::baru(m, saat[f].putar, l.pandang.1).gambar(
                m,
                &pose[f],
                b,
                (w, h),
                rapat,
                &pakai,
            );
            let isi = |c: [u8; 4]| b.iter().flat_map(|k| if *k { c } else { [0; 4] }).collect();
            (
                isi([warna[0], warna[1], warna[2], 255]),
                isi([128, 128, 255, 255]),
            )
        })
    } else {
        let mut sikap: Vec<Sikap> = (0..n)
            .map(|f| Sikap::baru(m, raster::kamera(saat[f].putar, l.pandang.1), &pose[f]))
            .collect();
        let putar: Vec<f64> = saat.iter().map(|s| s.putar).collect();
        kunci_ke_piksel(m, &mut sikap, &putar, b.skala);
        let tangga = piksel::tangga(&m.adegan.bahan, latar.palet.as_deref());
        let aturan = Aturan {
            w,
            h,
            skala: b.skala,
            nada: l.nada.unwrap_or(if w.min(h) < 40 { 3 } else { 4 }),
            garis: l.garis.unwrap_or(if latar.tepi {
                Garis::Dalam
            } else {
                Garis::Penuh
            }),
            tangga: &tangga,
        };
        let semua = vec![true; m.bagian.len()];
        let digambar = if l.utuh { &pakai } else { &semua };
        serentak(unik.len(), |i| {
            let layar = raster::gambar(m, &sikap[unik[i]], b, (w, h), rapat, digambar);
            let Jadi {
                mut warna,
                pemilik,
                mut normal,
            } = piksel::lukis(m, &layar, &aturan);
            // layer per bagian adalah potongan gambar utuh, jadi ditumpuk lagi hasilnya persis sama
            for (i, p) in pemilik.iter().enumerate() {
                if *p != KOSONG && !pakai[*p as usize] {
                    warna[i * 4..][..4].fill(0);
                    normal[i * 4..][..4].fill(0)
                }
            }
            (warna, normal)
        })
    };
    let ke = |f: usize| unik.iter().position(|u| *u == asal[f]).unwrap_or(0);
    Ok(Cetakan {
        warna: (0..n).map(|f| jadi[ke(f)].0.clone()).collect(),
        normal: (0..n).map(|f| jadi[ke(f)].1.clone()).collect(),
        bingkai: b,
    })
}

/// cetak satu layer dari resep seragam, atau ambil dari ingatan
fn layer(nama: &str, seragam: &str, sumber: &Path) -> Result<Arc<Cetakan>, String> {
    /// dihitung dalam byte
    static INGAT: Mutex<Ingatan<Cetakan>> = Mutex::new(Ingatan::baru(96 << 20));
    let latar = Latar::baca(seragam)?;
    let l = latar.lapis.iter().find(|l| l.nama == nama);
    let l = l.ok_or_else(|| format!("layer '{nama}' tidak ada"))?;
    let kerja = || -> Result<Arc<Cetakan>, String> {
        let benda = resep_benda(&l.aset, sumber)?;
        // hanya yang ikut menentukan pikselnya; nama layer dan layer lain tidak
        let kelompok: Vec<&Lapis> = latar.lapis.iter().filter(|o| o.sebingkai(l)).collect();
        let ciri = |l: &Lapis| {
            let mut l = (*l).clone();
            l.nama.clear();
            format!("{l:?}")
        };
        let tag = latar.tag.iter().map(|t| (&t.nama, t.dari, t.sampai));
        let k = sidik(&(
            &benda,
            (latar.w, latar.h, latar.n, latar.tepi),
            &latar.palet,
            tag.collect::<Vec<_>>(),
            ciri(l),
            kelompok.iter().map(|l| ciri(l)).collect::<Vec<_>>(),
        ));
        if let Some(c) = kunci(&INGAT).ambil(k) {
            return Ok(c);
        }
        let m = model(&l.aset, &benda)?;
        let c = Arc::new(cetak(&m, l, bingkai(&m, &kelompok, &latar)?, &latar)?);
        let berat = latar.w * latar.h * latar.n * 8;
        kunci(&INGAT).simpan(k, berat, c.clone());
        Ok(c)
    };
    kerja().map_err(|e| format!("layer '{nama}': {e}"))
}

fn berkas(semu: &str, sumber: &Path, normal: bool) -> Result<Berkas, String> {
    let (nama, seragam) = semu.split_once('\n').ok_or("layer cetak tidak terbaca")?;
    let c = layer(nama, seragam, sumber)?;
    let latar = Latar::baca(seragam)?;
    Ok(Berkas {
        w: latar.w,
        h: latar.h,
        durasi: vec![100; latar.n],
        palet: vec![],
        lapis: vec![Layer {
            nama: nama.into(),
            pekat: 255,
            campur: Campur::Normal,
            tampak: true,
            tangan: false,
            cel: if normal {
                c.normal.clone()
            } else {
                c.warna.clone()
            },
        }],
        tag: vec![],
        peringatan: vec![],
    })
}
/// isi `bangun::lukisan` untuk nama semu dari `nama_semu`
pub fn muat(semu: &str, sumber: &Path) -> Result<Berkas, String> {
    berkas(semu, sumber, false)
}

// ---------------------------------------------------------------- normal map gambar 2D

/// Normal map untuk gambar yang punya layer cetak, mengikuti piksel akhirnya. Lukisan tangan di
/// atas benda memakai arah permukaan di bawahnya; di luar benda, arah piksel benda terdekat.
/// None kalau tidak ada layer cetak yang tampak.
pub fn peta_normal(
    seragam: &str,
    g: &crate::seni::Gambar,
    sumber: &Path,
) -> Result<Option<Vec<u8>>, String> {
    let latar = Latar::baca(seragam)?;
    let arah = |n: &str| latar.lapis.iter().any(|l| l.nama == n && !l.bayangan);
    if !g.isi.lapis.iter().any(|l| l.tampak && arah(&l.nama)) {
        return Ok(None);
    }
    // lewat jalan yang sama dengan warnanya, jadi move= ikut memindahkan arahnya
    let muat = |b: &str| match b.strip_prefix(TANDA) {
        Some(s) => berkas(s, sumber, true),
        None => bangun::lukisan(sumber, b),
    };
    let n = crate::seni::gambar(seragam, &muat, false)?;
    let (w, h) = (g.isi.w, g.isi.h);
    let bayangan = |n: &str| latar.lapis.iter().any(|l| l.nama == n && l.bayangan);
    let mut o = vec![0u8; w * h * g.n * 4];
    for f in 0..g.n {
        let benda: Vec<Option<[u8; 4]>> = (0..w * h)
            .map(|i| {
                let l = n.isi.lapis.iter().rev();
                l.filter(|l| l.tampak && arah(&l.nama))
                    .find(|l| l.cel[f][i * 4 + 3] > 0)
                    .map(|l| {
                        let p = &l.cel[f][i * 4..][..4];
                        [p[0], p[1], p[2], 255]
                    })
            })
            .collect();
        for i in 0..w * h {
            let ke = ((i / w) * w * g.n + f * w + i % w) * 4;
            if g.piksel[ke + 3] == 0 {
                continue;
            }
            let dekat = || {
                let (x, y) = ((i % w) as i64, (i / w) as i64);
                (-4i64..=4)
                    .flat_map(|dy| (-4i64..=4).map(move |dx| (dx, dy)))
                    .filter(|(dx, dy)| {
                        (0..w as i64).contains(&(x + dx)) && (0..h as i64).contains(&(y + dy))
                    })
                    .filter_map(|(dx, dy)| {
                        let p = benda[((y + dy) * w as i64 + x + dx) as usize]?;
                        Some((dx * dx + dy * dy, p))
                    })
                    .min_by_key(|d| d.0)
                    .map(|d| d.1)
            };
            // bayangan jatuh di lantai, jadi tidak ikut arah benda di sebelahnya
            let atas = g.isi.lapis.iter().rev().filter(|l| l.tampak);
            let atas = atas.filter(|l| l.cel[f][i * 4 + 3] > 0).map(|l| &l.nama);
            let datar = atas.take(1).any(|n| bayangan(n));
            let p = benda[i]
                .or_else(|| if datar { None } else { dekat() })
                .unwrap_or([128, 128, 255, 255]);
            o[ke..ke + 4].copy_from_slice(&p)
        }
    }
    Ok(Some(o))
}

// ---------------------------------------------------------------- baris `sprite` di resep benda

/// Lembar sprite dan normal map dari baris `sprite` di resep benda.
pub fn dari_benda(
    d: crate::resep::Adegan,
    minta: &[crate::resep::Sprite],
) -> Result<Vec<(Vec<u8>, Vec<u8>)>, String> {
    let m = Model::baru(d);
    minta
        .iter()
        .map(|s| {
            let ada = m.adegan.anim.iter().any(|a| a.nama == s.anim);
            let klip = ada.then(|| Klip {
                nama: s.anim.clone(),
                detik: None,
                tag: None,
            });
            let l = Lapis {
                nama: s.anim.clone(),
                aset: String::new(),
                klip: klip.into_iter().collect(),
                pandang: s.kamera,
                arah: 1,
                bagian: None,
                utuh: false,
                bayangan: false,
                nada: Some(s.warna.clamp(2, 5)),
                garis: None,
                skala: None,
                di: None,
            };
            let latar = Latar {
                w: s.ukuran,
                h: s.ukuran,
                n: s.frame,
                tepi: false,
                palet: None,
                tag: vec![],
                lapis: vec![],
            };
            let c = cetak(&m, &l, bingkai(&m, &[&l], &latar)?, &latar)?;
            let lembar = |cel: &[Vec<u8>]| {
                let mut o = vec![0u8; s.ukuran * s.ukuran * s.frame * 4];
                for (f, c) in cel.iter().enumerate() {
                    for (y, b) in c.chunks(s.ukuran * 4).enumerate() {
                        let ke = (y * s.frame + f) * s.ukuran * 4;
                        o[ke..ke + b.len()].copy_from_slice(b)
                    }
                }
                o
            };
            Ok((lembar(&c.warna), lembar(&c.normal)))
        })
        .collect()
}

// ---------------------------------------------------------------- untuk editor

/// kunci cetak satu baris layer seragam, untuk inspector; None untuk layer biasa
pub fn json(baris: &str) -> Value {
    let k = kunci_baris(baris);
    if !k.contains_key("cetak") {
        return Value::Null;
    }
    let isi = KUNCI.iter().filter_map(|(id, en)| {
        let v = k.get(id)?;
        Some((en.to_string(), json!(v)))
    });
    Value::Object(isi.collect())
}
/// versi benda sumbernya: cel dengan cap lama berarti bendanya sudah berubah
pub fn cap(render: &Value, sumber: &Path) -> Value {
    let Some(n) = render["render"].as_str() else {
        return Value::Null;
    };
    let isi = resep_benda(n, sumber);
    json!(isi.map_or(String::new(), |r| format!("{:016x}", sidik(&r))))
}
/// nilai dari editor untuk satu kunci; None menghapusnya
pub fn nilai_editor(v: &Value, en: &str) -> Result<Option<String>, String> {
    let s = match &v[en] {
        Value::Null => return Ok(None),
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        x => return Err(format!("{en}= tidak sah: {x}")),
    };
    // pemisah baris dan kunci resep tidak boleh menyelinap
    if s.is_empty() || s.contains(|c: char| c.is_whitespace() || c == '=' || c == '#') {
        return Err(format!("{en}= tidak sah"));
    }
    Ok(Some(s))
}
