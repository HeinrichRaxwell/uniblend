//! Tileset dari resep: satu atau dua bahan kecil menjadi 47 ubin (atau 16) yang semuanya bersambung.
//!
//! Kenapa pasti bersambung: bentuk tepi bukan gambar per ubin, tapi satu fungsi `tepi` dari posisi
//! piksel dan delapan tetangga. Lebar tepi di sisi utara hanya bergantung pada x, di sisi barat hanya
//! pada y, keduanya berulang tiap satu ubin. Jadi dua ubin yang berbagi garis batas menghitung tepi
//! dengan angka yang sama. Variasi hanya boleh mengubah bagian yang jauh dari garis batas.
pub(crate) mod bahan;
mod keluar;

pub use bahan::TEKSTUR;
use bahan::{Bahan, Motif, Rgb, acak};
pub use keluar::{hasilkan, peta_contoh, tres};
use std::collections::BTreeMap;

/// urutan bit tetangga, searah jarum jam dari utara
pub const ARAH: [(i32, i32); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];
const N: usize = 0;
const E: usize = 1;
const S: usize = 2;
const W: usize = 3;

/// pengambil aset 2D lain di proyek dari namanya
pub type Ambil<'a> = dyn Fn(&str) -> Result<crate::seni::Gambar, String> + 'a;

pub struct Ubin {
    pub nama: String,
    nama_medan: String,
    pub s: i32,
    /// hanya empat sisi yang dilihat; sudut selalu dianggap kosong (jalan, pagar, pipa)
    pub enam_belas: bool,
    pub variasi: usize,
    dasar: Option<Bahan>,
    medan: Bahan,
    tudung: Option<Bahan>,
    /// lebar tepi per sisi, per variasi, per piksel di sepanjang sisi
    lebar: [Vec<Vec<f64>>; 4],
    lebar_tudung: Vec<Vec<f64>>,
    bulat: f64,
    kilau: i32,
    bayang: i32,
    pub peringatan: Vec<String>,
}

/// jarak ke tepi terdekat (negatif = di luar medan) dan arah ke luar
struct Tepi {
    jarak: f64,
    nx: f64,
    ny: f64,
    /// sisa tebal tudung di piksel ini; negatif = di bawah tudung
    tudung: f64,
}

/// sejauh mana topeng melewati ubin; lebih lebar dari bayangan terpanjang (8)
const PINGGIR: i32 = 10;
struct Topeng {
    l: i32,
    isi: Vec<bool>,
}
impl Topeng {
    fn di(&self, x: i32, y: i32) -> bool {
        self.isi[((y + PINGGIR) * self.l + x + PINGGIR) as usize]
    }
}

/// bit sudut hanya berarti kalau kedua sisi di sebelahnya terisi: 256 kemungkinan menjadi 47
pub fn ringkas(m: u8, enam_belas: bool) -> u8 {
    let mut o = m & 0b0101_0101;
    if !enam_belas {
        for i in [1, 3, 5, 7] {
            let dua = 1 << (i - 1) | 1 << ((i + 1) % 8);
            if m & dua == dua {
                o |= m & 1 << i
            }
        }
    }
    o
}

/// bagi 0..s menjadi potongan selebar `lo` sampai `hi`
fn bagi(s: i32, (lo, hi): (i32, i32), seed: u64) -> Vec<(i32, i32)> {
    let (mut o, mut x) = (vec![], 0);
    while x < s {
        let sisa = s - x;
        let mut l = lo + (acak(x, 1, 0, seed) * (hi - lo + 1) as f64) as i32;
        if sisa - l < lo {
            l = if sisa <= hi || sisa < 2 * lo {
                sisa
            } else {
                sisa - lo
            }
        }
        o.push((x, l));
        x += l
    }
    o
}

/// lebar tepi sepanjang satu sisi. Potongan pertama dan terakhir sama untuk semua variasi
fn profil(gaya: &str, s: i32, variasi: usize, dalam: f64, min: f64, seed: u64) -> Vec<Vec<f64>> {
    let besar = s as f64 / 16.;
    let selang = match gaya {
        "grass" => (2, (3. * besar).round().clamp(3., 7.) as i32),
        _ => (2, (4. * besar).round().clamp(3., 9.) as i32),
    };
    let bersama = bagi(s, selang, seed);
    let batas = (s / 6).max(2);
    let kepala = bersama.iter().take_while(|p| p.0 < batas).count();
    let ekor = bersama
        .iter()
        .rposition(|p| p.0 + p.1 <= s - batas)
        .map_or(0, |i| i + 1)
        .max(kepala);
    (0..variasi as u64)
        .map(|v| {
            let mut o = vec![dalam; s as usize];
            if gaya == "soft" {
                let n = (s / 4).max(3);
                for (i, t) in o.iter_mut().enumerate() {
                    let x = (i as f64 + 0.5) * n as f64 / s as f64;
                    let simpul = |k: i32| {
                        let k = k.rem_euclid(n);
                        let w = if k == 0 { 0 } else { v as i32 };
                        acak(k, 7, w, seed)
                    };
                    let u = x.fract();
                    let u = u * u * (3. - 2. * u);
                    let d = simpul(x as i32) * (1. - u) + simpul(x as i32 + 1) * u;
                    *t = dalam - (dalam - min) * 0.7 * d;
                }
                return o;
            }
            if gaya == "straight" {
                return o;
            }
            let mut p: Vec<(i32, i32, u64)> = bersama.iter().map(|p| (p.0, p.1, 0)).collect();
            if v > 0 && ekor > kepala {
                let (a, b) = (bersama[kepala].0, bersama[ekor - 1].0 + bersama[ekor - 1].1);
                let tengah = bagi(b - a, selang, seed ^ (v << 20));
                p.splice(kepala..ekor, tengah.iter().map(|q| (q.0 + a, q.1, v)));
            }
            let banyak = p.len();
            for (k, (x, l, v)) in p.into_iter().enumerate() {
                let r = acak(x, 2, v as i32, seed);
                let puncak = acak(x, 3, v as i32, seed);
                for i in 0..l {
                    let t = &mut o[(x + i) as usize];
                    *t = if gaya == "grass" {
                        // helai: runcing di puncak, celahnya kembali ke lebar penuh
                        let tinggi = (dalam - min) * (0.45 + 0.55 * r);
                        let c = (0.5 + puncak * (l - 1) as f64).floor().min(l as f64 - 1.);
                        let jauh = (i as f64 - c).abs() / (l as f64 * 0.75);
                        dalam - tinggi * (1. - jauh).max(0.)
                    } else if k == 0 || k == banyak - 1 {
                        // batu: nilai di garis batas sama dari kedua arah
                        (dalam + min) / 2.
                    } else {
                        min + (dalam - min) * r
                    }
                }
            }
            o
        })
        .collect()
}

impl Ubin {
    fn lebar(&self, sisi: usize, v: usize, u: i32) -> f64 {
        self.lebar[sisi][v][u.rem_euclid(self.s) as usize]
    }
    /// lebar tepi tepat di garis batas, sama untuk semua variasi
    fn ujung(&self, sisi: usize) -> f64 {
        (self.lebar(sisi, 0, 0) + self.lebar(sisi, 0, -1)) / 2.
    }

    /// Tepi medan di piksel (x,y) sebuah ubin. Koordinat boleh sedikit keluar ubin: hasilnya adalah
    /// perkiraan ubin ini tentang piksel tetangganya, yang dipakai bayangan dan uji sambungan.
    fn tepi(&self, x: i32, y: i32, m: u8, v: usize) -> Tepi {
        let s = self.s as f64;
        let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
        let ada = |i: usize| m >> i & 1 == 1;
        let mut t = Tepi {
            jarak: s,
            nx: 0.,
            ny: 0.,
            tudung: -s,
        };
        let sisi: [Option<f64>; 4] = [
            (!ada(0)).then(|| py - self.lebar(N, v, x)),
            (!ada(2)).then(|| s - px - self.lebar(E, v, y)),
            (!ada(4)).then(|| s - py - self.lebar(S, v, x)),
            (!ada(6)).then(|| px - self.lebar(W, v, y)),
        ];
        const LUAR: [(f64, f64); 4] = [(0., -1.), (1., 0.), (0., 1.), (-1., 0.)];
        for (d, n) in sisi.iter().zip(LUAR) {
            if let Some(d) = d
                && *d < t.jarak
            {
                (t.jarak, t.nx, t.ny) = (*d, n.0, n.1)
            }
        }
        if let Some(d) = sisi[N] {
            t.tudung = self.tebal_tudung(v, x) - d
        }
        let r = self.bulat;
        for (a, b, bit) in [(N, E, 1), (S, E, 3), (S, W, 5), (N, W, 7)] {
            let (ka, kb) = (LUAR[a], LUAR[b]);
            match (sisi[a], sisi[b]) {
                // sudut luar: dibulatkan
                (Some(da), Some(db)) if da < r && db < r => {
                    let (qa, qb) = (r - da, r - db);
                    let h = qa.hypot(qb).max(1e-9);
                    if r - h < t.jarak {
                        t.jarak = r - h;
                        (t.nx, t.ny) = ((kb.0 * qb) / h, (ka.1 * qa) / h)
                    }
                }
                // sudut dalam: seperempat lingkaran yang menyambung tepi kedua tetangga
                (None, None) if !ada(bit) => {
                    let dx = if kb.0 > 0. { s - px } else { px };
                    let dy = if ka.1 > 0. { s - py } else { py };
                    // di luar ubin, tepi berlanjut lurus di sel tetangga
                    let (jx, jy) = (dx.max(0.), dy.max(0.));
                    let h = jx.hypot(jy).max(1e-9);
                    let sudut = jy.atan2(jx) / std::f64::consts::FRAC_PI_2;
                    let lebar = if dy < 0. {
                        self.lebar(b, v, y)
                    } else if dx < 0. {
                        self.lebar(a, v, x)
                    } else {
                        self.ujung(b) * (1. - sudut) + self.ujung(a) * sudut
                    };
                    if h - lebar < t.jarak {
                        t.jarak = h - lebar;
                        (t.nx, t.ny) = (kb.0 * jx / h, ka.1 * jy / h)
                    }
                    if a == N && self.tudung.is_some() {
                        let penuh = (self.tebal_tudung(0, 0) + self.tebal_tudung(0, -1)) / 2.;
                        t.tudung = t
                            .tudung
                            .max(penuh * (sudut * std::f64::consts::FRAC_PI_2).sin() - (h - lebar))
                    }
                }
                _ => {}
            }
        }
        t
    }
    fn tebal_tudung(&self, v: usize, x: i32) -> f64 {
        self.lebar_tudung
            .get(v)
            .map_or(-1., |l| l[x.rem_euclid(self.s) as usize])
    }

    /// Piksel mana yang tertutup medan, termasuk sedikit di luar ubin. Piksel yang berdiri sendiri
    /// (ujung helai selebar satu piksel) diratakan dengan sekitarnya.
    fn topeng(&self, m: u8, v: usize) -> Topeng {
        let l = self.s + 2 * PINGGIR;
        let mentah: Vec<bool> = (0..l * l)
            .map(|i| self.tepi(i % l - PINGGIR, i / l - PINGGIR, m, v).jarak >= 0.)
            .collect();
        let mut isi = mentah.clone();
        for y in 1..l - 1 {
            for x in 1..l - 1 {
                let i = (y * l + x) as usize;
                let l = l as usize;
                if [i - 1, i + 1, i - l, i + l]
                    .iter()
                    .all(|j| mentah[*j] != mentah[i])
                {
                    isi[i] = !mentah[i]
                }
            }
        }
        Topeng { l, isi }
    }
    /// bayangan jatuh ke bawah dan sedikit ke kanan
    fn dibayangi(&self, t: &Topeng, x: i32, y: i32) -> bool {
        (1..=self.bayang).any(|k| t.di(x, y - k))
            || (1..self.bayang).any(|k| t.di(x - 1, y - k + 1))
    }

    /// Satu piksel ubin medan dengan tetangga `m`.
    fn piksel(&self, topeng: &Topeng, x: i32, y: i32, m: u8, v: usize) -> [u8; 4] {
        let t = self.tepi(x, y, m, v);
        if !topeng.di(x, y) {
            let Some(d) = &self.dasar else { return [0; 4] };
            let bebas = |q: &Motif| {
                q.titik
                    .iter()
                    .all(|p| !topeng.di(p.0, p.1) && !self.dibayangi(topeng, p.0, p.1))
            };
            let i = d.nomor(x, y, v, bebas);
            let gelap = self.dibayangi(topeng, x, y);
            return pekat(if gelap { d.gelap[i] } else { d.warna[i] });
        }
        let cahaya = -(0.35 * t.nx + 0.94 * t.ny);
        let kilau = |b: &Bahan| -> Option<Rgb> {
            if t.jarak >= self.kilau as f64 {
                return None;
            }
            let luar = t.jarak < 1.;
            match cahaya {
                c if c > 0.3 => Some(b.tangga[if luar { 4 } else { 3 }]),
                c if c < -0.5 => Some(b.tangga[if luar { 0 } else { 1 }]),
                _ => luar.then(|| b.tangga[1]),
            }
        };
        if let Some(b) = &self.tudung {
            if t.tudung >= 0. {
                if let Some(c) = kilau(b) {
                    return pekat(c);
                }
                if t.tudung < 1. && self.kilau > 0 {
                    return pekat(b.tangga[1]);
                }
                return pekat(b.warna[b.nomor(x, y, v, |_| false)]);
            }
            if t.tudung >= -self.bayang as f64 {
                return pekat(self.medan.gelap[self.medan.nomor(x, y, v, |_| false)]);
            }
        }
        if let Some(c) = kilau(&self.medan) {
            return pekat(c);
        }
        let bebas = |q: &Motif| {
            q.titik.iter().all(|p| {
                let t = self.tepi(p.0, p.1, m, v);
                t.jarak >= self.kilau as f64 + 1. && t.tudung < -self.bayang as f64 - 1.
            })
        };
        pekat(self.medan.warna[self.medan.nomor(x, y, v, bebas)])
    }

    pub fn punya_dasar(&self) -> bool {
        self.dasar.is_some()
    }
    pub fn punya_tudung(&self) -> bool {
        self.tudung.is_some()
    }
    /// Tebal tepi rata-rata per sisi (atas, kanan, bawah, kiri) kalau medannya benda padat, yaitu
    /// tampak samping: bertudung dan tanpa dasar. Medan tampak atas bisa diinjak, jadi tidak padat.
    pub fn padat(&self) -> Option<[i32; 4]> {
        (self.punya_tudung() && !self.punya_dasar()).then(|| {
            std::array::from_fn(|sisi| {
                let mut l: Vec<f64> = self.lebar[sisi].iter().flatten().copied().collect();
                l.sort_by(f64::total_cmp);
                l[l.len() / 2].round() as i32
            })
        })
    }
    /// RGBA satu ubin medan
    pub fn ubin(&self, m: u8, v: usize) -> Vec<[u8; 4]> {
        let m = ringkas(m, self.enam_belas);
        let t = self.topeng(m, v);
        (0..self.s * self.s)
            .map(|i| self.piksel(&t, i % self.s, i / self.s, m, v))
            .collect()
    }
    /// RGBA ubin dasar, atau kosong kalau resep tidak punya `base`
    pub fn ubin_dasar(&self, v: usize) -> Vec<[u8; 4]> {
        (0..self.s * self.s)
            .map(|i| {
                self.dasar.as_ref().map_or([0; 4], |d| {
                    pekat(d.warna[d.nomor(i % self.s, i / self.s, v, |_| true)])
                })
            })
            .collect()
    }
}

fn pekat(c: Rgb) -> [u8; 4] {
    [c[0], c[1], c[2], 255]
}

fn warna(s: &str) -> Option<Rgb> {
    let b = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
    Some([b(1)?, b(3)?, b(5)?])
}

/// `teks`: resep seragam dari `tabel`
pub fn baca(teks: &str, ambil: &Ambil) -> Result<Ubin, String> {
    type Baris<'a> = (usize, &'a str, BTreeMap<&'a str, &'a str>);
    let mut kepala: Option<Baris> = None;
    let mut lapis: BTreeMap<&str, Baris> = BTreeMap::new();
    for (i, b) in teks.lines().enumerate() {
        let w: Vec<&str> = b.split_whitespace().collect();
        let Some(p) = w.first() else { continue };
        let k: BTreeMap<&str, &str> = w.iter().filter_map(|t| t.split_once('=')).collect();
        let nama = w.get(1).filter(|t| !t.contains('=')).copied();
        let nama = nama.ok_or_else(|| format!("baris {}: '{p}' butuh nama", i + 1))?;
        if w.len() != k.len() + 2 {
            return Err(format!(
                "baris {}: hanya satu nama, sisanya kunci=nilai",
                i + 1
            ));
        }
        let baris = (i + 1, nama, k);
        let ganda = if *p == "ubin" {
            kepala.replace(baris).is_some()
        } else {
            lapis.insert(p, baris).is_some()
        };
        if ganda {
            return Err(format!(
                "baris {}: satu tileset hanya punya satu '{p}'. Buat tileset lain untuk medan lain",
                i + 1
            ));
        }
    }
    let (_, nama, kepala) = kepala.ok_or("baris pertama harus 'tileset nama'")?;
    let medan = lapis
        .get("medan")
        .ok_or("tileset butuh satu baris 'terrain'")?;
    let angka = |k: &BTreeMap<&str, &str>, n: &str, bawaan: f64| {
        k.get(n).and_then(|v| v.parse().ok()).unwrap_or(bawaan)
    };
    let s = angka(&kepala, "s", 16.) as i32;
    let variasi = angka(&kepala, "variasi", 3.) as usize;
    let seed = angka(&kepala, "seed", 1.) as u64;
    let mut peringatan = vec![];
    let mut bahan = |p: &str, urut: u64| -> Result<Option<Bahan>, String> {
        let Some((no, _, k)) = lapis.get(p) else {
            return Ok(None);
        };
        let salah = |e: String| format!("baris {no}: {e}");
        let daftar: Vec<Rgb> = k
            .get("warna")
            .map_or(vec![], |w| w.split(',').filter_map(warna).collect());
        if daftar.len() > 5 {
            return Err(salah("color paling banyak 5, dari gelap ke terang".into()));
        }
        if let Some(a) = k.get("dari") {
            if k.contains_key("tekstur") || k.contains_key("rinci") {
                return Err(salah("pilih salah satu: from atau texture/detail".into()));
            }
            let g = ambil(a).map_err(salah)?;
            let jahit = angka(k, "jahit", 0.) >= 1.;
            return Bahan::dari_gambar(&g, a, s, jahit, &daftar, &mut peringatan)
                .map(Some)
                .map_err(salah);
        }
        if k.contains_key("jahit") {
            return Err(salah("mend hanya untuk bahan dari aset (from)".into()));
        }
        if daftar.is_empty() {
            return Err(salah("butuh color=#rrggbb atau from=nama_aset".into()));
        }
        Ok(Some(Bahan::prosedural(
            &daftar,
            k.get("tekstur").copied().unwrap_or("flat"),
            angka(k, "rinci", 0.5),
            s,
            variasi,
            seed.wrapping_mul(31).wrapping_add(urut),
        )))
    };
    let (b_dasar, b_medan, b_tudung) =
        (bahan("dasar", 1)?, bahan("medan", 2)?, bahan("tudung", 3)?);
    let b_medan = b_medan.ok_or("tileset butuh satu baris 'terrain'")?;

    let (no, nama_medan, k) = medan;
    let gaya = k.get("tepi").copied().unwrap_or("soft");
    let dalam = angka(k, "dalam", (s as f64 / 4.).round());
    if dalam > (s / 3) as f64 {
        return Err(format!(
            "baris {no}: depth paling besar {} untuk size={s}",
            s / 3
        ));
    }
    let bayang = angka(k, "bayang", if b_dasar.is_some() { 2. } else { 0. });
    let bayang = bayang.min(dalam);
    let bulat = angka(k, "bulat", (s as f64 * 0.375).round());
    if bulat > (s / 2) as f64 {
        return Err(format!(
            "baris {no}: round paling besar {} untuk size={s}",
            s / 2
        ));
    }
    let kilau = angka(k, "kilau", if s >= 32 { 2. } else { 1. });
    let min = dalam.min(1.);
    let buat = |sisi: u64, gaya: &str, dalam: f64, min: f64| {
        profil(
            gaya,
            s,
            variasi,
            dalam,
            min.min(dalam),
            seed.wrapping_mul(97).wrapping_add(sisi),
        )
    };
    // rumput: helai panjang hanya menggantung di bawah; samping lebih tenang
    let samping = if gaya == "grass" {
        (dalam - 2.).max(min)
    } else {
        min
    };
    let mut lebar = [
        buat(
            0,
            gaya,
            dalam,
            if gaya == "grass" { dalam * 0.4 } else { min },
        ),
        buat(1, gaya, dalam, samping.max(bayang.min(2.))),
        buat(2, gaya, dalam, min.max(bayang)),
        buat(3, gaya, dalam, samping),
    ];
    let mut lebar_tudung = vec![];
    if let Some((no, _, k)) = lapis.get("tudung") {
        let gaya = k.get("tepi").copied().unwrap_or("grass");
        let dalam = angka(k, "dalam", (s as f64 / 3.).round());
        if dalam > (s / 2) as f64 {
            return Err(format!(
                "baris {no}: depth paling besar {} untuk size={s}",
                s / 2
            ));
        }
        // permukaan pijakan hampir rata, ujung bawah tudung yang bergerigi
        lebar[N] = buat(0, gaya, 2f64.min(dalam), 1.);
        let p = buat(9, gaya, dalam, dalam * 0.35);
        lebar_tudung = p
            .into_iter()
            .map(|l| l.iter().map(|t| dalam * 1.35 - t).collect())
            .collect();
    }
    Ok(Ubin {
        nama: nama.into(),
        nama_medan: nama_medan.to_string(),
        s,
        enam_belas: kepala.get("isi") == Some(&"16"),
        variasi,
        dasar: b_dasar,
        medan: b_medan,
        tudung: b_tudung,
        lebar,
        lebar_tudung,
        bulat,
        kilau: kilau as i32,
        bayang: bayang as i32,
        peringatan,
    })
}

#[cfg(test)]
mod uji;
