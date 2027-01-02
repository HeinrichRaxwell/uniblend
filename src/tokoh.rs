//! Tokoh 2D yang siap bergerak: menebak sendi dari nama dan bentuk layer, lalu menulis gerak
//! (jalan, lari, diam, serang, lompat, sakit) sebagai baris `anim` biasa yang bisa diubah.
//! Ukuran langkah, ayunan, dan kain yang menyusul dihitung dari tubuh tokohnya sendiri.
use crate::dna::Dna;
use crate::lukis::{self, pasang};
use crate::rig2d::{self, Jalur, KURVA, Kunci, Rig};
use crate::seni::{self, Gambar, Muat, Tujuan};
use crate::tabel::{self, Macam};
use serde_json::{Value, json};
use std::path::Path;

/// (nama tag Indonesia, Inggris, frame, ms tiap frame)
const GERAKAN: [(&str, &str, usize, &[u16]); 6] = [
    ("jalan", "walk", 8, &[100]),
    ("lari", "run", 6, &[80]),
    ("diam", "idle", 6, &[170]),
    ("serang", "attack", 8, &[90, 150, 50, 50, 130, 90, 90, 90]),
    ("lompat", "jump", 8, &[80, 110, 60, 80, 100, 80, 80, 90]),
    ("sakit", "hurt", 5, &[60, 90, 110, 90, 90]),
];
pub const AKSI: [&str; 7] = [
    "tebak", "jalan", "lari", "diam", "serang", "lompat", "sakit",
];

type Titik = (i64, i64);

// ---------------------------------------------------------------- mengenali layer

#[derive(Clone, Copy, PartialEq, Debug)]
enum Bagian {
    Badan,
    Kepala,
    /// menempel kaku di kepala
    Wajah,
    Rambut,
    Kain,
    Ekor,
    Lengan,
    LenganBawah,
    Tangan,
    Kaki,
    KakiBawah,
    Telapak,
    Senjata,
    /// bayangan atau latar: bukan bagian tokoh
    Luar,
    Lain,
}
use Bagian::*;

const KATA: [(Bagian, &[&str]); 13] = [
    (
        Luar,
        &[
            "bayangan",
            "shadow",
            "latar",
            "background",
            "bg",
            "tanah",
            "ground",
            "lantai",
        ],
    ),
    (
        Wajah,
        &[
            "mata", "eye", "eyes", "mulut", "mouth", "hidung", "nose", "telinga", "ear", "ears",
            "alis", "janggut", "jenggot", "kumis", "beard", "topi", "hat", "mahkota", "crown",
            "tanduk", "horn", "helm", "helmet", "wajah", "face",
        ],
    ),
    (Kepala, &["kepala", "head"]),
    (Rambut, &["rambut", "hair", "kuncir", "ponytail", "poni"]),
    (
        Kain,
        &[
            "jubah",
            "cape",
            "cloak",
            "syal",
            "scarf",
            "selendang",
            "kain",
            "cloth",
            "rok",
            "skirt",
            "bendera",
            "flag",
            "pita",
            "ribbon",
        ],
    ),
    (Ekor, &["ekor", "tail"]),
    (
        Senjata,
        &[
            "pedang", "sword", "senjata", "weapon", "tongkat", "staff", "stik", "tombak", "spear",
            "kapak", "axe", "busur", "bow", "palu", "hammer", "belati", "dagger", "perisai",
            "shield", "tameng", "obor", "torch",
        ],
    ),
    (KakiBawah, &["betis", "shin", "calf"]),
    (
        Telapak,
        &["telapak", "foot", "feet", "sepatu", "shoe", "boot", "boots"],
    ),
    (Kaki, &["kaki", "leg", "paha", "thigh"]),
    (LenganBawah, &["forearm", "hasta"]),
    (Lengan, &["lengan", "arm"]),
    (Tangan, &["tangan", "hand", "kepal", "fist"]),
];
const KATA_BADAN: &[&str] = &[
    "badan", "tubuh", "torso", "body", "dada", "chest", "baju", "perut", "zirah", "armor",
    "pinggul", "hip",
];
/// kanan dan depan dianggap sisi yang sama: pada tokoh menyamping keduanya dekat kamera
const SISI: [(&str, &[&str]); 4] = [
    ("kanan", &["kanan", "right", "r", "ka"]),
    ("kiri", &["kiri", "left", "l", "ki"]),
    ("depan", &["depan", "front", "near", "dekat"]),
    ("belakang", &["belakang", "back", "far", "jauh"]),
];

fn kata(nama: &str) -> Vec<String> {
    nama.to_lowercase()
        .split(|c: char| !c.is_alphabetic())
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}
fn kenali(nama: &str) -> Bagian {
    let k = kata(nama);
    let ada = |l: &[&str]| k.iter().any(|x| l.contains(&x.as_str()));
    let bawah = ada(&["bawah", "lower"]);
    match KATA.iter().find(|(_, l)| ada(l)) {
        Some((Kaki, _)) if bawah => KakiBawah,
        Some((Lengan, _)) if bawah => LenganBawah,
        Some((Tangan, _)) if bawah => LenganBawah,
        Some((Tangan, _)) if ada(&["atas", "upper"]) => Lengan,
        Some((b, _)) => *b,
        None if ada(KATA_BADAN) => Badan,
        None => Lain,
    }
}
fn sisi(nama: &str) -> Vec<&'static str> {
    let k = kata(nama);
    let mut o: Vec<&str> = SISI
        .iter()
        .filter(|(_, l)| k.iter().any(|x| l.contains(&x.as_str())))
        .map(|s| s.0)
        .collect();
    o.sort();
    o
}

/// piksel satu layer di pose asli
struct Bentuk {
    w: i64,
    h: i64,
    isi: Vec<bool>,
    warna: Vec<[u8; 4]>,
    /// x0, y0, x1, y1; None kalau kosong
    kotak: Option<[i64; 4]>,
    luas: i64,
}
impl Bentuk {
    fn baru(c: &[u8], w: usize, h: usize) -> Bentuk {
        let warna: Vec<[u8; 4]> = c.as_chunks::<4>().0.to_vec();
        let isi: Vec<bool> = warna.iter().map(|p| p[3] > 0).collect();
        let mut kotak: Option<[i64; 4]> = None;
        for i in (0..isi.len()).filter(|i| isi[*i]) {
            let (x, y) = ((i % w) as i64, (i / w) as i64);
            let k = kotak.unwrap_or([x, y, x, y]);
            kotak = Some([k[0].min(x), k[1].min(y), k[2].max(x), k[3].max(y)]);
        }
        Bentuk {
            w: w as i64,
            h: h as i64,
            luas: isi.iter().filter(|x| **x).count() as i64,
            isi,
            warna,
            kotak,
        }
    }
    fn di(&self, x: i64, y: i64) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h && self.isi[(y * self.w + x) as usize]
    }
    fn k(&self) -> [i64; 4] {
        self.kotak.unwrap_or([0; 4])
    }
    /// tengah kotaknya, dalam setengah piksel
    fn tengah(&self) -> Titik {
        let k = self.k();
        (k[0] + k[2] + 1, k[1] + k[3] + 1)
    }
    fn tegak(&self) -> bool {
        let k = self.k();
        k[3] - k[1] >= k[2] - k[0]
    }
    fn panjang(&self) -> i64 {
        let k = self.k();
        (k[2] - k[0]).max(k[3] - k[1]) + 1
    }
    /// kiri dan kanan isi di satu baris, atau atas dan bawah di satu kolom
    fn irisan(&self, tegak: bool, di: i64) -> Option<(i64, i64)> {
        let n = if tegak { self.w } else { self.h };
        let ada = |i: &i64| {
            if tegak {
                self.di(*i, di)
            } else {
                self.di(di, *i)
            }
        };
        Some(((0..n).find(ada)?, (0..n).rev().find(ada)?))
    }
    /// titik di sumbu panjangnya, `dalam` piksel dari ujung awal (atas/kiri) atau akhir
    fn poros(&self, awal: bool, dalam: i64) -> Titik {
        let (k, t) = (self.k(), self.tegak());
        let (a, b) = if t { (k[1], k[3]) } else { (k[0], k[2]) };
        let di = if awal { a + dalam } else { b - dalam }.clamp(a, b);
        let (p, q) = self.irisan(t, di).unwrap_or((a, a));
        let melintang = p + q + 1;
        if t {
            (melintang, 2 * di + 1)
        } else {
            (2 * di + 1, melintang)
        }
    }
    /// tengah daerah yang menumpuk atau menempel dengan layer lain, dalam setengah piksel
    fn kontak(&self, lain: &Bentuk) -> Option<Titik> {
        let (mut x, mut y, mut n) = (0, 0, 0);
        for i in (0..self.isi.len() as i64).filter(|i| self.isi[*i as usize]) {
            let (px, py) = (i % self.w, i / self.w);
            let dekat = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)];
            if dekat.iter().any(|d| lain.di(px + d.0, py + d.1)) {
                (x, y, n) = (x + 2 * px + 1, y + 2 * py + 1, n + 1)
            }
        }
        (n > 0).then(|| ((x + n / 2) / n, (y + n / 2) / n))
    }
    fn jarak(&self, t: Titik) -> i64 {
        (0..self.isi.len() as i64)
            .filter(|i| self.isi[*i as usize])
            .map(|i| jarak2((2 * (i % self.w) + 1, 2 * (i / self.w) + 1), t))
            .min()
            .unwrap_or(i64::MAX)
    }
}
fn jarak2(a: Titik, b: Titik) -> i64 {
    (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2)
}

/// yang ditulis ke baris layer
#[derive(Clone, Default, Debug)]
struct Sendi {
    sendi: Option<Titik>,
    ujung: Option<Titik>,
    induk: Option<usize>,
    tekuk: i64,
    telapak: i64,
}

struct Tokoh {
    nama: Vec<String>,
    bagian: Vec<Bagian>,
    bentuk: Vec<Bentuk>,
    sendi: Vec<Sendi>,
    /// 1 menghadap kanan, -1 kiri
    hadap: i64,
}

impl Tokoh {
    /// tebakan untuk layer yang belum punya sendi; yang sudah diatur tidak diubah
    fn tebak(g: &Gambar, ada: &[rig2d::Lapis]) -> Result<Tokoh, String> {
        let (w, h) = (g.isi.w, g.isi.h);
        let lapis: Vec<&seni::Layer> = g.isi.lapis.iter().filter(|l| l.nama != "tepi").collect();
        let bentuk: Vec<Bentuk> = lapis
            .iter()
            .map(|l| {
                let isi = l.cel.iter().find(|c| c.iter().any(|v| *v > 0));
                Bentuk::baru(isi.unwrap_or(&l.cel[0]), w, h)
            })
            .collect();
        let nama: Vec<String> = lapis.iter().map(|l| l.nama.clone()).collect();
        let mut bagian: Vec<Bagian> = nama.iter().map(|n| kenali(n)).collect();
        // layer tersembunyi adalah gambar pengganti, misalnya tangan terbuka
        for (b, l) in bagian.iter_mut().zip(&lapis) {
            if !l.tampak {
                *b = Luar
            }
        }
        for (b, s) in bagian.iter_mut().zip(&bentuk) {
            if s.kotak.is_none() {
                *b = Luar
            }
        }
        if !bagian.contains(&Badan) {
            dari_bentuk(&bentuk, &mut bagian)?
        }
        // tanpa layer lengan atau kaki, tangan dan telapak adalah anggota badannya
        for (utuh, ujung) in [(Lengan, Tangan), (Kaki, Telapak)] {
            let bawah = if utuh == Lengan {
                LenganBawah
            } else {
                KakiBawah
            };
            for i in 0..bagian.len() {
                let pasangan = |b: Bagian| {
                    (0..bagian.len()).any(|j| bagian[j] == b && sisi(&nama[j]) == sisi(&nama[i]))
                };
                if (bagian[i] == ujung && !pasangan(utuh) && !pasangan(bawah))
                    || (bagian[i] == bawah && !pasangan(utuh))
                {
                    bagian[i] = utuh
                }
            }
        }
        if !bagian.contains(&Kepala)
            && let Some(i) = (0..nama.len()).find(|i| {
                bagian[*i] == Wajah
                    && kata(&nama[*i])
                        .iter()
                        .any(|k| ["helm", "helmet", "wajah", "face"].contains(&k.as_str()))
            })
        {
            bagian[i] = Kepala
        }
        let mut o = Tokoh {
            sendi: ada
                .iter()
                .map(|l| Sendi {
                    sendi: l.sendi,
                    ujung: l.ujung,
                    induk: l.induk,
                    tekuk: l.tekuk,
                    telapak: l.telapak,
                })
                .collect(),
            nama,
            bagian,
            bentuk,
            hadap: 1,
        };
        o.hadap = o.tebak_hadap();
        o.pasang_sendi();
        Ok(o)
    }
    fn semua(&self, b: Bagian) -> Vec<usize> {
        (0..self.nama.len())
            .filter(|i| self.bagian[*i] == b)
            .collect()
    }
    /// layer terluas dari satu jenis
    fn utama(&self, b: Bagian) -> Option<usize> {
        self.semua(b)
            .into_iter()
            .max_by_key(|i| (self.bentuk[*i].luas, std::cmp::Reverse(*i)))
    }
    fn tebak_hadap(&self) -> i64 {
        // kepala yang jauh dari tengah badan, seperti hewan berkaki empat, sudah pasti
        if let (Some(b), Some(k)) = (self.utama(Badan), self.utama(Kepala)) {
            let (k, b, kb) = (
                self.bentuk[k].tengah().0,
                self.bentuk[b].tengah().0,
                self.bentuk[b].k(),
            );
            if (k - b).abs() * 4 > 2 * (kb[2] - kb[0] + 1) {
                return (k - b).signum();
            }
        }
        // ujung sepatu lebih panjang ke depan
        let mut n = 0;
        for i in 0..self.nama.len() {
            if ![Kaki, KakiBawah, Telapak].contains(&self.bagian[i]) {
                continue;
            }
            let (b, k) = (&self.bentuk[i], self.bentuk[i].k());
            let tengah = |y| b.irisan(true, y).map_or(0, |(p, q)| p + q);
            n += (tengah(k[3]) - tengah((k[1] + k[3]) / 2)).signum()
        }
        if n == 0
            && let Some(k) = self.utama(Kepala)
        {
            for i in self.semua(Wajah) {
                if kata(&self.nama[i])
                    .iter()
                    .any(|k| ["mata", "eye", "eyes", "hidung", "nose"].contains(&k.as_str()))
                {
                    n += (self.bentuk[i].tengah().0 - self.bentuk[k].tengah().0).signum()
                }
            }
        }
        if n < 0 { -1 } else { 1 }
    }
    fn pasang_sendi(&mut self) {
        let Some(badan) = self.utama(Badan) else {
            return;
        };
        let (kb, tb) = (self.bentuk[badan].k(), self.bentuk[badan].tengah());
        let kepala = self.utama(Kepala);
        let baru: Vec<bool> = self
            .sendi
            .iter()
            .map(|s| s.sendi.is_none() && s.induk.is_none())
            .collect();
        for i in (0..self.nama.len()).filter(|i| baru[*i]) {
            let pas = |b: Bagian| {
                let s = sisi(&self.nama[i]);
                let l = self.semua(b);
                l.iter()
                    .copied()
                    .filter(|j| sisi(&self.nama[*j]) == s)
                    .chain(l.iter().copied())
                    .next()
            };
            let induk = match self.bagian[i] {
                Luar => continue,
                Badan if i == badan => None,
                Wajah | Rambut => kepala.or(Some(badan)),
                LenganBawah => pas(Lengan),
                Tangan => pas(LenganBawah).or_else(|| pas(Lengan)),
                KakiBawah => pas(Kaki),
                Telapak => pas(KakiBawah).or_else(|| pas(Kaki)),
                _ => Some(badan),
            };
            self.sendi[i].induk = induk.filter(|p| *p != i);
        }
        // pangkal anggota badan, dari atas ke bawah rantainya
        let bahu = (tb.0, 2 * kb[1] + (kb[3] - kb[1]) / 2);
        for jenis in [
            Badan,
            Kepala,
            Lengan,
            LenganBawah,
            Tangan,
            Kaki,
            KakiBawah,
            Telapak,
        ] {
            for i in self.semua(jenis).into_iter().filter(|i| baru[*i]) {
                let b = &self.bentuk[i];
                let Some(p) = self.sendi[i].induk else {
                    // badan berputar di pinggulnya
                    self.sendi[i].sendi = Some((tb.0, 2 * kb[3] + 1));
                    continue;
                };
                let kontak = b.kontak(&self.bentuk[p]);
                let acuan = match jenis {
                    Kepala | Badan => {
                        self.sendi[i].sendi = (jenis == Kepala)
                            .then(|| kontak.unwrap_or((b.tengah().0, 2 * b.k()[3] + 1)));
                        continue;
                    }
                    Lengan => bahu,
                    Kaki => (b.tengah().0, 2 * kb[3]),
                    _ => self.sendi[p].ujung.unwrap_or(self.bentuk[p].tengah()),
                };
                let awal = jarak2(b.poros(true, 0), acuan) <= jarak2(b.poros(false, 0), acuan);
                let ujung = b.poros(awal, 0);
                // sendi sedikit ke dalam, paling jauh setengah tebalnya
                let (t, m) = (b.tegak(), b.panjang());
                let tebal = b
                    .irisan(
                        t,
                        if t {
                            b.tengah().1 / 2
                        } else {
                            b.tengah().0 / 2
                        },
                    )
                    .map_or(2, |(p, q)| q - p + 1);
                let masuk = kontak.map_or(0, |c| {
                    if t { c.1 - ujung.1 } else { c.0 - ujung.0 }.abs() / 2
                });
                let masuk = masuk.min((tebal / 2).min(m / 4));
                let s = b.poros(awal, masuk);
                let mut akhir = b.poros(
                    !awal,
                    if matches!(jenis, Kaki | KakiBawah) {
                        0
                    } else {
                        tebal / 2
                    },
                );
                if matches!(jenis, Kaki | KakiBawah | Telapak) && t {
                    // ujung kaki di bawah tulang keringnya, bukan di tengah sepatu
                    akhir.0 = b.poros(awal, m / 2).0
                }
                self.sendi[i].sendi = Some(s);
                self.sendi[i].ujung = Some(akhir);
            }
        }
        for i in (0..self.nama.len()).filter(|i| baru[*i]) {
            match self.bagian[i] {
                KakiBawah => self.sendi[i].tekuk = self.hadap,
                LenganBawah => self.sendi[i].tekuk = -self.hadap,
                _ => {}
            }
            // telapak terpisah menjadi ujung tulang di atasnya
            if matches!(self.bagian[i], Telapak | Tangan) {
                self.sendi[i].ujung = None
            }
            if matches!(self.bagian[i], Kaki | KakiBawah)
                && !self.punya_anak(i, KakiBawah)
                && !self.punya_anak(i, Telapak)
            {
                self.sendi[i].telapak = self.tinggi_telapak(i)
            }
            if self.punya_anak(i, KakiBawah)
                || self.punya_anak(i, LenganBawah)
                || self.bagian[i] == Badan
            {
                self.sendi[i].ujung = None
            }
        }
        // kain, rambut, ekor, dan benda yang dipegang
        let tangan: Vec<(usize, Titik)> = (0..self.nama.len())
            .filter(|i| matches!(self.bagian[*i], Lengan | LenganBawah | Tangan))
            .map(|i| (i, self.sendi[i].ujung.unwrap_or(self.bentuk[i].tengah())))
            .collect();
        for i in (0..self.nama.len()).filter(|i| baru[*i]) {
            let b = &self.bentuk[i];
            match self.bagian[i] {
                Kain | Ekor | Rambut => {
                    let p = self.sendi[i].induk.unwrap_or(badan);
                    let ip = &self.bentuk[p];
                    let menutup = (0..b.isi.len()).filter(|j| b.isi[*j] && ip.isi[*j]).count();
                    // kain yang melilit di depan badan ikut kaku, misalnya syal di leher
                    let melilit = self.bagian[i] == Rambut || (self.bagian[i] == Kain && i > p);
                    if melilit && menutup as i64 * 2 > b.luas {
                        continue;
                    }
                    let acuan = match self.bagian[i] {
                        Kain => bahu,
                        _ => ip.tengah(),
                    };
                    let awal = jarak2(b.poros(true, 0), acuan) <= jarak2(b.poros(false, 0), acuan);
                    self.sendi[i].sendi = Some(b.poros(awal, 1));
                }
                Senjata => {
                    let dekat = tangan.iter().min_by_key(|(_, t)| b.jarak(*t));
                    if let Some((p, t)) = dekat.filter(|(_, t)| b.jarak(*t) <= 144) {
                        self.sendi[i].induk = Some(*p);
                        self.sendi[i].sendi = Some(b.kontak(&self.bentuk[*p]).unwrap_or(*t));
                    }
                }
                Lain => {
                    // hiasan ikut layer yang paling banyak disentuhnya
                    let bersama = |j: usize| {
                        let l = &self.bentuk[j];
                        (0..b.isi.len()).filter(|k| b.isi[*k] && l.isi[*k]).count()
                    };
                    let calon = (0..self.nama.len())
                        .filter(|j| *j != i && !matches!(self.bagian[*j], Luar | Lain));
                    self.sendi[i].induk = calon
                        .max_by_key(|j| (bersama(*j), std::cmp::Reverse(*j)))
                        .filter(|j| bersama(*j) > 0);
                }
                _ => {}
            }
        }
    }
    /// baris di dasar kaki yang lebih lebar atau berwarna lain dari tulang keringnya: sepatu
    fn tinggi_telapak(&self, i: usize) -> i64 {
        let b = &self.bentuk[i];
        let k = b.k();
        let tengah = (k[1] + k[3]) / 2;
        let lebar = |y| b.irisan(true, y).map_or(0, |(p, q)| q - p + 1);
        let warna = |y: i64| {
            let p = b.irisan(true, y).map_or(0, |(p, _)| p);
            b.warna[(y * b.w + p) as usize]
        };
        let lebih = (tengah + 1..=k[3])
            .rev()
            .take_while(|y| lebar(*y) > lebar(tengah))
            .count() as i64;
        let beda = (tengah + 1..=k[3])
            .rev()
            .take_while(|y| warna(*y) != warna(tengah))
            .count() as i64;
        let p = if lebih > 0 { lebih } else { beda };
        p.clamp(1, ((k[3] - k[1] + 1) / 2).max(1))
    }
}

/// Layer tanpa nama yang dikenal: badan adalah yang terluas di tengah, sisanya dari letaknya.
fn dari_bentuk(bentuk: &[Bentuk], bagian: &mut [Bagian]) -> Result<(), String> {
    let calon: Vec<usize> = (0..bentuk.len()).filter(|i| bagian[*i] == Lain).collect();
    let penuh = |b: &Bentuk| {
        let k = b.k();
        k[2] - k[0] + 1 >= b.w && k[3] - k[1] + 1 >= b.h
    };
    for i in &calon {
        if penuh(&bentuk[*i]) {
            bagian[*i] = Luar
        }
    }
    let calon: Vec<usize> = calon.into_iter().filter(|i| bagian[*i] == Lain).collect();
    let dasar = calon.iter().map(|i| bentuk[*i].k()[3]).max().unwrap_or(0);
    let menapak = |i: usize| bentuk[i].k()[3] + 1 >= dasar && bentuk[i].tegak();
    let badan = calon
        .iter()
        .copied()
        .filter(|i| !menapak(*i) || calon.len() == 1)
        .max_by_key(|i| {
            // dari dua yang sama luas, yang lebih bawah
            (bentuk[*i].luas, bentuk[*i].k()[1])
        })
        .ok_or("tidak ketemu badannya. Beri nama layer, misalnya badan, kepala, lengan_kiri, kaki_kanan")?;
    // kepala besar khas pixel art bisa lebih luas dari badannya
    let di_bawah = calon.iter().copied().find(|i| {
        let (a, b) = (bentuk[*i].k(), bentuk[badan].k());
        *i != badan
            && !menapak(*i)
            && bentuk[*i].luas * 3 > bentuk[badan].luas
            && a[1] + 1 >= b[3]
            && (bentuk[*i].tengah().0 - bentuk[badan].tengah().0).abs() <= b[2] - b[0] + 1
    });
    let badan = di_bawah.unwrap_or(badan);
    bagian[badan] = Badan;
    let kb = bentuk[badan].k();
    for i in calon.into_iter().filter(|i| *i != badan) {
        let (k, t) = (bentuk[i].k(), bentuk[i].tengah());
        bagian[i] = if menapak(i) && t.1 > 2 * kb[3] - 2 {
            Kaki
        } else if t.1 <= 2 * kb[1] + 2 && bentuk[i].luas * 4 >= bentuk[badan].luas {
            Kepala
        } else if bentuk[i].panjang() * 2 > kb[3] - kb[1]
            && bentuk[i].tegak()
            && k[1] >= kb[1] - 2
            && bentuk[i].luas * 2 < bentuk[badan].luas
        {
            Lengan
        } else {
            Lain
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- gerak

/// satu baris `anim`
#[derive(Clone, Debug)]
struct Gerak {
    lapis: usize,
    capai: bool,
    kurva: usize,
    kunci: Vec<Kunci>,
}
const LURUS: usize = 0;
const KELUAR: usize = 2;
const HALUS: usize = 3;

fn kunci(l: &[(i64, [i64; 4])]) -> Vec<Kunci> {
    let mut o: Vec<Kunci> = l.iter().map(|(f, v)| Kunci { f: *f, v: *v }).collect();
    o.sort_by_key(|k| k.f);
    o.dedup_by_key(|k| k.f);
    o
}
fn putar(l: &[(i64, i64)]) -> Vec<Kunci> {
    kunci(
        &l.iter()
            .map(|(f, d)| (*f, [*d, 0, 0, 0]))
            .collect::<Vec<_>>(),
    )
}
fn bulat(x: f64) -> i64 {
    (x + 0.5).floor() as i64
}
/// buang kunci yang nilainya sudah didapat dari tetangganya
fn hemat(mut k: Vec<Kunci>, lebih: i64) -> Vec<Kunci> {
    let mut i = 1;
    while i + 1 < k.len() {
        let (a, b, c) = (k[i - 1], k[i], k[i + 1]);
        let pas = (0..4).all(|j| {
            let u = (b.f - a.f) as f64 / (c.f - a.f) as f64;
            let v = a.v[j] as f64 + (c.v[j] - a.v[j]) as f64 * u;
            (v - b.v[j] as f64).abs() <= if j == 0 { lebih as f64 } else { 0. }
        });
        if pas {
            k.remove(i);
        } else {
            i += 1
        }
    }
    if k.len() == 2 && k[0].v == k[1].v {
        k.pop();
    }
    k
}

struct Kaki1 {
    /// layer yang diberi sasaran
    lapis: usize,
    /// pinggul dan telapak, dalam setengah piksel
    pinggul: Titik,
    ujung: Titik,
    /// panjang tulang-tulangnya, dalam piksel
    panjang: f64,
}
struct Lengan1 {
    atas: usize,
    bawah: Option<usize>,
    senjata: Option<usize>,
}

impl Tokoh {
    fn kaki(&self) -> Vec<Kaki1> {
        let mut o = vec![];
        for i in 0..self.nama.len() {
            let s = &self.sendi[i];
            let p = s.induk.filter(|_| s.sendi.is_some());
            let (Some(sendi), Some(p)) = (s.sendi, p) else {
                continue;
            };
            let kaki = [Kaki, KakiBawah, Telapak].contains(&self.bagian[i]) || s.telapak > 0;
            // telapak terpisah: sasarannya sendi telapak itu
            let (tulang, ujung) = match s.ujung {
                Some(u) => (i, u),
                None if self.bagian[i] == Telapak && self.sendi[p].induk.is_some() => (p, sendi),
                _ => continue,
            };
            if !kaki || (self.bagian[i] != Telapak && self.punya_anak(i, Telapak)) {
                continue;
            }
            let Some(st) = self.sendi[tulang].sendi else {
                continue;
            };
            let atas = self.sendi[tulang]
                .induk
                .filter(|_| self.sendi[tulang].tekuk != 0)
                .and_then(|a| self.sendi[a].sendi);
            let d = |a: Titik, b: Titik| (jarak2(a, b) as f64).sqrt() / 2.;
            o.push(Kaki1 {
                lapis: i,
                pinggul: atas.unwrap_or(st),
                ujung,
                panjang: atas.map_or(0., |a| d(a, st)) + d(st, ujung),
            })
        }
        o
    }
    fn punya_anak(&self, i: usize, b: Bagian) -> bool {
        self.semua(b)
            .iter()
            .any(|j| self.sendi[*j].induk == Some(i))
    }
    fn lengan(&self) -> Vec<Lengan1> {
        let anak = |i: usize, b: &[Bagian]| {
            (0..self.nama.len())
                .find(|j| self.sendi[*j].induk == Some(i) && b.contains(&self.bagian[*j]))
        };
        let l = self.semua(Lengan).into_iter();
        l.filter(|i| self.sendi[*i].sendi.is_some())
            .map(|atas| {
                let bawah = anak(atas, &[LenganBawah]);
                let tangan = anak(bawah.unwrap_or(atas), &[Tangan]);
                let senjata = [Some(atas), bawah, tangan]
                    .into_iter()
                    .flatten()
                    .find_map(|i| anak(i, &[Senjata]));
                Lengan1 {
                    atas,
                    bawah,
                    senjata,
                }
            })
            .collect()
    }
    /// arah ujung terjauh dari sendi, derajat searah jarum jam dari kanan
    fn arah(&self, i: usize) -> f64 {
        let (b, s) = (&self.bentuk[i], self.sendi[i].sendi.unwrap_or((0, 0)));
        let (mut x, mut y) = (0., 0.);
        for j in (0..b.isi.len() as i64).filter(|j| b.isi[*j as usize]) {
            x += (2 * (j % b.w) + 1 - s.0) as f64;
            y += (2 * (j / b.w) + 1 - s.1) as f64;
        }
        y.atan2(x).to_degrees()
    }

    /// jarak piksel terjauh dari sendinya
    fn jari(&self, i: usize) -> f64 {
        let (b, s) = (&self.bentuk[i], self.sendi[i].sendi.unwrap_or((0, 0)));
        (0..b.isi.len() as i64)
            .filter(|j| b.isi[*j as usize])
            .map(|j| jarak2((2 * (j % b.w) + 1, 2 * (j / b.w) + 1), s))
            .max()
            .map_or(0., |d| (d as f64).sqrt() / 2.)
    }
    fn gambar(&self) -> Vec<Vec<u8>> {
        let satu = |b: &Bentuk| b.warna.iter().flatten().copied().collect();
        self.bentuk.iter().map(satu).collect()
    }

    fn gerakkan(&self, apa: &str, n: usize) -> Result<Vec<Gerak>, String> {
        let badan = self
            .utama(Badan)
            .filter(|b| self.sendi[*b].sendi.is_some())
            .ok_or("belum ada layer badan. Beri nama salah satu layer 'badan'")?;
        let mut o = match apa {
            "jalan" => self.melangkah(badan, n, false),
            "lari" => self.melangkah(badan, n, true),
            "diam" => self.diam(badan, n),
            "serang" => self.serang(badan, n),
            "lompat" => self.lompat(badan, n),
            _ => self.sakit(badan, n),
        }?;
        self.susulan(apa, n, &mut o);
        o.retain(|g| !g.kunci.is_empty());
        // gerak yang tidak mengubah apa-apa tidak perlu ditulis, kecuali telapak yang menapak
        o.retain(|g| g.capai || g.kunci.iter().any(|k| k.v != [0; 4]));
        o.sort_by_key(|g| g.lapis);
        Ok(o)
    }

    /// Seberapa jauh pinggul harus turun supaya telapak di `dx` masih terjangkau.
    fn turun(k: &Kaki1, dx: i64) -> i64 {
        let x = dx as f64 + (k.ujung.0 - k.pinggul.0) as f64 / 2.;
        let y = (k.ujung.1 - k.pinggul.1) as f64 / 2.;
        let jangkau = (k.panjang * k.panjang - x * x).max(0.).sqrt();
        ((y - jangkau - 0.6).ceil() as i64).max(0)
    }

    fn melangkah(&self, badan: usize, n: usize, lari: bool) -> Result<Vec<Gerak>, String> {
        let mut kaki = self.kaki();
        let s = self.hadap;
        if kaki.is_empty() {
            return Err("belum ada kaki untuk melangkah. Beri nama layer kaki_kiri dan kaki_kanan, atau pakai move=hop".into());
        }
        if n < 4 || n % 2 > 0 {
            return Err(format!(
                "jalan butuh 4, 6, 8, atau lebih frame genap, tag ini {n}"
            ));
        }
        let (ni, h) = (n as i64, n as i64 / 2);
        // kaki belakang hewan melangkah berselang-seling dengan kaki depannya
        kaki.sort_by_key(|k| (std::cmp::Reverse(k.ujung.0 * s), k.lapis));
        let berempat = kaki.len() >= 4;
        if !berempat {
            kaki.sort_by_key(|k| std::cmp::Reverse(k.lapis))
        }
        let panjang = kaki.iter().map(|k| k.panjang).fold(0., f64::max);
        // telapak di tanah mundur dengan kecepatan tetap, piksel utuh per frame: tidak tergelincir
        let tapak = if lari { (h - 1).max(1) } else { h };
        let jauh = panjang
            * if lari {
                1.15
            } else if berempat {
                0.7
            } else {
                0.85
            };
        let laju = bulat(jauh / tapak as f64).max(1);
        let maju = (laju * tapak + 1) / 2;
        let angkat = (panjang * if lari { 0.4 } else { 0.22 }).round().max(1.);
        let letak = |i: i64| -> [i64; 4] {
            // i: frame sejak telapak ini mendarat, 0..n
            if i <= tapak {
                return [s * (maju - laju * i), 0, 0, 0];
            }
            let u = (i - tapak) as f64 / (ni - tapak) as f64;
            let x = (maju - laju * tapak) as f64 + (laju * tapak) as f64 * u * u * (3. - 2. * u);
            // tumit terangkat dulu, lalu ujung kaki naik menjelang mendarat
            let miring = if panjang < 9. {
                0
            } else if u < 0.4 {
                30 * s
            } else if u > 0.7 {
                -15 * s
            } else {
                0
            };
            let y = -(angkat * (std::f64::consts::PI * u.powf(0.8)).sin()).round();
            [s * bulat(x), (y as i64).min(-((u < 1.) as i64)), 0, miring]
        };
        let fase = |j: usize| -> i64 {
            if berempat {
                // langkah menyilang: depan dekat bersama belakang jauh
                ((j / 2 + j % 2) % 2) as i64 * h
            } else {
                (j % 2) as i64 * h
            }
        };
        // tokoh tiga perempat: kedua jalur kaki didekatkan supaya lebar langkah kiri dan kanan sama
        let pusat = kaki.iter().map(|k| k.ujung.0).sum::<i64>() / kaki.len() as i64;
        let rapat = |k: &Kaki1| if berempat { 0 } else { (pusat - k.ujung.0) / 4 };
        let mut o = vec![];
        for (j, k) in kaki.iter().enumerate() {
            let l: Vec<(i64, [i64; 4])> = (0..=ni)
                .map(|f| {
                    let v = letak((f + fase(j)) % ni);
                    (f + 1, [v[0] + rapat(k), v[1], v[2], v[3]])
                })
                .collect();
            o.push(Gerak {
                lapis: k.lapis,
                capai: true,
                kurva: LURUS,
                kunci: hemat(kunci(&l), 0),
            })
        }
        // badan turun saat kaki terbuka lebar dan naik saat melewati kaki yang menapak
        let badan_y: Vec<i64> = (0..ni)
            .map(|f| {
                let p = (f % h) as f64 / h as f64;
                let butuh = kaki
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| (f + fase(*j)) % ni <= tapak)
                    .map(|(j, k)| Self::turun(k, letak((f + fase(j)) % ni)[0] + rapat(k)))
                    .max()
                    .unwrap_or(0);
                let irama = if lari {
                    if p < 0.3 {
                        1
                    } else if p < 0.6 {
                        2.min(panjang as i64 / 5)
                    } else {
                        -1
                    }
                } else if p < 0.45 {
                    1
                } else {
                    0
                };
                butuh.max(irama)
            })
            .collect();
        let y = |f: i64| badan_y[f.rem_euclid(ni) as usize];
        let condong = if lari { 8 * s } else { 0 };
        let l: Vec<_> = (0..=ni).map(|f| (f + 1, [condong, 0, y(f), 0])).collect();
        o.push(Gerak {
            lapis: badan,
            capai: false,
            kurva: LURUS,
            kunci: hemat(kunci(&l), 0),
        });
        self.kepala_menyusul(&mut o, ni, &|f| y(f), &|_| -condong);
        let dekat = kaki[0].lapis;
        let lengan = self.lengan();
        for (j, a) in lengan.iter().enumerate() {
            // lengan berlawanan dengan kaki di sisi yang sama
            let (p, q) = (sisi(&self.nama[a.atas]), sisi(&self.nama[dekat]));
            let searah = match p.is_empty() || q.is_empty() {
                true => j + 1 == lengan.len(),
                false => p == q,
            };
            let t = if searah { s } else { -s };
            let ayun = match (lari, a.senjata.is_some()) {
                (false, true) => 12,
                (true, true) => 25,
                (false, false) => 30,
                (true, false) => 50,
            };
            o.push(Gerak {
                lapis: a.atas,
                capai: false,
                kurva: HALUS,
                kunci: putar(&[(1, t * ayun), (h + 1, -t * ayun), (ni + 1, t * ayun)]),
            });
            if let Some(b) = a.bawah {
                // siku menyusul satu frame, dan lebih menekuk saat lengannya di depan
                let (lemas, tekuk) = match (lari, a.senjata.is_some()) {
                    (true, false) => (-60, -95),
                    (true, true) => (-30, -45),
                    (false, false) => (-8, -32),
                    // senjata dijaga tetap mengarah ke depan
                    (false, true) => (-2, -8),
                };
                let (p, q) = if t == s {
                    (lemas, tekuk)
                } else {
                    (tekuk, lemas)
                };
                let tengah = (p + q) / 2;
                let arah = if t == s { lemas } else { tekuk };
                o.push(Gerak {
                    lapis: b,
                    capai: false,
                    kurva: LURUS,
                    kunci: putar(&[
                        (1, s * (tengah + (arah - tengah) / 2)),
                        (2, s * p),
                        (h + 2, s * q),
                        (ni + 1, s * (tengah + (arah - tengah) / 2)),
                    ]),
                })
            }
        }
        Ok(o)
    }

    /// kepala terlambat satu frame dari badan, paling jauh satu piksel
    fn kepala_menyusul(
        &self,
        o: &mut Vec<Gerak>,
        n: i64,
        y: &dyn Fn(i64) -> i64,
        sudut: &dyn Fn(i64) -> i64,
    ) {
        let Some(i) = self
            .utama(Kepala)
            .filter(|i| self.sendi[*i].sendi.is_some())
        else {
            return;
        };
        let l: Vec<_> = (0..=n)
            .map(|f| (f + 1, [sudut(f), 0, (y(f - 1) - y(f)).clamp(-1, 1), 0]))
            .collect();
        o.push(Gerak {
            lapis: i,
            capai: false,
            kurva: LURUS,
            kunci: hemat(kunci(&l), 0),
        })
    }
    fn menapak(&self, o: &mut Vec<Gerak>) {
        for k in self.kaki() {
            if !o.iter().any(|g| g.lapis == k.lapis) {
                o.push(Gerak {
                    lapis: k.lapis,
                    capai: true,
                    kurva: LURUS,
                    kunci: kunci(&[(1, [0; 4])]),
                })
            }
        }
    }

    fn diam(&self, badan: usize, n: usize) -> Result<Vec<Gerak>, String> {
        let ni = n as i64;
        let mut o = vec![];
        // napas: turun pelan, tahan, naik
        let y = |f: i64| (f.rem_euclid(ni) * 2 >= ni) as i64;
        // badan turun satu piksel ke atas kaki yang diam, jadi lututnya tidak ikut bergoyang
        for i in (0..self.nama.len()).filter(|i| self.bagian[*i] == Kaki) {
            if self.sendi[i].induk == Some(badan) {
                let l: Vec<_> = (0..=ni).map(|f| (f + 1, [0, 0, -y(f), 0])).collect();
                o.push(Gerak {
                    lapis: i,
                    capai: false,
                    kurva: LURUS,
                    kunci: hemat(kunci(&l), 0),
                })
            }
        }
        let l: Vec<_> = (0..=ni).map(|f| (f + 1, [0, 0, y(f), 0])).collect();
        o.push(Gerak {
            lapis: badan,
            capai: false,
            kurva: LURUS,
            kunci: hemat(kunci(&l), 0),
        });
        self.kepala_menyusul(&mut o, ni, &y, &|_| 0);
        for a in self.lengan() {
            if let Some(b) = a.bawah {
                let t = -6 * self.hadap;
                o.push(Gerak {
                    lapis: b,
                    capai: false,
                    kurva: HALUS,
                    kunci: putar(&[(1, t), (ni / 2 + 1, 2 * t), (ni + 1, t)]),
                })
            }
        }
        Ok(o)
    }

    fn serang(&self, badan: usize, n: usize) -> Result<Vec<Gerak>, String> {
        if n < 5 {
            return Err(format!("serang butuh minimal 5 frame, tag ini {n}"));
        }
        let (s, ni) = (self.hadap, n as i64);
        // ancang-ancang, ayun, kena, lewat, kembali
        let t = |u: f64| 1 + bulat(u * (ni - 1) as f64 / 7.);
        let (siap, ayun, kena, lewat) = (t(1.), t(2.), t(3.), t(4.));
        let mut kaki = self.kaki();
        kaki.sort_by_key(|k| std::cmp::Reverse(k.ujung.0 * s));
        let panjang = kaki.iter().map(|k| k.panjang).fold(4., f64::max);
        let langkah = bulat(panjang * 0.4).max(1);
        let maju = (langkah * 2 / 3).max(1);
        let mut o = vec![];
        if let Some(k) = kaki.first() {
            let l = [
                (1, [0, 0, 0, 0]),
                (siap, [0, 0, 0, 0]),
                (ayun, [s * langkah / 2, -bulat(panjang * 0.2).max(1), 0, 0]),
                (kena, [s * langkah, 0, 0, 0]),
                (lewat + 1, [s * langkah, 0, 0, 0]),
                (ni, [s * langkah / 3, 0, 0, 0]),
                (ni + 1, [0; 4]),
            ];
            o.push(Gerak {
                lapis: k.lapis,
                capai: true,
                kurva: LURUS,
                kunci: kunci(&l),
            })
        }
        self.menapak(&mut o);
        let condong = if panjang >= 9. { [-6, 4, 10] } else { [0; 3] };
        let turun = kaki
            .iter()
            .map(|k| Self::turun(k, 0))
            .max()
            .unwrap_or(0)
            .max(1);
        let tubuh = [
            (1, [0, 0, 0, 0]),
            (siap, [s * condong[0], -s * maju.min(2), turun, 0]),
            (ayun, [s * condong[1], s * (maju / 2), 0, 0]),
            (kena, [s * condong[2], s * maju, turun, 0]),
            (lewat, [s * condong[2], s * maju, turun, 0]),
            (ni, [0, s * maju / 3, 0, 0]),
            (ni + 1, [0; 4]),
        ];
        o.push(Gerak {
            lapis: badan,
            capai: false,
            kurva: LURUS,
            kunci: kunci(&tubuh),
        });
        if let Some(i) = self
            .utama(Kepala)
            .filter(|i| self.sendi[*i].sendi.is_some())
        {
            // kepala tetap tegak menatap lawan
            let l: Vec<_> = tubuh.iter().map(|(f, v)| (*f, [-v[0], 0, 0, 0])).collect();
            o.push(Gerak {
                lapis: i,
                capai: false,
                kurva: LURUS,
                kunci: hemat(kunci(&l), 0),
            })
        }
        let lengan = self.lengan();
        let pukul = lengan
            .iter()
            .max_by_key(|a| (a.senjata.is_some(), a.atas > badan, a.atas));
        let Some(pukul) = pukul else { return Ok(o) };
        // lengan atas diangkat lewat depan sampai ke belakang kepala, lalu ditebaskan
        let (atas, bawah): ([i64; 4], [i64; 4]) = if pukul.senjata.is_some() {
            ([-185, -130, -70, -45], [-60, -50, -8, -15])
        } else {
            ([45, 0, -88, -85], [-110, -90, 0, -8])
        };
        let waktu = [siap, ayun, kena, lewat];
        let jadi = |v: [i64; 4], kembali: i64| {
            let mut l = vec![(1, 0)];
            l.extend(waktu.iter().zip(v).map(|(f, d)| (*f, s * d)));
            l.extend([(ni, s * kembali), (ni + 1, 0)]);
            putar(&l)
        };
        // lengan yang tadinya di belakang badan maju ke depan selama menebas
        let depan = (0..self.nama.len())
            .filter(|i| matches!(self.bagian[*i], Badan | Kepala))
            .max()
            .unwrap_or(badan) as i64;
        let naik = (depan - pukul.atas as i64 + 1).max(0);
        let mut k = jadi(atas, atas[3] / 3);
        k.iter_mut()
            .filter(|k| k.f >= ayun && k.f <= lewat)
            .for_each(|k| k.v[3] = naik);
        o.push(Gerak {
            lapis: pukul.atas,
            capai: false,
            kurva: LURUS,
            kunci: k.clone(),
        });
        let siku = pukul.bawah.map(|b| {
            let k = jadi(bawah, bawah[3] / 2);
            o.push(Gerak {
                lapis: b,
                capai: false,
                kurva: LURUS,
                kunci: k.clone(),
            });
            k
        });
        if let Some(i) = pukul.senjata {
            // arah bilah yang diinginkan: belakang atas, atas depan, depan, depan bawah
            let asal = self.arah(i);
            let mau = [-140., -60., 10., 35.].map(|a| if s > 0 { a } else { 180. - a });
            let tubuh = kunci(&tubuh);
            let di = |l: &[Kunci], f: i64| l.iter().find(|k| k.f == f).map_or(0, |k| k.v[0]);
            let rig = self.rig(&o, n);
            let (gambar, w) = (self.gambar(), self.bentuk[i].w);
            let jauh = self.jari(i);
            let mut l = vec![(1, 0)];
            let mut lalu = 0.;
            for (f, a) in waktu.iter().zip(mau) {
                let induk = di(&k, *f) + siku.as_ref().map_or(0, |s| di(s, *f)) + di(&tubuh, *f);
                // bilah yang akan terpotong tepi gambar dimiringkan secukupnya
                let pegang = rig.pose(*f as usize - 1, &gambar, w as usize)[i].ke;
                let muat = |d: &f64| {
                    let (y, x) = (a + d).to_radians().sin_cos();
                    let (x, y) = (
                        pegang.0 as f64 / 2. + x * jauh,
                        pegang.1 as f64 / 2. + y * jauh,
                    );
                    x > 1. && y > 1. && x < w as f64 - 1. && y < self.bentuk[i].h as f64 - 1.
                };
                let geser =
                    (0..=14).map(|d| ((d + 1) / 2 * 5) as f64 * if d % 2 > 0 { -1. } else { 1. });
                let a = a + geser.into_iter().find(muat).unwrap_or(0.);
                let mut v = a - asal - induk as f64;
                // pilih putaran yang paling dekat dengan kunci sebelumnya
                v -= ((v - lalu) / 360.).round() * 360.;
                lalu = v;
                l.push((*f, bulat(v)))
            }
            l.extend([(ni, bulat(lalu / 3.)), (ni + 1, 0)]);
            o.push(Gerak {
                lapis: i,
                capai: false,
                kurva: LURUS,
                kunci: putar(&l),
            })
        }
        // lengan satunya mengimbangi
        for a in lengan.iter().filter(|a| a.atas != pukul.atas) {
            o.push(Gerak {
                lapis: a.atas,
                capai: false,
                kurva: HALUS,
                kunci: putar(&[
                    (1, 0),
                    (siap, -s * 35),
                    (kena, s * 45),
                    (lewat, s * 45),
                    (ni + 1, 0),
                ]),
            });
            if let Some(b) = a.bawah {
                o.push(Gerak {
                    lapis: b,
                    capai: false,
                    kurva: HALUS,
                    kunci: putar(&[
                        (1, 0),
                        (siap, -s * 50),
                        (kena, -s * 30),
                        (lewat, -s * 30),
                        (ni + 1, 0),
                    ]),
                })
            }
        }
        Ok(o)
    }

    fn lompat(&self, badan: usize, n: usize) -> Result<Vec<Gerak>, String> {
        if n < 6 {
            return Err(format!("lompat butuh minimal 6 frame, tag ini {n}"));
        }
        let (s, ni) = (self.hadap, n as i64);
        let kaki = self.kaki();
        let panjang = kaki.iter().map(|k| k.panjang).fold(4., f64::max);
        let atas = (0..self.nama.len())
            .filter(|i| self.bagian[*i] != Luar)
            .map(|i| self.bentuk[i].k()[1])
            .min()
            .unwrap_or(0);
        // tidak menabrak tepi atas gambar
        let tinggi = bulat(panjang * 0.9).min(atas - 2).max(2);
        let jongkok = bulat(panjang * 0.3).max(1);
        let t = |u: f64| 1 + bulat(u * (ni - 1) as f64 / 7.);
        let (a, b, c, d, e, f) = (t(1.), t(2.), t(3.), t(4.), t(5.), t(6.));
        let tekuk = bulat(panjang * 0.25);
        let mut o: Vec<Gerak> = kaki
            .iter()
            .map(|k| Gerak {
                lapis: k.lapis,
                capai: true,
                kurva: LURUS,
                kunci: kunci(&[
                    (1, [0; 4]),
                    (a, [0; 4]),
                    (b, [-s, 0, 0, 30 * s * (panjang >= 9.) as i64]),
                    (c, [-s, -tinggi * 3 / 4 - tekuk / 2, 0, 0]),
                    (d, [0, -tinggi - tekuk, 0, 0]),
                    (e, [s, -tinggi / 2, 0, 0]),
                    (f, [0; 4]),
                    (ni + 1, [0; 4]),
                ]),
            })
            .collect();
        o.push(Gerak {
            lapis: badan,
            capai: false,
            kurva: LURUS,
            kunci: kunci(&[
                (1, [0, 0, jongkok / 2, 0]),
                (a, [0, 0, jongkok, 0]),
                (b, [0, 0, -1, 0]),
                (c, [0, 0, -tinggi * 3 / 4, 0]),
                (d, [0, 0, -tinggi, 0]),
                (e, [0, 0, -tinggi / 2, 0]),
                (f, [0, 0, jongkok, 0]),
                (ni, [0, 0, jongkok / 2, 0]),
                (ni + 1, [0; 4]),
            ]),
        });
        for l in self.lengan() {
            let kuat = if l.senjata.is_some() { 2 } else { 1 };
            o.push(Gerak {
                lapis: l.atas,
                capai: false,
                kurva: HALUS,
                kunci: putar(&[
                    (1, 0),
                    (a, s * 45 / kuat),
                    (c, -s * 70 / kuat),
                    (e, -s * 50 / kuat),
                    (f, s * 15),
                    (ni + 1, 0),
                ]),
            })
        }
        Ok(o)
    }

    fn sakit(&self, badan: usize, n: usize) -> Result<Vec<Gerak>, String> {
        if n < 3 {
            return Err(format!("sakit butuh minimal 3 frame, tag ini {n}"));
        }
        let (s, ni) = (self.hadap, n as i64);
        let panjang = self.kaki().iter().map(|k| k.panjang).fold(4., f64::max);
        let mundur = bulat(panjang * 0.3).max(1);
        let miring = if panjang >= 9. { 14 } else { 0 };
        let mut o = vec![];
        self.menapak(&mut o);
        o.push(Gerak {
            lapis: badan,
            capai: false,
            kurva: KELUAR,
            kunci: kunci(&[
                (1, [-s * miring, -s * mundur, 0, 0]),
                (2, [-s * miring, -s * mundur, 1, 0]),
                (ni + 1, [0; 4]),
            ]),
        });
        if let Some(i) = self
            .utama(Kepala)
            .filter(|i| self.sendi[*i].sendi.is_some())
        {
            o.push(Gerak {
                lapis: i,
                capai: false,
                kurva: KELUAR,
                kunci: kunci(&[
                    (1, [s * 10, s, 0, 0]),
                    (2, [-s * 8, 0, 0, 0]),
                    (ni + 1, [0; 4]),
                ]),
            })
        }
        for a in self.lengan() {
            o.push(Gerak {
                lapis: a.atas,
                capai: false,
                kurva: KELUAR,
                kunci: putar(&[(1, -s * 20), (2, -s * 55), (ni + 1, 0)]),
            })
        }
        Ok(o)
    }

    /// Kain, rambut, dan ekor menyusul induknya: bandul teredam yang pangkalnya dibawa pose.
    fn susulan(&self, apa: &str, n: usize, o: &mut Vec<Gerak>) {
        let lentur: Vec<usize> = (0..self.nama.len())
            .filter(|i| matches!(self.bagian[*i], Kain | Ekor | Rambut))
            .filter(|i| self.sendi[*i].sendi.is_some() && self.sendi[*i].induk.is_some())
            .collect();
        if lentur.is_empty() {
            return;
        }
        let rig = self.rig(o, n);
        let w = self.bentuk[0].w as usize;
        let diam = self.gambar();
        let pose: Vec<Vec<rig2d::Letak>> = (0..n).map(|f| rig.pose(f, &diam, w)).collect();
        let berulang = matches!(apa, "jalan" | "lari" | "diam");
        let s = self.hadap as f64;
        // angin dari gerak maju, per frame kuadrat
        let angin = match apa {
            "jalan" => 0.22,
            "lari" => 0.55,
            _ => 0.,
        };
        for i in lentur {
            let Some(p) = self.sendi[i].induk else {
                continue;
            };
            let arah = self.arah(i).to_radians();
            let panjang = (self.bentuk[i].panjang() as f64).max(3.);
            let pangkal = |f: i64| {
                let f = if berulang {
                    f.rem_euclid(n as i64)
                } else {
                    f.clamp(0, n as i64 - 1)
                };
                let l = pose[f as usize][i].ke;
                (l.0 as f64 / 2., l.1 as f64 / 2.)
            };
            let (kaku, redam) = (1.0, 0.75);
            let (mut a, mut v) = (0f64, 0f64);
            let putaran = if berulang { 8 } else { 1 };
            let mut hasil = vec![0f64; n];
            for f in 0..(putaran * n) as i64 {
                let (p0, p1, p2) = (pangkal(f - 1), pangkal(f), pangkal(f + 1));
                let (ax, ay) = (p2.0 - 2. * p1.0 + p0.0, p2.1 - 2. * p1.1 + p0.1);
                let fase = f as f64 / n as f64 * std::f64::consts::TAU;
                // ekor dan kain tidak pernah benar-benar diam
                let hidup = match (apa, self.bagian[i]) {
                    ("diam", Ekor) => 0.16 * fase.sin(),
                    ("diam", _) => 0.07 * fase.sin(),
                    (_, Ekor) if berulang => 0.14 * fase.sin(),
                    (_, _) if berulang => 0.07 * (2. * fase).sin(),
                    _ => 0.,
                };
                hasil[f.rem_euclid(n as i64) as usize] = a;
                for _ in 0..4 {
                    let (ux, uy) = ((arah + a).cos(), (arah + a).sin());
                    let (fx, fy) = (-1.4 * ax / panjang - s * angin, -1.4 * ay / panjang);
                    let gaya = ux * fy - uy * fx - kaku * a - redam * v + hidup;
                    v += gaya / 4.;
                    a += v / 4.
                }
                a = a.clamp(-1.2, 1.2)
            }
            let l: Vec<(i64, i64)> = (0..=n)
                .map(|f| {
                    let g = match (f < n, berulang) {
                        (true, _) => hasil[f],
                        (false, true) => hasil[0],
                        _ => 0.,
                    };
                    let induk = lipat(pose[f % n][p].putar);
                    let d = bulat(g.to_degrees()) - if f < n || berulang { induk } else { 0 };
                    (f as i64 + 1, d)
                })
                .collect();
            o.push(Gerak {
                lapis: i,
                capai: false,
                kurva: LURUS,
                kunci: hemat(putar(&l), 2),
            })
        }
    }

    /// rig sementara berisi gerak yang baru dibuat, untuk membaca pergerakannya
    fn rig(&self, o: &[Gerak], n: usize) -> Rig {
        let lapis = self.sendi.iter().enumerate().map(|(i, s)| rig2d::Lapis {
            sendi: s.sendi,
            ujung: s.ujung,
            induk: s.induk,
            tekuk: s.tekuk,
            telapak: s.telapak,
            ikut: s.sendi.is_some() || s.induk.is_some() || o.iter().any(|g| g.lapis == i),
        });
        let jalur = o.iter().map(|g| Jalur {
            lapis: g.lapis,
            dari: 0,
            sampai: n - 1,
            capai: g.capai,
            kurva: g.kurva,
            kunci: g.kunci.iter().map(|k| (*k, None)).collect(),
        });
        Rig::susun(
            lapis.collect(),
            jalur.collect(),
            (self.bentuk[0].w, self.bentuk[0].h),
        )
    }
}
fn lipat(d: i64) -> i64 {
    let r = d.rem_euclid(360);
    if r > 180 { r - 360 } else { r }
}

// ---------------------------------------------------------------- resep

/// Beri rig dan, kalau `aksi` sebuah gerak, tulis geraknya. Mengembalikan resep baru dan kabar.
pub(crate) fn gubah(
    resep: &str,
    sumber: &Path,
    muat: &Muat,
    aksi: &str,
) -> Result<(String, String), String> {
    if tabel::macam(resep) != Macam::Gambar {
        return Err("rig hanya untuk gambar 2D (art)".into());
    }
    let gerakan = GERAKAN.iter().find(|g| g.0 == aksi || g.1 == aksi);
    if gerakan.is_none() && !["tebak", "guess"].contains(&aksi) {
        return Err(format!(
            "gerak '{aksi}' tidak ada, yang ada: {}{}",
            AKSI.join(", "),
            tabel::saran(aksi, AKSI.into_iter())
        ));
    }
    let dna = Dna::buka(resep, sumber)?;
    let seragam = tabel::seragamkan(&dna.terapkan(resep)?)?;
    if seragam
        .lines()
        .next()
        .is_some_and(|b| b.contains(" halus=1"))
    {
        return Err("rig butuh piksel tegas: hapus smooth=1 dari baris art".into());
    }
    let g = seni::gambar_untuk(&seragam, muat, Tujuan::Diam)?;
    let lapis: Vec<&seni::Layer> = g.isi.lapis.iter().filter(|l| l.nama != "tepi").collect();
    let nama: Vec<&str> = lapis.iter().map(|l| l.nama.as_str()).collect();
    if nama.len() < 2 {
        return Err("rig butuh bagian tubuh di layer terpisah, misalnya badan, kepala, kaki_kiri, kaki_kanan".into());
    }
    let ukuran = (g.isi.w, g.isi.h);
    let lama = Rig::baca(&seragam, &nama, &g.isi.tag, g.n, ukuran)?;
    let ada = lama.map_or(vec![rig2d::Lapis::default(); nama.len()], |r| r.lapis);
    let t = Tokoh::tebak(&g, &ada)?;

    let mut baris: Vec<String> = resep.lines().map(String::from).collect();
    let daftar = tabel::daftar_perintah(Macam::Gambar);
    let perintah = |id: &str| daftar.iter().find(|p| p.id == id);
    let (Some(plapis), Some(pgambar)) = (perintah("lapis"), perintah("gambar")) else {
        return Err("perintah layer tidak ada".into());
    };
    let milik = |b: &str, id: &str, n: Option<&str>| {
        let b = dna.baris(b);
        let w: Vec<&str> = tabel::tanpa_komentar(&b).split_whitespace().collect();
        let p = w
            .first()
            .and_then(|w| daftar.iter().find(|p| p.id == *w || p.en == *w));
        p.is_some_and(|p| p.id == id) && n.is_none_or(|n| w.get(1) == Some(&n))
    };
    for (i, n) in nama.iter().enumerate() {
        let s = &t.sendi[i];
        // layer tangan di luar tokoh tetap diberi sendi, supaya cukup dilukis sekali
        let sendi = s.sendi.or((gerakan.is_some()
            && lapis[i].tangan
            && lapis[i].tampak
            && s.induk.is_none())
        .then_some((0, 0)));
        let b = baris.iter_mut().find(|b| milik(b, "lapis", Some(n)));
        let Some(b) = b else { continue };
        let hadap = |t: i64| match t {
            0 => None,
            1 => Some("right".to_string()),
            _ => Some("left".to_string()),
        };
        for (id, v) in [
            ("induk", s.induk.map(|p| nama[p].to_string())),
            ("sendi", sendi.map(rig2d::tulis_titik)),
            ("ujung", s.ujung.map(rig2d::tulis_titik)),
            ("tekuk", hadap(s.tekuk)),
            ("telapak", (s.telapak > 0).then(|| s.telapak.to_string())),
        ] {
            let kini = lukis::nilai(&dna.baris(b), plapis, id);
            if kini.is_none() && v.is_some() {
                *b = pasang(b, plapis, id, v, &dna)
            }
        }
    }
    let bersendi = t
        .sendi
        .iter()
        .filter(|s| s.sendi.is_some() || s.induk.is_some())
        .count();
    let kabar = format!(
        "rig: {bersendi} dari {} layer, menghadap {}",
        nama.len(),
        if t.hadap > 0 { "kanan" } else { "kiri" }
    );
    let gabung = |b: Vec<String>| b.join("\n") + "\n";
    let Some((id, en, banyak, ms)) = gerakan else {
        return Ok((gabung(baris), kabar));
    };

    // tag yang sudah ada dipakai apa adanya; yang baru ditaruh sesudah frame terakhir
    let inggris = seragam_inggris(resep);
    let nama_tag = if inggris && aksi == *en { en } else { id };
    let tag = g.isi.tag.iter().find(|t| t.nama == *id || t.nama == *en);
    let mut durasi = g.isi.durasi.clone();
    let mut tambahan = vec![];
    let (nama_tag, n) = match tag {
        Some(t) => (t.nama.clone(), t.sampai - t.dari + 1),
        None => {
            let dari = if g.n == 1 && g.isi.tag.is_empty() {
                0
            } else {
                g.n
            };
            let jumlah = dari + banyak;
            if jumlah > 32 {
                return Err(format!(
                    "{id} butuh {banyak} frame, padahal gambar ini sudah {} dari 32. Hapus animasi yang tidak dipakai, atau pisahkan ke aset lain",
                    g.n
                ));
            }
            durasi.truncate(dari);
            durasi.extend((0..*banyak).map(|i| ms[i % ms.len()]));
            let lama_tag = if ms.len() == 1 {
                format!(" ms={}", ms[0])
            } else {
                String::new()
            };
            tambahan.push(format!(
                "tag {nama_tag} frames={},{jumlah}{lama_tag}",
                dari + 1
            ));
            let Some(k) = baris.iter_mut().find(|b| milik(b, "gambar", None)) else {
                return Err("baris art tidak terbaca".into());
            };
            *k = pasang(k, pgambar, "frame", Some(jumlah.to_string()), &dna);
            let daftar_ms = lukis::nilai(&dna.baris(k), pgambar, "ms");
            if ms.len() > 1 || daftar_ms.is_some_and(|m| m.contains(',')) {
                let l: Vec<String> = durasi.iter().map(u16::to_string).collect();
                *k = pasang(k, pgambar, "ms", Some(l.join(",")), &dna)
            }
            (nama_tag.to_string(), *banyak)
        }
    };
    let gerak = t.gerakkan(id, n)?;
    // gerak lama di tag ini diganti; gerak jadi dari move= akan berebut dengan rig
    baris.retain(|b| !(milik(b, "anim", Some(&nama_tag))));
    for (i, n) in nama.iter().enumerate() {
        if t.sendi[i].sendi.is_none() && t.sendi[i].induk.is_none() {
            continue;
        }
        let Some(b) = baris.iter_mut().find(|b| milik(b, "lapis", Some(n))) else {
            continue;
        };
        let lama = lukis::nilai(&dna.baris(b), plapis, "gerak");
        let akhir = format!("@{nama_tag}");
        let mut l: Vec<String> = lama
            .iter()
            .flat_map(|s| s.split(';'))
            .filter(|s| !s.ends_with(&akhir) || s.starts_with("blink") || s.starts_with("kedip"))
            .map(String::from)
            .collect();
        let mata = kata(n)
            .iter()
            .any(|k| ["mata", "eye", "eyes"].contains(&k.as_str()));
        let berkedip = l
            .iter()
            .any(|s| s.starts_with("blink") || s.starts_with("kedip"));
        if *id == "diam" && mata && !berkedip {
            l.push(format!("blink{akhir}"))
        }
        let baru = (!l.is_empty()).then(|| l.join(";"));
        *b = pasang(b, plapis, "gerak", baru, &dna)
    }
    for g in &gerak {
        tambahan.push(tulis_anim(
            &nama_tag,
            nama[g.lapis],
            g.capai,
            g.kurva,
            g.kunci.iter().map(|k| rig2d::tulis_kunci(k, None, g.capai)),
        ))
    }
    baris.extend(tambahan);
    Ok((
        gabung(baris),
        format!("{kabar}; {nama_tag}: {n} frame, {} baris anim", gerak.len()),
    ))
}
/// `gubah` untuk resep di folder `sumber`
pub fn gubah_dari(resep: &str, sumber: &Path, aksi: &str) -> Result<(String, String), String> {
    gubah(resep, sumber, &|b| crate::bangun::lukisan(sumber, b), aksi)
}
fn seragam_inggris(resep: &str) -> bool {
    resep
        .lines()
        .any(|b| b.split_whitespace().next() == Some("art"))
}
fn tulis_anim(
    tag: &str,
    lapis: &str,
    capai: bool,
    kurva: usize,
    kunci: impl Iterator<Item = String>,
) -> String {
    let mut b = format!("anim {tag} layer={lapis}");
    if capai {
        b += " type=reach"
    }
    if kurva > 0 {
        b += &format!(" ease={}", KURVA[kurva])
    }
    for k in kunci {
        b += " ";
        b += &k
    }
    b
}

// ---------------------------------------------------------------- editor

/// kolom rig satu baris `lapis` yang sudah seragam
pub fn lapis_json(o: &mut Value, ambil: &dyn Fn(&str) -> Option<String>) {
    let titik = |k: &str| {
        let t = ambil(k).and_then(|s| rig2d::baca_titik(&s));
        json!(t.map(|t| [t.0 as f64 / 2., t.1 as f64 / 2.]))
    };
    o["joint"] = titik("sendi");
    o["tip"] = titik("ujung");
    o["parent"] = json!(ambil("induk"));
    o["bend"] = json!(ambil("tekuk").map(|t| match t.as_str() {
        "right" | "kanan" => "right",
        _ => "left",
    }));
    o["sole"] = json!(
        ambil("telapak")
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(0.) as i64
    );
}
/// satu baris `anim` yang sudah seragam
fn anim_json(baris: &str) -> Option<Value> {
    let w: Vec<&str> = tabel::tanpa_komentar(baris).split_whitespace().collect();
    if w.first() != Some(&"anim") {
        return None;
    }
    let ambil = |k: &str| {
        w.iter()
            .filter_map(|t| t.split_once('='))
            .find(|t| t.0 == k)
            .map(|t| t.1)
    };
    let mut isi = w[1..].iter().filter(|t| !t.contains('='));
    let tag = isi.next()?;
    let kunci = isi
        .map(|t| rig2d::baca_kunci(t).ok())
        .collect::<Option<Vec<_>>>()?;
    Some(json!({
        "tag": tag,
        "layer": ambil("lapis"),
        "reach": matches!(ambil("jenis"), Some("reach" | "capai")),
        "ease": ambil("kurva").unwrap_or("linear"),
        "keys": kunci.iter().map(|(k, g)| json!({"f": k.f, "v": k.v, "swap": g})).collect::<Vec<_>>(),
    }))
}
pub fn anims_json(seragam: &str) -> Vec<Value> {
    seragam.lines().filter_map(anim_json).collect()
}

/// Tulis kolom rig dari dokumen editor ke baris layer. Kolom yang tidak dikirim tidak berubah.
pub fn tulis_lapis(
    kepala: String,
    l: &Value,
    dna: &Dna,
    nama: &[String],
) -> Result<String, String> {
    let daftar = tabel::daftar_perintah(Macam::Gambar);
    let Some(p) = daftar.iter().find(|p| p.id == "lapis") else {
        return Ok(kepala);
    };
    let mut kepala = kepala;
    let salah = |k: &str| format!("{k} layer '{}' salah", l["name"].as_str().unwrap_or(""));
    let titik = |v: &Value| -> Option<String> {
        let a = v.as_array().filter(|a| a.len() == 2)?;
        let b = |v: &Value| v.as_f64().map(|x| x * 2.);
        let (x, y) = (b(&a[0])?, b(&a[1])?);
        let sah = |x: f64| x.fract() == 0. && (0. ..=1024.).contains(&x);
        (sah(x) && sah(y)).then(|| rig2d::tulis_titik((x as i64, y as i64)))
    };
    for (kunci, id) in [
        ("parent", "induk"),
        ("joint", "sendi"),
        ("tip", "ujung"),
        ("bend", "tekuk"),
        ("sole", "telapak"),
    ] {
        let Some(v) = l.get(kunci) else { continue };
        let baru = match (kunci, v) {
            (_, Value::Null) => None,
            ("sole", v) => {
                let n = v
                    .as_u64()
                    .filter(|n| *n <= 64)
                    .ok_or_else(|| salah(kunci))?;
                (n > 0).then(|| n.to_string())
            }
            ("parent" | "bend", v) => {
                let s = v.as_str().unwrap_or("");
                let sah = match kunci {
                    "bend" => ["left", "right"].contains(&s),
                    _ => nama.iter().any(|n| n == s),
                };
                Some(sah.then(|| s.to_string()).ok_or_else(|| salah(kunci))?)
            }
            (_, v) => Some(titik(v).ok_or_else(|| salah(kunci))?),
        };
        let lama = lukis::nilai(&dna.baris(&kepala), p, id);
        // kanan dan right sama artinya
        let sama = match (kunci, &lama, &baru) {
            ("bend", Some(a), Some(b)) => (a == "kanan" || a == "right") == (b == "right"),
            ("joint" | "tip", Some(a), Some(b)) => rig2d::baca_titik(a) == rig2d::baca_titik(b),
            (_, a, b) => a == b,
        };
        if !sama {
            kepala = pasang(&kepala, p, id, baru, dna)
        }
    }
    Ok(kepala)
}

/// Baris `anim` dari dokumen editor. Baris lama yang artinya sama dipakai persis.
pub fn tulis_anims(d: &Value, lama: &[String], dna: &Dna) -> Result<Vec<String>, String> {
    let Some(l) = d["anims"].as_array() else {
        return Ok(lama.to_vec());
    };
    if l.len() > 512 {
        return Err("paling banyak 512 baris anim".into());
    }
    let arti = |b: &str| {
        let s = tabel::seragamkan(&format!("art x\n{}", dna.baris(b))).ok()?;
        anim_json(s.lines().nth(1)?)
    };
    let lama: Vec<(Option<Value>, &String)> = lama.iter().map(|b| (arti(b), b)).collect();
    let mut o = vec![];
    for j in l {
        let kata = |k: &str| {
            let s = j[k].as_str().unwrap_or("");
            let sah =
                !s.is_empty() && !s.contains(|c: char| c.is_whitespace() || "=#@".contains(c));
            sah.then(|| s.to_string())
                .ok_or_else(|| format!("'{k}' di anims salah"))
        };
        let (tag, lapis) = (kata("tag")?, kata("layer")?);
        let capai = j["reach"] == json!(true);
        let kurva = j["ease"].as_str().unwrap_or("linear");
        let kurva = KURVA
            .iter()
            .position(|k| *k == kurva)
            .ok_or("ease tidak dikenal")?;
        let mut kunci = vec![];
        for k in j["keys"].as_array().ok_or("'keys' harus daftar")? {
            let v = k["v"].as_array().filter(|v| v.len() == 4);
            let v: Option<Vec<i64>> = v.and_then(|v| v.iter().map(Value::as_i64).collect());
            let (Some(f), Some(v)) = (k["f"].as_i64(), v) else {
                return Err(format!("kunci {k} salah"));
            };
            let s = Kunci {
                f,
                v: [v[0], v[1], v[2], v[3]],
            };
            let ganti = k["swap"].as_str();
            if ganti.is_some_and(|g| g.contains(|c: char| c.is_whitespace() || "=#@".contains(c))) {
                return Err(format!("kunci {k} salah"));
            }
            let t = rig2d::tulis_kunci(&s, ganti, capai);
            rig2d::baca_kunci(&t)?;
            kunci.push(t)
        }
        if kunci.is_empty() {
            continue;
        }
        let baru = tulis_anim(&tag, &lapis, capai, kurva, kunci.into_iter());
        let isi = arti(&baru);
        o.push(
            lama.iter()
                .find(|(a, _)| a.is_some() && *a == isi)
                .map_or(baru, |(_, b)| b.to_string()),
        )
    }
    Ok(o)
}

/// Usul untuk dokumen editor yang belum tersimpan: hanya kolom rig, waktu, dan tag-nya.
pub fn usul(d: &Value, folder: &Path) -> Result<Value, String> {
    let s = lukis::susun(d["name"].as_str().unwrap_or("x"), d, folder)?;
    let muat = |b: &str| match &s.tangan {
        Some(t) if !b.starts_with(crate::cetak::TANDA) => crate::ase::baca(t),
        _ => crate::bangun::lukisan(folder, b),
    };
    let (resep, kabar) = gubah(&s.resep, folder, &muat, d["action"].as_str().unwrap_or(""))?;
    let j = lukis::buka_dengan(&resep, folder, &muat)?;
    let lapis = j["layers"]
        .as_array()
        .ok_or("layer hilang")?
        .iter()
        .map(|l| {
            let mut o = l.clone();
            if let Some(o) = o.as_object_mut() {
                o.remove("cels");
            }
            o
        });
    Ok(json!({
        "layers": lapis.collect::<Vec<_>>(),
        "anims": j["anims"],
        "ms": j["ms"],
        "tags": j["tags"],
        "summary": kabar,
    }))
}
