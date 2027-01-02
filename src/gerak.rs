//! Gerak layer: satu gambar diam jadi hidup di beberapa frame, tanpa mengubah gambarnya.
//! Yang dihitung hanya peta "piksel hasil diambil dari piksel asal mana", jadi tidak pernah ada
//! warna baru atau piksel setengah. Semuanya bilangan bulat: `studio/gerak.js` menghitung hal
//! yang sama di editor dan harus sama persis. Ubah keduanya bersamaan, lalu jalankan
//! `node tests/gerak.mjs`.
use crate::tabel::saran;

/// Urutannya juga urutan penerapan: bagian kecil dulu, perpindahan seluruh badan terakhir.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Jenis {
    Kedip,
    Ayun,
    Lambai,
    Kibar,
    Napas,
    Lompat,
    Langkah,
    Apung,
    Getar,
}
use Jenis::*;
impl Jenis {
    /// punya titik yang diam, jadi `anchor=` berarti; yang lain berpijak di dasar badannya
    pub fn bertumpu(self) -> bool {
        matches!(self, Ayun | Lambai | Kibar)
    }
}

/// (jenis, Indonesia, Inggris, kekuatan bawaan)
const NAMA: [(Jenis, &str, &str, i64); 9] = [
    (Kedip, "kedip", "blink", 1),
    (Ayun, "ayun", "swing", 3),
    (Lambai, "lambai", "sway", 2),
    (Kibar, "kibar", "wave", 2),
    (Napas, "napas", "breathe", 1),
    (Lompat, "lompat", "hop", 5),
    (Langkah, "langkah", "bob", 1),
    (Apung, "apung", "float", 2),
    (Getar, "getar", "shake", 2),
];
const MAKS_GERAK: usize = 4;

#[derive(Clone, PartialEq, Debug)]
pub struct Gerak {
    pub jenis: Jenis,
    /// piksel; untuk kedip banyaknya frame tertutup
    pub kuat: i64,
    /// terlambat sekian frame
    pub tunda: i64,
    pub tag: Option<String>,
}

/// `jenis,kuat,tunda@tag;jenis,...`
pub fn baca(s: &str) -> Result<Vec<Gerak>, String> {
    let mut o: Vec<Gerak> = vec![];
    for satu in s.split(';') {
        let (isi, tag) = match satu.split_once('@') {
            Some((_, "")) => return Err(format!("nama tag sesudah @ kosong di '{satu}'")),
            Some((i, t)) => (i, Some(t.to_string())),
            None => (satu, None),
        };
        let b: Vec<&str> = isi.split(',').collect();
        let (jenis, _, _, bawaan) = NAMA
            .iter()
            .find(|n| n.1 == b[0] || n.2 == b[0])
            .ok_or_else(|| {
                let en: Vec<&str> = NAMA.iter().map(|n| n.2).collect();
                format!(
                    "gerak '{}' tidak ada, yang ada: {}{}",
                    b[0],
                    en.join(", "),
                    saran(b[0], NAMA.iter().flat_map(|n| [n.2, n.1]))
                )
            })?;
        if b.len() > 3 {
            return Err(format!("'{isi}' harus jenis,kekuatan,tunda"));
        }
        let bulat = |i: usize, lo: i64, hi: i64, bawaan: i64, apa: &str| match b.get(i) {
            None => Ok(bawaan),
            Some(v) => v
                .parse::<i64>()
                .ok()
                .filter(|x| (lo..=hi).contains(x))
                .ok_or_else(|| format!("{apa} '{v}' harus bilangan bulat {lo} sampai {hi}")),
        };
        let g = Gerak {
            jenis: *jenis,
            kuat: bulat(1, 1, 32, *bawaan, "kekuatan")?,
            tunda: bulat(2, 0, 31, 0, "tunda")?,
            tag,
        };
        if o.iter().any(|x| x.jenis == g.jenis && x.tag == g.tag) {
            return Err(format!("gerak '{}' ditulis dua kali", b[0]));
        }
        o.push(g);
    }
    if o.len() > MAKS_GERAK {
        return Err(format!("paling banyak {MAKS_GERAK} gerak per layer"));
    }
    o.sort_by_key(|g| g.jenis);
    Ok(o)
}

/// gerak yang rentang framenya sudah pasti
#[derive(Clone, PartialEq, Debug)]
pub struct Aktif {
    pub jenis: Jenis,
    pub kuat: i64,
    pub tunda: i64,
    /// frame dari 0, termasuk keduanya; selalu lebih dari satu frame
    pub dari: usize,
    pub sampai: usize,
}
impl Aktif {
    /// penanda "semua frame" untuk `sumber_cel`
    pub fn semua(jumlah: usize) -> Self {
        Aktif {
            jenis: Apung,
            kuat: 0,
            tunda: 0,
            dari: 0,
            sampai: jumlah - 1,
        }
    }
    fn berlaku(&self, f: usize) -> bool {
        (self.dari..=self.sampai).contains(&f)
    }
}

/// Lukisan tangan yang bergerak cukup dilukis sekali: frame kosong memakai lukisan sebelumnya
/// di rentang geraknya, atau yang sesudahnya kalau sebelumnya tidak ada.
pub fn sumber_cel(gerak: &[Aktif], f: usize, kosong: impl Fn(usize) -> bool) -> usize {
    let Some(g) = gerak.iter().find(|g| g.berlaku(f)) else {
        return f;
    };
    (g.dari..=f)
        .rev()
        .chain(f + 1..=g.sampai)
        .find(|i| !kosong(*i))
        .unwrap_or(f)
}

/// satu layer di satu frame, sebelum bergerak
pub struct Bagian<'a> {
    pub gerak: &'a [Aktif],
    pub tumpu: Option<(i64, i64)>,
    pub cel: &'a [u8],
}
/// hasil untuk satu layer
#[derive(Default)]
pub struct Hasil {
    /// untuk tiap piksel hasil: nomor piksel asal, atau -1. None = tidak bergerak di frame ini
    pub peta: Option<Vec<i32>>,
    /// ada bagian yang keluar dari gambar
    pub keluar: bool,
    /// diminta berkedip, tapi tidak ada yang berbentuk mata
    pub tanpa_mata: bool,
}

/// a / b dibulatkan, tengah menjauhi nol; b > 0
fn bagi(a: i64, b: i64) -> i64 {
    a.signum() * ((2 * a.abs() + b) / (2 * b))
}
/// sinus satu putaran untuk fase a/b, -1024..1024 (pendekatan Bhaskara)
fn sinus(a: i64, b: i64) -> i64 {
    let p = 2 * a.rem_euclid(b);
    let (tanda, p) = if p < b { (1, p) } else { (-1, p - b) };
    let k = p * (b - p);
    tanda * bagi(16 * 1024 * k, 5 * b * b - 4 * k)
}
/// pelan, cepat, pelan: 0 di awal putaran, `kuat` di tengahnya
fn naik(kuat: i64, t: i64, n: i64) -> i64 {
    // satu piksel hanya punya dua keadaan; digeser setengah frame supaya sama lamanya
    let (a, b) = if kuat == 1 && n >= 3 {
        (2 * t + 1, 2 * n)
    } else {
        (t, n)
    };
    bagi(kuat * (1024 - sinus(4 * a + b, 4 * b)), 2048)
}

type Kotak = (i64, i64, i64, i64);

/// Layer dengan gerak yang sama persis bergerak sebagai satu badan: kotak dan tempat
/// meregangnya dihitung dari semuanya.
struct Badan<'a> {
    cel: Vec<&'a [u8]>,
    w: i64,
    h: i64,
}
impl Badan<'_> {
    fn kotak(&self) -> Option<Kotak> {
        let mut k: Option<Kotak> = None;
        for c in &self.cel {
            for (i, _) in c
                .as_chunks::<4>()
                .0
                .iter()
                .enumerate()
                .filter(|(_, p)| p[3] > 0)
            {
                let (x, y) = (i as i64 % self.w, i as i64 / self.w);
                let b = k.unwrap_or((x, y, x, y));
                k = Some((b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y)))
            }
        }
        k
    }
    fn beda(c: &[u8], a: i64, b: i64) -> i64 {
        let (a, b) = (&c[a as usize * 4..][..4], &c[b as usize * 4..][..4]);
        (a != b && (a[3] > 0 || b[3] > 0)) as i64
    }
    /// Seberapa kentara kalau baris y digandakan atau dibuang: bedanya dengan baris berikutnya,
    /// dan terutama banyaknya rincian yang dilewatinya. Mata dan mulut jadi terhindar.
    fn harga_baris(&self, y: i64, ke: i64) -> i64 {
        let (w, z) = (self.w, y + ke);
        let mut o = 0;
        for c in &self.cel {
            for x in 0..w {
                if z >= 0 && z < self.h {
                    o += Self::beda(c, y * w + x, z * w + x)
                }
                if x + 1 < w {
                    o += 3 * Self::beda(c, y * w + x, y * w + x + 1)
                }
            }
        }
        o
    }
    fn harga_kolom(&self, x: i64, ke: i64) -> i64 {
        let (w, z) = (self.w, x + ke);
        let mut o = 0;
        for c in &self.cel {
            for y in 0..self.h {
                if z >= 0 && z < w {
                    o += Self::beda(c, y * w + x, y * w + z)
                }
                if y + 1 < self.h {
                    o += 3 * Self::beda(c, y * w + x, (y + 1) * w + x)
                }
            }
        }
        o
    }
}

/// `k` tempat meregang di antara `m` calon: satu di tiap bagian yang sama besar, dipilih yang
/// paling tidak kentara
fn jahitan(m: i64, k: i64, harga: impl Fn(i64) -> i64) -> Vec<i64> {
    let k = k.min(m).max(0);
    (0..k)
        .filter_map(|j| {
            let (a, b) = (j * m / k, (j + 1) * m / k);
            (a..b).min_by_key(|r| (harga(*r), (2 * r - a - b + 1).abs(), *r))
        })
        .collect()
}

/// satu sumbu: tiap tujuan diambil dari asal mana
struct Sumbu {
    asal: Vec<i32>,
    /// asal yang seharusnya tampil tapi jatuh di luar
    keluar: Vec<bool>,
}
impl Sumbu {
    fn geser(n: i64, d: i64) -> Self {
        Sumbu {
            asal: (0..n)
                .map(|i| {
                    if (0..n).contains(&(i - d)) {
                        (i - d) as i32
                    } else {
                        -1
                    }
                })
                .collect(),
            keluar: (0..n).map(|i| !(0..n).contains(&(i + d))).collect(),
        }
    }
    /// Susun ulang dari `mulai` ke arah `ke` (1 atau -1) menjauhi titik tumpu; tiap asal dipakai
    /// `salin` kali. Yang di sisi lain tetap di tempatnya.
    fn susun(&mut self, mulai: i64, ke: i64, salin: impl Fn(i64) -> i64) {
        let n = self.asal.len() as i64;
        let mut i = mulai;
        while i >= 0 && i < n {
            self.asal[i as usize] = -1;
            i += ke
        }
        let (mut asal, mut tuju) = (mulai, mulai);
        while asal >= 0 && asal < n {
            for _ in 0..salin(asal) {
                match self.asal.get_mut(tuju as usize) {
                    Some(t) => *t = asal as i32,
                    None => self.keluar[asal as usize] = true,
                }
                tuju += ke
            }
            asal += ke
        }
    }
    /// sesudah disusun, geser semuanya sejauh d
    fn lalu_geser(&mut self, d: i64) {
        let n = self.asal.len() as i64;
        let lama = std::mem::replace(&mut self.asal, vec![-1; n as usize]);
        for (i, a) in lama.into_iter().enumerate().filter(|(_, a)| *a >= 0) {
            match i as i64 + d {
                t if (0..n).contains(&t) => self.asal[t as usize] = a,
                _ => self.keluar[a as usize] = true,
            }
        }
    }
}

enum Langkahnya {
    /// baris dan kolom terpisah
    Pisah(Sumbu, Sumbu),
    /// tiap baris hasil digeser mendatar
    Baris(Sumbu, Vec<i64>),
    /// tiap kolom hasil digeser tegak
    Kolom(Sumbu, Vec<i64>),
}

/// Geseran tiap baris, dihitung dari titik tumpu ke luar. Dua baris bertetangga paling banyak
/// selisih satu piksel, supaya batang setipis satu piksel tidak putus.
fn lentur(n: i64, tumpu: i64, sisi: [bool; 2], geser: impl Fn(i64) -> i64) -> Vec<i64> {
    let mut o = vec![0; n as usize];
    for (ke, _) in [-1, 1].into_iter().zip(sisi).filter(|s| s.1) {
        let (mut lalu, mut i) = (0, tumpu + ke);
        while i >= 0 && i < n {
            lalu = geser(i - tumpu).clamp(lalu - 1, lalu + 1);
            o[i as usize] = lalu;
            i += ke
        }
    }
    o
}

fn langkah(g: &Aktif, tumpu: Option<(i64, i64)>, b: &Badan, f: usize) -> Option<Langkahnya> {
    let (w, h) = (b.w, b.h);
    let n = (g.sampai - g.dari + 1) as i64;
    let t = (f as i64 - g.dari as i64 - g.tunda).rem_euclid(n);
    let a = g.kuat;
    let pindah = |dx, dy| Some(Langkahnya::Pisah(Sumbu::geser(w, dx), Sumbu::geser(h, dy)));
    let (x0, y0, x1, y1) = b.kotak()?;
    let tumpu = tumpu.map(|(x, y)| (x.clamp(0, w - 1), y.clamp(0, h - 1)));
    match g.jenis {
        Kedip => None,
        Apung => pindah(0, -naik(a, t, n)),
        Langkah => {
            // dua kali turun per putaran: sekali untuk tiap kaki
            let (t, n) = if n >= 4 { (2 * t, n) } else { (t, n) };
            let naiknya = if a == 1 && n >= 6 {
                bagi(1024 - sinus(4 * (t + 1) + n, 4 * n), 2048)
            } else {
                bagi(a * (1024 - sinus(4 * t + n, 4 * n)), 2048)
            };
            pindah(0, a - naiknya)
        }
        Getar => {
            let d = bagi(a * (n - 1 - t), n - 1);
            pindah(if t % 2 == 0 { d } else { -d }, 0)
        }
        Napas => {
            let ty = y1;
            // dada mengembang dulu, kepala menyusul
            let susul = (n / 6).max(1);
            let dada = naik(a, t, n);
            let kepala = naik(a, (t - susul).rem_euclid(n), n);
            let m = ty - y0 - 1;
            let harga = |r: i64| b.harga_baris(r, 1);
            let bawah = jahitan(m - m / 2, a, |i| harga(ty - 1 - i));
            let atas = jahitan(m / 2, a, |i| harga(y0 + 1 + i));
            let beda = kepala - dada;
            let mut s = Sumbu::geser(h, 0);
            s.susun(ty, -1, |r| {
                let di = |l: &[i64], k: i64, dari: &dyn Fn(i64) -> i64| {
                    l.iter().take(k.max(0) as usize).any(|i| dari(*i) == r)
                };
                1 + di(&bawah, dada, &|i| ty - 1 - i) as i64
                    + di(&atas, beda, &|i| y0 + 1 + i) as i64
                    - di(&atas, -beda, &|i| y0 + 1 + i) as i64
            });
            Some(Langkahnya::Pisah(Sumbu::geser(w, 0), s))
        }
        Lompat => {
            let (ty, tengah) = (y1, x0 + x1);
            let (tinggi, lebar) = ((ty - y0 + 1).max(1), x1 - x0 + 1);
            let q = ((a + 1) / 3).max(1).min(((tinggi + 3) / 7).max(1));
            // jongkok, terbang, mendarat, kembali tegak
            let tanah = bagi(n, 4).max(1);
            // frame di udara ganjil, supaya puncaknya satu frame
            let tanah = tanah + (n - tanah + 1) % 2;
            let udara = n - tanah;
            let (naiknya, regang) = if t == 0 {
                (0, if tanah == 1 { -q } else { -((q + 1) / 2) })
            } else if t <= udara {
                let m = udara + 1;
                (
                    bagi(4 * a * t * (m - t), m * m),
                    bagi(q * (2 * t - m).abs(), m),
                )
            } else {
                match t - udara {
                    1 => (0, -q),
                    2 => (0, -(q / 2)),
                    _ => (0, 0),
                }
            };
            let m = (ty - y0 - 1).max(0);
            let baris = jahitan(m, regang.abs(), |i| b.harga_baris(y0 + 1 + i, 1));
            // isinya tetap: yang memendek juga melebar
            let pasang = bagi(lebar * baris.len() as i64, 2 * tinggi);
            let (kiri, kanan) = ((tengah - 1).div_euclid(2), tengah.div_euclid(2) + 1);
            let m = (kiri - x0).min(x1 - kanan).max(0);
            let kolom = jahitan(m, pasang, |i| {
                b.harga_kolom(kiri - i, -1) + b.harga_kolom(kanan + i, 1)
            });
            let arah = regang.signum();
            let mut sy = Sumbu::geser(h, 0);
            sy.susun(ty, -1, |r| 1 + arah * baris.contains(&(r - y0 - 1)) as i64);
            sy.lalu_geser(-naiknya);
            let mut sx = Sumbu::geser(w, 0);
            sx.susun(kiri, -1, |r| 1 - arah * kolom.contains(&(kiri - r)) as i64);
            sx.susun(kanan, 1, |r| 1 - arah * kolom.contains(&(r - kanan)) as i64);
            Some(Langkahnya::Pisah(sx, sy))
        }
        Lambai => {
            let ty = tumpu.map_or(y1, |p| p.1);
            let p = (ty - y0).max(y1 - ty).max(1);
            // ujungnya paling jauh dan paling terlambat; seperempat terluar bergerak utuh, jadi
            // kepala bunga dan pucuk daun tidak miring
            let p = p - p / 4;
            let d = lentur(h, ty, [true, tumpu.is_some()], |k| {
                let k = k.abs().min(p);
                bagi(
                    a * k * (k + p) * sinus(6 * t * p - n * k, 6 * n * p),
                    2048 * p * p,
                )
            });
            Some(Langkahnya::Baris(Sumbu::geser(h, 0), d))
        }
        Kibar => {
            let tx = tumpu.map_or(x0, |p| p.0);
            let p = (tx - x0).max(x1 - tx).max(1);
            let p = p - p / 6;
            let d = lentur(w, tx, [tumpu.is_some(), true], |k| {
                let k = k.abs().min(p);
                -bagi(
                    a * p.min(2 * k) * sinus(4 * t * p - 3 * n * k, 4 * n * p),
                    1024 * p,
                )
            });
            Some(Langkahnya::Kolom(Sumbu::geser(w, 0), d))
        }
        Ayun => {
            let (tx, ty) = tumpu.unwrap_or(((x0 + x1).div_euclid(2), y0));
            let tegak = (ty - y0).max(y1 - ty);
            let datar = (tx - x0).max(x1 - tx);
            let s = sinus(t, n);
            // bagian yang memanjang ke samping mengayun naik-turun
            let miring = datar > tegak;
            let (p, pusat, batas) = if miring {
                (datar, tx, w)
            } else {
                (tegak, ty, h)
            };
            let p = p.max(1);
            let ujung = bagi(a * s, 1024);
            // ayunan lebar jadi lebih pendek seperti berputar sungguhan; langkah biasa tidak,
            // supaya kaki tetap menapak
            let pendek = (ujung * ujung / (4 * p)).min(p / 4);
            let (lo, hi) = if miring { (x0, x1) } else { (y0, y1) };
            let harga = |r: i64, ke: i64| {
                if miring {
                    b.harga_kolom(r, ke)
                } else {
                    b.harga_baris(r, ke)
                }
            };
            let mut sumbu = Sumbu::geser(batas, 0);
            for ke in [-1, 1] {
                let panjang = if ke < 0 { pusat - lo } else { hi - pusat };
                let buang = jahitan(panjang - 1, pendek * panjang.max(0) / p, |i| {
                    harga(pusat + ke * (i + 1), ke)
                });
                sumbu.susun(pusat + ke, ke, |r| {
                    1 - buang.contains(&((r - pusat) * ke - 1)) as i64
                })
            }
            let p = p - pendek;
            let d = lentur(batas, pusat, [true, true], |k| bagi(a * s * k, 1024 * p));
            Some(if miring {
                Langkahnya::Kolom(sumbu, d)
            } else {
                Langkahnya::Baris(sumbu, d)
            })
        }
    }
}

/// Tutup tiap gumpalan yang berbentuk mata menjadi satu garis berwarna tergelapnya.
/// None kalau tidak ada yang berbentuk mata.
fn kedip(g: &Aktif, c: &[u8], w: i64, h: i64, f: usize, peta: &mut [i32]) -> Option<()> {
    let n = (g.sampai - g.dari + 1) as i64;
    let t = (f as i64 - g.dari as i64 - g.tunda).rem_euclid(n);
    let tutup = g.kuat.min(n - 1);
    let setengah = n >= 6 && t == n - tutup - 1;
    let rapat = t >= n - tutup;
    let isi = |i: i64| c[i as usize * 4 + 3] > 0;
    let gelap = |i: i64| {
        let p = &c[i as usize * 4..][..3];
        299 * p[0] as i64 + 587 * p[1] as i64 + 114 * p[2] as i64
    };
    let mut sudah = vec![false; (w * h) as usize];
    let (mut ada, mut garis, mut hapus) = (None, vec![], vec![]);
    for mulai in 0..w * h {
        if !isi(mulai) || sudah[mulai as usize] {
            continue;
        }
        sudah[mulai as usize] = true;
        let (mut gumpal, mut ke) = (vec![mulai], 0);
        while ke < gumpal.len() {
            let (x, y) = (gumpal[ke] % w, gumpal[ke] / w);
            ke += 1;
            for ny in (y - 1).max(0)..=(y + 1).min(h - 1) {
                for nx in (x - 1).max(0)..=(x + 1).min(w - 1) {
                    let j = ny * w + nx;
                    if isi(j) && !sudah[j as usize] {
                        sudah[j as usize] = true;
                        gumpal.push(j)
                    }
                }
            }
        }
        let x0 = gumpal.iter().map(|i| i % w).min()?;
        let x1 = gumpal.iter().map(|i| i % w).max()?;
        let y0 = gumpal.iter().map(|i| i / w).min()?;
        let y1 = gumpal.iter().map(|i| i / w).max()?;
        let (l, p) = (x1 - x0 + 1, y1 - y0 + 1);
        // mulut lebih lebar, badan lebih besar
        if p < 2 || 3 * p < 2 * l || 3 * p > h {
            continue;
        }
        ada = Some(());
        let baris = match (rapat, setengah && p >= 4) {
            (true, _) => y0 + 2 * p / 3,
            (_, true) => y0 + p / 2,
            _ => continue,
        };
        hapus.extend(gumpal.iter().filter(|i| rapat || *i / w < baris));
        for x in x0..=x1 {
            let kolom = gumpal.iter().filter(|i| *i % w == x);
            if let Some(i) = kolom.min_by_key(|i| (gelap(**i), **i)) {
                garis.push((baris * w + x, *i))
            }
        }
    }
    hapus.into_iter().for_each(|i: i64| peta[i as usize] = -1);
    garis
        .into_iter()
        .for_each(|(ke, dari)| peta[ke as usize] = dari as i32);
    ada
}

/// gerak semua layer di satu frame
pub fn gerakkan(w: usize, h: usize, f: usize, lapis: &[Bagian]) -> Vec<Hasil> {
    let (w, h) = (w as i64, h as i64);
    let mut jadi: Vec<(&Aktif, Option<(i64, i64)>, Option<Langkahnya>)> = vec![];
    lapis
        .iter()
        .map(|l| {
            let mut o = Hasil::default();
            for g in l.gerak.iter().filter(|g| g.berlaku(f)) {
                let tumpu = l.tumpu.filter(|_| g.jenis.bertumpu());
                let mut kini = o
                    .peta
                    .take()
                    .unwrap_or_else(|| (0..(w * h) as i32).collect());
                if g.jenis == Kedip {
                    o.tanpa_mata = kedip(g, l.cel, w, h, f, &mut kini).is_none();
                    o.peta = Some(kini);
                    continue;
                }
                let ke = jadi.iter().position(|j| j.0 == g && j.1 == tumpu);
                let ke = ke.unwrap_or_else(|| {
                    let sama = |x: &&Bagian| {
                        x.gerak.contains(g) && (x.tumpu == l.tumpu || !g.jenis.bertumpu())
                    };
                    let b = Badan {
                        cel: lapis.iter().filter(sama).map(|x| x.cel).collect(),
                        w,
                        h,
                    };
                    jadi.push((g, tumpu, langkah(g, tumpu, &b, f)));
                    jadi.len() - 1
                });
                o.peta = Some(match &jadi[ke].2 {
                    None => kini,
                    Some(s) => terapkan(s, &kini, l.cel, w, h, &mut o.keluar),
                });
            }
            o
        })
        .collect()
}

fn terapkan(
    s: &Langkahnya,
    kini: &[i32],
    cel: &[u8],
    w: i64,
    h: i64,
    keluar: &mut bool,
) -> Vec<i32> {
    let di = |x: i64, y: i64| {
        if x >= 0 && y >= 0 && x < w && y < h {
            kini[(y * w + x) as usize]
        } else {
            -1
        }
    };
    let isi = |x: i64, y: i64| {
        let i = di(x, y);
        i >= 0 && cel[i as usize * 4 + 3] > 0
    };
    let tiap = |asal: &dyn Fn(usize, usize) -> i32| {
        let mut o = Vec::with_capacity(kini.len());
        for y in 0..h as usize {
            for x in 0..w as usize {
                o.push(asal(x, y))
            }
        }
        o
    };
    match s {
        Langkahnya::Pisah(sx, sy) => {
            *keluar |= (0..w * h).any(|i| {
                (sx.keluar[(i % w) as usize] || sy.keluar[(i / w) as usize]) && isi(i % w, i / w)
            });
            tiap(&|x, y| di(sx.asal[x] as i64, sy.asal[y] as i64))
        }
        Langkahnya::Baris(sy, d) => {
            *keluar |= (0..w * h).any(|i| {
                let t = i % w + d[(i / w) as usize];
                (t < 0 || t >= w) && isi(i % w, sy.asal[(i / w) as usize] as i64)
            });
            tiap(&|x, y| di(x as i64 - d[y], sy.asal[y] as i64))
        }
        Langkahnya::Kolom(sx, d) => {
            *keluar |= (0..w * h).any(|i| {
                let t = i / w + d[(i % w) as usize];
                (t < 0 || t >= h) && isi(sx.asal[(i % w) as usize] as i64, i / w)
            });
            tiap(&|x, y| di(sx.asal[x] as i64, y as i64 - d[x]))
        }
    }
}
