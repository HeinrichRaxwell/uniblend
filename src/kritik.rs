//! Kritik terukur untuk gambar 2D: apa yang salah, seberapa parah, di mana, dan ubah apa di
//! resep. Lebih baik diam daripada salah menuduh: satu alarm palsu membuat semuanya diabaikan.
//! Karena itu hampir semua pemeriksaan punya syarat kedua yang mengecualikan gaya yang sah.
use crate::gaya::Gaya;
use crate::oklab;
use crate::peta::{self, Bahan, KOSONG, Kotak, Niat, Peta, tetangga};
use crate::seni::{self, Gambar};
use crate::tabel::{self, Macam};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Berat {
    Rendah,
    Sedang,
    Tinggi,
}
impl Berat {
    fn nama(self) -> &'static str {
        ["rendah", "sedang", "tinggi"][self as usize]
    }
    fn inggris(self) -> &'static str {
        ["low", "medium", "high"][self as usize]
    }
}

#[derive(Debug, Clone)]
pub struct Temuan {
    /// tetap antar versi, jadi boleh dipakai program lain
    pub kode: &'static str,
    pub berat: Berat,
    /// nilai yang diukur; satuannya ada di `pesan`
    pub nilai: f64,
    pub pesan: String,
    pub saran: String,
    /// mulai dari 1 seperti `frames=` di resep; 0 = seluruh gambar
    pub frame: usize,
    /// untuk musik: `x` = bar dan `y` = langkah, mulai dari 1; 0 = seluruh jalur
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
    pub lapis: Option<String>,
}

impl Temuan {
    pub(crate) fn baru(
        kode: &'static str,
        berat: Berat,
        nilai: f64,
        pesan: String,
        saran: String,
    ) -> Self {
        Temuan {
            kode,
            berat,
            nilai,
            pesan,
            saran,
            frame: 0,
            x: 0,
            y: 0,
            w: 0,
            h: 0,
            lapis: None,
        }
    }
    fn di(mut self, f: usize, k: &Kotak) -> Self {
        (self.frame, self.x, self.y, self.w, self.h) = (f + 1, k.x0, k.y0, k.w(), k.h());
        self
    }
    fn lapis(mut self, l: Option<&str>) -> Self {
        // `dasar` hanya nama dalam untuk resep tanpa layer
        self.lapis = l.filter(|l| *l != "dasar").map(String::from);
        self
    }
    pub fn json(&self) -> Value {
        json!({
            "code": self.kode, "severity": self.berat.inggris(), "value": (self.nilai * 1000.).round() / 1000.,
            "message": self.pesan, "fix": self.saran, "frame": self.frame,
            "x": self.x, "y": self.y, "w": self.w, "h": self.h, "layer": self.lapis,
        })
    }
}

/// Paling banyak dua per kode dan delapan semuanya: yang paling penting dibereskan dulu,
/// lalu diperiksa lagi.
const MAKS_PER_KODE: usize = 2;
const MAKS_TEMUAN: usize = 8;

/// gambar dan hal-hal yang dihitung sekali untuk semua pemeriksaan
pub struct Bahasan {
    pub g: Gambar,
    pub niat: Niat,
    pub peta: Peta,
    pub bahan: Vec<Bahan>,
}

/// `sumber`: folder resep, tempat file lukisan tangan
pub fn siapkan(teks: &str, sumber: &Path) -> Result<Bahasan, String> {
    if tabel::macam(teks) != Macam::Gambar {
        return Err("hanya untuk gambar 2D (art), musik (song), dan efek suara (sfx)".into());
    }
    let seragam = tabel::seragamkan(&crate::dna::terapkan(teks, sumber)?)?;
    let muat = |b: &str| crate::bangun::lukisan(sumber, b);
    let g = seni::gambar(&seragam, &muat, true)?;
    let niat = Niat::baca(&seragam);
    let peta = Peta::baru(&g, &niat);
    let bahan = peta.bahan();
    Ok(Bahasan {
        g,
        niat,
        peta,
        bahan,
    })
}

pub fn periksa(teks: &str, sumber: &Path, gaya: Option<&Gaya>) -> Result<Vec<Temuan>, String> {
    if matches!(tabel::macam(teks), Macam::Lagu | Macam::Efek) {
        return crate::gubah::periksa(teks, sumber);
    }
    let b = siapkan(teks, sumber)?;
    let mut o = analisa(&b);
    if let Some(g) = gaya {
        o.extend(g.bandingkan(&b));
    }
    Ok(pilih(o))
}

pub fn ringkas(t: &[Temuan]) -> String {
    if t.is_empty() {
        return "OK tidak ada temuan".into();
    }
    let mut o = format!("{} temuan", t.len());
    for t in t {
        o.push_str(&format!("\n{} {}", t.berat.nama(), t.kode));
        if t.frame > 0 {
            o.push_str(&format!(" f{} {},{} {}x{}", t.frame, t.x, t.y, t.w, t.h))
        }
        if let Some(l) = &t.lapis {
            o.push_str(&format!(" [{l}]"))
        }
        o.push_str(&format!(": {}. {}", t.pesan, t.saran));
    }
    o
}

pub(crate) fn pilih(mut t: Vec<Temuan>) -> Vec<Temuan> {
    t.sort_by(|a, b| {
        b.berat
            .cmp(&a.berat)
            .then(a.kode.cmp(b.kode))
            .then(b.nilai.total_cmp(&a.nilai))
            .then((a.frame, a.y, a.x).cmp(&(b.frame, b.y, b.x)))
    });
    let mut banyak: BTreeMap<&str, usize> = BTreeMap::new();
    t.retain(|t| {
        let n = banyak.entry(t.kode).or_default();
        *n += 1;
        *n <= MAKS_PER_KODE
    });
    t.truncate(MAKS_TEMUAN);
    t
}

pub fn analisa(b: &Bahasan) -> Vec<Temuan> {
    let mut o = vec![];
    if b.peta.warna.is_empty() {
        return o;
    }
    terpotong(b, &mut o);
    kontras(b, &mut o);
    ramp_lurus(b, &mut o);
    siluet(b, &mut o);
    animasi(b, &mut o);
    // aturan pixel art; tidak berlaku untuk gambar bertepi halus atau berwarna sangat banyak
    if !b.peta.halus {
        yatim(b, &mut o);
        tonjol(b, &mut o);
        gerigi(b, &mut o);
        bantal_dan_pita(b, &mut o);
        datar(b, &mut o);
        palet_kembar(b, &mut o);
    }
    o
}

/// "2 frame" kalau lebih dari satu, supaya tidak dikira hanya di frame yang disebut
fn di_frame(n: usize) -> String {
    if n > 1 {
        format!(" di {n} frame")
    } else {
        String::new()
    }
}

fn titik(x: usize, y: usize) -> Kotak {
    Kotak {
        x0: x,
        y0: y,
        x1: x,
        y1: y,
    }
}

/// Piksel sendirian. Kilau mata, debu, dan bintang juga satu piksel, jadi yang ditaruh dengan
/// `pixel`, `noise`, `dither`, atau bentuk sebesar piksel dianggap sengaja. Lebih dari empat per
/// frame dianggap tekstur.
fn yatim(b: &Bahasan, o: &mut Vec<Temuan>) {
    let (p, w, h) = (&b.peta, b.peta.w, b.peta.h);
    let (mut pertama, mut frame, mut semua) = (None, 0, 0);
    for f in 0..p.n {
        let mut kena = vec![];
        for i in (0..w * h).filter(|i| p.isi(f, *i)) {
            let (x, y) = (i % w, i / w);
            // isi yang terkurung di antara titik kilau juga bukan noda
            let dekat_titik = (y.saturating_sub(1)..y + 2)
                .any(|ny| (x.saturating_sub(1)..x + 2).any(|nx| b.niat.titik.contains(&(nx, ny))));
            if dekat_titik || b.niat.disengaja(x, y) {
                continue;
            }
            let c = p.frame[f][i];
            // satu piksel isi yang terjepit di garis tepi atau ujung siluet itu wajar
            let melayang = tetangga(i, w, h).all(|j| p.frame[f][j] == KOSONG);
            let di_dalam = tetangga(i, w, h).all(|j| p.isi(f, j));
            if !melayang && !di_dalam {
                continue;
            }
            let sendiri = (y.saturating_sub(1)..(y + 2).min(h)).all(|ny| {
                (x.saturating_sub(1)..(x + 2).min(w)).all(|nx| {
                    let d = p.frame[f][ny * w + nx];
                    // 0.08: di bawah ini beda warnanya terlalu lemah untuk terlihat sebagai noda
                    (nx, ny) == (x, y)
                        || d == KOSONG
                        || (d != c && oklab::jarak(p.lab(c), p.lab(d)) > 0.08)
                })
            });
            if sendiri {
                kena.push(i);
                if kena.len() > 4 {
                    break;
                }
            }
        }
        // layer lukisan tangan: satu titik di tengah gambar mungkin keputusan pelukisnya
        kena.retain(|i| {
            let lapis = peta::lapis_di(&b.g, f, *i);
            !b.g.isi
                .lapis
                .iter()
                .any(|l| l.tangan && Some(l.nama.as_str()) == lapis)
        });
        if kena.is_empty() || kena.len() > 4 {
            continue;
        }
        frame += 1;
        semua += kena.len();
        pertama.get_or_insert((f, kena[0]));
    }
    if let Some((f, i)) = pertama {
        let lapis = peta::lapis_di(&b.g, f, i);
        o.push(
            Temuan::baru(
                "yatim",
                Berat::Rendah,
                semua as f64,
                format!(
                    "{semua} piksel {} sendirian{}, terbaca sebagai noda",
                    p.hex(p.frame[f][i]),
                    di_frame(frame)
                ),
                "Geser atau kecilkan bentuk yang menyisakannya, atau timpa dengan pixel".into(),
            )
            .di(f, &titik(i % w, i / w))
            .lapis(lapis),
        );
    }
}

/// Lebar tiap baris lingkaran persis seperti `seni` menghitungnya, dari baris paling atas.
fn lebar_lingkaran(c: f64, d: f64, rc: f64, rd: f64) -> Vec<(i64, usize)> {
    let baris = |v: i64| {
        let t = 1. - ((v as f64 + 0.5 - c) / rc).powi(2);
        if t < 0. {
            return 0;
        }
        let s = rd * t.sqrt();
        ((d + s - 0.5).floor() - (d - s - 0.5).ceil() + 1.).max(0.) as usize
    };
    ((c - rc).floor() as i64..=(c + rc).ceil() as i64)
        .map(|v| (v, baris(v)))
        .filter(|(_, n)| *n > 0)
        .collect()
}
fn bertonjol(l: &[(i64, usize)]) -> bool {
    // satu piksel di atas baris yang paling sedikit empat piksel: terlihat seperti puting
    l.len() > 3 && l[0].1 == 1 && l[1].1 >= 4
}

/// Lingkaran berpusat .5 dengan radius bulat punya satu piksel menonjol di empat sisinya.
/// Dihitung dari resepnya, jadi sarannya bisa menyebut radius pengganti yang sudah dicoba.
fn tonjol(b: &Bahasan, o: &mut Vec<Temuan>) {
    let p = &b.peta;
    for s in &b.niat.bentuk {
        let (Some([x, y, rx, ry]), Some(c)) = (s.bulat, s.warna) else {
            continue;
        };
        let (tegak, datar) = (lebar_lingkaran(y, x, ry, rx), lebar_lingkaran(x, y, rx, ry));
        if !bertonjol(&tegak) && !bertonjol(&datar) {
            continue;
        }
        let f = s.frame.first().map_or(0, |f| f - 1);
        // empat ujungnya; yang tertutup bentuk lain atau di luar gambar tidak dihitung
        let (kx, ky) = (x.floor() as i64, y.floor() as i64);
        let ujung = [
            (bertonjol(&tegak), (kx, tegak[0].0), (0, 1)),
            (bertonjol(&tegak), (kx, tegak[tegak.len() - 1].0), (0, -1)),
            (bertonjol(&datar), (datar[0].0, ky), (1, 0)),
            (bertonjol(&datar), (datar[datar.len() - 1].0, ky), (-1, 0)),
        ];
        let warna = |x: i64, y: i64| {
            let dalam = x >= 0 && y >= 0 && (x as usize) < p.w && (y as usize) < p.h;
            let c = if dalam {
                p.frame[f][y as usize * p.w + x as usize]
            } else {
                KOSONG
            };
            (c != KOSONG).then(|| p.warna[c as usize].rgb)
        };
        let tampak: Vec<(i64, i64)> = ujung
            .iter()
            .filter(|(ada, (x, y), (dx, dy))| {
                *ada && f < p.n
                    && warna(*x, *y) == Some(c)
                    && warna(x + dx, y + dy) == Some(c)
                    && warna(x + dy, y + dx) != Some(c)
                    && warna(x - dy, y - dx) != Some(c)
            })
            .map(|u| u.1)
            .collect();
        if tampak.is_empty() {
            continue;
        }
        let ganti = [-0.25, 0.25, -0.4, 0.4].into_iter().find_map(|d| {
            let (a, b) = (rx + d, ry + d);
            (a > 0.5
                && b > 0.5
                && !bertonjol(&lebar_lingkaran(y, x, b, a))
                && !bertonjol(&lebar_lingkaran(x, y, a, b)))
            .then(|| {
                if rx == ry {
                    format!("{a}")
                } else {
                    format!("{a},{b}")
                }
            })
        });
        let ganti = ganti.map_or("Geser pusatnya setengah piksel".into(), |r| {
            format!("Pakai radius={r}")
        });
        let (x, y) = tampak[0];
        o.push(
            Temuan::baru(
                "tonjol",
                Berat::Sedang,
                tampak.len() as f64,
                format!(
                    "circle baris {} punya {} tonjolan satu piksel di ujungnya",
                    s.baris,
                    tampak.len()
                ),
                ganti,
            )
            .di(f, &titik(x as usize, y as usize))
            .lapis(Some(&s.lapis)),
        );
    }
}

/// Tepi luar setiap bentuk sebagai langkah: (arah 0 timur 1 selatan 2 barat 3 utara, panjang, x, y)
pub(crate) fn kontur(w: usize, h: usize, isi: &[bool]) -> Vec<Vec<(u8, usize, usize, usize)>> {
    let ada = |x: i64, y: i64| {
        x >= 0 && y >= 0 && x < w as i64 && y < h as i64 && isi[y as usize * w + x as usize]
    };
    // isi selalu di kanan arah jalan
    let sisi = |x: i64, y: i64, d: u8| match d {
        0 => ada(x, y) && !ada(x, y - 1),
        1 => ada(x - 1, y) && !ada(x, y),
        2 => ada(x - 1, y - 1) && !ada(x - 1, y),
        _ => ada(x, y - 1) && !ada(x - 1, y - 1),
    };
    let langkah = [(1i64, 0i64), (0, 1), (-1, 0), (0, -1)];
    let mut sudah = vec![false; (w + 1) * (h + 1) * 4];
    let mut o = vec![];
    for y in 0..h {
        for x in 0..w {
            if sudah[(y * (w + 1) + x) * 4] || !sisi(x as i64, y as i64, 0) {
                continue;
            }
            let (mut cx, mut cy, mut d) = (x as i64, y as i64, 0u8);
            let mut lari: Vec<(u8, usize, usize, usize)> = vec![];
            loop {
                let k = (cy as usize * (w + 1) + cx as usize) * 4 + d as usize;
                if sudah[k] {
                    break;
                }
                sudah[k] = true;
                match lari.last_mut() {
                    Some(l) if l.0 == d => l.1 += 1,
                    _ => lari.push((d, 1, cx as usize, cy as usize)),
                }
                (cx, cy) = (cx + langkah[d as usize].0, cy + langkah[d as usize].1);
                match [1u8, 0, 3]
                    .iter()
                    .map(|b| (d + b) % 4)
                    .find(|n| sisi(cx, cy, *n))
                {
                    Some(n) => d = n,
                    None => break,
                }
            }
            // awal dan akhir lingkaran kontur bisa satu sisi yang terbelah
            if lari.len() > 1 && lari[0].0 == lari[lari.len() - 1].0 {
                let akhir = lari.pop().unwrap_or((0, 0, 0, 0));
                lari[0] = (akhir.0, akhir.1 + lari[0].1, akhir.2, akhir.3);
            }
            o.push(lari);
        }
    }
    o
}

/// Tangga tepi yang tidak rata: panjang anak tangga naik-turun, misalnya 3,1,3,1.
/// Garis lurus digital hanya berselisih satu, dan lengkung berubah searah. Jadi yang dihitung
/// hanya empat perubahan berturut-turut yang selalu berbalik, masing-masing dua piksel atau lebih.
/// Tiga saja tidak cukup: sambungan dua lingkaran (awan, rambut) bisa membentuknya.
fn gerigi(b: &Bahasan, o: &mut Vec<Temuan>) {
    let p = &b.peta;
    // tepi berbintik memang tidak rata
    if b.niat.bintik {
        return;
    }
    let (mut pertama, mut semua, mut frame) = (None, 0, 0);
    for f in 0..p.n {
        let isi: Vec<bool> = (0..p.w * p.h).map(|i| p.isi(f, i)).collect();
        let mut di_sini = 0;
        for l in kontur(p.w, p.h, &isi) {
            let n = l.len();
            if n < 11 {
                continue;
            }
            let mut i = 0;
            while i < n {
                let r = |k: usize| l[(i + k) % n];
                let searah = (0..9).all(|k| r(k).0 == r(k % 2).0)
                    && [1, 3, 5, 7].iter().all(|k| r(*k).1 == 1);
                let h = [0, 2, 4, 6, 8].map(|k| r(k).1 as i64);
                let d: Vec<i64> = h.windows(2).map(|h| h[1] - h[0]).collect();
                let zigzag =
                    d.iter().all(|d| d.abs() >= 2) && d.windows(2).all(|d| d[0] * d[1] < 0);
                let (x, y) = (r(2).2.min(p.w - 1), r(2).3.min(p.h - 1));
                if searah && zigzag && !b.niat.disengaja(x, y) {
                    di_sini += 1;
                    pertama.get_or_insert((f, x, y, h));
                    i += 8;
                } else {
                    i += 1;
                }
            }
        }
        semua += di_sini;
        frame += (di_sini > 0) as usize;
    }
    if let Some((f, x, y, h)) = pertama {
        let i = y * p.w + x;
        o.push(
            Temuan::baru(
                "gerigi",
                if semua > 1 && !b.g.bersendi {
                    Berat::Sedang
                } else {
                    Berat::Rendah
                },
                semua as f64,
                format!(
                    "{semua} bagian tepi bergerigi{}, anak tangganya {},{},{},{},{}",
                    di_frame(frame),
                    h[0],
                    h[1],
                    h[2],
                    h[3],
                    h[4]
                ),
                if b.g.bersendi {
                    "Kalau ini dari putaran rig: gambar bagian itu lurus tegak atau mendatar, atau ubah sudutnya di anim".into()
                } else {
                    format!(
                        "Ratakan jadi kira-kira {} piksel per anak tangga",
                        (h.iter().sum::<i64>() + 2) / 5
                    )
                },
            )
            .di(f, &titik(x, y))
            .lapis(peta::lapis_di(&b.g, f, i)),
        );
    }
}

/// r Pearson
fn korelasi(a: &[(f64, f64)]) -> f64 {
    let n = a.len().max(1) as f64;
    let (ma, mb) = (
        a.iter().map(|p| p.0).sum::<f64>() / n,
        a.iter().map(|p| p.1).sum::<f64>() / n,
    );
    let (mut ab, mut aa, mut bb) = (0., 0., 0.);
    for (x, y) in a {
        ab += (x - ma) * (y - mb);
        aa += (x - ma).powi(2);
        bb += (y - mb).powi(2);
    }
    ab / (aa * bb).sqrt().max(1e-9)
}

/// Dua cacat gradasi, per bahan bernada tiga atau lebih.
///
/// Bantal: terang mengikuti jarak dari tepi (r >= 0.7), dan hampir tidak berarah (r terhadap x
/// maupun y di bawah 0.25). Bola yang benar cahayanya bergeser ke satu sisi, jadi salah satu r
/// arahnya tinggi. Sumber cahaya memang terang di tengah: layer add/screen dan inti yang hampir
/// putih dilewati.
///
/// Pita: nada tengah hanya jadi garis satu piksel yang menempel sepanjang lengkungan nada lain,
/// jadi tangga piksel ketiganya berbaris. Strip lurus (tepi tombol) tidak dihitung.
fn bantal_dan_pita(b: &Bahasan, o: &mut Vec<Temuan>) {
    let (p, w) = (&b.peta, b.peta.w);
    if peta::bercahaya(&b.g) {
        return;
    }
    for bahan in b.bahan.iter().take(4).filter(|b| b.nada.len() >= 3) {
        let terang = p.lab(bahan.nada[bahan.nada.len() - 1]);
        let (mut bantal, mut pita): (Option<(f64, usize, Kotak)>, Option<(f64, usize, Kotak, u8)>) =
            (None, None);
        let mut frame_bantal = 0;
        for f in 0..p.n {
            let px = &p.frame[f];
            let ikut = |i: usize| p.isi(f, i) && bahan.warna.contains(&px[i]);
            let (nomor, luas) = p.gugus(|_, _| true, ikut);
            let Some((k, n)) = (1..luas.len())
                .map(|k| (k, luas[k]))
                .max_by_key(|(k, n)| (*n, std::cmp::Reverse(*k)))
                .filter(|(_, n)| *n >= 64)
            else {
                continue;
            };
            let dalam = |i: usize| nomor[i] == k as u32;
            let Some(kotak) = p.kotak(dalam) else {
                continue;
            };
            let nada = bahan
                .nada
                .iter()
                .filter(|c| (0..px.len()).filter(|i| dalam(*i) && px[*i] == **c).count() * 20 >= n)
                .count();
            if nada >= 3 && terang[0] < 0.94 {
                let d = p.kedalaman(dalam);
                let l = |i: usize| p.lab(px[i])[0];
                let isi: Vec<usize> = (0..px.len()).filter(|i| dalam(*i)).collect();
                let r = korelasi(
                    &isi.iter()
                        .map(|i| (d[*i] as f64, l(*i)))
                        .collect::<Vec<_>>(),
                );
                let rx = korelasi(
                    &isi.iter()
                        .map(|i| ((i % w) as f64, l(*i)))
                        .collect::<Vec<_>>(),
                );
                let ry = korelasi(
                    &isi.iter()
                        .map(|i| ((i / w) as f64, l(*i)))
                        .collect::<Vec<_>>(),
                );
                if r >= 0.7 && rx.hypot(ry) < 0.25 {
                    frame_bantal += 1;
                    if bantal.as_ref().is_none_or(|b| r > b.0) {
                        bantal = Some((r, f, kotak));
                    }
                }
            }
            for t in bahan.nada.windows(3) {
                let (mut banyak, mut tipis, mut miring) = (0, 0, 0);
                let l = |j: usize| px[j];
                for i in (0..px.len()).filter(|i| dalam(*i) && px[*i] == t[1]) {
                    banyak += 1;
                    let (x, y) = (i % w, i / w);
                    if x == 0 || y == 0 || x + 1 == w || y + 1 == p.h {
                        continue;
                    }
                    let apit = |a: usize, b: usize| {
                        (l(a) == t[0] && l(b) == t[2]) || (l(a) == t[2] && l(b) == t[0])
                    };
                    if apit(i - 1, i + 1) || apit(i - w, i + w) {
                        tipis += 1;
                        let serong = [i - w - 1, i - w + 1, i + w - 1, i + w + 1];
                        miring += serong.iter().any(|j| l(*j) == t[1]) as usize;
                    }
                }
                if banyak >= 12 && tipis * 10 >= banyak * 7 && miring >= 8 && miring * 4 >= banyak {
                    let r = tipis as f64 / banyak as f64;
                    if pita.as_ref().is_none_or(|p| r > p.0)
                        && let Some(k) = p.kotak(|i| dalam(i) && px[i] == t[1])
                    {
                        pita = Some((r, f, k, t[1]));
                    }
                }
            }
        }
        let lapis = |f: usize, k: &Kotak| {
            let i = (k.y0 + k.h() / 2) * w + k.x0 + k.w() / 2;
            peta::lapis_di(&b.g, f, i)
        };
        if let Some((r, f, k)) = &bantal {
            let (a, c) = (
                p.hex(bahan.nada[0]),
                p.hex(bahan.nada[bahan.nada.len() - 1]),
            );
            o.push(
                Temuan::baru(
                    "bantal",
                    Berat::Sedang,
                    *r,
                    format!(
                        "bayangan mengikuti tepi, bukan arah cahaya (r={r:.2}){}",
                        di_frame(frame_bantal)
                    ),
                    format!(
                        "Geser {c} {} piksel ke kiri atas, sisakan {a} di kanan bawah",
                        (k.w().min(k.h()) / 6).max(1)
                    ),
                )
                .di(*f, k)
                .lapis(lapis(*f, k)),
            );
        }
        if let Some((r, f, k, c)) = &pita {
            o.push(
                Temuan::baru(
                    "pita",
                    Berat::Rendah,
                    *r,
                    format!(
                        "{} hanya garis satu piksel yang menempel di lengkungan ({:.0}%)",
                        p.hex(*c),
                        r * 100.
                    ),
                    "Lebarkan nada itu jadi 2 piksel atau lebih di satu sisi, atau hapus".into(),
                )
                .di(*f, k)
                .lapis(lapis(*f, k)),
            );
        }
    }
}

/// Satu warna polos yang luas: sedikitnya 250 piksel, separuh isi, dan 6 piksel dari warna lain
/// (jadi tekstur rumput tidak kena). Persegi penuh dilewati: itu panel atau latar.
fn datar(b: &Bahasan, o: &mut Vec<Temuan>) {
    let p = &b.peta;
    let mut parah: Option<(f64, usize, u8, Kotak)> = None;
    for f in 0..p.n {
        let px = &p.frame[f];
        let isi = (0..px.len()).filter(|i| p.isi(f, *i)).count();
        let (nomor, luas) = p.gugus(|a, b| px[a] == px[b], |i| p.isi(f, i));
        let Some((k, n)) = (1..luas.len())
            .map(|k| (k, luas[k]))
            .max_by_key(|(k, n)| (*n, std::cmp::Reverse(*k)))
        else {
            continue;
        };
        if n < 250 || n * 2 < isi {
            continue;
        }
        let dalam = |i: usize| nomor[i] == k as u32;
        let Some(kotak) = p.kotak(dalam) else {
            continue;
        };
        let tebal = p.kedalaman(dalam).into_iter().max().unwrap_or(0);
        if tebal < 6 || n * 100 >= kotak.w() * kotak.h() * 95 {
            continue;
        }
        let bagian = n as f64 / isi as f64;
        if parah.as_ref().is_none_or(|q| bagian > q.0) {
            let c = (0..px.len()).find(|i| dalam(*i)).map_or(0, |i| px[i]);
            parah = Some((bagian, f, c, kotak));
        }
    }
    if let Some((r, f, c, k)) = parah {
        let lapis = (0..p.w * p.h)
            .find(|i| p.frame[f][*i] == c && p.isi(f, *i))
            .and_then(|i| peta::lapis_di(&b.g, f, i));
        let teduh = oklab::hex(oklab::teduh(p.lab(c), 0.13, 10.));
        o.push(
            Temuan::baru(
                "datar",
                Berat::Rendah,
                r,
                format!("{:.0}% isi satu warna polos {}", r * 100., p.hex(c)),
                format!("Tambah bayangan {teduh} di sisi yang jauh dari cahaya"),
            )
            .di(f, &k)
            .lapis(lapis),
        );
    }
}

/// Dua bagian bersebelahan yang susah dibedakan. Gradasi sengaja memakai warna berdekatan, jadi
/// yang dihitung hanya: (1) beda layer dengan jarak OKLab di bawah 0.05, yang tidak berguna
/// sebagai bayangan sekalipun; (2) bahan berona beda yang terangnya sama (beda L di bawah 0.05)
/// dan jaraknya di bawah 0.1.
fn kontras(b: &Bahasan, o: &mut Vec<Temuan>) {
    let p = &b.peta;
    // (sisi bersentuhan, sisi yang beda layer, frame pertama)
    let mut pasang: BTreeMap<(u8, u8), (usize, usize, usize)> = BTreeMap::new();
    let tampak: Vec<_> =
        b.g.isi
            .lapis
            .iter()
            .filter(|l| l.tampak && l.pekat > 0)
            .collect();
    for f in 0..p.n {
        let px = &p.frame[f];
        let asal: Vec<u8> = (0..px.len())
            .map(|i| {
                tampak
                    .iter()
                    .rposition(|l| l.cel[f][i * 4 + 3] > 0)
                    .unwrap_or(0) as u8
            })
            .collect();
        // satu warna yang dipakai di dua layer dihitung terpisah lewat `asal`
        for i in (0..px.len()).filter(|i| p.isi(f, *i)) {
            for j in tetangga(i, p.w, p.h).filter(|j| *j > i && p.isi(f, *j) && px[*j] != px[i]) {
                let e = pasang
                    .entry((px[i].min(px[j]), px[i].max(px[j])))
                    .or_insert((0, 0, f));
                e.0 += 1;
                e.1 += (asal[i] != asal[j]) as usize;
            }
        }
    }
    for ((c, d), (sisi, beda, f)) in pasang {
        // tepi halus dan shade=: hanya warna yang ditulis di resep, bukan yang dihitung
        let ditulis = |c: u8| {
            let rgb = p.warna[c as usize].rgb;
            b.niat.bentuk.iter().any(|t| t.warna == Some(rgb))
        };
        if (p.halus || b.niat.dihitung) && !(ditulis(c) && ditulis(d)) {
            continue;
        }
        // bayangan tembus pandang: warnanya bergantung latar di game, bukan pada resepnya
        if p.warna[c as usize].a.min(p.warna[d as usize].a) < 128 {
            continue;
        }
        let (x, y) = (p.lab(c), p.lab(d));
        let (jarak, dl) = (oklab::jarak(x, y), (x[0] - y[0]).abs());
        let sebahan = b
            .bahan
            .iter()
            .any(|b| b.warna.contains(&c) && b.warna.contains(&d));
        let samar = (jarak < 0.05 && beda >= 8 && beda * 2 >= sisi)
            || (!sebahan && sisi >= 8 && dl < 0.05 && jarak < 0.1);
        // nyaris sama: itu urusan palet_kembar
        if !samar || (jarak < KEMBAR && !p.halus) {
            continue;
        }
        let kecil = if p.warna[c as usize].n < p.warna[d as usize].n {
            c
        } else {
            d
        };
        let lain = if kecil == c { d } else { c };
        let Some(k) = p.kotak(|i| p.isi(f, i) && p.frame[f][i] == kecil) else {
            continue;
        };
        let i = (0..p.w * p.h).find(|i| p.isi(f, *i) && p.frame[f][*i] == kecil);
        // jauhi warna tetangganya
        let ganti = if p.lab(lain)[0] > 0.5 {
            oklab::teduh(p.lab(kecil), 0.18, 10.)
        } else {
            oklab::terang(p.lab(kecil), 0.18, 10.)
        };
        o.push(
            Temuan::baru(
                "kontras",
                Berat::Sedang,
                jarak,
                format!(
                    "{} dan {} bersebelahan tapi hampir sama terang (beda {jarak:.2})",
                    p.hex(kecil),
                    p.hex(lain)
                ),
                format!("Ganti {} jadi {}", p.hex(kecil), oklab::hex(ganti)),
            )
            .di(f, &k)
            .lapis(i.and_then(|i| peta::lapis_di(&b.g, f, i))),
        );
    }
}

/// Beda yang nyaris tidak terlihat: satu JND di OKLab kira-kira 0.02.
pub(crate) const KEMBAR: f64 = 0.022;

/// Dua warna yang tidak bisa dibedakan. Opacity dan blend membuat warna baru sendiri, jadi resep
/// yang memakainya dilewati.
fn palet_kembar(b: &Bahasan, o: &mut Vec<Temuan>) {
    let p = &b.peta;
    let campuran =
        |l: &seni::Layer| l.tampak && (l.pekat < 255 || l.campur != seni::Campur::Normal);
    if b.g.isi.lapis.iter().any(campuran) {
        return;
    }
    for (i, a) in p.warna.iter().enumerate() {
        for d in &p.warna[i + 1..] {
            let jarak = oklab::jarak(a.lab, d.lab);
            if a.a == d.a && jarak < KEMBAR {
                let (x, y) = (oklab::hex(a.rgb), oklab::hex(d.rgb));
                o.push(Temuan::baru(
                    "palet_kembar",
                    Berat::Rendah,
                    KEMBAR - jarak,
                    format!("{y} dan {x} tidak bisa dibedakan (beda {jarak:.3})"),
                    format!("Ganti semua {y} jadi {x}"),
                ));
            }
        }
    }
}

/// Gradasi tiga nada atau lebih yang hanya berubah terangnya. Abu-abu (jenuh < 0.04) dilewati:
/// batu dan besi memang begitu.
fn ramp_lurus(b: &Bahasan, o: &mut Vec<Temuan>) {
    let p = &b.peta;
    for r in b.bahan.iter().filter(|r| r.nada.len() >= 3 && r.luas >= 40) {
        let lab: Vec<_> = r.nada.iter().map(|c| p.lab(*c)).collect();
        let (awal, akhir) = (lab[0], lab[lab.len() - 1]);
        if lab.iter().any(|l| oklab::jenuh(*l) < 0.04) || akhir[0] - awal[0] < 0.15 {
            continue;
        }
        let geser = lab
            .iter()
            .flat_map(|x| {
                lab.iter()
                    .map(|y| oklab::beda_sudut(oklab::rona(*x), oklab::rona(*y)))
            })
            .fold(0., f64::max);
        // 4 derajat: pembulatan ke 8 bit saja sudah bisa menggeser rona 1 sampai 2 derajat
        if geser >= 4. {
            continue;
        }
        let (g, t) = (r.nada[0], r.nada[r.nada.len() - 1]);
        o.push(Temuan::baru(
            "ramp_lurus",
            Berat::Rendah,
            geser,
            format!(
                "{} nada {} sampai {} hanya beda terang, ronanya tetap",
                r.nada.len(),
                p.hex(g),
                p.hex(t)
            ),
            format!(
                "Geser bayangan ke biru dan cahaya ke kuning: {} jadi {}, {} jadi {}",
                p.hex(g),
                oklab::hex(oklab::teduh(awal, 0., 8.)),
                p.hex(t),
                oklab::hex(oklab::terang(akhir, 0., 8.))
            ),
        ));
    }
}

const SISI: [&str; 4] = ["kiri", "atas", "kanan", "bawah"];

/// Gambar terpotong di tepi kanvas. Sprite yang pas menyentuh tepi itu biasa, jadi harus ada
/// bukti: bentuk di resep memang keluar satu piksel atau lebih, atau `outline=` hilang di sisi itu.
/// Sisi yang hampir seluruhnya terisi adalah tile atau latar.
fn terpotong(b: &Bahasan, o: &mut Vec<Temuan>) {
    let (p, w, h) = (&b.peta, b.peta.w, b.peta.h);
    let mut sudah = [false; 4];
    for f in 0..p.n {
        let sisi: [Vec<usize>; 4] = [
            (0..h).map(|y| y * w).collect(),
            (0..w).collect(),
            (0..h).map(|y| y * w + w - 1).collect(),
            (0..w).map(|x| (h - 1) * w + x).collect(),
        ];
        let kena: Vec<Vec<usize>> = sisi
            .iter()
            .map(|s| s.iter().copied().filter(|i| p.isi(f, *i)).collect())
            .collect();
        // kiri dan kanan (atau atas dan bawah) terisi di tempat yang sama: tile yang bersambung
        let sambung = |a: usize, b: usize, geser: usize| {
            let n = kena[a].len().max(kena[b].len());
            let sama = kena[a].iter().filter(|i| kena[b].contains(&(**i + geser)));
            n > 0 && sama.count() * 5 >= n * 4
        };
        let bersambung = [sambung(0, 2, w - 1), sambung(1, 3, (h - 1) * w)];
        let penuh: Vec<bool> = (0..4)
            .map(|s| bersambung[s % 2] || kena[s].len() * 5 >= sisi[s].len() * 4)
            .collect();
        if penuh.iter().filter(|p| **p).count() >= 2 {
            continue;
        }
        for s in 0..4 {
            if sudah[s] || penuh[s] || kena[s].len() < 2 {
                continue;
            }
            let (k0, k1) = (kena[s][0], kena[s][kena[s].len() - 1]);
            let keluar = |t: &peta::Bentuk| match s {
                0 => -t.batas[0],
                1 => -t.batas[1],
                2 => t.batas[2] - w as f64,
                _ => t.batas[3] - h as f64,
            };
            // bentuknya harus benar-benar terlihat di sisi itu, bukan tertutup atau dihapus
            let pelaku = b
                .niat
                .bentuk
                .iter()
                .filter(|t| t.frame.is_empty() || t.frame.contains(&(f + 1)))
                .filter(|t| keluar(t) >= 1. && t.warna.is_some())
                .filter(|t| {
                    kena[s].iter().any(|i| {
                        let (x, y) = ((i % w) as f64 + 0.5, (i / w) as f64 + 0.5);
                        Some(p.warna[p.frame[f][*i] as usize].rgb) == t.warna
                            && x >= t.batas[0]
                            && x <= t.batas[2]
                            && y >= t.batas[1]
                            && y <= t.batas[3]
                    })
                })
                .max_by(|a, b| keluar(a).total_cmp(&keluar(b)).then(b.baris.cmp(&a.baris)));
            let kotak = Kotak {
                x0: k0 % w,
                y0: k0 / w,
                x1: k1 % w,
                y1: k1 / w,
            };
            let lapis = peta::lapis_di(&b.g, f, k0);
            if let Some(t) = pelaku {
                let n = keluar(t).ceil() + b.niat.tepi as usize as f64;
                sudah[s] = true;
                o.push(
                    Temuan::baru(
                        "terpotong",
                        Berat::Tinggi,
                        keluar(t),
                        format!("{} baris {} terpotong di {}", t.nama, t.baris, SISI[s]),
                        format!(
                            "Geser {n} piksel ke {}, atau perbesar size",
                            SISI[(s + 2) % 4]
                        ),
                    )
                    .di(f, &kotak)
                    .lapis(lapis),
                );
            } else if b.niat.tepi && kena[s].len() >= 3 {
                sudah[s] = true;
                o.push(
                    Temuan::baru(
                        "terpotong",
                        Berat::Sedang,
                        kena[s].len() as f64,
                        format!("garis tepi hilang di {}: isi menempel di kanvas", SISI[s]),
                        format!(
                            "Geser isi 1 piksel ke {}, atau perbesar size",
                            SISI[(s + 2) % 4]
                        ),
                    )
                    .di(f, &kotak)
                    .lapis(lapis),
                );
            }
        }
    }
}

/// Siluet yang hilang kalau dikecilkan separuh, dan gambar yang hanya memakai sedikit kanvas.
fn siluet(b: &Bahasan, o: &mut Vec<Temuan>) {
    let (p, w, h) = (&b.peta, b.peta.w, b.peta.h);
    let Some(k) = p.kotak(|i| (0..p.n).any(|f| p.frame[f][i] != KOSONG)) else {
        return;
    };
    let pakai = (k.w() as f64 / w as f64).max(k.h() as f64 / h as f64);
    // 0.4: efek dan peluru sering berbagi ukuran kanvas, jadi baru disebut kalau jauh lebih kecil
    if pakai < 0.4 && w.min(h) >= 32 {
        o.push(
            Temuan::baru(
                "ruang",
                Berat::Rendah,
                pakai,
                format!("gambar hanya {}x{} di kanvas {w}x{h}", k.w(), k.h()),
                "Perbesar bentuknya atau kecilkan size".into(),
            )
            .di(0, &k),
        );
    }
    if k.w().max(k.h()) < 24 {
        return;
    }
    let luas = (0..w * h).filter(|i| p.frame[0][*i] != KOSONG).count();
    // mesin game mengambil satu dari tiap 2x2 piksel; yang mana tergantung letaknya, jadi
    // dihitung yang terburuk
    let mut ambil = [0usize; 4];
    for i in (0..w * h).filter(|i| p.frame[0][*i] != KOSONG) {
        ambil[i / w % 2 * 2 + i % w % 2] += 1
    }
    let sisa = ambil.iter().min().unwrap_or(&0) * 4;
    let hilang = 1. - sisa as f64 / luas.max(1) as f64;
    if luas >= 24 && hilang >= 0.35 {
        o.push(
            Temuan::baru(
                "siluet",
                Berat::Rendah,
                hilang,
                format!(
                    "{:.0}% siluet hilang kalau dikecilkan separuh",
                    hilang * 100.
                ),
                "Tebalkan garis satu piksel jadi 2, misalnya line width=2".into(),
            )
            .di(0, &k),
        );
    }
}

struct Rentang {
    nama: String,
    dari: usize,
    sampai: usize,
    /// namanya menandakan gerak berulang
    daur: bool,
    /// kakinya menapak di tanah
    tanah: bool,
    jalan: bool,
}

/// Nama gerak menentukan pemeriksaan: lompat dan mati memang tidak kembali ke awal, dan ledakan
/// memang membesar. Nama yang tidak dikenal hanya diperiksa untuk hal yang pasti salah.
fn rentang(b: &Bahasan) -> Vec<Rentang> {
    let buat = |nama: &str, dari: usize, sampai: usize, arah: u8| {
        let kata = nama.to_lowercase();
        let ada = |l: &[&str]| {
            kata.split(|c: char| !c.is_ascii_alphabetic())
                .any(|k| l.contains(&k))
        };
        let jalan = ada(&["walk", "jalan", "run", "lari"]);
        let tanah = jalan || ada(&["idle", "diam"]);
        Rentang {
            nama: nama.into(),
            dari,
            sampai,
            daur: arah != 2
                && (tanah
                    || ada(&[
                        "fly", "terbang", "spin", "putar", "loop", "float", "swim", "renang",
                    ])),
            tanah,
            jalan,
        }
    };
    let t = &b.g.isi.tag;
    if t.is_empty() {
        return vec![buat(&b.niat.nama, 0, b.g.n - 1, 0)];
    }
    t.iter()
        .map(|t| buat(&t.nama, t.dari, t.sampai, t.arah))
        .collect()
}

fn animasi(b: &Bahasan, o: &mut Vec<Temuan>) {
    let p = &b.peta;
    if p.n < 2 {
        return;
    }
    let ukur: Vec<(usize, Option<Kotak>)> = (0..p.n)
        .map(|f| {
            let n = (0..p.w * p.h).filter(|i| p.isi(f, *i)).count();
            (n, p.kotak(|i| p.isi(f, i)))
        })
        .collect();
    for r in rentang(b).into_iter().filter(|r| r.sampai > r.dari) {
        let n = r.sampai - r.dari + 1;
        kembar(b, &r, n, o);
        if r.daur && n >= 3 {
            sambungan(b, &r, o);
        }
        volume(&ukur, &r, n, o);
        // kaki benda 3D yang dilihat miring memang naik-turun di layar saat melangkah
        if r.tanah && !b.niat.dicetak {
            goyang(&ukur, &r, o);
        }
    }
}

fn kembar(b: &Bahasan, r: &Rentang, n: usize, o: &mut Vec<Temuan>) {
    let p = &b.peta;
    let sama: Vec<usize> = (r.dari + 1..=r.sampai)
        .filter(|f| p.frame[*f] == p.frame[f - 1])
        .collect();
    let Some(&f) = sama.first() else { return };
    let d = &b.g.isi.durasi;
    let t = if sama.len() + 1 == n {
        Temuan::baru(
            "frame_kembar",
            Berat::Sedang,
            sama.len() as f64,
            format!("semua {n} frame '{}' sama, tidak ada gerak", r.nama),
            "Beri frames= ke bentuk yang bergerak, beri layer move=, atau jadikan satu frame"
                .into(),
        )
    } else {
        // frame yang menahan gerak lebih murah ditulis sebagai ms
        let lama: u32 = d[f - 1] as u32 + d[f] as u32;
        Temuan::baru(
            "frame_kembar",
            Berat::Rendah,
            sama.len() as f64,
            format!("frame {} sama dengan frame {f}", f + 1),
            if b.g.bergerak {
                "Kurangi frames= dan naikkan ms=, atau besarkan angka di move=".into()
            } else {
                format!("Hapus frame {} dan beri frame {f} ms {lama}", f + 1)
            },
        )
    };
    o.push(Temuan {
        frame: f + 1,
        w: p.w,
        h: p.h,
        ..t
    });
}

fn beda_frame(p: &Peta, a: usize, b: usize) -> f64 {
    let (mut beda, mut isi) = (0, 0);
    for (x, y) in p.frame[a].iter().zip(&p.frame[b]) {
        beda += (x != y) as usize;
        isi += (*x != KOSONG || *y != KOSONG) as usize;
    }
    beda as f64 / isi.max(1) as f64
}

/// Lompatan dari frame terakhir ke pertama. Dibandingkan dengan perpindahan terbesar di
/// dalamnya, jadi gerak yang memang cepat tidak kena.
fn sambungan(b: &Bahasan, r: &Rentang, o: &mut Vec<Temuan>) {
    let p = &b.peta;
    let terbesar = (r.dari + 1..=r.sampai)
        .map(|f| beda_frame(p, f - 1, f))
        .fold(0., f64::max);
    let s = beda_frame(p, r.sampai, r.dari);
    let t = if s == 0. && terbesar > 0. {
        // pose yang ditahan beberapa frame: hanya boros, tidak tersendat
        let ditahan = p.frame[r.dari] == p.frame[r.dari + 1];
        Temuan::baru(
            "sambungan",
            if ditahan {
                Berat::Rendah
            } else {
                Berat::Sedang
            },
            0.,
            format!(
                "frame terakhir '{}' sama dengan yang pertama, putarannya tersendat",
                r.nama
            ),
            if b.g.bergerak {
                "Kurangi frames= dan naikkan ms=, atau besarkan angka di move=".into()
            } else {
                format!("Hapus frame {}", r.sampai + 1)
            },
        )
    } else if s > 2. * terbesar && s > 0.3 {
        Temuan::baru(
            "sambungan",
            Berat::Sedang,
            s,
            format!(
                "'{}' melompat saat mengulang: {:.0}% piksel berubah, di dalamnya paling banyak {:.0}%",
                r.nama,
                s * 100.,
                terbesar * 100.
            ),
            format!(
                "Tambah frame antara {} dan {}, atau pakai direction=pingpong",
                r.sampai + 1,
                r.dari + 1
            ),
        )
    } else {
        return;
    };
    o.push(Temuan {
        frame: r.sampai + 1,
        w: p.w,
        h: p.h,
        ..t
    });
}

/// Luas isi yang berubah mendadak. Benda berputar memang menyempit dengan tinggi tetap, jadi
/// dikecualikan. Gerak berulang: 25% antar frame (squash yang menjaga isi hanya belasan persen).
/// Gerak lain: hanya satu frame yang 40% berbeda dari dua tetangganya yang hampir sama.
fn volume(ukur: &[(usize, Option<Kotak>)], r: &Rentang, n: usize, o: &mut Vec<Temuan>) {
    let tinggi: Vec<usize> = (r.dari..=r.sampai)
        .filter_map(|f| ukur[f].1.as_ref().map(Kotak::h))
        .collect();
    if tinggi.len() < n {
        return;
    }
    let rentang = |v: &[usize]| v.iter().max().unwrap_or(&0) - v.iter().min().unwrap_or(&0);
    let lebar: Vec<usize> = (r.dari..=r.sampai)
        .filter_map(|f| ukur[f].1.as_ref().map(Kotak::w))
        .collect();
    if rentang(&tinggi) <= 1 && rentang(&lebar) > 2 {
        return;
    }
    let a = |f: usize| ukur[f].0 as f64;
    let ubah = |x: f64, y: f64| (x - y).abs() / x.max(y).max(1.);
    let parah = if r.daur {
        (r.dari + 1..=r.sampai)
            .map(|f| (ubah(a(f), a(f - 1)), f, f - 1))
            .filter(|t| t.0 >= 0.25)
            .max_by(|x, y| x.0.total_cmp(&y.0).then(y.1.cmp(&x.1)))
    } else {
        (r.dari + 1..r.sampai)
            .filter(|f| {
                let (k, t, l) = (a(f - 1), a(*f), a(f + 1));
                ubah(k, l) <= 0.1 && ubah(t, k) >= 0.4 && ubah(t, l) >= 0.4
            })
            .map(|f| (ubah(a(f), a(f - 1)), f, f - 1))
            .max_by(|x, y| x.0.total_cmp(&y.0).then(y.1.cmp(&x.1)))
    };
    if let Some((u, f, lalu)) = parah
        && let Some(k) = &ukur[f].1
    {
        o.push(
            Temuan::baru(
                "volume",
                Berat::Sedang,
                u,
                format!(
                    "luas badan berubah {:.0}% dari frame {} ke {} ({} ke {} piksel)",
                    u * 100.,
                    lalu + 1,
                    f + 1,
                    ukur[lalu].0,
                    ukur[f].0
                ),
                "Kalau ditinggikan, sempitkan sebanding: lebar x tinggi kira-kira tetap".into(),
            )
            .di(f, k),
        );
    }
}

/// Titik tapak naik-turun. Makhluk melayang ikut bergerak seluruhnya, jadi untuk idle gerak
/// yang kaku (atas dan bawah bergeser sama) dilewati.
fn goyang(ukur: &[(usize, Option<Kotak>)], r: &Rentang, o: &mut Vec<Temuan>) {
    let k: Vec<(usize, &Kotak)> = (r.dari..=r.sampai)
        .filter_map(|f| Some((f, ukur[f].1.as_ref()?)))
        .collect();
    let Some(lantai) = k.iter().map(|k| k.1.y1).max() else {
        return;
    };
    let kaku = k.windows(2).all(|w| w[0].1.h() == w[1].1.h());
    if kaku && !r.jalan {
        return;
    }
    // lantai = baris terbawah yang paling sering dipakai
    let sering = |y: usize| k.iter().filter(|k| k.1.y1 == y).count();
    let dasar = (0..=lantai)
        .max_by_key(|y| (sering(*y), *y))
        .unwrap_or(lantai);
    let Some((f, kotak)) = k
        .iter()
        .max_by_key(|k| (k.1.y1.abs_diff(dasar), std::cmp::Reverse(k.0)))
    else {
        return;
    };
    let geser = kotak.y1.abs_diff(dasar);
    if geser == 0 {
        return;
    }
    let arah = if kotak.y1 > dasar { "atas" } else { "bawah" };
    o.push(
        Temuan::baru(
            "goyang",
            if geser > 1 {
                Berat::Sedang
            } else {
                Berat::Rendah
            },
            geser as f64,
            format!(
                "tapak '{}' bergeser {geser} piksel: y={} di frame {}, biasanya {dasar}",
                r.nama,
                kotak.y1,
                f + 1
            ),
            format!("Geser isi frame {} ke {arah} {geser} piksel", f + 1),
        )
        .di(
            *f,
            &Kotak {
                y0: kotak.y1,
                ..**kotak
            },
        ),
    );
}

#[cfg(test)]
mod uji {
    use super::*;

    fn kode(resep: &str) -> Vec<&'static str> {
        let mut k: Vec<_> = periksa(resep, Path::new("."), None)
            .unwrap()
            .iter()
            .map(|t| t.kode)
            .collect();
        k.sort();
        k.dedup();
        k
    }
    fn ada(resep: &str, k: &str) {
        assert!(
            kode(resep).contains(&k),
            "{k} tidak ditemukan: {:?}\n{resep}",
            kode(resep)
        );
    }
    fn bersih(resep: &str, k: &str) {
        assert!(!kode(resep).contains(&k), "{k} salah alarm\n{resep}");
    }

    /// bola dengan cahaya dari kiri atas, tanpa cacat
    const BOLA: &str = "art bola size=32 outline=#3a1030
circle color=#9c2f5a at=16,16 radius=12
circle color=#d4495a at=14,14 radius=9
circle color=#f08a62 at=12,12 radius=5
";

    #[test]
    fn bola_bercahaya_dari_samping_tidak_dikritik() {
        assert_eq!(kode(BOLA), Vec::<&str>::new());
    }

    #[test]
    fn bantal_dan_pita() {
        let bantal = "art a size=32\ncircle color=#9c2f5a at=16,16 radius=14\ncircle color=#d4495a at=16,16 radius=10\ncircle color=#f08a62 at=16,16 radius=6\n";
        ada(bantal, "bantal");
        bersih(bantal, "pita");
        // sumber cahaya memang terang di tengah
        bersih(
            &bantal.replace("art a size=32", "art a size=32\nlayer api blend=add"),
            "bantal",
        );
        let pita = "art a size=32\ncircle color=#9c2f5a at=16,16 radius=14\ncircle color=#d4495a at=16,16 radius=11\ncircle color=#f08a62 at=16,16 radius=10\n";
        ada(pita, "pita");
        // tepi tombol: strip lurus satu piksel
        bersih(
            "art a size=32\nrect color=#9c2f5a at=2,2 size=28,28\nrect color=#d4495a at=5,5 size=22,22\nrect color=#f08a62 at=6,6 size=20,20\n",
            "pita",
        );
    }

    #[test]
    fn yatim_hanya_yang_tidak_disengaja() {
        // dua kotak menyisakan satu piksel
        let sisa = "art a size=16\nrect color=#3050c0 at=2,2 size=12,12\nrect color=#f0e060 at=5,5 size=3,3\nrect color=#3050c0 at=5,5 size=3,2\nrect color=#3050c0 at=5,5 size=2,3\n";
        ada(sisa, "yatim");
        bersih(
            "art a size=16\nrect color=#3050c0 at=2,2 size=12,12\npixel color=#f0e060 p=7,7\n",
            "yatim",
        );
        bersih(
            "art a size=16\nrect color=#3050c0 at=2,2 size=12,12\nnoise color=#f0e060 density=.02\n",
            "yatim",
        );
    }

    #[test]
    fn tonjolan_lingkaran_dan_radius_pengganti() {
        let r = "art a size=32\ncircle color=#3050c0 at=16.5,16.5 radius=10\n";
        let t = periksa(r, Path::new("."), None).unwrap();
        let t = t.iter().find(|t| t.kode == "tonjol").unwrap();
        assert_eq!((t.nilai, t.x, t.y), (4., 16, 6), "{t:?}");
        let radius = t.saran.strip_prefix("Pakai ").unwrap();
        bersih(&r.replace("radius=10", radius), "tonjol");
        bersih(&r.replace("16.5,16.5", "16,16"), "tonjol");
    }

    #[test]
    fn gerigi_hanya_tangga_yang_tidak_rata() {
        // baris demi baris, kanan bertambah 3,1,3,1,3
        let tangga = |l: &[usize]| {
            let mut r = "art a size=40\n".to_string();
            let mut w = 4;
            for (y, n) in l.iter().enumerate() {
                w += n;
                r.push_str(&format!("rect color=#3050c0 at=2,{} size={w},1\n", y + 4));
            }
            r
        };
        ada(&tangga(&[3, 1, 3, 1, 3, 1, 3]), "gerigi");
        bersih(&tangga(&[2, 3, 2, 3, 2, 3, 2]), "gerigi");
        bersih(&tangga(&[5, 3, 2, 1, 1, 2, 3, 5]), "gerigi");
    }

    #[test]
    fn bentuk_biasa_tidak_bergerigi() {
        // garis, oval, dan awan di banyak ukuran: rasterisasinya sudah benar
        for i in 0..60 {
            let (a, b) = (5 + i % 11, 4 + i % 7);
            for s in [
                format!(
                    "circle color=#3050c0 at=20,20 radius={a}.{},{b}.{}",
                    i % 10,
                    i % 3
                ),
                format!(
                    "line color=#3050c0 p=3,{a};36,{} width={}",
                    20 + b,
                    1 + i % 4
                ),
                format!("poly color=#3050c0 p=4,{a};35,{b};{},36", 8 + i % 20),
                format!(
                    "circle color=#3050c0 at=14,20 radius={a}\ncircle color=#3050c0 at=25,22 radius={b}"
                ),
            ] {
                bersih(&format!("art a size=40\n{s}\n"), "gerigi");
            }
        }
    }

    #[test]
    fn terpotong_butuh_bukti() {
        ada(
            "art a size=16\ncircle color=#3050c0 at=8,3 radius=6\n",
            "terpotong",
        );
        // pas di kanvas, tile, dan bentuk luar yang tertutup
        bersih(
            "art a size=16\ncircle color=#3050c0 at=8,8 radius=8\n",
            "terpotong",
        );
        bersih(
            "art a size=16\nrect color=#3050c0 at=-2,-2 size=20,20\n",
            "terpotong",
        );
        bersih(
            "art a size=16\nrect color=#3050c0 at=-2,6 size=20,20\n",
            "terpotong",
        );
        ada(
            "art a size=16 outline=#101020\nrect color=#3050c0 at=0,4 size=8,8\n",
            "terpotong",
        );
    }

    #[test]
    fn kontras_dan_palet() {
        let dua = |a: &str, b: &str| {
            format!(
                "art a size=24\nrect color={a} at=2,2 size=20,20\nlayer baju\nrect color={b} at=6,6 size=10,10\n"
            )
        };
        ada(&dua("#3f8f50", "#48995a"), "kontras");
        bersih(&dua("#3f8f50", "#7ddc6b"), "kontras");
        bersih(&dua("#3f8f50", "#c04040"), "kontras");
        ada(&dua("#3f8f50", "#40914f"), "palet_kembar");
        // tepi halus membuat warna campuran yang bukan pilihan siapa pun
        bersih(
            "art a size=32 smooth=1\ncircle color=#2f7d46 at=16,16 radius=13\ncircle color=#8fe0a4 at=14,14 radius=8\n",
            "kontras",
        );
    }

    #[test]
    fn gradasi_dan_bidang_polos() {
        let g = |a: &str, b: &str, c: &str| {
            format!(
                "art a size=32\ncircle color={a} at=16,16 radius=13\ncircle color={b} at=14,14 radius=10\ncircle color={c} at=12,12 radius=6\n"
            )
        };
        ada(&g("#4d9238", "#5da845", "#79c45a"), "ramp_lurus");
        bersih(&g("#9c2f5a", "#d4495a", "#f08a62"), "ramp_lurus");
        bersih(&g("#505050", "#808080", "#b0b0b0"), "ramp_lurus");
        ada(
            "art a size=32\ncircle color=#3050c0 at=16,16 radius=13\n",
            "datar",
        );
        bersih(
            "art a size=32\nrect color=#3050c0 at=2,2 size=28,28\n",
            "datar",
        );
    }

    #[test]
    fn siluet_tipis_dan_kanvas_kosong() {
        ada(
            "art a size=32\nline color=#3050c0 p=3.5,2;3.5,30 width=1\nline color=#3050c0 p=11.5,2;11.5,30 width=1\nline color=#3050c0 p=2,9.5;30,9.5 width=1\nline color=#3050c0 p=2,20.5;30,20.5 width=1\npixel color=#3050c0 p=20,2\n",
            "siluet",
        );
    }

    #[test]
    fn animasi() {
        let gerak = |kepala: &str, badan: &[(f64, f64, f64)], tag: &str| {
            let mut r = format!("art {kepala} size=40 frames={}\n", badan.len());
            for (i, (y, rx, ry)) in badan.iter().enumerate() {
                r.push_str(&format!(
                    "circle color=#3050c0 at=20,{y} radius={rx},{ry} frames={}\n",
                    i + 1
                ));
            }
            r + tag
        };
        let t = "tag idle frames=1,4\n";
        let baik = [
            (28., 10., 8.),
            (27., 9., 9.),
            (28., 10., 8.),
            (29., 11., 7.),
        ];
        let k = kode(&gerak("a", &baik, t));
        assert!(
            !k.iter()
                .any(|k| ["volume", "goyang", "sambungan", "frame_kembar"].contains(k)),
            "{k:?}"
        );
        let mut buruk = baik;
        buruk[1] = (23., 9., 13.);
        ada(&gerak("a", &buruk, t), "volume");
        buruk = baik;
        buruk[1].0 = 24.;
        ada(&gerak("a", &buruk, t), "goyang");
        // lompat memang meninggalkan tanah
        bersih(&gerak("a", &buruk, "tag lompat frames=1,4\n"), "goyang");
        let kembar = [baik[0], baik[1], baik[1], baik[3]];
        ada(&gerak("a", &kembar, t), "frame_kembar");
        let ulang = [baik[0], baik[1], baik[3], baik[0]];
        ada(&gerak("a", &ulang, t), "sambungan");
        bersih(&gerak("a", &ulang, "tag pukul frames=1,4\n"), "sambungan");
        // koin berputar: menyempit dengan tinggi tetap
        let koin = [
            (20., 12., 12.),
            (20., 8., 12.),
            (20., 3., 12.),
            (20., 8., 12.),
        ];
        bersih(&gerak("koin_putar", &koin, ""), "volume");
    }

    #[test]
    fn contoh_bawaan_hanya_dapat_saran_ringan() {
        for c in crate::bangun::CONTOH
            .iter()
            .filter(|c| tabel::macam(c.2) == Macam::Gambar)
        {
            for t in periksa(c.2, Path::new("contoh"), None).unwrap() {
                assert_eq!(t.berat, Berat::Rendah, "{}: {t:?}", c.0);
            }
        }
    }

    /// bentuk acak, sering di luar kanvas: tidak boleh panik, dan letaknya harus di dalam gambar
    #[test]
    fn resep_acak_tidak_membuat_panik() {
        let mut s = 7u64;
        let mut acak = |n: u64| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s % n
        };
        for _ in 0..1500 {
            let (w, h, n) = (4 + acak(29), 4 + acak(29), 1 + acak(4));
            let tepi = [
                "",
                " outline=#101020",
                " smooth=1",
                " outline=#101020 smooth=1",
            ][acak(4) as usize];
            let mut r = format!("art a size={w},{h} frames={n}{tepi}\n");
            for i in 0..1 + acak(6) {
                let c = ["#3050c0", "#3858c8", "#90a0f0", "#c04040", "none"][acak(5) as usize];
                let (x, y) = (acak(44) as f64 / 2. - 6., acak(44) as f64 / 2. - 6.);
                let (a, b) = (1 + acak(14), 1 + acak(14));
                r.push_str(&match acak(6) {
                    0 => format!("rect color={c} at={x},{y} size={a},{b}"),
                    1 => format!("circle color={c} at={x},{y} radius={a},{b}"),
                    2 => format!("line color={c} p={x},{y};{a},{b} width=1"),
                    3 => format!("pixel color={c} p={a},{b};{x},{y}"),
                    4 => format!(
                        "layer l{i} opacity=.{}\nrect color={c} at={x},{y} size={a},{b}",
                        1 + acak(9)
                    ),
                    _ => format!("noise color={c} density=.1"),
                });
                r.push_str(&format!(" frames={}\n", 1 + acak(n)));
            }
            if n > 1 {
                r.push_str(&format!("tag walk frames=1,{n}\n"));
            }
            let g = crate::gaya::belajar(&[("a".into(), r.clone(), Path::new("."))]).ok();
            let t = periksa(&r, Path::new("."), g.as_ref()).unwrap_or_else(|e| panic!("{e}\n{r}"));
            for t in &t {
                let dalam =
                    t.x + t.w <= w as usize && t.y + t.h <= h as usize && t.frame <= n as usize;
                assert!(dalam, "{t:?}\n{r}");
                assert!(
                    !t.kode.starts_with("gaya_"),
                    "dikritik gayanya sendiri: {t:?}\n{r}"
                );
            }
            crate::mata::teks(&r, Path::new("."), &Default::default()).unwrap();
        }
    }

    #[test]
    fn gambar_terbesar_tetap_selesai() {
        let r = "art a size=512 frames=32\nnoise color=#3050c0 density=.5\nnoise color=#c05030 density=.3 seed=4\n";
        let t = std::time::Instant::now();
        periksa(r, Path::new("."), None).unwrap();
        assert!(t.elapsed().as_secs() < 60, "{:?}", t.elapsed());
    }
}
