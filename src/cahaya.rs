//! Bayangan otomatis dari warna polos (`layer nama shade=...`).
//!
//! Tiap daerah sewarna digembungkan menjadi volume: permukaan yang tingginya nol di tepi dan
//! membulat ke tengah (persamaan Poisson; untuk lingkaran hasilnya persis setengah bola). Hitungan
//! ini menyempit sendiri di leher dan pangkal lengan, jadi bagian yang tersambung tetap terbaca
//! terpisah. Arah permukaannya disinari dari satu arah, lalu dibulatkan ke beberapa anak tangga
//! warna yang ronanya bergeser. Karena yang dihitung arah permukaan dan bukan jarak dari tepi,
//! bayangannya jatuh di satu sisi, bukan mengelilingi bentuk seperti bantal.
//!
//! Studio meminta hasilnya dari sini lewat `/api/paint`, jadi tidak ada salinan hitungan di
//! JavaScript yang bisa berbeda.
use crate::oklab::{self, Lab};
use crate::peta::tetangga;
use std::collections::BTreeMap;

pub type Rgb = [u8; 3];

/// kiri atas, sedikit lebih banyak dari atas
pub const ARAH_BAWAAN: (f64, f64) = (-0.5, -0.65);
/// di atas ini gambarnya bukan warna polos lagi
const MAKS_WARNA: usize = 96;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rupa {
    Auto,
    Bulat,
    Pipih,
}

/// isi `shade=`
#[derive(Clone, PartialEq, Debug)]
pub struct Teduh {
    /// banyak nada; None = menurut besar bagiannya, 0 = hanya efek (cast, rim, outline)
    pub langkah: Option<u8>,
    pub kuat: f64,
    pub rim: bool,
    pub tepi: bool,
    pub jatuh: bool,
    pub sentuh: bool,
    pub rupa: Rupa,
}

const KATA: [&str; 6] = ["rim", "outline", "cast", "nocontact", "flat", "round"];

pub fn baca(s: &str) -> Result<Teduh, String> {
    let mut t = Teduh {
        langkah: None,
        kuat: 1.,
        rim: false,
        tepi: false,
        jatuh: false,
        sentuh: true,
        rupa: Rupa::Auto,
    };
    let mut ada: Vec<&str> = vec![];
    for (i, k) in s.split(',').enumerate() {
        if ada.contains(&k) {
            return Err(format!("'{k}' ditulis dua kali"));
        }
        match (i, k) {
            (0, "auto") => {}
            (0, "0" | "3" | "4" | "5") => t.langkah = k.parse().ok(),
            (0, _) => {
                return Err(format!(
                    "'{k}' harus auto, 3, 4, atau 5 (jumlah nada), atau 0 untuk efeknya saja. Contoh: auto,rim"
                ));
            }
            (_, "rim") => t.rim = true,
            (_, "outline") => t.tepi = true,
            (_, "cast") => t.jatuh = true,
            (_, "nocontact") => t.sentuh = false,
            (_, "flat") if !ada.contains(&"round") => t.rupa = Rupa::Pipih,
            (_, "round") if !ada.contains(&"flat") => t.rupa = Rupa::Bulat,
            (_, "flat" | "round") => return Err("pilih salah satu: flat atau round".into()),
            (1, a) if a.parse::<f64>().is_ok() => {
                t.kuat = a.parse().unwrap_or(1.);
                if !(0.3..=2.).contains(&t.kuat) {
                    return Err(format!("kekuatan {a} di luar batas 0.3 sampai 2"));
                }
            }
            _ => {
                return Err(format!(
                    "'{k}' tidak dikenal, yang ada: {}{}",
                    KATA.join(", "),
                    crate::tabel::saran(k, KATA.into_iter())
                ));
            }
        }
        if i > 0 {
            ada.push(k)
        }
    }
    Ok(t)
}

/// warna yang boleh dipakai; `ketat` melarang warna baru
#[derive(Clone, Copy, Default)]
pub struct Palet<'a> {
    pub warna: &'a [Rgb],
    pub ketat: bool,
}

/// anak tangga warna dari -3 (garis) sampai 2 (kilau); 0 selalu warna asalnya
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tangga {
    warna: [Rgb; 6],
    pub rim: Rgb,
}
impl Tangga {
    pub fn di(&self, t: i8) -> Rgb {
        self.warna[(t.clamp(-3, 2) + 3) as usize]
    }
}

/// di bawah ini dua nada tidak terbaca sebagai dua nada
const BEDA: f64 = 0.03;

fn sasaran(c: Lab, t: i8, kuat: f64) -> Rgb {
    let dl = [-0.33, -0.215, -0.11, 0., 0.085, 0.165][(t + 3) as usize] * kuat;
    // abu-abu murni tidak punya rona untuk digeser, jadi diberi sedikit
    let c = if oklab::jenuh(c) < 0.02 {
        let arah: [f64; 2] = if t < 0 { [0.002, -0.016] } else { [0., 0.012] };
        [c[0], c[1] + arah[0], c[2] + arah[1]]
    } else {
        c
    };
    if t < 0 {
        // warna gelap punya ruang turun yang lebih sempit
        let dl = dl * (0.4 + 0.6 * (c[0] / 0.65).min(1.15));
        let jenuh = 1. + 0.05 * t as f64;
        oklab::teduh([c[0], c[1] * jenuh, c[2] * jenuh], -dl, -9. * t as f64)
    } else {
        let dl = dl * (0.55 + 0.45 * ((1. - c[0]) / 0.35).min(1.2));
        let jenuh = 1. - 0.09 * t as f64;
        oklab::terang([c[0], c[1] * jenuh, c[2] * jenuh], dl, 9. * t as f64)
    }
}

pub fn tangga(asal: Rgb, kuat: f64, palet: Palet) -> Tangga {
    let lab = oklab::dari_rgb(asal);
    let mut warna = [asal; 6];
    let semua: Vec<(Rgb, Lab)> = palet
        .warna
        .iter()
        .map(|c| (*c, oklab::dari_rgb(*c)))
        .collect();
    let beda = |a: Lab, b: Lab| {
        ((a[0] - b[0]).powi(2) + 2.5 * ((a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2))).sqrt()
    };
    for t in [-1i8, -2, -3, 1, 2] {
        let (i, lalu) = ((t + 3) as usize, warna[(t - t.signum() + 3) as usize]);
        let (ideal, l) = (sasaran(lab, t, kuat), oklab::dari_rgb(lalu));
        let tuju = oklab::dari_rgb(ideal);
        let arah = t.signum() as f64;
        let dekat = semua
            .iter()
            .filter(|c| (c.1[0] - l[0]) * arah > 0.03)
            .map(|c| (beda(c.1, tuju), c.0))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        // palet longgar: warna yang sudah ada dipakai lagi kalau nyaris sama
        let batas = if palet.ketat { 0.17 } else { 0.035 };
        warna[i] = match dekat {
            Some((d, c)) if d <= batas => c,
            _ if palet.ketat => lalu,
            _ if (tuju[0] - l[0]) * arah > 0. && oklab::jarak(tuju, l) >= BEDA => ideal,
            _ => lalu,
        };
    }
    let rona = oklab::dari_rgb(oklab::teduh(lab, 0.01, 22.));
    let mut ideal = [rona[0], rona[1] * 0.8, rona[2] * 0.8 - 0.03];
    if oklab::jarak(ideal, lab) < 0.05 {
        ideal[0] += 0.07
    }
    let rim = if palet.ketat {
        semua
            .iter()
            .filter(|c| (c.1[0] - lab[0]).abs() < 0.2)
            .map(|c| (beda(c.1, ideal), c.0))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .filter(|c| c.0 < 0.2)
            .map_or(asal, |c| c.1)
    } else {
        oklab::ke_rgb(ideal)
    };
    Tangga { warna, rim }
}

/// kelompok piksel bernilai sama yang tersambung empat arah; 0 untuk yang None
fn gugus<T: PartialEq>(n: &[Option<T>], w: usize, h: usize) -> (Vec<u32>, Vec<usize>) {
    let mut nomor = vec![0u32; w * h];
    let (mut luas, mut antre) = (vec![0usize], vec![]);
    for i in 0..w * h {
        if nomor[i] > 0 || n[i].is_none() {
            continue;
        }
        let k = luas.len() as u32;
        luas.push(0);
        nomor[i] = k;
        antre.push(i);
        while let Some(a) = antre.pop() {
            luas[k as usize] += 1;
            for b in tetangga(a, w, h) {
                if nomor[b] == 0 && n[b] == n[i] {
                    nomor[b] = k;
                    antre.push(b)
                }
            }
        }
    }
    (nomor, luas)
}

/// jarak ke luar kelompok dalam langkah empat arah; 1 = tepi. Pinggir kanvas bukan tepi.
fn dalam(label: &[u32], w: usize, h: usize) -> Vec<u32> {
    let mut d = vec![0u32; w * h];
    let mut kini: Vec<usize> = (0..w * h)
        .filter(|i| label[*i] > 0 && tetangga(*i, w, h).any(|j| label[j] != label[*i]))
        .collect();
    let mut n = 1;
    kini.iter().for_each(|i| d[*i] = 1);
    while !kini.is_empty() {
        n += 1;
        let mut lanjut = vec![];
        for i in kini {
            for j in tetangga(i, w, h) {
                if d[j] == 0 && label[j] == label[i] {
                    d[j] = n;
                    lanjut.push(j)
                }
            }
        }
        kini = lanjut;
    }
    d
}

/// seberapa kuat tepi menahan tinggi ke nol: ke luar penuh, ke bagian lain separuh
const TEPI_LUAR: f32 = 2.;
const TEPI_BAGIAN: f32 = 0.9;

struct Gembung<'a> {
    label: &'a [u32],
    /// piksel kosong (di luar badan)
    w: usize,
    h: usize,
}
impl Gembung<'_> {
    /// (tetangga sebagian, atau tahanan tepinya) di arah 0 kiri, 1 kanan, 2 atas, 3 bawah
    fn sisi(&self, i: usize, arah: usize) -> Result<usize, f32> {
        let (x, y, w, h) = (i % self.w, i / self.w, self.w, self.h);
        let j = match arah {
            0 if x > 0 => i - 1,
            1 if x + 1 < w => i + 1,
            2 if y > 0 => i - w,
            3 if y + 1 < h => i + w,
            // permukaan dianggap berlanjut di luar kanvas
            _ => return Err(0.),
        };
        if self.label[j] == self.label[i] {
            Ok(j)
        } else if self.label[j] == 0 {
            Err(TEPI_LUAR)
        } else {
            Err(TEPI_BAGIAN)
        }
    }

    /// u dengan turunan kedua -4 di tiap kelompok; tingginya akar u
    fn hitung(&self) -> Vec<f32> {
        let (w, h) = (self.w, self.h);
        let tebal = dalam(self.label, w, h).into_iter().max().unwrap_or(0) as usize;
        let mut u = vec![0f32; w * h];
        let (mut putaran, mut omega) = (tebal * 3 + 10, 1.5f32);
        if tebal > 12 {
            // daerah besar: jawaban kasar dari gambar separuh ukuran, lalu dihaluskan
            let (a, b) = (w.div_ceil(2), h.div_ceil(2));
            let kecil: Vec<u32> = (0..a * b)
                .map(|i| self.label[i / a * 2 * w + i % a * 2])
                .collect();
            let k = Gembung {
                label: &kecil,
                w: a,
                h: b,
            }
            .hitung();
            for i in 0..w * h {
                if self.label[i] > 0 {
                    u[i] = 4. * k[i / w / 2 * a + i % w / 2]
                }
            }
            (putaran, omega) = (16, 1.3);
        } else if tebal > 2 {
            omega = 2. / (1. + (std::f32::consts::PI / (2 * tebal + 1) as f32).sin());
        }
        let isi: Vec<usize> = (0..w * h).filter(|i| self.label[*i] > 0).collect();
        // tetangga dihitung sekali; indeks sendiri berarti tepi
        let sisi: Vec<([u32; 4], f32)> = isi
            .iter()
            .map(|i| {
                let (mut t, mut bobot) = ([*i as u32; 4], 0.);
                for (a, t) in t.iter_mut().enumerate() {
                    match self.sisi(*i, a) {
                        Ok(j) => {
                            *t = j as u32;
                            bobot += 1.
                        }
                        Err(k) => bobot += k,
                    }
                }
                (t, bobot)
            })
            .collect();
        for _ in 0..putaran {
            for (i, (t, bobot)) in isi.iter().zip(&sisi) {
                let mut jumlah = 4f32;
                for j in t {
                    if *j as usize != *i {
                        jumlah += u[*j as usize]
                    }
                }
                let baru = jumlah / bobot.max(0.01);
                u[*i] = (u[*i] + omega * (baru - u[*i])).clamp(0., 1e6);
            }
        }
        u
    }

    /// arah permukaan di satu piksel, panjangnya satu
    fn arah(&self, u: &[f32], i: usize) -> [f64; 3] {
        let g = |a: usize| match self.sisi(i, a) {
            Ok(j) => (u[j] - u[i]) as f64,
            Err(k) => -(k * u[i]) as f64,
        };
        let (x, y) = ((g(1) - g(0)) / 2., (g(3) - g(2)) / 2.);
        satuan([-x, -y, 2. * (u[i].max(0.) as f64).sqrt()])
    }
}

fn satuan(v: [f64; 3]) -> [f64; 3] {
    let p = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if p < 1e-9 {
        [0., 0., 1.]
    } else {
        v.map(|x| x / p)
    }
}

struct Daerah {
    warna: Rgb,
    lab: Lab,
    luas: usize,
    tebal: u32,
    /// garis tinta: dipertahankan, dan memisahkan bagian di kedua sisinya
    tinta: bool,
    /// detail kecil (mata, kancing) yang tetap polos
    kecil: bool,
    /// geseran nada kalau warnanya satu tangga dengan daerah induknya
    geser: i8,
    /// warna asal untuk tangganya
    asal: Rgb,
}

fn akar(induk: &mut [usize], mut i: usize) -> usize {
    while induk[i] != i {
        induk[i] = induk[induk[i]];
        i = induk[i]
    }
    i
}

/// Goresan bahan dan bayangan yang sudah dilukis memakai anak tangga warna dasarnya. Warna seperti
/// itu dikembalikan ke warna dasar, supaya daerahnya utuh, dan geseran nadanya disimpan.
fn ke_dasar(
    dasar: &mut [Option<Rgb>],
    baku: &BTreeMap<Rgb, Tangga>,
    (w, h): (usize, usize),
) -> Vec<i8> {
    let mut geser = vec![0i8; w * h];
    let (nomor, luas) = gugus(dasar, w, h);
    // per warna: (banyak piksel, gugus terbesar, tetangga per warna; None = kosong)
    type Rinci = (usize, usize, BTreeMap<Option<Rgb>, usize>);
    let mut per: BTreeMap<Rgb, Rinci> = BTreeMap::new();
    for i in 0..w * h {
        let Some(c) = dasar[i] else { continue };
        let e = per.entry(c).or_default();
        e.0 += 1;
        e.1 = e.1.max(luas[nomor[i] as usize]);
        for j in tetangga(i, w, h).filter(|j| dasar[*j] != dasar[i]) {
            *e.2.entry(dasar[j]).or_default() += 1
        }
    }
    let mut ganti: BTreeMap<Rgb, (Rgb, i8)> = BTreeMap::new();
    for (c, (banyak, terbesar, sisi)) in &per {
        let semua: usize = sisi.values().sum();
        let calon = baku.iter().filter_map(|(b, t)| {
            let g = (-3..=2i8).find(|g| *g != 0 && t.di(*g) == *c)?;
            let (n, _, _) = per.get(b)?;
            let keluarga: usize = (-3..=2)
                .map(|k| t.di(k))
                .collect::<std::collections::BTreeSet<_>>()
                .iter()
                .filter(|k| *k != c)
                .filter_map(|k| sisi.get(&Some(*k)))
                .sum();
            (b != c
                && n > banyak
                && (terbesar * 3 <= *n && keluarga * 2 >= semua || keluarga * 5 >= semua * 4))
                .then_some((*n, *b, g))
        });
        if let Some((_, b, g)) = calon.max() {
            ganti.insert(*c, (b, g));
        }
    }
    for (i, d) in dasar.iter_mut().enumerate() {
        if let Some((b, g)) = d.and_then(|c| ganti.get(&c)) {
            (*d, geser[i]) = (Some(*b), *g)
        }
    }
    geser
}

/// satu layer yang sudah disinari
struct Hasil {
    piksel: Vec<u8>,
    /// nada satu tingkat lebih gelap dari tiap warna yang dipakai
    turun: BTreeMap<Rgb, Rgb>,
}

fn rgb(c: &[u8], i: usize) -> Rgb {
    [c[i * 4], c[i * 4 + 1], c[i * 4 + 2]]
}

fn sinari(
    cel: &[u8],
    t: &Teduh,
    (w, h): (usize, usize),
    cahaya: (f64, f64),
    palet: Palet,
    dikenal: &mut Vec<Rgb>,
) -> Option<Hasil> {
    let n = w * h;
    let mut dasar: Vec<Option<Rgb>> = (0..n)
        .map(|i| (cel[i * 4 + 3] > 0).then(|| rgb(cel, i)))
        .collect();
    let mut pakai: Vec<Rgb> = dasar.iter().flatten().copied().collect();
    pakai.sort();
    pakai.dedup();
    if pakai.is_empty() || pakai.len() > MAKS_WARNA {
        return None;
    }
    let mut jenis: BTreeMap<Rgb, (Tangga, Lab)> = BTreeMap::new();
    for c in &pakai {
        // nada yang nyaris sama dengan nada bahan lain dipakai bersama, jadi paletnya hemat
        let bersama = Palet {
            warna: dikenal,
            ketat: palet.ketat,
        };
        let tg = tangga(*c, t.kuat, bersama);
        jenis.insert(*c, (tg, oklab::dari_rgb(*c)));
        for q in tg.warna {
            if !palet.ketat && !dikenal.contains(&q) {
                dikenal.push(q)
            }
        }
    }
    let baku: BTreeMap<Rgb, Tangga> = pakai.iter().map(|c| (*c, tangga(*c, 1., palet))).collect();
    let geser = ke_dasar(&mut dasar, &baku, (w, h));
    let mut piksel = cel.to_vec();
    let mut turun = BTreeMap::new();
    for (tg, _) in jenis.values() {
        for k in -2..=2 {
            turun.entry(tg.di(k)).or_insert(tg.di(k - 1));
        }
    }
    let (nomor, luas) = gugus(&dasar, w, h);
    let tebal_px = dalam(&nomor, w, h);
    let mut d: Vec<Daerah> = luas
        .iter()
        .map(|l| Daerah {
            warna: [0; 3],
            lab: [0.; 3],
            luas: *l,
            tebal: 0,
            tinta: false,
            kecil: false,
            geser: 0,
            asal: [0; 3],
        })
        .collect();
    let mut batas: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut luar = vec![0usize; d.len()];
    for i in (0..n).filter(|i| nomor[*i] > 0) {
        let k = nomor[i] as usize;
        let c = dasar[i].unwrap_or_default();
        (d[k].warna, d[k].asal, d[k].lab) = (c, c, jenis[&c].1);
        d[k].tebal = d[k].tebal.max(tebal_px[i]);
        for j in tetangga(i, w, h).filter(|j| nomor[*j] != nomor[i]) {
            match nomor[j] as usize {
                0 => luar[k] += 1,
                m => *batas.entry((k, m)).or_default() += 1,
            }
        }
    }
    for k in d.iter_mut().skip(1) {
        k.tinta = k.lab[0] < 0.3 && k.tebal <= 1 && k.luas >= 3 && oklab::jenuh(k.lab) < 0.08;
    }

    // gabungkan hiasan (sabuk, garis baju, lencana) ke bagian yang memuatnya
    let mut induk: Vec<usize> = (0..d.len()).collect();
    let mut urut: Vec<usize> = (1..d.len()).filter(|k| !d[*k].tinta).collect();
    urut.sort_by_key(|k| (d[*k].luas, *k));
    for k in urut {
        let sisi: Vec<(usize, usize)> = batas
            .range((k, 0)..(k + 1, 0))
            .filter(|((_, m), _)| !d[*m].tinta)
            .map(|((_, m), n)| (*m, *n))
            .collect();
        let keliling = luar[k] + batas.range((k, 0)..(k + 1, 0)).map(|b| b.1).sum::<usize>();
        let Some((m, sentuh)) = sisi
            .iter()
            .max_by_key(|(m, n)| (*n, d[*m].luas, std::cmp::Reverse(*m)))
            .copied()
        else {
            d[k].kecil = d[k].luas <= 2;
            continue;
        };
        let terkurung = sisi.iter().map(|s| s.1).sum::<usize>() as f64 / keliling as f64;
        let (a, b) = (d[k].luas as f64, d[m].luas as f64);
        // warna yang memang anak tangga warna sebelahnya: bayangan atau tekstur yang sudah dilukis
        let keluarga = (-2..=2i8)
            .filter(|g| *g != 0)
            .find(|g| baku[&d[m].warna].di(*g) == d[k].warna)
            .filter(|_| a < b && sentuh as f64 >= 0.3 * keliling as f64);
        let hiasan = (terkurung >= 0.85 && a <= 0.5 * b)
            || (terkurung >= 0.5
                && a <= 1.2 * b
                && (d[k].tebal <= 1 || d[k].tebal * 2 <= d[m].tebal));
        if let Some(g) = keluarga {
            d[k].geser = g;
            d[k].asal = d[m].warna;
        } else if hiasan {
            d[k].kecil = a <= 6. && terkurung >= 0.6;
        } else {
            continue;
        }
        let (a, b) = (akar(&mut induk, k), akar(&mut induk, m));
        induk[a] = b;
    }
    let bagian: Vec<u32> = (0..n)
        .map(|i| match nomor[i] as usize {
            0 => 0,
            k if d[k].tinta => 0,
            k => akar(&mut induk, k) as u32,
        })
        .collect();
    // garis tinta di antara dua bagian ditandai terpisah supaya bukan "luar"
    let badan: Vec<Option<()>> = dasar.iter().map(|c| c.map(|_| ())).collect();
    let (badan, _) = gugus(&badan, w, h);

    let gb = Gembung {
        label: &bagian,
        w,
        h,
    };
    let gs = Gembung {
        label: &badan,
        w,
        h,
    };
    let (u, s) = (gb.hitung(), gs.hitung());
    let tebal_bagian = dalam(&bagian, w, h);
    let mut ukur: BTreeMap<u32, Ukur> = BTreeMap::new();
    for i in (0..n).filter(|i| bagian[*i] > 0) {
        let (x, y) = (i % w, i / w);
        let q = ukur.entry(bagian[i]).or_insert(Ukur {
            kotak: [x, y, x, y],
            luas: 0,
            tebal: 0,
        });
        q.kotak = [
            q.kotak[0].min(x),
            q.kotak[1].min(y),
            q.kotak[2].max(x),
            q.kotak[3].max(y),
        ];
        q.luas += 1;
        q.tebal = q.tebal.max(tebal_bagian[i]);
    }
    let lurus = cahaya.0.hypot(cahaya.1);
    let k = if lurus > 0.95 { 0.95 / lurus } else { 1. };
    let (lx, ly) = (cahaya.0 * k, cahaya.1 * k);
    let sinar = [lx, ly, (1. - lx * lx - ly * ly).sqrt()];
    let titik = |a: [f64; 3]| a[0] * sinar[0] + a[1] * sinar[1] + a[2] * sinar[2];

    let mut terang = vec![0f64; n];
    for i in (0..n).filter(|i| bagian[*i] > 0) {
        let q = &ukur[&bagian[i]];
        let pipih = match t.rupa {
            Rupa::Pipih => true,
            Rupa::Bulat => false,
            Rupa::Auto => q.persegi(),
        };
        let a = if pipih {
            q.miring(&gb, i, tebal_bagian[i])
        } else {
            gb.arah(&u, i)
        };
        let b = gs.arah(&s, i);
        // seluruh badan ikut membulat: sisi yang jauh dari cahaya lebih gelap di semua bagian
        let m = 0.3;
        let a = satuan([0, 1, 2].map(|k| a[k] * (1. - m) + b[k] * m));
        let v = titik(a);
        // 0 = menghadap kita; 1 = tegak lurus cahaya; -1 = membelakanginya
        terang[i] = if v >= sinar[2] {
            (v - sinar[2]) / (1. - sinar[2]).max(0.05)
        } else {
            (v - sinar[2]) / (sinar[2] + (1. - sinar[2] * sinar[2]).sqrt()).max(0.05)
        };
    }
    // ratakan sedikit supaya batas nadanya melengkung bersih
    let halus: Vec<f64> = (0..n)
        .map(|i| {
            if bagian[i] == 0 || ukur[&bagian[i]].tebal < 3 {
                return terang[i];
            }
            let (mut j, mut b) = (terang[i] * 2., 2.);
            for k in tetangga(i, w, h).filter(|k| bagian[*k] == bagian[i]) {
                j += terang[k];
                b += 1.
            }
            j / b
        })
        .collect();
    let efek_saja = t.langkah == Some(0);
    let maks = t.langkah.unwrap_or(5);
    let mut nada: Vec<i8> = (0..n)
        .map(|i| {
            if bagian[i] == 0 || efek_saja {
                return 0;
            }
            let (bawah, atas) = ukur[&bagian[i]].rentang(maks);
            nada_dari(halus[i]).clamp(bawah, atas)
        })
        .collect();
    if !efek_saja {
        // kelompok dihitung per warna yang terlihat, bukan per bagian
        let daerah: Vec<u32> = (0..n)
            .map(|i| if bagian[i] > 0 { nomor[i] } else { 0 })
            .collect();
        rapikan(&mut nada, &daerah, &d, (w, h));
        if t.sentuh {
            sentuhan(&mut nada, &bagian, &ukur, (w, h), (lx, ly));
        }
    }
    let mut rim = vec![false; n];
    if t.rim {
        for i in (0..n).filter(|i| bagian[*i] > 0 && ukur[&bagian[*i]].tebal >= 4) {
            let a = gs.arah(&s, i);
            let tepi = (0..4).any(|k| gs.sisi(i, k) == Err(TEPI_LUAR))
                || tetangga(i, w, h).any(|j| {
                    d[nomor[j] as usize].tinta && (0..4).any(|k| gs.sisi(j, k) == Err(TEPI_LUAR))
                });
            rim[i] = tepi && nada[i] <= 0 && a[0] * lx + a[1] * ly < -0.33 * lurus.max(0.2);
        }
        // cahaya tepi yang terputus-putus terlihat seperti kotoran
        let mut sudah = vec![false; n];
        for i in 0..n {
            if !rim[i] || sudah[i] {
                continue;
            }
            let (mut g, mut k) = (vec![i], 0);
            sudah[i] = true;
            while k < g.len() {
                for j in sekitar(g[k], w, h).filter(|j| rim[*j]) {
                    if !std::mem::replace(&mut sudah[j], true) {
                        g.push(j)
                    }
                }
                k += 1
            }
            if g.len() < 4 {
                g.into_iter().for_each(|j| rim[j] = false)
            }
        }
    }
    for i in (0..n).filter(|i| bagian[*i] > 0) {
        let q = &d[nomor[i] as usize];
        let tg = jenis
            .get(&q.asal)
            .map_or_else(|| tangga(q.asal, t.kuat, palet), |j| j.0);
        let c = if rim[i] {
            tg.rim
        } else {
            let dasar = if q.kecil { 0 } else { nada[i] };
            let tambah = q.geser + geser[i];
            // bayangan yang sudah dilukis tetap terlihat di sisi gelap
            tg.di((dasar + tambah).clamp(if tambah < 0 { -3 } else { -2 }, 2))
        };
        piksel[i * 4..i * 4 + 3].copy_from_slice(&c);
    }
    // titik yang warnanya tidak ada di sekelilingnya ikut tetangga sedaerahnya; titik yang memang
    // digambar sendirian (daerahnya satu piksel) dibiarkan
    let asal = piksel.clone();
    let lab: BTreeMap<Rgb, Lab> = (0..n)
        .filter(|i| nomor[*i] > 0)
        .map(|i| rgb(&asal, i))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .map(|c| (c, oklab::dari_rgb(c)))
        .collect();
    for i in (0..n).filter(|i| bagian[*i] > 0) {
        let c = rgb(&asal, i);
        let mirip = |j: usize| {
            nomor[j] > 0 && {
                let q = rgb(&asal, j);
                q == c || oklab::jarak(lab[&q], lab[&c]) < 0.08
            }
        };
        if sekitar(i, w, h).any(mirip) {
            continue;
        }
        let sedaerah = |j: &usize| nomor[*j] == nomor[i] && !rim[*j];
        if let Some(j) = tetangga(i, w, h).chain(sekitar(i, w, h)).find(sedaerah) {
            piksel[i * 4..i * 4 + 3].copy_from_slice(&rgb(&asal, j))
        }
    }
    if t.tepi {
        garis_pilihan(&mut piksel, &nomor, &d, &jenis, (w, h), (lx, ly));
    }
    Some(Hasil { piksel, turun })
}

/// delapan tetangga
pub fn sekitar(i: usize, w: usize, h: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (i % w, i / w);
    (y.saturating_sub(1)..(y + 2).min(h))
        .flat_map(move |b| (x.saturating_sub(1)..(x + 2).min(w)).map(move |a| b * w + a))
        .filter(move |j| *j != i)
}

struct Ukur {
    kotak: [usize; 4],
    luas: usize,
    tebal: u32,
}
impl Ukur {
    fn sisi(&self) -> (usize, usize) {
        (
            self.kotak[2] - self.kotak[0] + 1,
            self.kotak[3] - self.kotak[1] + 1,
        )
    }
    /// kotak bersudut tajam yang cukup besar: papan, peti, dinding
    fn persegi(&self) -> bool {
        let (a, b) = self.sisi();
        a.min(b) >= 10 && self.luas * 100 >= a * b * 97
    }
    /// muka rata dengan tepi miring selebar satu piksel (dua untuk yang besar)
    fn miring(&self, g: &Gembung, i: usize, dalam: u32) -> [f64; 3] {
        let (a, b) = self.sisi();
        let lebar = if a.min(b) >= 28 { 2 } else { 1 };
        if dalam <= lebar {
            let mut v = [0., 0., 0.6];
            for k in 0..4 {
                let mut j = i;
                for _ in 0..lebar {
                    match g.sisi(j, k) {
                        Ok(n) => j = n,
                        Err(t) if t > 0. => {
                            v[k / 2] += if k % 2 == 0 { -1. } else { 1. };
                            break;
                        }
                        Err(_) => break,
                    }
                }
            }
            return satuan(v);
        }
        // bagian bawah sedikit membelakangi cahaya supaya muka lebar tidak kosong
        let y = (i / g.w - self.kotak[1]) as f64 / b as f64;
        satuan([0., if y > 0.66 { 0.42 } else { 0. }, 1.])
    }
    /// nada paling gelap dan paling terang yang muat di bagian setebal ini
    fn rentang(&self, maks: u8) -> (i8, i8) {
        let muat = match self.tebal {
            0..=1 => 2,
            2 => 3,
            3 => 4,
            _ => 5,
        };
        match maks.min(muat) {
            2 => (-1, 0),
            3 => (-1, 1),
            4 => (-2, 1),
            _ => (-2, 2),
        }
    }
}

fn nada_dari(v: f64) -> i8 {
    match v {
        v if v > 0.9 => 2,
        v if v > 0.52 => 1,
        v if v > -0.3 => 0,
        v if v > -0.66 => -1,
        _ => -2,
    }
}

/// Buang gugus yang terlalu kecil, tonjolan satu piksel, dan nada yang hanya jadi pita setipis
/// satu piksel di antara dua nada lain.
fn rapikan(nada: &mut [i8], daerah: &[u32], d: &[Daerah], (w, h): (usize, usize)) {
    let n = w * h;
    let sama = |a: usize, b: usize| daerah[a] == daerah[b];
    for putaran in 0..3 {
        // tonjolan: tiga dari empat sisinya satu nada lain
        for _ in 0..3 {
            let lama = nada.to_vec();
            for i in (0..n).filter(|i| daerah[*i] > 0) {
                let lain: Vec<i8> = tetangga(i, w, h)
                    .filter(|j| sama(i, *j) && lama[*j] != lama[i])
                    .map(|j| lama[j])
                    .collect();
                let sejenis = tetangga(i, w, h)
                    .filter(|j| sama(i, *j) && lama[*j] == lama[i])
                    .count();
                if lain.len() >= 3 && sejenis <= 1 {
                    let mut l = lain;
                    l.sort();
                    nada[i] = l[l.len() / 2]
                }
            }
            if nada == lama {
                break;
            }
        }
        if putaran < 2 {
            lebarkan_pita(nada, daerah, d.len(), (w, h));
        }
        let kunci: Vec<Option<(u32, i8)>> = (0..n)
            .map(|i| (daerah[i] > 0).then_some((daerah[i], nada[i])))
            .collect();
        let (g, luas) = gugus(&kunci, w, h);
        let mut suara: BTreeMap<u32, BTreeMap<i8, usize>> = BTreeMap::new();
        for i in (0..n).filter(|i| g[*i] > 0) {
            let min = ((d[daerah[i] as usize].luas as f64).sqrt() * 0.5).clamp(2., 7.) as usize;
            if luas[g[i] as usize] < min {
                let s = suara.entry(g[i]).or_default();
                for j in tetangga(i, w, h).filter(|j| sama(i, *j) && g[*j] != g[i]) {
                    *s.entry(nada[j]).or_default() += 1
                }
            }
        }
        let ganti: BTreeMap<u32, i8> = suara
            .into_iter()
            .filter_map(|(k, s)| Some((k, s.into_iter().max_by_key(|(t, n)| (*n, -t.abs()))?.0)))
            .collect();
        for i in 0..n {
            if let Some(t) = ganti.get(&g[i]) {
                nada[i] = *t
            }
        }
    }
}

/// Nada tengah yang kebanyakan hanya setipis satu piksel dilebarkan ke arah gelap.
fn lebarkan_pita(nada: &mut [i8], daerah: &[u32], banyak: usize, (w, h): (usize, usize)) {
    for t in [1i8, 0, -1] {
        let (mut isi, mut tipis) = (vec![0usize; banyak], vec![0usize; banyak]);
        for i in (0..w * h).filter(|i| daerah[*i] > 0 && nada[*i] == t) {
            let (x, y, k) = (i % w, i / w, daerah[i] as usize);
            isi[k] += 1;
            let di = |ok: bool, j: usize| (ok && daerah[j] == daerah[i]).then(|| nada[j]);
            let apit = |a: Option<i8>, b: Option<i8>| match (a, b) {
                (Some(a), Some(b)) => (a < t && b > t) || (a > t && b < t),
                _ => false,
            };
            let datar = apit(
                di(x > 0, i.saturating_sub(1)),
                di(x + 1 < w, (i + 1).min(w * h - 1)),
            );
            let tegak = apit(
                di(y > 0, i.saturating_sub(w)),
                di(y + 1 < h, (i + w).min(w * h - 1)),
            );
            tipis[k] += (datar || tegak) as usize;
        }
        let lama = nada.to_vec();
        for i in (0..w * h).filter(|i| daerah[*i] > 0 && lama[*i] == t - 1) {
            let k = daerah[i] as usize;
            if isi[k] >= 6
                && tipis[k] * 2 >= isi[k]
                && tetangga(i, w, h).any(|j| daerah[j] == daerah[i] && lama[j] == t)
            {
                nada[i] = t
            }
        }
    }
}

/// Bagian yang ada di arah cahaya menaungi bagian di bawahnya tepat di sambungannya.
fn sentuhan(
    nada: &mut [i8],
    bagian: &[u32],
    ukur: &BTreeMap<u32, Ukur>,
    (w, h): (usize, usize),
    (lx, ly): (f64, f64),
) {
    let besar = lx.abs().max(ly.abs());
    if besar < 0.15 {
        return;
    }
    let (sx, sy) = (
        if lx.abs() > 0.6 * besar {
            lx.signum() as i64
        } else {
            0
        },
        if ly.abs() > 0.6 * besar {
            ly.signum() as i64
        } else {
            0
        },
    );
    let di = |x: i64, y: i64| {
        if x < 0 || y < 0 || x >= w as i64 || y >= h as i64 {
            0
        } else {
            bagian[y as usize * w + x as usize]
        }
    };
    let asal = nada.to_vec();
    for i in (0..w * h).filter(|i| bagian[*i] > 0) {
        let (x, y) = ((i % w) as i64, (i / w) as i64);
        let q = &ukur[&bagian[i]];
        if q.tebal < 2 {
            continue;
        }
        let jauh = if q.tebal >= 8 { 2 } else { 1 };
        // dari atas lebih dulu; dari samping hanya kalau cahayanya memang miring
        let kena = (1..=jauh).any(|k| {
            let lain = |b: u32| b > 0 && b != bagian[i] && ukur[&b].tebal >= 2;
            (sy != 0 && lain(di(x, y + sy * k))) || (sx != 0 && sy == 0 && lain(di(x + sx * k, y)))
        });
        if kena {
            nada[i] = (asal[i] - 1).clamp(-2, -1)
        }
    }
}

/// Garis tepi berwarna: gelap di sisi bayangan, lebih ringan di sisi terang. Garis tinta yang sudah
/// ada diwarnai; kalau belum ada, garisnya ditambah di luar bentuk.
fn garis_pilihan(
    px: &mut [u8],
    nomor: &[u32],
    d: &[Daerah],
    jenis: &BTreeMap<Rgb, (Tangga, Lab)>,
    (w, h): (usize, usize),
    (lx, ly): (f64, f64),
) {
    let asal = px.to_vec();
    for i in 0..w * h {
        let k = nomor[i] as usize;
        let tinta = k > 0 && d[k].tinta;
        if k > 0 && !tinta {
            continue;
        }
        let (x, y) = ((i % w) as f64, (i / w) as f64);
        let (mut arah, mut pilih): ((f64, f64), BTreeMap<Rgb, usize>) = ((0., 0.), BTreeMap::new());
        let mut kosong = tinta && (i % w == 0 || i / w == 0 || i % w + 1 == w || i / w + 1 == h);
        for j in tetangga(i, w, h) {
            let m = nomor[j] as usize;
            if m == 0 {
                kosong = true;
            } else if !d[m].tinta {
                arah.0 += x - (j % w) as f64;
                arah.1 += y - (j / w) as f64;
                *pilih.entry(d[m].asal).or_default() += 1;
            }
        }
        let Some((c, _)) = pilih.into_iter().max_by_key(|(c, n)| (*n, *c)) else {
            continue;
        };
        let Some((tg, _)) = jenis.get(&c) else {
            continue;
        };
        // garis di dalam tetap gelap supaya bagiannya terpisah
        let disinari = kosong && arah.0 * lx + arah.1 * ly > 0.25;
        px[i * 4..i * 4 + 3].copy_from_slice(&tg.di(if disinari { -2 } else { -3 }));
        px[i * 4 + 3] = if tinta { asal[i * 4 + 3] } else { 255 };
    }
}

/// satu layer untuk `terapkan`
pub struct Lapis<'a> {
    pub cel: &'a mut Vec<u8>,
    pub teduh: Option<&'a Teduh>,
    pub tampak: bool,
}

/// Sinari semua layer di satu frame, dari yang paling bawah. Mengembalikan nomor layer yang
/// warnanya terlalu banyak untuk dibaca sebagai warna polos.
pub fn terapkan(
    lapis: &mut [Lapis],
    (w, h): (usize, usize),
    cahaya: (f64, f64),
    palet: Palet,
) -> Vec<usize> {
    let mut ramai = vec![];
    if lapis.iter().all(|l| l.teduh.is_none()) {
        return ramai;
    }
    let mut turun: BTreeMap<Rgb, Rgb> = BTreeMap::new();
    let mut dikenal = palet.warna.to_vec();
    if !palet.ketat {
        let isi = lapis.iter().filter(|l| l.teduh.is_some());
        let isi = isi.flat_map(|l| l.cel.as_chunks::<4>().0.iter());
        let isi: std::collections::BTreeSet<Rgb> = isi
            .filter(|p| p[3] > 0)
            .map(|p| [p[0], p[1], p[2]])
            .collect();
        if isi.len() <= 2 * MAKS_WARNA {
            dikenal.extend(isi)
        }
    }
    for (i, l) in lapis.iter_mut().enumerate() {
        let Some(t) = l.teduh else { continue };
        if l.cel.as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
            continue;
        }
        match sinari(l.cel, t, (w, h), cahaya, palet, &mut dikenal) {
            Some(h) => {
                *l.cel = h.piksel;
                for (k, v) in h.turun {
                    turun.entry(k).or_insert(v);
                }
            }
            None => ramai.push(i),
        }
    }
    let besar = cahaya.0.abs().max(cahaya.1.abs());
    if besar < 0.1 {
        return ramai;
    }
    // bayangan jatuh: menjauhi cahaya, sejauh kira-kira seperduapuluh gambar
    let jauh = ((w.min(h) as f64 / 20.).round() as i64).clamp(1, 4);
    let langkah: Vec<(i64, i64)> = (1..=jauh)
        .map(|k| {
            let k = k as f64 / besar;
            ((cahaya.0 * k).round() as i64, (cahaya.1 * k).round() as i64)
        })
        .collect();
    let mut sudah = vec![false; w * h];
    for a in (1..lapis.len()).rev() {
        if !lapis[a].tampak || !lapis[a].teduh.is_some_and(|t| t.jatuh) {
            continue;
        }
        let atas: Vec<bool> = (0..w * h).map(|i| lapis[a].cel[i * 4 + 3] > 0).collect();
        for i in (0..w * h).filter(|i| !atas[*i]) {
            let (x, y) = ((i % w) as i64, (i / w) as i64);
            let kena = langkah.iter().any(|(dx, dy)| {
                let (x, y) = (x + dx, y + dy);
                x >= 0
                    && y >= 0
                    && x < w as i64
                    && y < h as i64
                    && atas[y as usize * w + x as usize]
            });
            if !kena || sudah[i] {
                continue;
            }
            let bawah = (0..a)
                .rev()
                .find(|b| lapis[*b].tampak && lapis[*b].cel[i * 4 + 3] > 0);
            let Some(b) = bawah else { continue };
            sudah[i] = true;
            let c = rgb(lapis[b].cel, i);
            let gelap = *turun
                .entry(c)
                .or_insert_with(|| tangga(c, 1., palet).di(-1));
            lapis[b].cel[i * 4..i * 4 + 3].copy_from_slice(&gelap);
        }
    }
    ramai
}
