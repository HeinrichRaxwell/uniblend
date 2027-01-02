//! Gambar 2D langsung dari bentuk: ikon, tombol, tile, dan animasi frame demi frame,
//! dengan layer, palet, dan tag animasi. Koordinat piksel, (0,0) di kiri atas.
//! Masukannya sudah diperiksa `tabel`.
use crate::ase::Berkas;
use crate::cahaya;
use crate::gerak::{self, Aktif, Gerak};
use crate::rig2d::{self, Rig};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

const MAKS_KERJA: usize = 60_000_000;
/// piksel semua layer di semua frame
pub const MAKS_PIKSEL: usize = 8_388_608;
pub const MAKS_LAPIS: usize = 16;
const MAKS_TAG: usize = 16;
const MAKS_PALET: usize = 256;

#[derive(Clone, Copy, PartialEq)]
pub enum Campur {
    Normal,
    Kali,
    Layar,
    Tambah,
}
impl Campur {
    /// nomor blend mode di format .aseprite
    pub fn kode(self) -> u16 {
        match self {
            Campur::Normal => 0,
            Campur::Kali => 1,
            Campur::Layar => 2,
            Campur::Tambah => 16,
        }
    }
    pub fn nama(self) -> &'static str {
        match self {
            Campur::Normal => "normal",
            Campur::Kali => "multiply",
            Campur::Layar => "screen",
            Campur::Tambah => "add",
        }
    }
}

pub struct Layer {
    pub nama: String,
    pub pekat: u8,
    pub campur: Campur,
    pub tampak: bool,
    /// lukisan tangan dari file, bukan bentuk di resep
    pub tangan: bool,
    /// RGBA satu layer, per frame
    pub cel: Vec<Vec<u8>>,
}
pub struct Tag {
    pub nama: String,
    /// frame dari 0, termasuk keduanya
    pub dari: usize,
    pub sampai: usize,
    /// 0 maju, 1 mundur, 2 bolak-balik
    pub arah: u8,
}
pub struct Gambar {
    pub n: usize,
    /// lembar mendatar, semua layer tampak sudah digabung
    pub piksel: Vec<u8>,
    /// ukuran, layer, durasi, palet, dan tag
    pub isi: Berkas,
    /// palet ditulis di resep, bukan dikumpulkan dari warna yang dipakai
    pub palet_resep: bool,
    /// banyak warna berbeda di hasil
    pub warna: usize,
    /// piksel tanpa tetangga sama sekali
    pub yatim: usize,
    /// ada layer yang digerakkan dengan move= atau rig
    pub bergerak: bool,
    /// ada layer bersendi
    pub bersendi: bool,
    /// z-index tiap layer per frame dari rig; kosong kalau urutannya tidak pernah berubah
    pub urutan: Vec<Vec<i16>>,
}
/// untuk apa gambarnya dihitung
#[derive(Clone, Copy, PartialEq)]
pub enum Tujuan {
    /// PNG dan .aseprite
    Hasil,
    /// garis tepi selalu jadi layer sendiri
    Lapis,
    /// seperti Lapis, tapi `move=` belum diterapkan: pose asli untuk dilukis di editor
    Diam,
}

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
        asal: (i64, i64),
    },
}
enum Isi {
    Bentuk(Bentuk, Option<[u8; 3]>),
    /// piksel satu per satu
    Titik(Vec<(f64, f64)>, Option<[u8; 3]>),
    /// ember cat: daerah sewarna yang tersambung dengan titik ini
    Ember {
        x: i64,
        y: i64,
        /// x, y, w, h: cat tidak mengalir keluar dari kotak ini
        dalam: Option<[i64; 4]>,
        warna: Option<[u8; 3]>,
    },
    /// dua warna berselang-seling di dalam kotak
    Arsir {
        x: i64,
        y: i64,
        w: i64,
        h: i64,
        satu: Option<[u8; 3]>,
        dua: Option<[u8; 3]>,
        pekat: f64,
        acak: Option<u64>,
        asal: (i64, i64),
    },
    /// pola bahan; butuh arah cahaya dan palet, jadi dikerjakan di `gambar_untuk`
    Tekstur(crate::bahan2d::Tekstur),
}
struct Operasi {
    isi: Isi,
    lapis: usize,
    frame: Vec<usize>,
}
struct Atur {
    nama: String,
    pekat: u8,
    campur: Campur,
    tampak: bool,
    berkas: Option<String>,
    gerak: Vec<Gerak>,
    tumpu: Option<(i64, i64)>,
    teduh: Option<cahaya::Teduh>,
}

impl Atur {
    /// isinya dicetak dari benda 3D, bukan dari file
    fn dicetak(&self) -> bool {
        let b = self.berkas.as_deref();
        b.is_some_and(|b| b.starts_with(crate::cetak::TANDA))
    }
}

/// pengambil file lukisan tangan dari namanya
pub type Muat<'a> = dyn Fn(&str) -> Result<Berkas, String> + 'a;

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
        Bentuk::Bintik {
            peluang,
            seed,
            asal,
        } => {
            // acak tetap per piksel, jadi tile dan hasil ulangnya sama
            let (x, y) = (px.floor() as i64 - asal.0, py.floor() as i64 - asal.1);
            acak(x as u64, y as u64, *seed) < *peluang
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

/// acak tetap per piksel, jadi hasil ulangnya sama
fn acak(x: u64, y: u64, seed: u64) -> f64 {
    let mut h = x << 32 ^ y ^ seed.wrapping_mul(0x9E3779B97F4A7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D049BB133111EB);
    ((h ^ (h >> 31)) % 10_000) as f64 / 10_000.
}

type Kanvas = Vec<Option<[u8; 3]>>;

/// isi satu piksel logis (sampel x sampel titik di kanvas)
fn blok(k: &mut Kanvas, bw: usize, sampel: usize, x: usize, y: usize, c: Option<[u8; 3]>) {
    for sy in 0..sampel {
        for sx in 0..sampel {
            k[(y * sampel + sy) * bw + x * sampel + sx] = c
        }
    }
}

fn kerjakan(k: &mut Kanvas, isi: &Isi, w: usize, h: usize, sampel: usize) {
    let bw = w * sampel;
    match isi {
        Isi::Tekstur(_) => {}
        Isi::Bentuk(b, c) => {
            let (x0, y0, x1, y1) = batas(b, w as f64, h as f64);
            for y in y0 * sampel..y1 * sampel {
                for x in x0 * sampel..x1 * sampel {
                    let (px, py) = (
                        (x as f64 + 0.5) / sampel as f64,
                        (y as f64 + 0.5) / sampel as f64,
                    );
                    if kena(b, px, py) {
                        k[y * bw + x] = *c
                    }
                }
            }
        }
        Isi::Titik(p, c) => {
            for &(x, y) in p {
                if x >= 0. && y >= 0. && (x as usize) < w && (y as usize) < h {
                    blok(k, bw, sampel, x as usize, y as usize, *c)
                }
            }
        }
        Isi::Ember {
            x,
            y,
            dalam,
            warna: c,
        } => {
            // batas aliran dalam titik kanvas; tanpa `within=` seluruh gambar
            let [dx, dy, dw, dh] = dalam.unwrap_or([0, 0, w as i64, h as i64]);
            let jepit = |v: i64, m: usize| v.clamp(0, m as i64) as usize;
            let (x0, y0) = (jepit(dx, w), jepit(dy, h));
            let (x1, y1) = (jepit(dx + dw, w), jepit(dy + dh, h));
            if *x < 0 || *y < 0 {
                return;
            }
            let (x, y) = (jepit(*x, w), jepit(*y, h));
            if x < x0 || y < y0 || x >= x1 || y >= y1 {
                return;
            }
            let (x0, y0, x1, y1) = (x0 * sampel, y0 * sampel, x1 * sampel, y1 * sampel);
            let mulai = (y * sampel + sampel / 2) * bw + x * sampel + sampel / 2;
            let lama = k[mulai];
            if lama == *c {
                return;
            }
            let mut antre = vec![mulai];
            k[mulai] = *c;
            while let Some(i) = antre.pop() {
                let (x, y) = (i % bw, i / bw);
                let tetangga = [
                    (x > x0).then(|| i - 1),
                    (x + 1 < x1).then(|| i + 1),
                    (y > y0).then(|| i - bw),
                    (y + 1 < y1).then(|| i + bw),
                ];
                for j in tetangga.into_iter().flatten() {
                    if k[j] == lama {
                        k[j] = *c;
                        antre.push(j)
                    }
                }
            }
        }
        Isi::Arsir {
            x,
            y,
            w: lebar,
            h: tinggi,
            satu,
            dua,
            pekat,
            acak: seed,
            asal,
        } => {
            const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
            for py in (*y).max(0)..(y + tinggi).min(h as i64) {
                for px in (*x).max(0)..(x + lebar).min(w as i64) {
                    let (px, py) = (px as usize, py as usize);
                    let nilai = match seed {
                        Some(s) => {
                            acak((px as i64 - asal.0) as u64, (py as i64 - asal.1) as u64, *s)
                        }
                        None => {
                            let sel = |p: usize, a: i64| (p as i64 - a).rem_euclid(4) as usize;
                            (BAYER[sel(py, asal.1) * 4 + sel(px, asal.0)] as f64 + 0.5) / 16.
                        }
                    };
                    if nilai < *pekat {
                        blok(k, bw, sampel, px, py, *satu)
                    } else if dua.is_some() {
                        blok(k, bw, sampel, px, py, *dua)
                    }
                }
            }
        }
    }
}

/// titik kosong di dekat titik berisi
fn garis_tepi(isi: &[bool], bw: usize, bh: usize, sampel: usize) -> Vec<usize> {
    let mut o = vec![];
    for y in 0..bh {
        for x in 0..bw {
            let dekat = !isi[y * bw + x]
                && (1..=sampel).any(|d| {
                    (x >= d && isi[y * bw + x - d])
                        || (x + d < bw && isi[y * bw + x + d])
                        || (y >= d && isi[(y - d) * bw + x])
                        || (y + d < bh && isi[(y + d) * bw + x])
                });
            if dekat {
                o.push(y * bw + x)
            }
        }
    }
    o
}

fn perkecil(k: &Kanvas, w: usize, h: usize, sampel: usize) -> Vec<u8> {
    let bw = w * sampel;
    let mut o = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let (mut c, mut n) = ([0u32; 3], 0u32);
            for sy in 0..sampel {
                for sx in 0..sampel {
                    if let Some(p) = k[(y * sampel + sy) * bw + x * sampel + sx] {
                        (0..3).for_each(|i| c[i] += p[i] as u32);
                        n += 1
                    }
                }
            }
            if n > 0 {
                let i = (y * w + x) * 4;
                (0..3).for_each(|j| o[i + j] = (c[j] / n) as u8);
                o[i + 3] = (n * 255 / (sampel * sampel) as u32) as u8;
            }
        }
    }
    o
}

/// a * b / 255, dibulatkan
fn kali(a: u32, b: u32) -> u32 {
    let t = a * b + 128;
    ((t >> 8) + t) >> 8
}

/// tumpuk satu cel di atas hasil (RGBA tidak premultiplied)
fn tumpuk(bawah: &mut [u8], atas: &[u8], pekat: u8, campur: Campur) {
    for (b, a) in bawah
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(atas.as_chunks::<4>().0)
    {
        let sa = kali(a[3] as u32, pekat as u32);
        if sa == 0 {
            continue;
        }
        let ba = b[3] as u32;
        if ba == 0 {
            b.copy_from_slice(&[a[0], a[1], a[2], sa as u8]);
            continue;
        }
        let ra = sa + ba - kali(sa, ba);
        for i in 0..3 {
            let (bc, sc) = (b[i] as u32, a[i] as u32);
            let hasil = match campur {
                Campur::Normal => sc,
                Campur::Kali => kali(bc, sc),
                Campur::Layar => bc + sc - kali(bc, sc),
                Campur::Tambah => (bc + sc).min(255),
            };
            // mode campur hanya berlaku sebanyak latar di bawahnya ada
            let sumber = kali(255 - ba, sc) + kali(ba, hasil);
            b[i] = (bc as i32 + (sumber as i32 - bc as i32) * sa as i32 / ra as i32) as u8;
        }
        b[3] = ra as u8;
    }
}

/// gerak tiap layer dengan rentang frame dari tag-nya; juga peringatan untuk yang tidak berguna
fn rentang_gerak(
    lapis: &[Atur],
    tag: &[Tag],
    jumlah: usize,
    peringatan: &mut Vec<String>,
) -> Result<Vec<Vec<Aktif>>, String> {
    if jumlah < 2
        && let Some(l) = lapis.iter().find(|l| !l.gerak.is_empty())
    {
        return Err(format!(
            "layer '{}' bergerak, tapi gambarnya hanya satu frame. Tambah misalnya frames=4 ms=200 di baris art",
            l.nama
        ));
    }
    let satu = |l: &Atur, g: &Gerak, peringatan: &mut Vec<String>| {
        let (dari, sampai) = match &g.tag {
            None => (0, jumlah - 1),
            Some(n) => {
                let t = tag.iter().find(|t| t.nama == *n).ok_or_else(|| {
                    format!(
                        "layer '{}': tag '{n}' di move= tidak ada{}",
                        l.nama,
                        crate::tabel::saran(n, tag.iter().map(|t| t.nama.as_str()))
                    )
                })?;
                if t.dari == t.sampai {
                    peringatan.push(format!(
                        "layer '{}' diam di tag '{n}': tag itu hanya satu frame",
                        l.nama
                    ));
                    return Ok(None);
                }
                (t.dari, t.sampai)
            }
        };
        Ok(Some(Aktif {
            jenis: g.jenis,
            kuat: g.kuat,
            tunda: g.tunda,
            dari,
            sampai,
        }))
    };
    lapis
        .iter()
        .map(|l| {
            l.gerak
                .iter()
                .filter_map(|g| satu(l, g, peringatan).transpose())
                .collect()
        })
        .collect()
}

/// terapkan `shade=`; hasilnya juga ditulis ke kanvas bentuk, yang masih dipakai untuk garis tepi
fn sinari(
    pose: &mut [Vec<u8>],
    kanvas: &mut [Option<Kanvas>],
    lapis: &[Atur],
    ukuran: (usize, usize),
    sinar: (f64, f64),
    palet: &[[u8; 3]],
    ketat: bool,
) -> Vec<usize> {
    if lapis.iter().all(|l| l.teduh.is_none()) {
        return vec![];
    }
    let mut l: Vec<cahaya::Lapis> = pose
        .iter_mut()
        .zip(lapis)
        .map(|(cel, a)| cahaya::Lapis {
            cel,
            teduh: a.teduh.as_ref(),
            tampak: a.tampak && a.pekat > 0,
        })
        .collect();
    let palet = cahaya::Palet {
        warna: palet,
        ketat,
    };
    let ramai = cahaya::terapkan(&mut l, ukuran, sinar, palet);
    for (c, k) in pose.iter().zip(kanvas) {
        let Some(k) = k else { continue };
        for (k, p) in k.iter_mut().zip(c.as_chunks::<4>().0) {
            *k = (p[3] > 0).then_some([p[0], p[1], p[2]])
        }
    }
    ramai
}

/// Pose rig di satu frame, sesudah move= diterapkan. Mengembalikan geseran urutan layer.
fn berpose(
    rig: &Rig,
    f: usize,
    (w, h): (usize, usize),
    pose: &mut [Vec<u8>],
    kanvas: &mut [Option<Kanvas>],
    gerakan: &mut [gerak::Hasil],
) -> Vec<i64> {
    let mut cel: Vec<Vec<u8>> = pose
        .iter()
        .zip(gerakan.iter())
        .map(|(c, g)| match &g.peta {
            None => c.clone(),
            Some(p) => p
                .iter()
                .flat_map(|d| match usize::try_from(*d) {
                    Ok(d) => [c[d * 4], c[d * 4 + 1], c[d * 4 + 2], c[d * 4 + 3]],
                    Err(_) => [0; 4],
                })
                .collect(),
        })
        .collect();
    let Some(h) = rig.terapkan(f, (w, h), pose, &mut cel) else {
        return vec![0; pose.len()];
    };
    for (i, c) in cel.into_iter().enumerate() {
        gerakan[i].peta = None;
        gerakan[i].keluar |= h.keluar[i];
        if let Some(k) = &mut kanvas[i] {
            *k = c
                .as_chunks::<4>()
                .0
                .iter()
                .map(|p| (p[3] > 0).then_some([p[0], p[1], p[2]]))
                .collect()
        }
        pose[i] = c
    }
    h.urutan
}

/// `pisah_tepi`: garis tepi selalu jadi layer sendiri, untuk editor
pub fn gambar(teks: &str, muat: &Muat, pisah_tepi: bool) -> Result<Gambar, String> {
    let tujuan = if pisah_tepi {
        Tujuan::Lapis
    } else {
        Tujuan::Hasil
    };
    gambar_untuk(teks, muat, tujuan)
}

pub fn gambar_untuk(teks: &str, muat: &Muat, tujuan: Tujuan) -> Result<Gambar, String> {
    let (mut w, mut h, mut jumlah, mut tepi, mut halus) = (64usize, 64usize, 1usize, None, false);
    let mut ms = vec![100u16];
    let mut lapis = vec![Atur {
        nama: "dasar".into(),
        pekat: 255,
        campur: Campur::Normal,
        tampak: true,
        berkas: None,
        gerak: vec![],
        tumpu: None,
        teduh: None,
    }];
    let mut sinar = cahaya::ARAH_BAWAAN;
    let mut operasi: Vec<Operasi> = vec![];
    let mut tag: Vec<Tag> = vec![];
    let mut tag_ms: Vec<(usize, usize, u16)> = vec![];
    let (mut palet, mut ketat): (Vec<[u8; 3]>, bool) = (vec![], false);
    // warna yang dipakai, untuk palet ketat
    let mut dipakai: Vec<(usize, [u8; 3])> = vec![];
    for (no, baris) in teks.lines().enumerate() {
        let token: Vec<&str> = baris.split_whitespace().collect();
        let Some(perintah) = token.first() else {
            continue;
        };
        let k: BTreeMap<&str, &str> = token.iter().filter_map(|t| t.split_once('=')).collect();
        let n = |nama: &str, bawaan: &str| angka(k.get(nama).copied().unwrap_or(bawaan));
        let salah = |p: &str| format!("baris {}: {p}", no + 1);
        let nama = || token.get(1).filter(|t| !t.contains('=')).copied();
        let di = n("di", "0,0");
        // titik awal pola: pola yang bergantung posisi ikut bergeser bersama gambarnya
        let asal = n("asal", "0,0");
        let asal = (asal[0].floor() as i64, asal[1].floor() as i64);
        let mut cat = |kunci: &str| -> Result<Option<[u8; 3]>, String> {
            let s = k
                .get(kunci)
                .ok_or_else(|| salah(&format!("'{kunci}=' belum ada")))?;
            let c = warna(s);
            if let Some(c) = c {
                dipakai.push((no + 1, c));
            }
            Ok(c)
        };
        let isi = match *perintah {
            "gambar" => {
                let s = n("s", "64,64");
                (w, h) = (s[0] as usize, *s.get(1).unwrap_or(&s[0]) as usize);
                jumlah = n("frame", "1")[0] as usize;
                ms = n("ms", "100").iter().map(|x| *x as u16).collect();
                tepi = k.get("tepi").and_then(|s| warna(s));
                if let Some(c) = tepi {
                    dipakai.push((no + 1, c));
                }
                halus = n("halus", "0")[0] >= 1.;
                if k.contains_key("cahaya") {
                    let c = n("cahaya", "0,0");
                    sinar = (c[0], c[1]);
                }
                continue;
            }
            "palet" => {
                palet = k
                    .get("daftar")
                    .map_or(vec![], |s| s.split(',').filter_map(warna).collect());
                ketat = n("ketat", "0")[0] >= 1.;
                continue;
            }
            "lapis" => {
                let nama = nama().ok_or_else(|| salah("layer butuh nama"))?;
                if lapis[1..].iter().any(|l| l.nama == nama) || nama == "tepi" {
                    return Err(salah(&format!("nama layer '{nama}' sudah dipakai")));
                }
                lapis.push(Atur {
                    nama: nama.into(),
                    pekat: (n("pekat", "1")[0] * 255.).round() as u8,
                    campur: match k.get("campur").copied() {
                        Some("multiply") => Campur::Kali,
                        Some("screen") => Campur::Layar,
                        Some("add") => Campur::Tambah,
                        _ => Campur::Normal,
                    },
                    tampak: n("tampak", "1")[0] >= 1.,
                    berkas: crate::cetak::nama_semu(nama, &k, teks)
                        .map_err(|e| salah(&e))?
                        .or(k.get("berkas").map(|s| s.to_string())),
                    gerak: k
                        .get("gerak")
                        .map_or(Ok(vec![]), |s| gerak::baca(s))
                        .map_err(|e| salah(&e))?,
                    tumpu: k.contains_key("tumpu").then(|| {
                        let t = n("tumpu", "0,0");
                        (t[0] as i64, t[1] as i64)
                    }),
                    teduh: k
                        .get("bayang")
                        .map(|s| cahaya::baca(s))
                        .transpose()
                        .map_err(|e| salah(&e))?,
                });
                continue;
            }
            "tag" => {
                let nama = nama().ok_or_else(|| salah("tag butuh nama"))?;
                if tag.iter().any(|t| t.nama == nama) {
                    return Err(salah(&format!("nama tag '{nama}' sudah dipakai")));
                }
                let f = n("frame", "1");
                let (dari, sampai) = (f[0] as usize, *f.get(1).unwrap_or(&f[0]) as usize);
                if dari > sampai {
                    return Err(salah("frames di tag harus dari,sampai"));
                }
                if k.contains_key("ms") {
                    tag_ms.push((dari, sampai, n("ms", "100")[0] as u16));
                }
                tag.push(Tag {
                    nama: nama.into(),
                    dari: dari - 1,
                    sampai: sampai - 1,
                    arah: match k.get("arah").copied() {
                        Some("reverse") => 1,
                        Some("pingpong") => 2,
                        _ => 0,
                    },
                });
                continue;
            }
            "anim" => continue, // dibaca rig2d
            "kotak" => {
                let s = n("s", "8,8");
                let b = Bentuk::Kotak {
                    x: di[0],
                    y: di[1],
                    w: s[0],
                    h: *s.get(1).unwrap_or(&s[0]),
                    r: n("r", "0")[0],
                };
                Isi::Bentuk(b, cat("warna")?)
            }
            "bulat" => {
                let r = n("r", "8");
                let b = Bentuk::Bulat {
                    x: di[0],
                    y: di[1],
                    rx: r[0],
                    ry: *r.get(1).unwrap_or(&r[0]),
                };
                Isi::Bentuk(b, cat("warna")?)
            }
            "poli" => Isi::Bentuk(
                Bentuk::Poli(titik(k.get("p").ok_or_else(|| salah("'p=' belum ada"))?)),
                cat("warna")?,
            ),
            "garis" => Isi::Bentuk(
                Bentuk::Garis(
                    titik(k.get("p").ok_or_else(|| salah("'p=' belum ada"))?),
                    n("l", "2")[0],
                ),
                cat("warna")?,
            ),
            "bintik" => Isi::Bentuk(
                Bentuk::Bintik {
                    peluang: n("peluang", "0.1")[0],
                    seed: n("seed", "1")[0] as u64,
                    asal,
                },
                cat("warna")?,
            ),
            "titik" => Isi::Titik(
                titik(k.get("p").ok_or_else(|| salah("'p=' belum ada"))?),
                cat("warna")?,
            ),
            "ember" => {
                let dalam = n("dalam", "");
                if dalam.is_empty() && (di[0] < 0. || di[1] < 0.) {
                    return Err(salah("titik ember harus di dalam gambar"));
                }
                Isi::Ember {
                    x: di[0].floor() as i64,
                    y: di[1].floor() as i64,
                    dalam: (dalam.len() == 4).then(|| [0, 1, 2, 3].map(|i| dalam[i] as i64)),
                    warna: cat("warna")?,
                }
            }
            "arsir" => {
                let s = n("s", "8,8");
                Isi::Arsir {
                    x: di[0].floor() as i64,
                    y: di[1].floor() as i64,
                    w: s[0] as i64,
                    h: *s.get(1).unwrap_or(&s[0]) as i64,
                    satu: cat("warna")?,
                    dua: if k.contains_key("warna2") {
                        cat("warna2")?
                    } else {
                        None
                    },
                    pekat: n("peluang", "0.5")[0],
                    acak: (k.get("pola") == Some(&"random")).then(|| n("seed", "1")[0] as u64),
                    asal,
                }
            }
            "tekstur" => {
                let dua = |kunci: &str| {
                    k.contains_key(kunci).then(|| {
                        let a = n(kunci, "0");
                        (a[0], *a.get(1).unwrap_or(&a[0]))
                    })
                };
                let satu = |kunci: &str| k.contains_key(kunci).then(|| n(kunci, "0")[0]);
                Isi::Tekstur(crate::bahan2d::Tekstur {
                    bahan: k.get("jenis").unwrap_or(&"").to_string(),
                    warna: if k.contains_key("warna") {
                        cat("warna")?
                    } else {
                        None
                    },
                    jalur: k.get("p").map(|p| titik(p)),
                    lebar: n("l", "8")[0],
                    di: dua("di"),
                    ukuran: dua("s"),
                    sudut: satu("sudut"),
                    skala: satu("skala"),
                    benih: n("seed", "1")[0] as u64,
                })
            }
            x => return Err(salah(&format!("perintah '{x}' tidak dikenal"))),
        };
        if let Some(l) = lapis.last().filter(|l| l.berkas.is_some()) {
            return Err(salah(&format!(
                "layer '{}' berisi {}. Taruh bentuk di layer lain",
                l.nama,
                if l.dicetak() {
                    "benda 3D"
                } else {
                    "lukisan dari file"
                }
            )));
        }
        operasi.push(Operasi {
            isi,
            lapis: lapis.len() - 1,
            frame: k
                .get("frame")
                .map_or(vec![], |s| angka(s).iter().map(|x| *x as usize).collect()),
        });
    }
    if tag.is_empty() {
        let baris = teks.lines().filter(|b| b.starts_with("lapis "));
        let otomatis = crate::cetak::tag_otomatis(baris, jumlah);
        tag.extend(otomatis.into_iter().map(|t| Tag {
            nama: t.nama,
            dari: t.dari,
            sampai: t.sampai,
            arah: 0,
        }))
    }
    if operasi.is_empty() && lapis.iter().all(|l| l.berkas.is_none()) {
        return Err("gambar belum punya bentuk".into());
    }
    if ms.len() > 1 && ms.len() != jumlah {
        return Err(format!("ms berisi {} angka, frame ada {jumlah}", ms.len()));
    }
    if ketat {
        if palet.is_empty() {
            return Err("palet ketat butuh 'colors='".into());
        }
        if let Some((no, c)) = dipakai.iter().find(|(_, c)| !palet.contains(c)) {
            return Err(format!(
                "baris {no}: warna #{:02x}{:02x}{:02x} tidak ada di palet",
                c[0], c[1], c[2]
            ));
        }
        if halus
            || lapis
                .iter()
                .any(|l| l.pekat < 255 || l.campur != Campur::Normal)
        {
            return Err(
                "palet ketat tidak bisa dipakai dengan smooth, opacity, atau blend: ketiganya membuat warna baru"
                    .into(),
            );
        }
    }
    let bertekstur = operasi.iter().any(|o| matches!(o.isi, Isi::Tekstur(_)));
    if halus && (bertekstur || lapis.iter().any(|l| l.teduh.is_some())) {
        return Err("shade= dan texture hanya untuk pixel art: hapus smooth=1".into());
    }
    // layer bawaan dibuang kalau semua bentuk ada di layer bernama
    let geser = if lapis.len() > 1 && operasi.iter().all(|o| o.lapis > 0) {
        lapis.remove(0);
        1
    } else {
        if lapis[1..].iter().any(|l| l.nama == "dasar") {
            return Err("nama layer 'dasar' sudah dipakai bentuk di awal resep".into());
        }
        0
    };
    operasi.iter_mut().for_each(|o| o.lapis -= geser);
    if lapis.len() > MAKS_LAPIS {
        return Err(format!("paling banyak {MAKS_LAPIS} layer"));
    }
    if tag.len() > MAKS_TAG {
        return Err(format!("paling banyak {MAKS_TAG} tag"));
    }
    if palet.len() > MAKS_PALET {
        return Err(format!("palet paling banyak {MAKS_PALET} warna"));
    }
    if let Some(t) = tag.iter().find(|t| t.sampai >= jumlah) {
        return Err(format!(
            "tag '{}' memakai frame {}, gambar hanya punya {jumlah}",
            t.nama,
            t.sampai + 1
        ));
    }
    let sampel: usize = if halus { 4 } else { 1 };
    let kerja: usize = operasi
        .iter()
        .map(|o| match &o.isi {
            Isi::Bentuk(b, _) => {
                let (x0, y0, x1, y1) = batas(b, w as f64, h as f64);
                let titik = match b {
                    Bentuk::Poli(p) | Bentuk::Garis(p, _) => p.len(),
                    _ => 1,
                };
                x1.saturating_sub(x0) * y1.saturating_sub(y0) * titik.div_ceil(4)
            }
            Isi::Titik(p, _) => p.len(),
            Isi::Ember { .. } => w * h,
            Isi::Arsir { .. } => w * h,
            Isi::Tekstur(t) => w * h * (4 + t.jalur.as_ref().map_or(0, Vec::len)),
        })
        .sum::<usize>()
        .saturating_mul(jumlah * sampel * sampel);
    let mut peringatan = vec![];
    let bergerak = rentang_gerak(&lapis, &tag, jumlah, &mut peringatan)?;
    let nama: Vec<&str> = lapis.iter().map(|l| l.nama.as_str()).collect();
    let rig = Rig::baca(teks, &nama, &tag, jumlah, (w, h))?;
    if rig.is_some() && halus {
        return Err("rig butuh piksel tegas: hapus smooth=1 dari baris art".into());
    }
    let mut urutan: Vec<Vec<i64>> = vec![];
    if kerja > MAKS_KERJA || lapis.len() * jumlah * w * h > MAKS_PIKSEL {
        return Err(
            "gambar terlalu berat: kecilkan size, frames, layer, atau jumlah bentuk".into(),
        );
    }

    let mut berkas: BTreeMap<String, Berkas> = BTreeMap::new();
    for b in lapis.iter().filter_map(|l| l.berkas.as_ref()) {
        if !berkas.contains_key(b) {
            let isi = muat(b)?;
            if (isi.w, isi.h) != (w, h) {
                peringatan.push(format!(
                    "{b} berukuran {}x{}, gambar {w}x{h}: ditaruh dari kiri atas",
                    isi.w, isi.h
                ));
            }
            if isi.durasi.len() > jumlah {
                peringatan.push(format!(
                    "{b} punya {} frame, hanya {jumlah} yang dipakai",
                    isi.durasi.len()
                ));
            }
            berkas.insert(b.clone(), isi);
        }
    }

    let (bw, bh) = (w * sampel, h * sampel);
    // satu layer: garis tepi menyatu di layer itu. Lebih dari satu: layer sendiri di dasar
    let tepi_terpisah = tepi.is_some()
        && (tujuan != Tujuan::Hasil || lapis.len() > 1 || lapis.iter().any(|l| l.berkas.is_some()));
    let mut cel: Vec<Vec<Vec<u8>>> = lapis.iter().map(|_| vec![]).collect();
    let mut cel_tepi = vec![];
    // lukisan tangan satu layer di satu frame; frame yang belum dilukis tetap kosong
    let lukisan = |l: &Atur, b: &str, f: usize| -> Result<Vec<u8>, String> {
        let asal = &berkas[b];
        let layer = asal.lapis.iter().find(|x| x.nama == l.nama);
        let layer = layer.ok_or_else(|| format!("layer '{}' tidak ada di {b}", l.nama))?;
        let mut c = vec![0u8; w * h * 4];
        if let Some(s) = layer.cel.get(f) {
            let lebar = w.min(asal.w) * 4;
            for y in 0..h.min(asal.h) {
                c[y * w * 4..][..lebar].copy_from_slice(&s[y * asal.w * 4..][..lebar]);
            }
        }
        Ok(c)
    };
    let mut keluar: Vec<Vec<usize>> = lapis.iter().map(|_| vec![]).collect();
    let mut tanpa_mata = vec![false; lapis.len()];
    for f in 0..jumlah {
        // pose asli dulu: gerak satu layer bisa bergantung pada layer lain
        let mut kanvas: Vec<Option<Kanvas>> = vec![];
        let mut pose: Vec<Vec<u8>> = vec![];
        for (i, l) in lapis.iter().enumerate() {
            if let Some(b) = &l.berkas {
                let mut c = lukisan(l, b, f)?;
                if ketat {
                    let luar = c.as_chunks::<4>().0.iter();
                    let luar = luar
                        .filter(|p| p[3] > 0 && !palet.contains(&[p[0], p[1], p[2]]))
                        .count();
                    if luar > 0 {
                        peringatan.push(format!(
                            "layer '{}' frame {}: {luar} piksel di luar palet",
                            l.nama,
                            f + 1
                        ));
                    }
                }
                if tujuan == Tujuan::Diam {
                    cel[i].push(c.clone())
                }
                let bersendi = rig.as_ref().is_some_and(|r| r.lapis[i].ikut);
                if (bersendi || !bergerak[i].is_empty()) && !l.dicetak() {
                    let kosong =
                        |f: usize| lukisan(l, b, f).is_ok_and(|c| c.iter().all(|v| *v == 0));
                    // layer bersendi cukup dilukis sekali untuk semua frame
                    let sumber = if bersendi {
                        gerak::sumber_cel(&[Aktif::semua(jumlah)], f, kosong)
                    } else {
                        gerak::sumber_cel(&bergerak[i], f, kosong)
                    };
                    if sumber != f {
                        c = lukisan(l, b, sumber)?
                    }
                }
                kanvas.push(None);
                pose.push(c);
                continue;
            }
            let mut k: Kanvas = vec![None; bw * bh];
            for o in operasi
                .iter()
                .filter(|o| o.lapis == i && (o.frame.is_empty() || o.frame.contains(&(f + 1))))
            {
                if let Isi::Tekstur(t) = &o.isi {
                    let warna = &palet;
                    t.terapkan(&mut k, (w, h), sinar, cahaya::Palet { warna, ketat });
                }
                kerjakan(&mut k, &o.isi, w, h, sampel)
            }
            pose.push(perkecil(&k, w, h, sampel));
            kanvas.push(Some(k));
        }
        // bayangan melekat di pose asli, jadi ikut bergerak tanpa berkedip
        if tujuan != Tujuan::Diam {
            sinari(&mut pose, &mut kanvas, &lapis, (w, h), sinar, &palet, ketat)
                .into_iter()
                .filter(|i| f == 0 && *i < lapis.len())
                .for_each(|i| {
                    peringatan.push(format!(
                        "layer '{}' berwarna terlalu banyak untuk shade=. Pakai warna polos",
                        lapis[i].nama
                    ))
                });
        }
        let mut gerakan = if tujuan == Tujuan::Diam || bergerak.iter().all(Vec::is_empty) {
            lapis.iter().map(|_| gerak::Hasil::default()).collect()
        } else {
            let bagian: Vec<gerak::Bagian> = lapis
                .iter()
                .zip(&bergerak)
                .zip(&pose)
                .map(|((l, g), cel)| gerak::Bagian {
                    gerak: g,
                    tumpu: l.tumpu,
                    cel,
                })
                .collect();
            gerak::gerakkan(w, h, f, &bagian)
        };
        if let Some(r) = rig.as_ref().filter(|_| tujuan != Tujuan::Diam) {
            urutan.push(berpose(r, f, (w, h), &mut pose, &mut kanvas, &mut gerakan));
        }
        let mut gabungan = vec![false; if tepi_terpisah { bw * bh } else { 0 }];
        for (i, ((mut k, mut c), g)) in kanvas.into_iter().zip(pose).zip(gerakan).enumerate() {
            if g.keluar {
                keluar[i].push(f + 1)
            }
            tanpa_mata[i] |= g.tanpa_mata;
            if let Some(p) = &g.peta {
                let asal = std::mem::replace(&mut c, vec![0; w * h * 4]);
                for (ke, dari) in p.iter().enumerate().filter(|(_, d)| **d >= 0) {
                    c[ke * 4..][..4].copy_from_slice(&asal[*dari as usize * 4..][..4])
                }
                if let Some(k) = &mut k {
                    let asal = std::mem::replace(k, vec![None; bw * bh]);
                    for (ke, d) in k.iter_mut().enumerate() {
                        let (x, y) = (ke % bw, ke / bw);
                        let dari = p[y / sampel * w + x / sampel];
                        if dari >= 0 {
                            let dari = dari as usize;
                            *d = asal[(dari / w * sampel + y % sampel) * bw
                                + dari % w * sampel
                                + x % sampel]
                        }
                    }
                }
            }
            if tepi_terpisah {
                if lapis[i].tampak {
                    for (j, g) in gabungan.iter_mut().enumerate() {
                        *g |= match &k {
                            Some(k) => k[j].is_some(),
                            None => c[(j / bw / sampel * w + j % bw / sampel) * 4 + 3] > 0,
                        }
                    }
                }
            } else if let (Some(t), Some(k)) = (tepi, &mut k) {
                let isi: Vec<bool> = k.iter().map(Option::is_some).collect();
                for j in garis_tepi(&isi, bw, bh, sampel) {
                    k[j] = Some(t)
                }
                c = perkecil(k, w, h, sampel);
            }
            // di pose asli, cel lukisan sudah disimpan apa adanya
            if tujuan != Tujuan::Diam || k.is_some() {
                cel[i].push(c)
            }
        }
        if let (true, Some(t)) = (tepi_terpisah, tepi) {
            let mut k: Kanvas = vec![None; bw * bh];
            for j in garis_tepi(&gabungan, bw, bh, sampel) {
                k[j] = Some(t)
            }
            cel_tepi.push(perkecil(&k, w, h, sampel));
        }
    }
    for ((l, k), m) in lapis.iter().zip(&keluar).zip(tanpa_mata) {
        if let Some(f) = k.first() {
            peringatan.push(format!(
                "layer '{}' bergerak sampai keluar dari gambar di frame {f}. Kecilkan angka di move= atau anim, geser isinya, atau perbesar size",
                l.nama
            ))
        }
        if m {
            peringatan.push(format!(
                "layer '{}': tidak ada yang berbentuk mata untuk berkedip. Taruh mata di layer sendiri, tinggi minimal 2 piksel",
                l.nama
            ))
        }
    }
    let mut jadi: Vec<Layer> = lapis
        .into_iter()
        .zip(cel)
        .map(|(a, cel)| Layer {
            tangan: a.berkas.is_some() && !a.dicetak(),
            nama: a.nama,
            pekat: a.pekat,
            campur: a.campur,
            tampak: a.tampak,
            cel,
        })
        .collect();
    let polos = urutan.iter().flatten().all(|z| *z == 0);
    let susunan = |f: usize| match urutan.get(f).filter(|_| !polos) {
        Some(z) => rig2d::urutkan(z),
        None => (0..jadi.len()).collect(),
    };
    let susunan: Vec<Vec<usize>> = (0..jumlah).map(susunan).collect();
    if tepi_terpisah {
        jadi.insert(
            0,
            Layer {
                nama: "tepi".into(),
                pekat: 255,
                campur: Campur::Normal,
                tampak: true,
                tangan: false,
                cel: cel_tepi,
            },
        );
    }

    let mut piksel = vec![0u8; w * jumlah * h * 4];
    let mut warna_hasil: BTreeSet<[u8; 4]> = BTreeSet::new();
    let mut yatim = 0;
    for f in 0..jumlah {
        let mut satu = vec![0u8; w * h * 4];
        // garis tepi selalu paling bawah
        let isi = susunan[f].iter().map(|i| &jadi[i + tepi_terpisah as usize]);
        let tepi = jadi.iter().take(tepi_terpisah as usize);
        for l in tepi.chain(isi).filter(|l| l.tampak) {
            tumpuk(&mut satu, &l.cel[f], l.pekat, l.campur);
        }
        for y in 0..h {
            let o = (y * w * jumlah + f * w) * 4;
            piksel[o..o + w * 4].copy_from_slice(&satu[y * w * 4..(y + 1) * w * 4]);
            for x in 0..w {
                let p = &satu[(y * w + x) * 4..][..4];
                if p[3] == 0 {
                    continue;
                }
                warna_hasil.insert([p[0], p[1], p[2], p[3]]);
                let sendiri = (y.saturating_sub(1)..(y + 2).min(h)).all(|ny| {
                    (x.saturating_sub(1)..(x + 2).min(w))
                        .all(|nx| (nx, ny) == (x, y) || satu[(ny * w + nx) * 4 + 3] == 0)
                });
                yatim += sendiri as usize;
            }
        }
    }
    let warna = warna_hasil.len();
    // tanpa palet dari resep: isi dengan warna yang dipakai, kalau muat
    let palet_resep = !palet.is_empty();
    if palet.is_empty() {
        let pakai: BTreeSet<[u8; 3]> = warna_hasil.iter().map(|c| [c[0], c[1], c[2]]).collect();
        if pakai.len() <= MAKS_PALET {
            palet = pakai.into_iter().collect();
        }
    }
    let mut durasi: Vec<u16> = (0..jumlah).map(|i| ms[i.min(ms.len() - 1)]).collect();
    for (dari, sampai, ms) in tag_ms {
        durasi[dari - 1..sampai].iter_mut().for_each(|d| *d = ms);
    }
    let bergerak = rig.is_some() || bergerak.iter().any(|g| !g.is_empty());
    let urutan = if polos {
        vec![]
    } else {
        let tepi = vec![0i16; tepi_terpisah as usize];
        let satu = |z: &Vec<i64>| {
            let z = z
                .iter()
                .enumerate()
                .map(|(i, z)| rig2d::jepit(i, *z) as i16);
            tepi.iter().copied().chain(z).collect()
        };
        urutan.iter().map(satu).collect()
    };
    Ok(Gambar {
        bersendi: rig.is_some(),
        urutan,
        bergerak,
        n: jumlah,
        piksel,
        isi: Berkas {
            w,
            h,
            durasi,
            palet,
            lapis: jadi,
            tag,
            peringatan,
        },
        palet_resep,
        warna,
        yatim,
    })
}

pub const ARAH: [&str; 3] = ["forward", "reverse", "pingpong"];

/// keterangan untuk mesin game: posisi dan durasi frame, tag, dan layer
pub fn keterangan(g: &Gambar, png: &str) -> String {
    let (jumlah, g) = (g.n, &g.isi);
    json!({
        "image": png,
        "width": g.w,
        "height": g.h,
        "frames": (0..jumlah).map(|f| json!({"x": f * g.w, "y": 0, "w": g.w, "h": g.h, "ms": g.durasi[f]})).collect::<Vec<_>>(),
        "tags": g.tag.iter().map(|t| json!({"name": t.nama, "from": t.dari, "to": t.sampai, "direction": ARAH[t.arah as usize]})).collect::<Vec<_>>(),
        "layers": g.lapis.iter().map(|l| json!({"name": l.nama, "opacity": l.pekat, "blend": l.campur.nama(), "visible": l.tampak})).collect::<Vec<_>>(),
    })
    .to_string()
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
