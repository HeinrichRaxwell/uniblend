//! Rig 2D: layer bersendi yang diputar dan digeser per frame, tanpa mengubah gambarnya.
//! Posisi dihitung dengan bilangan bulat dan piksel diputar lewat `putar`, jadi tidak ada warna
//! baru. `studio/rig2d.js` menghitung hal yang sama di editor dan harus sama persis: ubah
//! keduanya bersamaan, lalu jalankan `node tests/rig2d.mjs`.
//!
//! Satuan: sendi dan letak dalam setengah piksel, sudut dalam derajat bulat searah jarum jam.
use crate::putar::{self, Sumber, Ubah};
use crate::seni::Tag;
use crate::tabel::{saran, tanpa_komentar};
use std::collections::BTreeMap;

const SATU: i64 = 1 << 16;
/// pecahan nilai kunci di antara dua frame
const HALUS: i64 = 64;
/// pecahan kemajuan kurva
const PENUH: i64 = 4096;
pub const KURVA: [&str; 5] = ["linear", "in", "out", "inout", "snap"];
pub const SEMUA: [&str; 2] = ["semua", "all"];
const MAKS_KUNCI: usize = 33;

type Titik = (i64, i64);

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Kunci {
    /// frame di dalam tag, mulai dari 1; satu sesudah yang terakhir = awal putaran berikutnya
    pub f: i64,
    /// putar: derajat, x, y, urutan. capai: x, y, urutan, derajat
    pub v: [i64; 4],
}
/// isi satu token kunci, dengan nama layer penggantinya
pub type KunciTeks = (Kunci, Option<String>);

/// `frame:angka,angka,...@layer`
pub fn baca_kunci(t: &str) -> Result<KunciTeks, String> {
    let salah = || format!("'{t}' harus frame:derajat atau frame:derajat,x,y,urutan@layer");
    let (f, isi) = t.split_once(':').ok_or_else(salah)?;
    let (isi, ganti) = match isi.split_once('@') {
        Some((_, "")) => return Err(salah()),
        Some((i, g)) => (i, Some(g.to_string())),
        None => (isi, None),
    };
    let bulat = |s: &str, lo: i64, hi: i64| {
        s.parse::<i64>()
            .ok()
            .filter(|x| (lo..=hi).contains(x))
            .ok_or_else(|| format!("'{s}' di '{t}' harus bilangan bulat {lo} sampai {hi}"))
    };
    let f = bulat(f, 1, 33)?;
    let l: Vec<&str> = isi.split(',').collect();
    if l.len() > 4 {
        return Err(salah());
    }
    let mut v = [0; 4];
    for (v, s) in v.iter_mut().zip(l) {
        *v = bulat(s, -720, 720)?
    }
    Ok((Kunci { f, v }, ganti))
}
pub fn tulis_kunci(k: &Kunci, ganti: Option<&str>, capai: bool) -> String {
    let sedikit = if capai { 2 } else { 1 };
    let n = (sedikit..4).rev().find(|i| k.v[*i] != 0);
    let l: Vec<String> = k.v[..n.map_or(sedikit, |i| i + 1)]
        .iter()
        .map(i64::to_string)
        .collect();
    let g = ganti.map_or(String::new(), |g| format!("@{g}"));
    format!("{}:{}{g}", k.f, l.join(","))
}
/// titik dalam setengah piksel dari `x,y`
pub fn baca_titik(s: &str) -> Option<Titik> {
    let mut l = s
        .split(',')
        .map(|x| x.parse::<f64>().ok().map(|x| x * 2.))
        .map(|x| x.filter(|x| x.fract() == 0.).map(|x| x as i64));
    Some((l.next()??, l.next()??))
}
pub fn tulis_titik(t: Titik) -> String {
    let satu = |v: i64| {
        let s = (v / 2).to_string();
        if v % 2 == 0 { s } else { s + ".5" }
    };
    format!("{},{}", satu(t.0), satu(t.1))
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Lapis {
    pub sendi: Option<Titik>,
    pub ujung: Option<Titik>,
    pub induk: Option<usize>,
    /// lutut atau siku menonjol ke kanan (1) atau kiri (-1); 0 = bukan tulang kedua
    pub tekuk: i64,
    /// baris piksel di atas `ujung` yang tetap datar selama kakinya melangkah
    pub telapak: i64,
    /// ikut rig: punya sendi, induk, atau kunci
    pub ikut: bool,
}
#[derive(Clone, Debug)]
pub struct Jalur {
    pub lapis: usize,
    /// frame gambar dari 0, termasuk keduanya
    pub dari: usize,
    pub sampai: usize,
    /// kuncinya letak ujung di kanvas, bukan sudut
    pub capai: bool,
    pub kurva: usize,
    pub kunci: Vec<(Kunci, Option<usize>)>,
}
#[derive(Clone, Debug)]
pub struct Rig {
    pub lapis: Vec<Lapis>,
    pub jalur: Vec<Jalur>,
    /// induk selalu sebelum anaknya
    urut: Vec<usize>,
    tengah: Titik,
}

/// letak satu layer di satu frame
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Letak {
    pub putar: i64,
    /// sendi di gambar asal dan di hasil
    pub dari: Titik,
    pub ke: Titik,
    pub urutan: i64,
    /// layer yang gambarnya dipakai
    pub gambar: usize,
    /// bagian bawah yang punya letak sendiri: (baris pertamanya, putar, dari, ke)
    pub telapak: Option<(i64, i64, Titik, Titik)>,
}
#[derive(Clone, Copy)]
enum Kendali {
    /// tulang pertama dari dua: (tulang kedua, ujungnya, sasaran)
    Atas(usize, Titik, Titik),
    /// tulang yang ujungnya harus sampai: (ujung, sasaran, koreksi terjauh)
    Bawah(Titik, Titik, i64),
    /// telapak di ujung tulang
    Telapak(Titik),
}

/// a / b dibulatkan ke terdekat, tengah ke atas; b > 0
fn bagi(a: i64, b: i64) -> i64 {
    (2 * a + b).div_euclid(2 * b)
}
/// sin dan cos derajat bulat, dalam 1/65536
pub fn sin_cos(d: i64) -> (i64, i64) {
    match d.rem_euclid(360) {
        0 => (0, SATU),
        90 => (SATU, 0),
        180 => (0, -SATU),
        270 => (-SATU, 0),
        r => {
            let (s, c) = (r as f64).to_radians().sin_cos();
            let b = |x: f64| (x * SATU as f64 + 0.5).floor() as i64;
            (b(s), b(c))
        }
    }
}
/// titik diputar searah jarum jam; hasilnya dikali `kali`
fn putar_titik(d: i64, (x, y): Titik, kali: i64) -> Titik {
    let (s, c) = sin_cos(d);
    (
        bagi((x * c - y * s) * kali, SATU),
        bagi((x * s + y * c) * kali, SATU),
    )
}
/// sudut -179..180
fn lipat(d: i64) -> i64 {
    let r = d.rem_euclid(360);
    if r > 180 { r - 360 } else { r }
}
/// letak terdekat dari `mau` yang berjarak piksel utuh dari `asal`
fn utuh(asal: Titik, mau: Titik) -> Titik {
    (
        asal.0 + 2 * bagi(mau.0 - asal.0, 2),
        asal.1 + 2 * bagi(mau.1 - asal.1, 2),
    )
}
fn jarak2(a: Titik, b: Titik) -> i64 {
    (a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)
}
/// kemajuan kurva untuk u 0..PENUH; rumusnya sama dengan gerak benda 3D di `rangka`
fn lengkung(kurva: usize, u: i64) -> i64 {
    let (m, kubik) = (PENUH, |u: i64| u * u * u / (PENUH * PENUH));
    match kurva {
        1 => kubik(u),
        2 => m - kubik(m - u),
        3 if 2 * u < m => 4 * kubik(u),
        3 => m - 4 * kubik(m - u),
        4 if 20 * u < 3 * m => u / 5,
        4 => {
            let s = m - (20 * u - 3 * m) / 17;
            m - s * s * s / (m * m) * s / m
        }
        _ => u,
    }
}

/// Sudut stabil: kelipatan yang memindahkan ujung kira-kira satu piksel, jadi sudut yang hampir
/// sama di frame berdekatan memberi gambar yang sama. `jari2`: kuadrat jarak terjauh dari sendi.
fn kelipatan(jari2: i64) -> i64 {
    match jari2 {
        0..=64 => 15,
        65..=256 => 9,
        257..=900 => 5,
        901..=3136 => 3,
        _ => 1,
    }
}
fn jari2(c: &[u8], w: usize, sendi: Titik) -> i64 {
    let isi = c.as_chunks::<4>().0.iter().enumerate();
    isi.filter(|(_, p)| p[3] > 0)
        .map(|(i, _)| jarak2(pusat(i, w), sendi))
        .max()
        .unwrap_or(0)
}
fn pusat(i: usize, w: usize) -> Titik {
    (2 * (i % w) as i64 + 1, 2 * (i / w) as i64 + 1)
}

impl Jalur {
    fn nilai(&self, f: usize) -> ([i64; 4], Option<usize>) {
        let t = (f - self.dari) as i64 + 1;
        let i = self.kunci.iter().rposition(|k| k.0.f <= t).unwrap_or(0);
        let (a, g) = self.kunci[i];
        let mut v = a.v.map(|x| x * HALUS);
        if let Some((b, _)) = self.kunci.get(i + 1).filter(|_| t > a.f) {
            let u = lengkung(self.kurva, (t - a.f) * PENUH / (b.f - a.f));
            for (v, (p, q)) in v.iter_mut().zip(a.v.iter().zip(b.v)) {
                *v = p * HALUS + bagi((q - p) * HALUS * u, PENUH)
            }
        }
        // urutan layer tidak punya nilai antara
        v[if self.capai { 2 } else { 3 }] = a.v[if self.capai { 2 } else { 3 }] * HALUS;
        (v, g)
    }
}

impl Rig {
    /// `teks` sudah lewat `tabel::seragamkan`. None kalau resepnya tidak memakai rig
    pub fn baca(
        teks: &str,
        nama: &[&str],
        tag: &[Tag],
        jumlah: usize,
        (w, h): (usize, usize),
    ) -> Result<Option<Rig>, String> {
        let mut lapis = vec![Lapis::default(); nama.len()];
        let mut jalur: Vec<Jalur> = vec![];
        for (no, baris) in teks.lines().enumerate() {
            let token: Vec<&str> = tanpa_komentar(baris).split_whitespace().collect();
            let salah = |p: String| format!("baris {}: {p}", no + 1);
            let cari = |n: &str| {
                nama.iter().position(|x| *x == n).ok_or_else(|| {
                    salah(format!(
                        "layer '{n}' tidak ada{}",
                        saran(n, nama.iter().copied())
                    ))
                })
            };
            let k: BTreeMap<&str, &str> = token.iter().filter_map(|t| t.split_once('=')).collect();
            let titik = |n: &str| match k.get(n) {
                None => Ok(None),
                Some(s) => baca_titik(s)
                    .map(Some)
                    .ok_or_else(|| salah(format!("'{s}' harus kelipatan setengah piksel"))),
            };
            match token.first() {
                Some(&"lapis") => {
                    let Some(l) = token
                        .get(1)
                        .and_then(|n| nama.iter().position(|x| x == n))
                        .map(|i| &mut lapis[i])
                    else {
                        continue;
                    };
                    l.sendi = titik("sendi")?;
                    l.ujung = titik("ujung")?;
                    l.induk = k.get("induk").map(|n| cari(n)).transpose()?;
                    l.tekuk = match k.get("tekuk") {
                        Some(&"right" | &"kanan") => 1,
                        Some(_) => -1,
                        None => 0,
                    };
                    l.telapak = k
                        .get("telapak")
                        .and_then(|s| s.parse::<f64>().ok())
                        .unwrap_or(0.) as i64;
                    l.ikut = l.sendi.is_some() || l.induk.is_some();
                    if l.telapak > 0 && l.ujung.is_none() {
                        return Err(salah("sole= butuh tip= di layer yang sama".into()));
                    }
                    if (l.ujung.is_some() || l.tekuk != 0) && l.sendi.is_none() {
                        return Err(salah(
                            "tip= dan bend= butuh joint= di layer yang sama".into(),
                        ));
                    }
                }
                Some(&"anim") => jalur.push(
                    Self::baca_jalur(&token, &k, tag, jumlah, cari)
                        .map_err(|e| if e.starts_with("baris ") { e } else { salah(e) })?,
                ),
                _ => {}
            }
        }
        for j in &jalur {
            lapis[j.lapis].ikut = true
        }
        if !lapis.iter().any(|l| l.ikut) {
            return Ok(None);
        }
        for (i, j) in jalur.iter().enumerate() {
            let bentrok =
                |x: &&Jalur| x.lapis == j.lapis && x.dari <= j.sampai && j.dari <= x.sampai;
            if jalur[..i].iter().any(|x| bentrok(&x)) {
                return Err(format!(
                    "layer '{}' punya dua baris anim di frame yang sama. Satukan kuncinya",
                    nama[j.lapis]
                ));
            }
            let l = &lapis[j.lapis];
            let tulang = |i: Option<usize>| i.is_some_and(|i| lapis[i].induk.is_some());
            if j.capai && l.ujung.is_none() && !(l.sendi.is_some() && tulang(l.induk)) {
                return Err(format!(
                    "layer '{}' memakai type=reach, jadi butuh tip=x,y: ujung yang harus sampai, misalnya telapak",
                    nama[j.lapis]
                ));
            }
        }
        match Self::urut_induk(&lapis) {
            Ok(urut) => Ok(Some(Rig {
                lapis,
                jalur,
                urut,
                tengah: (w as i64, h as i64),
            })),
            Err(i) => Err(format!(
                "parent= layer '{}' berputar kembali ke dirinya sendiri",
                nama[i]
            )),
        }
    }
    /// rig dari bagian yang sudah jadi; induk yang berputar-putar dilepas
    pub fn susun(mut lapis: Vec<Lapis>, jalur: Vec<Jalur>, tengah: Titik) -> Rig {
        loop {
            match Self::urut_induk(&lapis) {
                Ok(urut) => {
                    return Rig {
                        lapis,
                        jalur,
                        urut,
                        tengah,
                    };
                }
                Err(i) => lapis[i].induk = None,
            }
        }
    }
    /// induk sebelum anak; Err berisi layer yang induknya berputar kembali
    fn urut_induk(lapis: &[Lapis]) -> Result<Vec<usize>, usize> {
        let mut urut: Vec<usize> = vec![];
        let mut sisa: Vec<usize> = (0..lapis.len()).collect();
        while let Some(j) = sisa
            .iter()
            .position(|i| lapis[*i].induk.is_none_or(|p| urut.contains(&p)))
        {
            urut.push(sisa.remove(j))
        }
        sisa.first().map_or(Ok(urut), |i| Err(*i))
    }

    fn baca_jalur(
        token: &[&str],
        k: &BTreeMap<&str, &str>,
        tag: &[Tag],
        jumlah: usize,
        cari: impl Fn(&str) -> Result<usize, String>,
    ) -> Result<Jalur, String> {
        let mut isi = token[1..].iter().filter(|t| !t.contains('='));
        let n = isi.next().ok_or("anim butuh nama tag")?;
        let (dari, sampai) = match tag.iter().find(|t| t.nama == *n) {
            Some(t) => (t.dari, t.sampai),
            None if SEMUA.contains(n) => (0, jumlah - 1),
            None => {
                return Err(format!(
                    "tag '{n}' tidak ada{}. Pakai all untuk semua frame",
                    saran(n, tag.iter().map(|t| t.nama.as_str()))
                ));
            }
        };
        let lapis = cari(k.get("lapis").copied().unwrap_or(""))?;
        let batas = (sampai - dari) as i64 + 2;
        let mut kunci: Vec<(Kunci, Option<usize>)> = vec![];
        for t in isi {
            let (c, g) = baca_kunci(t)?;
            if c.f > batas {
                return Err(format!(
                    "kunci '{t}' di luar '{n}': framenya 1 sampai {}, atau {batas} untuk awal putaran berikutnya",
                    batas - 1
                ));
            }
            if kunci.last().is_some_and(|a| a.0.f >= c.f) {
                return Err(format!("kunci '{t}': nomor frame harus naik"));
            }
            kunci.push((c, g.map(|g| cari(&g)).transpose()?));
        }
        if kunci.is_empty() || kunci.len() > MAKS_KUNCI {
            return Err("anim butuh minimal satu kunci frame:derajat".into());
        }
        Ok(Jalur {
            lapis,
            dari,
            sampai,
            capai: matches!(k.get("jenis"), Some(&"reach" | &"capai")),
            kurva: k
                .get("kurva")
                .and_then(|s| KURVA.iter().position(|x| x == s))
                .unwrap_or(0),
            kunci,
        })
    }

    /// titik putar layer: miliknya, milik induknya, atau tengah gambar
    pub fn sendi(&self, i: usize) -> Titik {
        let l = &self.lapis[i];
        match (l.sendi, l.induk) {
            (Some(s), _) => s,
            (None, Some(p)) => self.sendi(p),
            _ => self.tengah,
        }
    }
    pub fn jalur_di(&self, i: usize, f: usize) -> Option<&Jalur> {
        self.jalur
            .iter()
            .find(|j| j.lapis == i && (j.dari..=j.sampai).contains(&f))
    }

    /// letak semua layer di frame f; `diam`: gambar tiap layer sebelum bergerak
    pub fn pose(&self, f: usize, diam: &[Vec<u8>], w: usize) -> Vec<Letak> {
        let n = self.lapis.len();
        let nilai: Vec<_> = (0..n)
            .map(|i| self.jalur_di(i, f).map(|j| (j.capai, j.nilai(f))))
            .collect();
        let mut kendali: Vec<Option<Kendali>> = vec![None; n];
        let mut telapak = vec![None; n];
        for i in 0..n {
            let Some((true, (v, _))) = &nilai[i] else {
                continue;
            };
            let (tulang, ujung) = match (self.lapis[i].ujung, self.lapis[i].induk) {
                (Some(u), _) => (i, u),
                (None, Some(p)) => (p, self.sendi(i)),
                _ => continue,
            };
            let (mut ujung, mut ke) = (
                ujung,
                (
                    ujung.0 + 2 * bagi(v[0], HALUS),
                    ujung.1 + 2 * bagi(v[1], HALUS),
                ),
            );
            if tulang == i && self.lapis[i].telapak > 0 {
                // telapak diputar di ujungnya sendiri; tulangnya cukup sampai ke pergelangan
                let y = ujung.1.div_euclid(2) + 1 - self.lapis[i].telapak;
                let a = bagi(v[3], HALUS * 15) * 15;
                telapak[i] = Some((y, a.rem_euclid(360), ujung, ke));
                let r = putar_titik(a, (0, 2 * y - ujung.1), 1);
                ke = utuh((ujung.0, 2 * y), (ke.0 + r.0, ke.1 + r.1));
                ujung.1 = 2 * y;
            }
            let dua = self.lapis[tulang]
                .induk
                .filter(|_| self.lapis[tulang].tekuk != 0);
            if let Some(a) = dua {
                kendali[a] = Some(Kendali::Atas(tulang, ujung, ke))
            }
            kendali[tulang] = Some(Kendali::Bawah(ujung, ke, if dua.is_some() { 2 } else { 4 }));
            if tulang != i {
                kendali[i] = Some(Kendali::Telapak(ke))
            }
        }
        let asal = |i: usize| Letak {
            putar: 0,
            dari: self.sendi(i),
            ke: self.sendi(i),
            urutan: 0,
            gambar: i,
            telapak: None,
        };
        let mut o: Vec<Letak> = (0..n).map(asal).collect();
        // sudut sebelum dibulatkan, per HALUS derajat
        let mut mentah = vec![0i64; n];
        for &i in &self.urut {
            let l = &self.lapis[i];
            if !l.ikut {
                continue;
            }
            let (v, ganti) = match &nilai[i] {
                None => ([0; 4], None),
                Some((true, (v, g))) => ([v[3], 0, 0, v[2]], *g),
                Some((false, (v, g))) => (*v, *g),
            };
            let s = self.sendi(i);
            let p = l.induk.map(|p| (o[p], mentah[p]));
            let langkah = kelipatan(jari2(&diam[i], w, s));
            let bulatkan = |m: i64| bagi(m, HALUS * langkah) * langkah;
            let mut ke = s;
            if let Some((p, _)) = &p {
                let r = putar_titik(p.putar, (s.0 - p.dari.0, s.1 - p.dari.1), 1);
                ke = utuh(s, (p.ke.0 + r.0, p.ke.1 + r.1))
            }
            ke.0 += 2 * bagi(v[1], HALUS);
            ke.1 += 2 * bagi(v[2], HALUS);
            let sudut;
            match kendali[i] {
                Some(Kendali::Atas(b, ujung, t)) => {
                    sudut = self.cari_lutut(ke, s, b, ujung, t, langkah);
                    mentah[i] = sudut * HALUS;
                }
                Some(Kendali::Bawah(ujung, t, jauh)) => {
                    let lengan = (ujung.0 - s.0, ujung.1 - s.1);
                    sudut = menghadap(lengan, (t.0 - ke.0, t.1 - ke.1), langkah);
                    mentah[i] = sudut * HALUS;
                    // sisa pembulatan dibereskan di sini, jadi telapak tidak pernah meleset
                    let r = putar_titik(sudut, lengan, 1);
                    let mau = utuh(s, (t.0 - r.0, t.1 - r.1));
                    ke.0 += (mau.0 - ke.0).clamp(-jauh, jauh);
                    ke.1 += (mau.1 - ke.1).clamp(-jauh, jauh);
                }
                Some(Kendali::Telapak(t)) => {
                    // telapak tetap datar; sudutnya hanya dari kuncinya sendiri
                    mentah[i] = v[0];
                    sudut = bulatkan(v[0]);
                    if (t.0 - ke.0).abs() <= 2 && (t.1 - ke.1).abs() <= 2 {
                        ke = t
                    }
                }
                None => {
                    let (a, m) = p.map_or((0, 0), |(p, m)| (p.putar, m));
                    mentah[i] = m + v[0];
                    // tanpa putaran sendiri, layer menempel kaku pada induknya
                    sudut = if v[0] == 0 { a } else { bulatkan(mentah[i]) };
                }
            }
            o[i] = Letak {
                putar: sudut.rem_euclid(360),
                dari: s,
                ke,
                urutan: bagi(v[3], HALUS) + p.map_or(0, |(p, _)| p.urutan),
                gambar: ganti.unwrap_or(i),
                telapak: telapak[i],
            };
        }
        o
    }

    /// Sudut tulang pertama supaya tulang kedua bisa sampai ke sasaran. Dicoba semua sudut yang
    /// boleh digambar, jadi tidak perlu rumus kosinus dan hasilnya selalu sudut yang stabil.
    fn cari_lutut(
        &self,
        ke: Titik,
        s: Titik,
        bawah: usize,
        ujung: Titik,
        sasaran: Titik,
        langkah: i64,
    ) -> i64 {
        let lutut = self.sendi(bawah);
        let (a, b) = ((lutut.0 - s.0, lutut.1 - s.1), jarak2(ujung, lutut) * 256);
        let d = (16 * (sasaran.0 - ke.0), 16 * (sasaran.1 - ke.1));
        let mut baik = (i64::MAX, 0, 0);
        for i in 0..360 / langkah {
            let t = lipat(i * langkah);
            let k = putar_titik(t, a, 16);
            if (d.0 * k.1 - d.1 * k.0) * self.lapis[bawah].tekuk > 0 {
                continue;
            }
            baik = baik.min(((jarak2(k, d) - b).abs(), t.abs(), t))
        }
        baik.2
    }

    /// Terapkan pose ke gambar semua layer. None kalau semuanya sama dengan pose asli.
    pub fn terapkan(
        &self,
        f: usize,
        (w, h): (usize, usize),
        diam: &[Vec<u8>],
        cel: &mut [Vec<u8>],
    ) -> Option<Hasil> {
        let pose = self.pose(f, diam, w);
        let asli = |(i, l): (usize, &Letak)| {
            let datar = l.telapak.is_none_or(|t| t.1 == 0 && t.2 == t.3);
            l.putar == 0 && l.dari == l.ke && l.urutan == 0 && l.gambar == i && datar
        };
        if pose.iter().enumerate().all(asli) {
            return None;
        }
        let (w, h) = (w as i64, h as i64);
        let mut keluar = vec![false; cel.len()];
        let mut jadi: Vec<Vec<u8>> = vec![];
        for (i, l) in pose.iter().enumerate() {
            let asal = &cel[l.gambar];
            // gambar pengganti diputar di sendinya sendiri
            let dari = match self.lapis[l.gambar].sendi {
                Some(s) if l.gambar != i => s,
                _ => l.dari,
            };
            // pengganti boleh bersendi di setengah piksel lain
            let ke = (
                l.ke.0 - (l.ke.0 - dari.0).rem_euclid(2),
                l.ke.1 - (l.ke.1 - dari.1).rem_euclid(2),
            );
            let t = Taruh {
                putar: l.putar,
                dari,
                ke,
            };
            let Some((baris, putar, dari, ke)) = l.telapak else {
                keluar[i] = t.keluar(asal, w, h);
                jadi.push(t.gambar(asal, w, h));
                continue;
            };
            let (mut atas, mut bawah) = (asal.clone(), asal.clone());
            let batas = (baris.clamp(0, h) * w * 4) as usize;
            atas[batas..].fill(0);
            bawah[..batas].fill(0);
            let b = Taruh { putar, dari, ke };
            keluar[i] = t.keluar(&atas, w, h) || b.keluar(&bawah, w, h);
            let (mut c, bawah_jadi) = (t.gambar(&atas, w, h), b.gambar(&bawah, w, h));
            let r = putar_titik(putar, (0, 2 * baris - dari.1), 1);
            let mata_kaki = (ke.0 + r.0, ke.1 + r.1);
            let lebar = lebar_sendi(&atas, w, h, (dari.0, 2 * baris - 1));
            for (j, p) in tambal(&c, &bawah_jadi, w, h, mata_kaki, lebar) {
                c[j * 4..][..4].copy_from_slice(&p)
            }
            for (a, b) in c
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(bawah_jadi.as_chunks::<4>().0)
            {
                if b[3] > 0 {
                    *a = *b
                }
            }
            jadi.push(c);
        }
        for i in 0..cel.len() {
            let Some(p) = self.lapis[i].induk else {
                continue;
            };
            let (a, b) = (&pose[i], &pose[p]);
            let r = putar_titik(b.putar, (a.dari.0 - b.dari.0, a.dari.1 - b.dari.1), 1);
            let pas = utuh(a.dari, (b.ke.0 + r.0, b.ke.1 + r.1));
            if self.lapis[i].sendi.is_none() || (a.putar == b.putar && a.ke == pas) {
                continue;
            }
            let lebar = lebar_sendi(&cel[a.gambar], w, h, a.dari);
            let tambalan = tambal(&jadi[i], &jadi[p], w, h, a.ke, lebar);
            for (j, c) in tambalan {
                jadi[i][j * 4..][..4].copy_from_slice(&c)
            }
        }
        cel.iter_mut().zip(jadi).for_each(|(c, j)| *c = j);
        Some(Hasil {
            urutan: pose.iter().map(|l| l.urutan).collect(),
            keluar,
        })
    }
}

/// yang berubah selain gambarnya
pub struct Hasil {
    /// geseran urutan tiap layer, seperti z-index cel di Aseprite
    pub urutan: Vec<i64>,
    pub keluar: Vec<bool>,
}

/// Urutan menggambar dari belakang ke depan, aturannya sama dengan z-index di Aseprite.
/// Geseran dijepit supaya tidak ada layer yang turun ke bawah garis tepi.
pub fn urutkan(urutan: &[i64]) -> Vec<usize> {
    let mut o: Vec<(i64, i64, usize)> = urutan
        .iter()
        .enumerate()
        .map(|(i, z)| {
            let z = jepit(i, *z);
            (i as i64 + z, z, i)
        })
        .collect();
    o.sort();
    o.into_iter().map(|t| t.2).collect()
}
pub fn jepit(i: usize, z: i64) -> i64 {
    z.clamp(-(i as i64), 64)
}

/// Sudut yang membuat `lengan` paling searah dengan `arah`.
fn menghadap(lengan: Titik, arah: Titik, langkah: i64) -> i64 {
    let mut baik = (i64::MAX, 0, 0);
    for i in 0..360 / langkah {
        let t = lipat(i * langkah);
        let r = putar_titik(t, lengan, 16);
        baik = baik.min((-(r.0 * arah.0 + r.1 * arah.1), t.abs(), t))
    }
    baik.2
}

struct Taruh {
    putar: i64,
    dari: Titik,
    ke: Titik,
}
impl Taruh {
    /// piksel hasil dari titik di gambar asal
    fn maju(&self, p: Titik) -> Titik {
        let r = putar_titik(self.putar, (p.0 - self.dari.0, p.1 - self.dari.1), 1);
        (
            (self.ke.0 + r.0).div_euclid(2),
            (self.ke.1 + r.1).div_euclid(2),
        )
    }
    /// ada piksel yang jatuh di luar gambar
    fn keluar(&self, asal: &[u8], w: i64, h: i64) -> bool {
        (0..(w * h) as usize).any(|j| {
            let (x, y) = self.maju(pusat(j, w as usize));
            asal[j * 4 + 3] > 0 && (x < 0 || y < 0 || x >= w || y >= h)
        })
    }
    fn gambar(&self, asal: &[u8], w: i64, h: i64) -> Vec<u8> {
        let mut o = vec![0u8; asal.len()];
        let Some((x0, y0, x1, y1)) = kotak(asal, w) else {
            return o;
        };
        if self.putar == 0 {
            let (dx, dy) = ((self.ke.0 - self.dari.0) / 2, (self.ke.1 - self.dari.1) / 2);
            for y in y0.max(-dy)..=y1.min(h - 1 - dy) {
                for x in x0.max(-dx)..=x1.min(w - 1 - dx) {
                    let (a, b) = ((y * w + x) as usize, ((y + dy) * w + x + dx) as usize);
                    o[b * 4..][..4].copy_from_slice(&asal[a * 4..][..4])
                }
            }
            return o;
        }
        // hanya kotak isinya yang dihitung
        let sudut = [
            (2 * x0, 2 * y0),
            (2 * x1 + 2, 2 * y0),
            (2 * x0, 2 * y1 + 2),
            (2 * x1 + 2, 2 * y1 + 2),
        ]
        .map(|p| self.maju(p));
        let tepi = |v: [i64; 4], n: i64| {
            let (a, b) = (v.iter().min().unwrap_or(&0), v.iter().max().unwrap_or(&0));
            ((a - 2).clamp(0, n), (b + 3).clamp(0, n))
        };
        let (kx0, kx1) = tepi(sudut.map(|p| p.0), w);
        let (ky0, ky1) = tepi(sudut.map(|p| p.1), h);
        let (lebar, tinggi) = (x1 - x0 + 1, y1 - y0 + 1);
        let mut px = Vec::with_capacity((lebar * tinggi * 4) as usize);
        for y in y0..=y1 {
            px.extend_from_slice(&asal[((y * w + x0) * 4) as usize..][..(lebar * 4) as usize])
        }
        let sumber = Sumber {
            px: &px,
            w: lebar as usize,
            h: tinggi as usize,
        };
        let u = Ubah {
            dari: (self.dari.0 - 2 * x0, self.dari.1 - 2 * y0),
            ke: (self.ke.0 - 2 * kx0, self.ke.1 - 2 * ky0),
            derajat: self.putar as f64,
            skala: (1., 1.),
        };
        let bw = (kx1 - kx0) as usize;
        let hasil = putar::ubah(&sumber, &u, bw, (ky1 - ky0) as usize);
        for (i, b) in hasil.chunks_exact((bw * 4).max(1)).enumerate() {
            o[(((ky0 + i as i64) * w + kx0) * 4) as usize..][..bw * 4].copy_from_slice(b)
        }
        self.rapikan(asal, &mut o, w, h);
        self.sambung(asal, &mut o, w, h);
        o
    }

    /// Duri dan takik satu piksel yang lahir dari putaran dibuang, seperti dirapikan tangan.
    /// Yang memang ada di gambar asal di tempat itu dibiarkan.
    fn rapikan(&self, asal: &[u8], o: &mut [u8], w: i64, h: i64) {
        let lama = o.to_vec();
        let balik = Taruh {
            putar: -self.putar,
            dari: self.ke,
            ke: self.dari,
        };
        for i in 0..w * h {
            let (x, y) = (i % w, i / w);
            let jenis = ciri(&lama, w, h, x, y);
            if jenis == 0 {
                continue;
            }
            let (a, b) = balik.maju((2 * x + 1, 2 * y + 1));
            if (-1..2).any(|q| (-1..2).any(|p| ciri(asal, w, h, a + p, b + q) == jenis)) {
                continue;
            }
            let i = (i * 4) as usize;
            if jenis == 1 {
                o[i..i + 4].fill(0)
            } else if let Some(d) = DEKAT[..4]
                .iter()
                .find(|d| ada(&lama, w, h, x + d.0, y + d.1))
            {
                let j = (((y + d.1) * w + x + d.0) * 4) as usize;
                o[i..i + 4].copy_from_slice(&lama[j..j + 4])
            }
        }
    }

    /// Garis setipis satu piksel bisa putus saat diputar. Kalau hasilnya pecah lebih banyak dari
    /// asalnya, piksel tipisnya ditaruh satu per satu dan celahnya disambung.
    fn sambung(&self, asal: &[u8], o: &mut [u8], w: i64, h: i64) {
        let (_, semula) = gumpal(asal, w, h);
        if gumpal(o, w, h).1.len() <= semula.len() {
            return;
        }
        let isi = |x: i64, y: i64| {
            x >= 0 && y >= 0 && x < w && y < h && asal[((y * w + x) * 4 + 3) as usize] > 0
        };
        let di = |x: i64, y: i64| x >= 0 && y >= 0 && x < w && y < h;
        for i in 0..w * h {
            let (x, y) = (i % w, i / w);
            let tebal = [(0, 0), (-1, 0), (0, -1), (-1, -1)].iter().any(|(a, b)| {
                isi(x + a, y + b)
                    && isi(x + a + 1, y + b)
                    && isi(x + a, y + b + 1)
                    && isi(x + a + 1, y + b + 1)
            });
            if !isi(x, y) || tebal {
                continue;
            }
            let (a, b) = self.maju((2 * x + 1, 2 * y + 1));
            let j = ((b * w + a) * 4) as usize;
            if di(a, b) && o[j + 3] == 0 {
                o[j..j + 4].copy_from_slice(&asal[(i * 4) as usize..][..4])
            }
        }
        let (mut label, gabung) = gumpal(o, w, h);
        let mut wakil: Vec<usize> = (0..gabung.len()).collect();
        fn akar(w: &[usize], mut i: usize) -> usize {
            while w[i] != i {
                i = w[i]
            }
            i
        }
        for i in 0..w * h {
            let (x, y) = (i % w, i / w);
            if !isi(x, y) {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 1), (0, 1), (1, 1)] {
                if !isi(x + dx, y + dy) {
                    continue;
                }
                let p = self.maju((2 * x + 1, 2 * y + 1));
                let q = self.maju((2 * (x + dx) + 1, 2 * (y + dy) + 1));
                if !di(p.0, p.1) || !di(q.0, q.1) {
                    continue;
                }
                let (a, b) = (
                    label[(p.1 * w + p.0) as usize],
                    label[(q.1 * w + q.0) as usize],
                );
                if a < 0 || b < 0 {
                    continue;
                }
                let (a, b) = (akar(&wakil, a as usize), akar(&wakil, b as usize));
                if a == b {
                    continue;
                }
                wakil[a.max(b)] = a.min(b);
                let n = (q.0 - p.0).abs().max((q.1 - p.1).abs());
                for t in 1..n {
                    let j = (p.1 + bagi((q.1 - p.1) * t, n)) * w + p.0 + bagi((q.0 - p.0) * t, n);
                    if label[j as usize] < 0 {
                        label[j as usize] = a.min(b) as i32;
                        o[(j * 4) as usize..][..4].copy_from_slice(&asal[(i * 4) as usize..][..4]);
                    }
                }
            }
        }
        // remah satu piksel yang tidak ada di gambar asal
        if semula.contains(&1) {
            return;
        }
        let (label, banyak) = gumpal(o, w, h);
        if banyak.len() > semula.len() {
            for (i, l) in label.iter().enumerate() {
                if *l >= 0 && banyak[*l as usize] == 1 {
                    o[i * 4..][..4].fill(0)
                }
            }
        }
    }
}

const DEKAT: [Titik; 8] = [
    (0, -1),
    (-1, 0),
    (1, 0),
    (0, 1),
    (-1, -1),
    (1, -1),
    (-1, 1),
    (1, 1),
];
fn ada(c: &[u8], w: i64, h: i64, x: i64, y: i64) -> bool {
    x >= 0 && y >= 0 && x < w && y < h && c[((y * w + x) * 4 + 3) as usize] > 0
}
/// 1 = duri (satu piksel mencuat dari sisi yang padat), 2 = takik (celah satu piksel), 0 = biasa
fn ciri(c: &[u8], w: i64, h: i64, x: i64, y: i64) -> u8 {
    if x < 0 || y < 0 || x >= w || y >= h {
        return 0;
    }
    let sisi = |x: i64, y: i64| {
        let n = DEKAT[..4].iter().filter(|d| ada(c, w, h, x + d.0, y + d.1));
        n.count()
    };
    let n = sisi(x, y);
    if !ada(c, w, h, x, y) {
        return if n > 2 { 2 } else { 0 };
    }
    let padat = |d: &&Titik| ada(c, w, h, x + d.0, y + d.1) && sisi(x + d.0, y + d.1) > 2;
    (n == 1 && DEKAT[..4].iter().any(|d| padat(&d))) as u8
}

fn kotak(c: &[u8], w: i64) -> Option<(i64, i64, i64, i64)> {
    let mut k: Option<(i64, i64, i64, i64)> = None;
    for (i, _) in c
        .as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .filter(|(_, p)| p[3] > 0)
    {
        let (x, y) = (i as i64 % w, i as i64 / w);
        let b = k.unwrap_or((x, y, x, y));
        k = Some((b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y)))
    }
    k
}

/// nomor gumpalan tiap piksel (-1 = kosong) dan banyaknya piksel tiap gumpalan
fn gumpal(c: &[u8], w: i64, h: i64) -> (Vec<i32>, Vec<usize>) {
    let mut label = vec![-1i32; (w * h) as usize];
    let mut banyak = vec![];
    for mulai in 0..(w * h) as usize {
        if c[mulai * 4 + 3] == 0 || label[mulai] >= 0 {
            continue;
        }
        let n = banyak.len() as i32;
        label[mulai] = n;
        let mut antre = vec![mulai];
        let mut ke = 0;
        while ke < antre.len() {
            let (x, y) = (antre[ke] as i64 % w, antre[ke] as i64 / w);
            ke += 1;
            for ny in (y - 1).max(0)..=(y + 1).min(h - 1) {
                for nx in (x - 1).max(0)..=(x + 1).min(w - 1) {
                    let j = (ny * w + nx) as usize;
                    if c[j * 4 + 3] > 0 && label[j] < 0 {
                        label[j] = n;
                        antre.push(j)
                    }
                }
            }
        }
        banyak.push(antre.len())
    }
    (label, banyak)
}

/// tebal anggota badan di sendinya, dalam piksel
fn lebar_sendi(c: &[u8], w: i64, h: i64, s: Titik) -> i64 {
    let isi = |x: i64, y: i64| {
        x >= 0 && y >= 0 && x < w && y < h && c[((y * w + x) * 4 + 3) as usize] > 0
    };
    let (x, y) = (s.0.div_euclid(2), s.1.div_euclid(2));
    let Some((x, y)) = [(x, y), (x - 1, y), (x, y - 1), (x - 1, y - 1)]
        .into_iter()
        .find(|p| isi(p.0, p.1))
    else {
        return 3;
    };
    let runtun = |dx: i64, dy: i64| {
        let satu = |k: i64| {
            (1..13)
                .take_while(|i| isi(x + k * i * dx, y + k * i * dy))
                .count()
        };
        (1 + satu(1) + satu(-1)) as i64
    };
    // langkah miring lebih panjang
    let miring = runtun(1, 1).min(runtun(1, -1)) * 7 / 5;
    runtun(1, 0).min(runtun(0, 1)).min(miring).min(12)
}

/// Celah di antara anak dan induknya ditutup dengan warna anaknya sendiri, hanya di dalam
/// lingkaran setebal anggota badan itu, jadi siku dan lutut membulat tapi tidak membengkak.
fn tambal(
    anak: &[u8],
    induk: &[u8],
    w: i64,
    h: i64,
    sendi: Titik,
    lebar: i64,
) -> Vec<(usize, [u8; 4])> {
    let warna = |c: &[u8], x: i64, y: i64| {
        let i = ((y * w + x) * 4) as usize;
        let ada = x >= 0 && y >= 0 && x < w && y < h && c[i + 3] > 0;
        ada.then(|| [c[i], c[i + 1], c[i + 2], c[i + 3]])
    };
    let mut o = vec![];
    let r = lebar + 1;
    let (x0, y0) = (sendi.0.div_euclid(2), sendi.1.div_euclid(2));
    for y in (y0 - r).max(0)..=(y0 + r).min(h - 1) {
        for x in (x0 - r).max(0)..=(x0 + r).min(w - 1) {
            if jarak2((2 * x + 1, 2 * y + 1), sendi) > r * r
                || warna(anak, x, y).or(warna(induk, x, y)).is_some()
            {
                continue;
            }
            let c = DEKAT.iter().find_map(|d| warna(anak, x + d.0, y + d.1));
            let sentuh = DEKAT
                .iter()
                .any(|d| warna(induk, x + d.0, y + d.1).is_some());
            // diapit paling sedikit dua sisi, supaya tidak jadi benjolan di luar siluet
            let apit = DEKAT[..4]
                .iter()
                .filter(|d| {
                    let (x, y) = (x + d.0, y + d.1);
                    warna(anak, x, y).or(warna(induk, x, y)).is_some()
                })
                .count();
            if let (Some(c), true) = (c, sentuh && apit > 1) {
                o.push(((y * w + x) as usize, c))
            }
        }
    }
    o
}

#[cfg(test)]
mod uji {
    use super::*;

    /// sidik yang sama dihitung `tests/rig2d.mjs` dari kode JavaScript, untuk semua sudut bulat
    #[test]
    fn sin_cos_sama_dengan_javascript() {
        let sidik = (0..360)
            .map(sin_cos)
            .flat_map(|(s, c)| [s, c])
            .fold(2166136261u32, |h, v| {
                (h ^ v as i32 as u32).wrapping_mul(16777619)
            });
        assert_eq!(sidik, 942227677);
    }

    #[test]
    fn kurva_mulai_dan_berakhir_tepat() {
        for k in 0..KURVA.len() {
            assert_eq!(lengkung(k, 0), 0, "{k}");
            assert_eq!(lengkung(k, PENUH), PENUH, "{k}");
            let mut lalu = 0;
            for u in 0..=PENUH {
                let v = lengkung(k, u);
                // snap memang mundur sedikit di akhir ancang-ancangnya
                assert!(v >= lalu || KURVA[k] == "snap", "{k} {u}");
                lalu = v
            }
        }
    }

    #[test]
    fn kunci_bolak_balik() {
        for (t, capai) in [
            ("3:20", false),
            ("1:-5,0,2", false),
            ("9:0,0,0,-3@kepal", false),
            ("2:4,-1", true),
            ("2:0,0,0,15", true),
        ] {
            let (k, g) = baca_kunci(t).unwrap();
            assert_eq!(tulis_kunci(&k, g.as_deref(), capai), t);
        }
        for t in [
            "0:1",
            "1",
            "1:",
            "1:2.5",
            "1:1,2,3,4,5",
            "1:900",
            "1:0@",
            "34:0",
        ] {
            assert!(baca_kunci(t).is_err(), "{t}")
        }
        assert_eq!(tulis_titik(baca_titik("13.5,20").unwrap()), "13.5,20");
        assert!(baca_titik("1.25,2").is_none());
    }

    /// batang setipis satu piksel tetap satu garis utuh di semua sudut
    #[test]
    fn garis_tipis_tidak_putus() {
        let (w, h) = (40i64, 40i64);
        for miring in [0, 1, 2] {
            let mut c = vec![0u8; (w * h * 4) as usize];
            for i in 0..15 {
                let x = 20 + [0, i, i / 2][miring];
                c[(((20 + i) * w + x) * 4) as usize..][..4].copy_from_slice(&[9, 9, 9, 255])
            }
            for putar in 0..360 {
                let t = Taruh {
                    putar,
                    dari: (41, 41),
                    ke: (41, 41),
                };
                let (_, n) = gumpal(&t.gambar(&c, w, h), w, h);
                assert!(
                    n.len() == 1 && n[0] >= 10,
                    "miring {miring} sudut {putar}: {n:?}"
                )
            }
        }
    }
}
