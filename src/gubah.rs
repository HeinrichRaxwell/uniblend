//! Pembantu menggubah: usul akor dan melodi dari aturan musik, variasi efek suara, dan
//! pemeriksaan yang menyebut masalahnya dengan kata biasa. Semuanya tanpa acak: masukan dan
//! `seed` yang sama selalu memberi hasil yang sama.
use crate::kritik::{self, Berat, Temuan};
use crate::suara::{self, Efek, Jalur, Lagu, Langkah, Langkah::*, NADA};
use crate::tabel::{self, Macam};
use crate::{efek, lagu};
use std::path::Path;

const MAYOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
const MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];

/// bilangan semu acak yang tetap antar versi dan mesin
struct Acak(u64);
impl Acak {
    fn baru(seed: u64, bumbu: u64) -> Self {
        Acak(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ bumbu.wrapping_mul(0xd1b5_4a32_d192_ed03))
    }
    fn lanjut(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn sampai(&mut self, n: usize) -> usize {
        (self.lanjut() % n as u64) as usize
    }
    /// -1 sampai 1
    fn geser(&mut self) -> f64 {
        (self.lanjut() >> 11) as f64 / (1u64 << 52) as f64 - 1.
    }
    fn pilih<'a, T: ?Sized>(&mut self, l: &[&'a T]) -> &'a T {
        l[self.sampai(l.len())]
    }
}

/// setengah nada dari nada dasar lagu
fn setengah(der: i32, minor: bool) -> i32 {
    let s = if minor { MINOR } else { MAYOR };
    s[(der - 1).rem_euclid(7) as usize] + 12 * (der - 1).div_euclid(7)
}
fn nama_nada(der: i32, l: &Lagu) -> &'static str {
    NADA[(l.nada as i32 + setengah(der, l.minor)).rem_euclid(12) as usize]
}
/// misalnya Dm, atau Bdim untuk akor berkurang
fn nama_akor(a: i32, l: &Lagu) -> String {
    let (d, t, k) = (
        setengah(a, l.minor),
        setengah(a + 2, l.minor),
        setengah(a + 4, l.minor),
    );
    let sifat = match (t - d, k - d) {
        (3, 6) => "dim",
        (3, _) => "m",
        _ => "",
    };
    format!("{}{sifat}", nama_nada(a, l))
}
fn nada_akor(der: i32, akor: i32) -> bool {
    matches!((der - akor).rem_euclid(7), 0 | 2 | 4)
}

// ---- akor

pub const SUASANA: [&str; 5] = ["ceria", "tenang", "megah", "sedih", "tegang"];
/// Empat bar per pola. Bar terakhirnya selalu menarik kembali ke akor pertama.
const PROGRESI: [&[[i32; 4]]; 5] = [
    &[[1, 5, 6, 4], [1, 4, 1, 5], [1, 6, 4, 5], [1, 4, 2, 5]],
    &[[1, 3, 4, 5], [1, 4, 6, 4], [1, 6, 2, 4], [1, 4, 1, 4]],
    &[[1, 4, 6, 5], [1, 5, 4, 5], [1, 3, 6, 4], [1, 6, 3, 4]],
    &[[1, 6, 3, 7], [1, 4, 6, 5], [1, 6, 4, 5], [1, 3, 6, 4]],
    &[[1, 1, 6, 7], [1, 6, 1, 5], [1, 4, 1, 7], [1, 1, 4, 5]],
];

/// akor untuk sejumlah bar, dan apakah suasananya butuh skala minor
pub fn akor(suasana: &str, bar: usize, seed: u64) -> Result<(Vec<i32>, bool), String> {
    let s = SUASANA.iter().position(|s| *s == suasana).ok_or_else(|| {
        format!(
            "suasana '{suasana}' tidak ada, yang ada: {}{}",
            SUASANA.join(", "),
            tabel::saran(suasana, SUASANA.iter().copied())
        )
    })?;
    let p = PROGRESI[s];
    let mulai = (seed % p.len() as u64) as usize;
    // frasa genap memakai pola yang sama, frasa ganjil pola lain: berulang tapi tidak datar
    let lain = (mulai + 1 + (seed / p.len() as u64) as usize % (p.len() - 1)) % p.len();
    let mut o: Vec<i32> = (0..bar)
        .map(|i| p[if i / 4 % 2 == 0 { mulai } else { lain }][i % 4])
        .collect();
    if bar > 1
        && let Some(a) = o.last_mut()
        && !kembali(*a, 1)
    {
        *a = 5
    }
    Ok((o, s >= 3))
}
/// Apakah akor `dari` menarik ke akor `ke`: turun kuint atau kuart, atau bersebelahan.
fn kembali(dari: i32, ke: i32) -> bool {
    matches!((dari - ke).rem_euclid(7), 1 | 3 | 4 | 6)
}

// ---- melodi

/// Irama satu bar dalam seperdelapan. Negatif = diam.
const IRAMA_A: [&[i32]; 6] = [
    &[2, 1, 1, 2, 2],
    &[3, 1, 2, 2],
    &[1, 1, 2, 2, 2],
    &[3, 3, 2],
    &[2, 2, 2, 1, 1],
    &[2, 1, 1, 4],
];
const IRAMA_B: [&[i32]; 5] = [
    &[4, 2, 2],
    &[2, 2, 3, -1],
    &[1, 1, 1, 1, 2, 2],
    &[3, 1, 4],
    &[2, 1, 1, 3, -1],
];
const IRAMA_AKHIR: [&[i32]; 4] = [
    &[2, 2, 3, -1],
    &[2, 1, 1, 3, -1],
    &[4, 3, -1],
    &[3, 1, 2, -2],
];
/// tinggi tujuan tiap bar di satu frasa: melengkung, naik bertahap, menurun, bergelombang
const KONTUR: [[i32; 4]; 4] = [[5, 6, 8, 5], [3, 5, 7, 5], [8, 7, 5, 3], [5, 8, 6, 4]];
const RENDAH: i32 = 1;
const TINGGI: i32 = 10;

/// Melodi untuk akor yang ada: nada akor di ketukan kuat, langkah sambung di antaranya, motif
/// bar pertama diulang dengan nada yang menyesuaikan akor, dan akhir yang mengantar ke awal.
pub fn melodi(akor: &[i32], seed: u64) -> Vec<Langkah> {
    let mut r = Acak::baru(seed, 1);
    let (a, b) = (r.pilih(&IRAMA_A), r.pilih(&IRAMA_B));
    let akhir = r.pilih(&IRAMA_AKHIR);
    let kontur = KONTUR[r.sampai(KONTUR.len())];
    // bentuk motif: seberapa jauh tiap not dari tujuan barnya
    let mut motif = |n: usize| -> Vec<i32> {
        (0..n)
            .map(|i| if i == 0 { 0 } else { r.sampai(5) as i32 - 2 })
            .collect()
    };
    let (motif_a, motif_b) = (motif(6), motif(6));

    struct Not {
        mulai: usize,
        lama: usize,
        akor: i32,
        /// berbunyi di ketukan 1 atau 3
        kuat: bool,
        tujuan: i32,
        der: i32,
    }
    let n = akor.len();
    let mut l: Vec<Not> = vec![];
    for (bar, ak) in akor.iter().enumerate() {
        let tutup = bar + 1 == n || bar % 4 == 3;
        let (irama, motif): (&[i32], &[i32]) = match bar % 4 {
            _ if tutup => (akhir, &[0; 6]),
            1 => (b, &motif_b),
            _ => (a, &motif_a),
        };
        // frasa kedua sedikit lebih tinggi supaya lagu punya puncak
        let pusat = kontur[bar % 4] + (bar / 4 % 2) as i32;
        let (mut di, mut k) = (0, 0);
        for d in irama {
            let lama = d.unsigned_abs() as usize;
            if *d > 0 {
                l.push(Not {
                    mulai: bar * 8 + di,
                    lama,
                    akor: *ak,
                    kuat: di == 0 || (di <= 4 && di + lama > 4),
                    tujuan: (pusat + motif[k]).clamp(RENDAH, TINGGI),
                    der: 0,
                });
                k += 1;
            }
            di += lama;
        }
    }

    // ketukan kuat dulu: nada akor terdekat dari tujuannya, tanpa lompatan besar
    let (mut dulu, mut sama, mut awal) = (None::<i32>, 0, 0);
    let jumlah = l.len();
    for i in 0..jumlah {
        let terakhir = i + 1 == jumlah;
        if !l[i].kuat && !terakhir {
            continue;
        }
        // di bar terakhir, arahnya pulang ke not pertama
        if i > 0 && l[i].mulai / 8 == n - 1 {
            l[i].tujuan = awal
        }
        let (tujuan, ak) = (l[i].tujuan, l[i].akor);
        let harga = |p: i32| {
            let mut h = (p - tujuan).abs() * 2;
            if let Some(d) = dulu {
                h += ((p - d).abs() - 4).max(0) * 20 + (p == d) as i32 * (1 + 4 * sama);
            }
            if terakhir {
                // berhenti di nada dasar kalau akornya mengizinkan
                h += ((p - awal).abs() - 2).max(0) * 30 - 3 * ((p - 1).rem_euclid(7) == 0) as i32;
            }
            h
        };
        let p = (RENDAH..=TINGGI)
            .filter(|p| nada_akor(*p, ak))
            .min_by_key(|p| harga(*p))
            .unwrap_or(ak);
        sama = if dulu == Some(p) { sama + 1 } else { 0 };
        if i == 0 {
            awal = p
        }
        dulu = Some(p);
        l[i].der = p
    }

    // lalu not di antaranya: melangkah menuju nada kuat berikutnya
    let mut i = 0;
    while i < jumlah {
        let mut j = i + 1;
        while j < jumlah && l[j].der == 0 {
            j += 1
        }
        if j < jumlah {
            let (p, q, m) = (l[i].der, l[j].der, (j - i) as i32);
            for k in 1..m {
                let arah = if l[i + k as usize].tujuan >= p { 1 } else { -1 };
                let x = match q - p {
                    // sama tinggi: singgah ke nada sebelahnya lalu kembali
                    0 => p + if k % 2 == 1 { arah } else { 0 },
                    // bersebelahan: lewati sedikit lalu turun kembali
                    d if d.abs() == 1 && k == m - 1 => q + d,
                    d => p + (d as f64 * k as f64 / m as f64).round() as i32,
                };
                l[i + k as usize].der = if (RENDAH - 1..=TINGGI + 1).contains(&x) {
                    x
                } else {
                    p
                }
            }
        }
        i = j
    }

    let mut o = vec![Diam; n * 8];
    for x in &l {
        o[x.mulai..x.mulai + x.lama].fill(Tahan);
        o[x.mulai] = Nada(x.der)
    }
    o
}

// ---- variasi efek suara

pub const BANYAK_VARIASI: usize = 6;

/// Beberapa suara di sekitar suara sekarang. Tinggi nadanya disebar merata supaya tidak ada
/// dua yang terdengar sama.
pub fn variasi(e: &Efek, seed: u64) -> Vec<Efek> {
    const SEBAR: [f64; BANYAK_VARIASI] = [-1., 3.5, -3.5, 1.5, -2., 5.];
    let mut r = Acak::baru(seed, 2);
    let putar = r.sampai(BANYAK_VARIASI);
    let bulat = |x: f64, d: f64, lo: f64, hi: f64| ((x * d).round() / d).clamp(lo, hi);
    (0..BANYAK_VARIASI)
        .map(|i| {
            // dalam setengah nada
            let nada = 2f64.powf((SEBAR[(i + putar) % BANYAK_VARIASI] + r.geser() * 0.5) / 12.);
            let lama = 1. + r.geser() * 0.25;
            let luruh = 1. + r.geser() * 0.35;
            match e {
                Efek::Jadi(j) => Efek::Jadi(suara::Jadi {
                    jenis: j.jenis.clone(),
                    nada: bulat(j.nada * nada, 100., 0.25, 4.),
                    durasi: bulat(j.durasi * lama, 100., 0.05, 3.),
                    benih: (1 + r.sampai(99_999)) as f64,
                }),
                Efek::Susun(l) => Efek::Susun(
                    l.iter()
                        .map(|b| suara::Bunyi {
                            frek: b
                                .frek
                                .iter()
                                .map(|f| bulat(f * nada, 1., 20., 12000.))
                                .collect(),
                            lama: bulat(b.lama * lama, 1000., 0.01, 3.),
                            // jarak antar nada ikut, supaya iramanya tetap
                            mulai: bulat(b.mulai * lama, 1000., 0., 3.),
                            luruh: bulat(b.luruh * luruh, 10., 0., 30.),
                            ..b.clone()
                        })
                        .collect(),
                ),
            }
        })
        .collect()
}

/// gelombang efek seperti yang akan ditulis ke WAV
fn dengar(seragam: &str) -> Result<Vec<f64>, String> {
    if seragam.lines().any(|b| b.contains(" jenis=")) {
        return lagu::sfx(seragam).map(|s| s.0);
    }
    efek::bunyikan(seragam)
}
/// WAV dari resep efek yang belum disimpan
pub fn wav_efek(resep: &str, sumber: &Path) -> Result<Vec<u8>, String> {
    if tabel::macam(resep) != Macam::Efek {
        return Err("aset ini bukan efek suara".into());
    }
    let s = dengar(&suara::seragam(resep, sumber)?)?;
    Ok(lagu::wav(&s, (0.89 / lagu::puncak(&s).max(1e-9)).min(1.)))
}

// ---- pemeriksaan

fn temuan(kode: &'static str, berat: Berat, nilai: f64, pesan: String, saran: &str) -> Temuan {
    Temuan::baru(kode, berat, nilai, pesan, saran.into())
}
/// letak di lagu: bar dan langkah mulai dari 1
fn di(mut t: Temuan, jalur: &str, bar: usize, langkah: usize) -> Temuan {
    t.lapis = Some(jalur.into());
    (t.x, t.y) = (bar, langkah);
    t
}

/// (langkah mulai, lama, derajat)
fn daftar_not(isi: &[Langkah]) -> Vec<(usize, usize, i32)> {
    let mut o: Vec<(usize, usize, i32)> = vec![];
    let mut bunyi = false;
    for (i, l) in isi.iter().enumerate() {
        match l {
            Nada(n) => {
                o.push((i, 1, *n));
                bunyi = true
            }
            Tahan if bunyi => {
                if let Some(x) = o.last_mut() {
                    x.1 += 1
                }
            }
            _ => bunyi = false,
        }
    }
    o
}

/// nada akor yang hanya berjarak setengah nada dari `der`; di situ bunyinya bergesekan
fn gesekan(der: i32, akor: i32, minor: bool) -> Option<i32> {
    [0, 2, 4].map(|k| akor + k).into_iter().find(|k| {
        matches!(
            (setengah(der, minor) - setengah(*k, minor)).rem_euclid(12),
            1 | 11
        )
    })
}

/// kritik terukur untuk `song` dan `sfx`
pub fn periksa(resep: &str, sumber: &Path) -> Result<Vec<Temuan>, String> {
    let s = suara::seragam(resep, sumber)?;
    let t = match tabel::macam(resep) {
        Macam::Lagu => periksa_lagu(&Lagu::baca(&s)?, &s)?,
        Macam::Efek => periksa_efek(&Efek::baca(&s)?, &s)?,
        _ => return Err("hanya untuk gambar 2D, musik, dan efek suara".into()),
    };
    Ok(kritik::pilih(t))
}

fn periksa_lagu(l: &Lagu, seragam: &str) -> Result<Vec<Temuan>, String> {
    use Berat::*;
    let mut o = vec![];
    // keras tiap jalur, tanpa nada rendah yang kurang terdengar di speaker kecil
    let keras = |j: &str| -> Result<f64, String> {
        let s = lagu::bunyikan(seragam, "full", Some(j))?.0;
        let (mut lp, mut e) = (0., 0.);
        for x in &s {
            lp += (x - lp) * 0.028; // sekitar 200 Hz
            e += (x - lp) * (x - lp)
        }
        Ok((e / s.len() as f64).sqrt())
    };
    let melodi = keras("melodi")?;
    let iringan = [
        ("petik", "pluck"),
        ("bass", "bass"),
        ("pad", "pad"),
        ("drum", "drum"),
    ]
    .into_iter()
    .map(|(j, en)| Ok((en, keras(j)?)))
    .collect::<Result<Vec<_>, String>>()?;
    if melodi < 1e-6 && iringan.iter().all(|i| i.1 < 1e-6) {
        o.push(temuan(
            "hening",
            Tinggi,
            0.,
            "lagu ini belum berisi not".into(),
            "Isi salah satu jalur, atau minta usulan melodi",
        ));
        return Ok(o);
    }
    let bar = l.akor.len();

    for j in l.jalur.iter().filter(|j| j.jenis == "bass") {
        for i in [0, 4, 8, 12] {
            let Nada(x) = j.isi[i] else { continue };
            let kena: Vec<(usize, i32)> = (0..bar)
                .filter_map(|b| {
                    let a = l.akor[b];
                    if nada_akor(x, 1) {
                        return None;
                    }
                    gesekan(a + x - 1, a, l.minor).map(|k| (b, k))
                })
                .collect();
            if let Some((b, k)) = kena.first() {
                let a = l.akor[*b];
                let t = temuan(
                    "bass_bentrok",
                    if i == 0 { Tinggi } else { Sedang },
                    kena.len() as f64,
                    format!(
                        "bass di langkah {} berbunyi {} sementara akornya {}, bergesekan dengan {} ({} dari {bar} bar)",
                        i + 1,
                        nama_nada(a + x - 1, l),
                        nama_akor(a, l),
                        nama_nada(*k, l),
                        kena.len()
                    ),
                    "Pakai 1 atau 5 di langkah itu",
                );
                o.push(di(t, "bass", b + 1, i + 1))
            }
        }
    }

    for j in l.jalur.iter().filter(|j| j.jenis == "melodi") {
        periksa_melodi(l, j, &mut o)
    }

    let (awal, akhir) = (l.akor[0], l.akor[bar - 1]);
    if bar > 1 && awal != akhir && !kembali(akhir, awal) {
        let t = temuan(
            "sambungan_akor",
            Rendah,
            akhir as f64,
            format!(
                "akor terakhir {} kurang menarik kembali ke {} saat lagu diulang",
                nama_akor(akhir, l),
                nama_akor(awal, l)
            ),
            "Akhiri dengan akor 5 atau 4",
        );
        o.push(di(t, "akor", bar, 1))
    }

    if melodi > 1e-4 {
        for (j, k) in iringan {
            let db = 20. * (k.max(1e-9) / melodi).log10();
            if db > BATAS_IMBANG {
                let t = temuan(
                    "tertutup",
                    Sedang,
                    db,
                    format!("{j} {db:.0} dB lebih keras dari melodi, jadi melodinya tertutup"),
                    "Kurangi not di jalur itu, atau buang baris yang kembar",
                );
                o.push(di(t, j, 0, 0))
            }
        }
    }
    Ok(o)
}
/// iringan sekeras ini di atas melodi membuat melodinya sulit didengar
const BATAS_IMBANG: f64 = 6.;

fn periksa_melodi(l: &Lagu, j: &Jalur, o: &mut Vec<Temuan>) {
    use Berat::*;
    let n = daftar_not(&j.isi);
    let (Some(pertama), Some(terakhir)) = (n.first(), n.last()) else {
        return;
    };
    let letak = |i: usize| (i / 8 + 1, i % 8 + 1);

    // not panjang yang bergesekan dengan akor bar tempat ia berbunyi
    for (mulai, lama, der) in &n {
        for b in mulai / 8..=(mulai + lama - 1) / 8 {
            let di_bar = (mulai + lama).min(b * 8 + 8) - (*mulai).max(b * 8);
            let a = l.akor[b];
            let Some(k) = gesekan(*der, a, l.minor) else {
                continue;
            };
            if di_bar < 3 || nada_akor(*der, a) {
                continue;
            }
            let (_, langkah) = letak((*mulai).max(b * 8));
            let t = temuan(
                "melodi_bentrok",
                Sedang,
                di_bar as f64,
                format!(
                    "{} ditahan {di_bar} langkah di atas akor {} dan bergesekan dengan {}",
                    nama_nada(*der, l),
                    nama_akor(a, l),
                    nama_nada(k, l)
                ),
                "Geser satu baris naik atau turun, atau pendekkan",
            );
            o.push(di(t, "melodi", b + 1, langkah))
        }
    }

    if j.isi.len() >= 16 {
        // diputar terus, jadi jedanya dihitung menyambung dari akhir ke awal
        let mut panjang = 0;
        let (mut kini, mut tahan) = (0, true);
        for l in j.isi.iter().chain(&j.isi) {
            tahan = match l {
                Diam => false,
                Nada(_) => true,
                Tahan => tahan,
            };
            kini = if tahan { kini + 1 } else { 0 };
            panjang = panjang.max(kini)
        }
        if panjang > 64 || panjang >= j.isi.len() {
            let t = temuan(
                "tanpa_jeda",
                Sedang,
                panjang.min(j.isi.len()) as f64 / 8.,
                "melodi tidak pernah berhenti, jadi melelahkan saat diulang".into(),
                "Kosongkan satu langkah di akhir bar ke-4",
            );
            o.push(di(t, "melodi", 0, 0))
        }
    }

    let (lo, hi) = n
        .iter()
        .fold((99, -99), |(a, b), x| (a.min(x.2), b.max(x.2)));
    if hi - lo > 11 {
        let t = temuan(
            "rentang_lebar",
            Sedang,
            (hi - lo) as f64,
            format!(
                "melodi merentang {} nada, dari {lo} sampai {hi}, sulit diingat",
                hi - lo + 1
            ),
            "Jaga dalam sekitar 10 nada: pindahkan yang paling jauh 7 nada mendekat",
        );
        o.push(di(t, "melodi", 0, 0))
    }
    for w in n.windows(2) {
        let d = (w[1].2 - w[0].2).abs();
        if d > 7 && hi - lo <= 11 {
            let (b, i) = letak(w[1].0);
            let t = temuan(
                "lompatan",
                Rendah,
                d as f64,
                format!("melodi melompat {d} nada sekaligus"),
                "Selipkan nada di antaranya",
            );
            o.push(di(t, "melodi", b, i))
        }
    }

    // ujung loop: not terakhir harus terasa selesai dan dekat dengan not pertama
    let jauh = (terakhir.2 - pertama.2).abs();
    let (b, i) = letak(terakhir.0);
    let menggantung = !nada_akor(terakhir.2, l.akor[b - 1]) && terakhir.1 >= 2;
    if jauh > 5 || menggantung {
        let pesan = if jauh > 5 {
            format!("not terakhir {jauh} nada dari not pertama, jadi ulangannya terasa melompat")
        } else {
            format!(
                "melodi berakhir di {} yang bukan bagian akor {}, jadi terasa menggantung",
                nama_nada(terakhir.2, l),
                nama_akor(l.akor[b - 1], l)
            )
        };
        let t = temuan(
            "sambungan_melodi",
            Sedang,
            jauh as f64,
            pesan,
            "Akhiri di nada akor bar itu yang dekat dengan not pertama",
        );
        o.push(di(t, "melodi", b, i))
    }
}

fn periksa_efek(e: &Efek, seragam: &str) -> Result<Vec<Temuan>, String> {
    use Berat::*;
    let mut o = vec![];
    let s = dengar(seragam)?;
    let puncak = lagu::puncak(&s);
    let detik = s.len() as f64 / lagu::SR as f64;
    if puncak < 0.2 {
        o.push(temuan(
            "pelan",
            if puncak < 0.02 { Tinggi } else { Sedang },
            puncak,
            format!("puncaknya hanya {:.0}% dari keras penuh", puncak * 100.),
            "Naikkan vol=",
        ))
    }
    if let Some(i) = s.iter().position(|x| x.abs() > puncak * 0.05)
        && i > lagu::SR / 25
    {
        let ms = i as f64 * 1000. / lagu::SR as f64;
        o.push(temuan(
            "terlambat",
            Sedang,
            ms,
            format!("{ms:.0} ms pertama hening, jadi suaranya terasa terlambat di game"),
            "Kurangi start= semua nada",
        ))
    }
    if detik > 2. {
        o.push(temuan(
            "panjang",
            Rendah,
            detik,
            format!("{detik:.1} detik, panjang untuk efek yang sering berbunyi"),
            "Pendekkan di bawah 1 detik kalau dipakai berulang",
        ))
    }
    let Efek::Susun(l) = e else { return Ok(o) };
    for (i, b) in l.iter().enumerate() {
        let rata = b.frek.iter().sum::<f64>() / b.frek.len() as f64;
        let tajam = matches!(b.gelombang.as_str(), "square" | "saw");
        // baru mengganggu kalau tidak cepat hilang
        if tajam && rata > 2500. && b.lama > 0.12 && b.keras > 0.3 && b.luruh < 6. {
            o.push(di(
                temuan(
                    "melengking",
                    Sedang,
                    rata,
                    format!(
                        "nada {} bertahan di {rata:.0} Hz dan menusuk telinga",
                        i + 1
                    ),
                    "Turunkan freq= di bawah 2000, atau pakai wave=triangle",
                ),
                "tone",
                0,
                i + 1,
            ))
        }
        if b.gelombang == "sine" && b.frek.iter().all(|f| *f < 70.) {
            o.push(di(
                temuan(
                    "terlalu_rendah",
                    Sedang,
                    rata,
                    format!(
                        "nada {} di {rata:.0} Hz tidak terdengar di speaker HP",
                        i + 1
                    ),
                    "Mulai dari sekitar 150 Hz lalu turun, misalnya freq=150,50",
                ),
                "tone",
                0,
                i + 1,
            ))
        }
    }
    Ok(o)
}

// ---- dipakai CLI dan MCP

pub struct Permintaan<'a> {
    /// melodi, akor, atau variasi
    pub apa: &'a str,
    pub suasana: Option<&'a str>,
    pub seed: u64,
    /// nomor variasi yang dipakai, mulai dari 1
    pub pilih: Option<u64>,
}

/// Resep baru, atau None kalau hanya menampilkan pilihan, dan kabar untuk pemanggil.
pub fn gubah(
    resep: &str,
    sumber: &Path,
    p: &Permintaan,
) -> Result<(Option<String>, String), String> {
    let m = tabel::macam(resep);
    let perlu = |m2: Macam, n: &str| {
        (m == m2)
            .then_some(())
            .ok_or_else(|| format!("'{}' hanya untuk {n}", p.apa))
    };
    let s = || suara::seragam(resep, sumber);
    let baris = |r: &str, id: [&str; 2]| {
        r.lines()
            .filter(|b| b.split_whitespace().next().is_some_and(|w| id.contains(&w)))
            .collect::<Vec<_>>()
            .join("\n")
    };
    match p.apa {
        "akor" | "melodi" => {
            perlu(Macam::Lagu, "song")?;
            let mut l = Lagu::baca(&s()?)?;
            let id = if p.apa == "akor" {
                let bawaan = if l.minor { "sedih" } else { "ceria" };
                let (a, minor) = akor(p.suasana.unwrap_or(bawaan), l.akor.len(), p.seed)?;
                (l.akor, l.minor) = (a, minor);
                ["akor", "chords"]
            } else {
                pasang_melodi(&mut l, p.seed);
                ["melodi", "melody"]
            };
            let peta: Vec<_> = (0..l.akor.len()).map(Some).collect();
            let r = suara::tulis_lagu(resep, sumber, &l, &peta)?;
            let mut kabar = baris(&r, id);
            if p.apa == "akor" {
                kabar = format!("{}\n{kabar}", baris(&r, ["lagu", "song"]))
            }
            Ok((Some(r), kabar))
        }
        "variasi" => {
            perlu(Macam::Efek, "sfx")?;
            let l = variasi(&Efek::baca(&s()?)?, p.seed);
            let tulis = |e: &Efek| suara::tulis_efek(resep, sumber, e);
            if let Some(n) = p.pilih {
                let e = (n as usize)
                    .checked_sub(1)
                    .and_then(|n| l.get(n))
                    .ok_or_else(|| format!("pilih harus 1 sampai {}", l.len()))?;
                let r = tulis(e)?;
                let kabar = baris(&r, ["efek", "sfx"]) + "\n" + &baris(&r, ["bunyi", "tone"]);
                return Ok((Some(r), kabar.trim_end().into()));
            }
            let mut o = vec!["belum disimpan; ulangi dengan pilih=nomor untuk memakai".to_string()];
            for (i, e) in l.iter().enumerate() {
                let r = tulis(e)?;
                let isi = match e {
                    Efek::Jadi(_) => baris(&r, ["efek", "sfx"]),
                    Efek::Susun(_) => baris(&r, ["bunyi", "tone"]).replace('\n', " / "),
                };
                o.push(format!("{}: {isi}", i + 1))
            }
            Ok((None, o.join("\n")))
        }
        x => Err(format!(
            "'{x}' tidak ada, yang ada: melodi, akor, variasi{}",
            tabel::saran(x, ["melodi", "akor", "variasi"].into_iter())
        )),
    }
}
/// ganti melodi pertama, atau tambah kalau belum ada
fn pasang_melodi(l: &mut Lagu, seed: u64) {
    let isi = melodi(&l.akor, seed);
    match l.jalur.iter_mut().find(|j| j.jenis == "melodi") {
        Some(j) => j.isi = isi,
        None => l.jalur.push(Jalur {
            baris: None,
            jenis: "melodi",
            isi,
        }),
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    const DI: &str = ".";
    fn kode(r: &str) -> Vec<&'static str> {
        periksa(r, Path::new(DI))
            .unwrap_or_else(|e| panic!("{r}: {e}"))
            .iter()
            .map(|t| t.kode)
            .collect()
    }

    #[test]
    fn melodi_selalu_memenuhi_aturannya() {
        let mut beda = std::collections::BTreeSet::new();
        for s in SUASANA {
            for bar in 1..=9 {
                for seed in 0..40 {
                    let (ak, minor) = akor(s, bar, seed).unwrap();
                    let m = melodi(&ak, seed);
                    assert_eq!(m, melodi(&ak, seed), "harus tetap");
                    assert_eq!(m.len(), bar * 8);
                    let n = daftar_not(&m);
                    for (mulai, lama, der) in &n {
                        let di = mulai % 8;
                        if di == 0 || (di <= 4 && di + lama > 4) {
                            assert!(nada_akor(*der, ak[mulai / 8]), "{ak:?} {m:?}");
                        }
                        assert!((0..=11).contains(der));
                    }
                    for w in n.windows(2) {
                        assert!((w[0].2 - w[1].2).abs() <= 5, "{ak:?} {m:?}");
                    }
                    let (a, z) = (n[0], n[n.len() - 1]);
                    assert!(
                        nada_akor(z.2, ak[bar - 1]) && (a.2 - z.2).abs() <= 3,
                        "{ak:?} {m:?}"
                    );
                    assert!(m.contains(&Diam));
                    // bar ketiga mengulang irama bar pertama
                    if bar > 3 {
                        let irama = |b: usize| {
                            m[b * 8..b * 8 + 8]
                                .iter()
                                .map(|l| matches!(l, Nada(_)))
                                .collect::<Vec<_>>()
                        };
                        assert_eq!(irama(0), irama(2));
                    }
                    let mut l = Lagu::baca("lagu\nakor 1").unwrap();
                    (l.minor, l.akor) = (minor, ak);
                    let mut t = vec![];
                    let j = Jalur {
                        baris: None,
                        jenis: "melodi",
                        isi: m.clone(),
                    };
                    periksa_melodi(&l, &j, &mut t);
                    assert!(t.is_empty(), "{:?} {m:?} {t:?}", l.akor);
                    if bar == 4 {
                        beda.insert(format!("{m:?}"));
                    }
                }
            }
        }
        assert!(beda.len() > 150, "hanya {} melodi berbeda", beda.len());
    }

    #[test]
    fn akor_menarik_kembali_ke_awal() {
        for s in SUASANA {
            let l: std::collections::BTreeSet<_> =
                (0..12).map(|i| akor(s, 8, i).unwrap().0).collect();
            assert!(l.len() > 8, "{s}");
            for bar in 2..12 {
                for seed in 0..12 {
                    let (a, _) = akor(s, bar, seed).unwrap();
                    assert!(a[0] == 1 && kembali(a[bar - 1], 1), "{s} {a:?}");
                }
            }
        }
        assert!(
            akor("sedhi", 4, 0)
                .unwrap_err()
                .contains("Maksudnya 'sedih'")
        );
    }

    #[test]
    fn masalah_disebut_dan_lagu_baik_dibiarkan() {
        let dasar = "song key=C\nchords 1 5 6 4\n";
        let baik = "melody 5 - 3 5 6 5 3 2 | 2 - 5 - 7 5 2 . | 3 - 1 3 5 3 6 - | 5 4 3 2 1 - . .\n";
        assert!(
            kode(&format!(
                "{dasar}{baik}bass 1.......5.......\ndrum k.h.s.h.\n"
            ))
            .is_empty()
        );
        for (r, k) in [
            (
                format!("{dasar}{baik}bass 4.......5.......\n"),
                "bass_bentrok",
            ),
            (
                format!(
                    "{dasar}melody 4 - - - 3 - 1 . | 2 . . . . . . . | 1 . . . . . . . | 1 . . . . . . .\n"
                ),
                "melodi_bentrok",
            ),
            (
                format!("{dasar}melody {}\n", "1 2 3 2 ".repeat(8)),
                "tanpa_jeda",
            ),
            (
                format!(
                    "{dasar}melody 1 . . . 15 . . . | 2 . . . . . . . | 1 . . . . . . . | 1 . . . . . . .\n"
                ),
                "rentang_lebar",
            ),
            (
                format!(
                    "{dasar}melody 1 . . . 5 . . . | 2 . . . . . . . | 1 . . . . . . . | 8 . . . . . . .\n"
                ),
                "sambungan_melodi",
            ),
            ("song\nchords 1 4 5 3\nbass 1...\n".into(), "sambungan_akor"),
            ("song\nchords 1 4\nbass ....\n".into(), "hening"),
            (
                format!(
                    "{dasar}melody 1 . . . . . . . | . . . . . . . . | . . . . . . . . | . . . . . . . .\n{}",
                    "pluck 1111111111111111\n".repeat(3)
                ),
                "tertutup",
            ),
            (
                "sfx a\ntone freq=3000 time=.5 vol=.5 decay=1\n".into(),
                "melengking",
            ),
            (
                "sfx a\ntone wave=sine freq=50 vol=.9\n".into(),
                "terlalu_rendah",
            ),
            ("sfx a\ntone vol=.1\n".into(), "pelan"),
            ("sfx a\ntone start=.3\n".into(), "terlambat"),
            ("sfx a kind=dash duration=2.5\n".into(), "panjang"),
        ] {
            assert!(
                kode(&r).contains(&k),
                "{k} tidak muncul: {:?}\n{r}",
                kode(&r)
            );
        }
        assert!(periksa("mat a #000000\n", Path::new(DI)).is_err());
    }

    #[test]
    fn contoh_suara_lolos_pemeriksaan() {
        for (n, _, r) in crate::bangun::CONTOH {
            if matches!(tabel::macam(r), Macam::Lagu | Macam::Efek) {
                assert_eq!(kode(r), Vec::<&str>::new(), "{n}");
            }
        }
    }

    #[test]
    fn variasi_tetap_berbeda_dan_bisa_dipilih() {
        for r in [
            "sfx a kind=hit pitch=4 duration=3 # x\n",
            "sfx a\ntone wave=saw freq=12000,20 time=3 start=3 decay=30\ntone freq=300\n",
        ] {
            let minta = |pilih| Permintaan {
                apa: "variasi",
                suasana: None,
                seed: 3,
                pilih,
            };
            let daftar = gubah(r, Path::new(DI), &minta(None)).unwrap();
            assert!(daftar.0.is_none());
            assert_eq!(daftar.1, gubah(r, Path::new(DI), &minta(None)).unwrap().1);
            let mut semua = std::collections::BTreeSet::new();
            for i in 1..=BANYAK_VARIASI as u64 {
                let b = gubah(r, Path::new(DI), &minta(Some(i))).unwrap().0.unwrap();
                assert!(wav_efek(&b, Path::new(DI)).unwrap().starts_with(b"RIFF"));
                semua.insert(b);
            }
            assert_eq!(semua.len(), BANYAK_VARIASI);
            assert!(gubah(r, Path::new(DI), &minta(Some(0))).is_err());
            assert!(gubah(r, Path::new(DI), &minta(Some(7))).is_err());
        }
    }

    #[test]
    fn gubah_menulis_hanya_baris_yang_diminta() {
        let r = "song bpm=90 key=A # pelan\nchords 1 4 1 5\nbass 1... # diam saja\n";
        let p = |apa, suasana| Permintaan {
            apa,
            suasana,
            seed: 1,
            pilih: None,
        };
        let (t, k) = gubah(r, Path::new(DI), &p("akor", Some("sedih"))).unwrap();
        let t = t.unwrap();
        assert!(
            t.starts_with("song bpm=90 key=A scale=minor # pelan\nchords 1 "),
            "{t}"
        );
        assert!(t.ends_with("bass 1... # diam saja\n") && k.contains("chords 1"));
        let (t, _) = gubah(&t, Path::new(DI), &p("melodi", None)).unwrap();
        let t = t.unwrap();
        assert!(t.contains("bass 1... # diam saja\nmelody "), "{t}");
        assert_eq!(kode(&t), Vec::<&str>::new());
        assert!(gubah(r, Path::new(DI), &p("variasi", None)).is_err());
        assert!(
            gubah(r, Path::new(DI), &p("melodie", None))
                .unwrap_err()
                .contains("'melodi'")
        );
    }

    #[test]
    fn nama_akor_sesuai_teori() {
        let l = Lagu::baca("lagu nada=C skala=minor\nakor 1").unwrap();
        let n: Vec<String> = (1..=7).map(|a| nama_akor(a, &l)).collect();
        assert_eq!(n, ["Cm", "Ddim", "D#", "Fm", "Gm", "G#", "A#"]);
    }
}
