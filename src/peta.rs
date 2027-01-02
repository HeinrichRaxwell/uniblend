//! Gambar 2D yang sudah disiapkan untuk diukur: tiap piksel jadi nomor warna, garis tepi
//! dipisah dari isi, dan bentuk di resep dibaca lagi untuk tahu mana yang disengaja.
//! Dipakai kritik, gaya proyek, dan tampilan teks.
use crate::oklab::{self, Lab};
use crate::seni::{Campur, Gambar};
use std::collections::{BTreeMap, BTreeSet};

/// lebih dari ini gambarnya bukan pixel art, dan warnanya dikelompokkan
pub const MAKS_WARNA: usize = 64;
/// nomor warna piksel kosong
pub const KOSONG: u8 = 255;

pub struct Warna {
    pub rgb: [u8; 3],
    pub a: u8,
    pub lab: Lab,
    /// piksel di semua frame
    pub n: usize,
}

#[derive(Clone, Copy)]
pub struct Kotak {
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}
impl Kotak {
    pub fn w(&self) -> usize {
        self.x1 - self.x0 + 1
    }
    pub fn h(&self) -> usize {
        self.y1 - self.y0 + 1
    }
}

/// satu bentuk di resep, dengan nomor barisnya
pub struct Bentuk {
    pub baris: usize,
    pub nama: &'static str,
    pub lapis: String,
    /// kosong = semua frame, selain itu mulai dari 1
    pub frame: Vec<usize>,
    pub warna: Option<[u8; 3]>,
    /// x0, y0, x1, y1
    pub batas: [f64; 4],
    /// x, y, rx, ry
    pub bulat: Option<[f64; 4]>,
}

/// yang dibaca dari resep: bentuk, serta piksel yang memang ditaruh satu per satu
#[derive(Default)]
pub struct Niat {
    /// nama di baris `art`
    pub nama: String,
    pub bentuk: Vec<Bentuk>,
    pub titik: BTreeSet<(usize, usize)>,
    /// ada `noise`, yang bisa mengenai piksel mana saja
    pub bintik: bool,
    pub arsir: Vec<[f64; 4]>,
    pub halus: bool,
    pub tepi: bool,
    /// ada layer yang dicetak dari benda 3D (`render=`)
    pub dicetak: bool,
    /// ada shade=, texture, atau render=: nadanya dihitung, jadi yang dinilai hanya `warna` yang ditulis
    pub dihitung: bool,
    pub warna: BTreeSet<String>,
}

impl Niat {
    /// `teks` sudah lewat `tabel::seragamkan`
    pub fn baca(teks: &str) -> Niat {
        let mut o = Niat::default();
        let mut lapis = "dasar".to_string();
        for (no, baris) in teks.lines().enumerate() {
            let w: Vec<&str> = baris.split_whitespace().collect();
            let Some(perintah) = w.first() else { continue };
            let k: BTreeMap<&str, &str> = w.iter().filter_map(|t| t.split_once('=')).collect();
            let n = |kunci: &str, bawaan: &str| -> Vec<f64> {
                let s = k.get(kunci).copied().unwrap_or(bawaan);
                s.split([',', ';']).filter_map(|x| x.parse().ok()).collect()
            };
            let dua = |kunci: &str, bawaan: &str| {
                let a = n(kunci, bawaan);
                let x = a.first().copied().unwrap_or(0.);
                (x, a.get(1).copied().unwrap_or(x))
            };
            let (dx, dy) = dua("di", "0,0");
            o.dihitung |= *perintah == "tekstur"
                || k.contains_key("bayang")
                || (*perintah == "lapis" && k.contains_key("cetak"));
            let berwarna = k.values().flat_map(|v| v.split(','));
            o.warna.extend(
                berwarna
                    .filter(|v| v.starts_with('#'))
                    .map(str::to_lowercase),
            );
            let mut bulat = None;
            let (nama, batas) = match *perintah {
                "gambar" => {
                    let nama = w.get(1).filter(|t| !t.contains('='));
                    o.nama = nama.map_or(String::new(), |t| t.to_string());
                    o.halus = n("halus", "0")[0] >= 1.;
                    o.tepi = k.contains_key("tepi");
                    continue;
                }
                "lapis" => {
                    o.dicetak |= k.contains_key("cetak");
                    lapis = w.get(1).unwrap_or(&"dasar").to_string();
                    continue;
                }
                "bintik" => {
                    o.bintik = true;
                    continue;
                }
                "titik" => {
                    let p = n("p", "");
                    let sah = p
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .filter(|t| t[0] >= 0. && t[1] >= 0.);
                    o.titik.extend(sah.map(|t| (t[0] as usize, t[1] as usize)));
                    continue;
                }
                "arsir" => {
                    let (w, h) = dua("s", "8,8");
                    o.arsir.push([dx, dy, dx + w, dy + h]);
                    continue;
                }
                "kotak" => {
                    let (w, h) = dua("s", "8,8");
                    ("rect", [dx, dy, dx + w, dy + h])
                }
                "bulat" => {
                    let (rx, ry) = dua("r", "8");
                    bulat = Some([dx, dy, rx, ry]);
                    ("circle", [dx - rx, dy - ry, dx + rx, dy + ry])
                }
                "poli" | "garis" => {
                    let tebal = if *perintah == "garis" {
                        n("l", "2")[0] / 2.
                    } else {
                        0.
                    };
                    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
                    for t in n("p", "").as_chunks::<2>().0 {
                        b = [
                            b[0].min(t[0] - tebal),
                            b[1].min(t[1] - tebal),
                            b[2].max(t[0] + tebal),
                            b[3].max(t[1] + tebal),
                        ];
                    }
                    (if tebal > 0. { "line" } else { "poly" }, b)
                }
                _ => continue,
            };
            // kotak atau bulatan sebesar satu piksel sama dengan `pixel`
            if batas[2] - batas[0] <= 2. && batas[3] - batas[1] <= 2. {
                for y in batas[1].max(0.) as usize..=batas[3].max(0.) as usize {
                    for x in batas[0].max(0.) as usize..=batas[2].max(0.) as usize {
                        o.titik.insert((x, y));
                    }
                }
            }
            let c = k.get("warna").and_then(|s| s.strip_prefix('#'));
            let bita = |s: &str, i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
            o.bentuk.push(Bentuk {
                baris: no + 1,
                nama,
                lapis: lapis.clone(),
                frame: n("frame", "").iter().map(|x| *x as usize).collect(),
                warna: c.and_then(|s| Some([bita(s, 0)?, bita(s, 2)?, bita(s, 4)?])),
                batas,
                bulat,
            });
        }
        o
    }
    pub fn disengaja(&self, x: usize, y: usize) -> bool {
        let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
        self.bintik
            || self.titik.contains(&(x, y))
            || self
                .arsir
                .iter()
                .any(|a| px >= a[0] - 1. && py >= a[1] - 1. && px <= a[2] + 1. && py <= a[3] + 1.)
    }
}

pub struct Peta {
    pub w: usize,
    pub h: usize,
    pub n: usize,
    /// tepinya dihaluskan atau warnanya terlalu banyak: aturan pixel art tidak berlaku
    pub halus: bool,
    pub warna: Vec<Warna>,
    /// nomor warna per piksel, per frame
    pub frame: Vec<Vec<u8>>,
    /// garis tepi: dari `outline=`, atau ditemukan di gambarnya
    pub garis: Vec<Vec<bool>>,
}

/// tetangga atas, kiri, kanan, bawah yang masih di dalam gambar
pub fn tetangga(i: usize, w: usize, h: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (i % w, i / w);
    [
        (y > 0).then(|| i - w),
        (x > 0).then(|| i - 1),
        (x + 1 < w).then(|| i + 1),
        (y + 1 < h).then(|| i + w),
    ]
    .into_iter()
    .flatten()
}

impl Peta {
    /// `niat` menentukan apakah resepnya memakai smooth; `g` dibuat dengan tepi terpisah
    pub fn baru(g: &Gambar, niat: &Niat) -> Peta {
        let (w, h, n) = (g.isi.w, g.isi.h, g.n);
        // tepi halus: piksel setengah bening hanya sisa perataan, bukan isi
        let bening = |a: u8| a == 0 || (niat.halus && a < 128);
        let px = |f: usize, i: usize| {
            let j = (i / w * w * n + f * w + i % w) * 4;
            let p = &g.piksel[j..j + 4];
            [p[0], p[1], p[2], p[3]]
        };
        let mut hitung: BTreeMap<[u8; 4], usize> = BTreeMap::new();
        for p in g.piksel.as_chunks::<4>().0.iter().filter(|p| !bening(p[3])) {
            let a = if niat.halus { 255 } else { p[3] };
            *hitung.entry([p[0], p[1], p[2], a]).or_default() += 1;
        }
        let banyak = hitung.len() > MAKS_WARNA;
        let mut urut: Vec<([u8; 4], usize)> = hitung.iter().map(|(c, n)| (*c, *n)).collect();
        urut.sort_by_key(|(c, n)| (std::cmp::Reverse(*n), *c));
        let warna: Vec<Warna> = urut
            .iter()
            .take(MAKS_WARNA)
            .map(|(c, n)| Warna {
                rgb: [c[0], c[1], c[2]],
                a: c[3],
                lab: oklab::dari_rgb([c[0], c[1], c[2]]),
                n: *n,
            })
            .collect();
        // Warna di luar 64 teratas ikut yang terdekat. Dicari per ember 5 bit per saluran,
        // jadi pencariannya paling banyak 32768 x 64 berapa pun warnanya.
        let ember = |p: [u8; 4]| [p[0] >> 3, p[1] >> 3, p[2] >> 3];
        let mut nomor: BTreeMap<[u8; 4], u8> = BTreeMap::new();
        let mut dekat: BTreeMap<[u8; 3], u8> = BTreeMap::new();
        for (i, (c, _)) in urut.iter().enumerate() {
            let k = if i < MAKS_WARNA {
                i as u8
            } else {
                *dekat.entry(ember(*c)).or_insert_with(|| {
                    let l = oklab::dari_rgb([c[0], c[1], c[2]]);
                    let j = |k: usize| oklab::jarak(warna[k].lab, l);
                    (0..warna.len())
                        .min_by(|a, b| j(*a).total_cmp(&j(*b)))
                        .unwrap_or(0) as u8
                })
            };
            nomor.insert(*c, k);
        }
        let mut frame = Vec::with_capacity(n);
        for f in 0..n {
            let mut satu = vec![KOSONG; w * h];
            // warna bertetangga sering sama, jadi pencarian terakhir disimpan
            let mut lalu = ([0u8; 4], KOSONG);
            for (i, s) in satu.iter_mut().enumerate() {
                let mut p = px(f, i);
                if bening(p[3]) {
                    continue;
                }
                if niat.halus {
                    p[3] = 255
                }
                if lalu.0 != p {
                    lalu = (p, nomor.get(&p).copied().unwrap_or(KOSONG));
                }
                *s = lalu.1;
            }
            frame.push(satu);
        }
        let mut o = Peta {
            w,
            h,
            n,
            halus: niat.halus || banyak,
            warna,
            frame,
            garis: vec![],
        };
        o.garis = o.cari_garis(g, niat.tepi);
        o
    }

    fn cari_garis(&self, g: &Gambar, ada_tepi: bool) -> Vec<Vec<bool>> {
        if ada_tepi && g.isi.lapis.first().is_some_and(|l| l.nama == "tepi") {
            return (0..self.n)
                .map(|f| {
                    (0..self.w * self.h)
                        .map(|i| {
                            self.frame[f][i] != KOSONG
                                && g.isi.lapis[1..]
                                    .iter()
                                    .filter(|l| l.tampak && l.pekat > 0)
                                    .all(|l| l.cel[f][i * 4 + 3] == 0)
                        })
                        .collect()
                })
                .collect();
        }
        // Garis yang digambar sendiri: piksel di batas siluet yang lebih gelap dari isi di
        // dalamnya. Baru dianggap gaya kalau tiga perempat batasnya begitu.
        let (mut batas, mut gelap) = (0usize, 0usize);
        let mut o = vec![];
        for p in &self.frame {
            let pinggir: Vec<bool> = (0..p.len())
                .map(|i| {
                    p[i] != KOSONG
                        && (tetangga(i, self.w, self.h).any(|j| p[j] == KOSONG)
                            || tetangga(i, self.w, self.h).count() < 4)
                })
                .collect();
            let garis: Vec<bool> = (0..p.len())
                .map(|i| {
                    if !pinggir[i] {
                        return false;
                    }
                    batas += 1;
                    let l = self.warna[p[i] as usize].lab[0];
                    let ya = tetangga(i, self.w, self.h).any(|j| {
                        !pinggir[j] && p[j] != KOSONG && self.warna[p[j] as usize].lab[0] > l + 0.12
                    }) || self.sudut_garis(p, &pinggir, i);
                    gelap += ya as usize;
                    ya
                })
                .collect();
            o.push(garis);
        }
        if batas == 0 || gelap * 4 < batas * 3 {
            o.iter_mut().for_each(|g| g.fill(false));
        }
        o
    }

    /// sudut garis tepi tidak menyentuh isi, tapi warnanya sama dengan garis di sebelahnya
    fn sudut_garis(&self, p: &[u8], pinggir: &[bool], i: usize) -> bool {
        tetangga(i, self.w, self.h).all(|j| pinggir[j] || p[j] == KOSONG)
            && tetangga(i, self.w, self.h).any(|j| {
                p[j] == p[i]
                    && tetangga(j, self.w, self.h).any(|k| {
                        !pinggir[k]
                            && p[k] != KOSONG
                            && self.warna[p[k] as usize].lab[0]
                                > self.warna[p[i] as usize].lab[0] + 0.12
                    })
            })
    }

    /// piksel berisi yang bukan garis tepi
    pub fn isi(&self, f: usize, i: usize) -> bool {
        self.frame[f][i] != KOSONG && !self.garis[f][i]
    }
    pub fn lab(&self, c: u8) -> Lab {
        self.warna[c as usize].lab
    }
    pub fn hex(&self, c: u8) -> String {
        oklab::hex(self.warna[c as usize].rgb)
    }

    pub fn kotak(&self, kena: impl Fn(usize) -> bool) -> Option<Kotak> {
        let mut o: Option<Kotak> = None;
        for i in (0..self.w * self.h).filter(|i| kena(*i)) {
            let (x, y) = (i % self.w, i / self.w);
            let k = o.get_or_insert(Kotak {
                x0: x,
                y0: y,
                x1: x,
                y1: y,
            });
            (k.x0, k.x1, k.y1) = (k.x0.min(x), k.x1.max(x), y);
        }
        o
    }

    /// kelompok piksel yang tersambung empat arah: nomor per piksel (0 = bukan) dan luasnya
    pub fn gugus(
        &self,
        sama: impl Fn(usize, usize) -> bool,
        ikut: impl Fn(usize) -> bool,
    ) -> (Vec<u32>, Vec<usize>) {
        let mut nomor = vec![0u32; self.w * self.h];
        let (mut luas, mut antre) = (vec![0usize], vec![]);
        for i in 0..nomor.len() {
            if nomor[i] > 0 || !ikut(i) {
                continue;
            }
            let k = luas.len() as u32;
            luas.push(0);
            nomor[i] = k;
            antre.push(i);
            while let Some(a) = antre.pop() {
                luas[k as usize] += 1;
                for b in tetangga(a, self.w, self.h) {
                    if nomor[b] == 0 && ikut(b) && sama(a, b) {
                        nomor[b] = k;
                        antre.push(b)
                    }
                }
            }
        }
        (nomor, luas)
    }

    /// jarak (langkah empat arah) ke piksel terdekat yang `!dalam`; luar gambar juga luar
    pub fn kedalaman(&self, dalam: impl Fn(usize) -> bool) -> Vec<u32> {
        let (w, h) = (self.w, self.h);
        let mut d: Vec<u32> = (0..w * h).map(|i| dalam(i) as u32 * u32::MAX / 2).collect();
        for i in 0..w * h {
            let kiri = if i % w > 0 { d[i - 1] } else { 0 };
            let atas = if i >= w { d[i - w] } else { 0 };
            d[i] = d[i].min(kiri.min(atas) + 1);
        }
        for i in (0..w * h).rev() {
            let kanan = if i % w + 1 < w { d[i + 1] } else { 0 };
            let bawah = if i + w < w * h { d[i + w] } else { 0 };
            d[i] = d[i].min(kanan.min(bawah) + 1);
        }
        (0..w * h).for_each(|i| {
            if !dalam(i) {
                d[i] = 0
            }
        });
        d
    }

    /// banyak sisi tempat dua warna isi bersentuhan, semua frame: `[a * 64 + b]`
    pub fn sentuhan(&self) -> Vec<u32> {
        let mut o = vec![0u32; MAKS_WARNA * MAKS_WARNA];
        for (f, p) in self.frame.iter().enumerate() {
            for i in (0..p.len()).filter(|i| self.isi(f, *i)) {
                for j in [
                    (i % self.w + 1 < self.w).then_some(i + 1),
                    (i + self.w < p.len()).then_some(i + self.w),
                ]
                .into_iter()
                .flatten()
                .filter(|j| self.isi(f, *j) && p[*j] != p[i])
                {
                    let (a, b) = (p[i] as usize, p[j] as usize);
                    o[a * MAKS_WARNA + b] += 1;
                    o[b * MAKS_WARNA + a] += 1;
                }
            }
        }
        o
    }

    /// Bahan: warna bersentuhan yang ronanya dekat, dianggap satu gradasi. Urut gelap ke
    /// terang, kelompok terluas dulu. Warna yang sangat jarang (kilau mata, titik) tidak ikut.
    pub fn bahan(&self) -> Vec<Bahan> {
        let mut luas = vec![0usize; self.warna.len()];
        for (f, p) in self.frame.iter().enumerate() {
            (0..p.len())
                .filter(|i| self.isi(f, *i))
                .for_each(|i| luas[p[i] as usize] += 1)
        }
        let total: usize = luas.iter().sum();
        let pakai: Vec<usize> = (0..luas.len())
            .filter(|c| luas[*c] * 200 >= total && luas[*c] > 0)
            .collect();
        let sentuh = self.sentuhan();
        let mut pasang: Vec<(f64, usize, usize)> = vec![];
        for (i, &a) in pakai.iter().enumerate() {
            for &b in &pakai[i + 1..] {
                let (x, y) = (self.warna[a].lab, self.warna[b].lab);
                let abu = (oklab::jenuh(x) < 0.03, oklab::jenuh(y) < 0.03);
                let sekeluarga = match abu {
                    (true, true) => true,
                    (false, false) => oklab::beda_sudut(oklab::rona(x), oklab::rona(y)) <= 35.,
                    _ => false,
                };
                if sekeluarga && (x[0] - y[0]).abs() <= 0.3 && sentuh[a * MAKS_WARNA + b] >= 4 {
                    pasang.push((oklab::jarak(x, y), a, b));
                }
            }
        }
        pasang.sort_by(|p, q| p.0.total_cmp(&q.0).then((p.1, p.2).cmp(&(q.1, q.2))));
        let mut induk: Vec<usize> = (0..self.warna.len()).collect();
        for (_, a, b) in pasang {
            let (a, b) = (induk[a], induk[b]);
            induk.iter_mut().filter(|i| **i == a).for_each(|i| *i = b);
        }
        let mut kel: BTreeMap<usize, Vec<u8>> = BTreeMap::new();
        for c in pakai {
            kel.entry(induk[c]).or_default().push(c as u8)
        }
        let mut o: Vec<Bahan> = kel
            .into_values()
            .map(|mut warna| {
                let l = |c: &u8| self.warna[*c as usize].lab[0];
                warna.sort_by(|a, b| l(a).total_cmp(&l(b)).then(a.cmp(b)));
                let n = warna.iter().map(|c| luas[*c as usize]).sum();
                // nada yang hanya beberapa piksel bukan bagian gradasi
                let besar = |c: &u8| luas[*c as usize] * 20 >= n;
                Bahan {
                    nada: warna.iter().copied().filter(besar).collect(),
                    warna,
                    luas: n,
                }
            })
            .collect();
        o.sort_by_key(|b| (std::cmp::Reverse(b.luas), b.warna[0]));
        o
    }
}

pub struct Bahan {
    pub warna: Vec<u8>,
    /// warna yang luasnya paling sedikit 5% dari bahan ini
    pub nada: Vec<u8>,
    pub luas: usize,
}

/// layer teratas yang mengisi sebuah piksel
pub fn lapis_di(g: &Gambar, f: usize, i: usize) -> Option<&str> {
    g.isi
        .lapis
        .iter()
        .rev()
        .filter(|l| l.tampak && l.pekat > 0)
        .find(|l| l.cel[f][i * 4 + 3] > 0)
        .map(|l| l.nama.as_str())
}

/// sprite memakai cahaya (`add`, `screen`), jadi terang di tengah memang disengaja
pub fn bercahaya(g: &Gambar) -> bool {
    g.isi
        .lapis
        .iter()
        .any(|l| l.tampak && matches!(l.campur, Campur::Tambah | Campur::Layar))
}
