//! Mata hemat: gambar 2D sebagai teks, supaya AI bisa membaca letak pikselnya dengan pasti
//! tanpa menerima PNG.
//!
//! Satu tata tulis untuk semua: `y x:isi`. `y` atau `y1-y2` baris yang isinya sama, `x` kolom
//! pertama, lalu panjang dan huruf warna: `14 5:2a8ba` = baris 14 mulai kolom 5, dua a, delapan
//! b, satu a. Titik = kosong. Frame berikutnya hanya ditulis bagian yang berubah.
use crate::kritik;
use crate::oklab;
use crate::peta::{KOSONG, Peta};
use std::path::Path;

const HURUF: &[u8; 52] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
/// gambar bertepi halus punya ratusan warna sisa; 16 sudah cukup untuk membaca bentuknya
const WARNA_HALUS: usize = 16;
/// kira-kira sebesar resep terbesar yang wajar dibaca sekali jalan
const MAKS_HURUF: usize = 12_000;

#[derive(Default)]
pub struct Opsi {
    /// x, y, lebar, tinggi dalam piksel
    pub kotak: Option<[usize; 4]>,
    /// satu sel = sekian piksel; 0 atau 1 = ukuran asli
    pub kecil: usize,
}
impl Opsi {
    pub fn baca(kotak: Option<&str>, kecil: usize) -> Result<Opsi, String> {
        let kotak = kotak
            .map(|s| {
                let a: Vec<usize> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                <[usize; 4]>::try_from(a)
                    .ok()
                    .filter(|a| a[2] > 0 && a[3] > 0 && a.iter().all(|v| *v <= 512))
                    .ok_or_else(|| format!("kotak '{s}' harus x,y,lebar,tinggi dalam piksel"))
            })
            .transpose()?;
        if kecil > 16 {
            return Err("kecil paling banyak 16".into());
        }
        Ok(Opsi { kotak, kecil })
    }
}

/// gambar yang sudah dipotong dan diperkecil
struct Kisi {
    w: usize,
    frame: Vec<Vec<u8>>,
}

pub fn teks(resep: &str, sumber: &Path, o: &Opsi) -> Result<String, String> {
    let b = kritik::siapkan(resep, sumber)?;
    let p = &b.peta;
    let [x, y, w, h] = o.kotak.unwrap_or([0, 0, p.w, p.h]);
    if x >= p.w || y >= p.h {
        return Err(format!("kotak di luar gambar {}x{}", p.w, p.h));
    }
    let daerah = [x, y, w.min(p.w - x), h.min(p.h - y)];
    let (petakan, banyak) = gabung_warna(p, if p.halus { WARNA_HALUS } else { HURUF.len() });
    let mut kecil = o.kecil.max(1);
    loop {
        let t = tulis(p, daerah, kecil, &petakan, banyak);
        if t.len() <= MAKS_HURUF || kecil >= 16 {
            return Ok(t);
        }
        kecil = if kecil == 1 { 2 } else { kecil + 2 };
    }
}

/// Nomor warna baru per warna. Warna terbanyak disimpan, sisanya ikut yang terdekat.
fn gabung_warna(p: &Peta, maks: usize) -> (Vec<u8>, usize) {
    let n = p.warna.len().min(maks);
    let o = (0..p.warna.len())
        .map(|i| {
            if i < n {
                return i as u8;
            }
            let j = |k: usize| oklab::jarak(p.warna[i].lab, p.warna[k].lab);
            (0..n).min_by(|a, b| j(*a).total_cmp(&j(*b))).unwrap_or(0) as u8
        })
        .collect();
    (o, n)
}

fn tulis(
    p: &Peta,
    [x0, y0, w, h]: [usize; 4],
    kecil: usize,
    petakan: &[u8],
    banyak: usize,
) -> String {
    let (kw, kh) = (w.div_ceil(kecil), h.div_ceil(kecil));
    let frame: Vec<Vec<u8>> = p
        .frame
        .iter()
        .map(|px| {
            (0..kw * kh)
                .map(|i| {
                    // warna terbanyak di sel; seri dimenangkan yang lebih dulu ditemui
                    let mut hitung = [0u16; 256];
                    let mut menang = KOSONG;
                    for y in (i / kw * kecil..((i / kw + 1) * kecil).min(h)).map(|y| y + y0) {
                        for x in (i % kw * kecil..((i % kw + 1) * kecil).min(w)).map(|x| x + x0) {
                            let c = px[y * p.w + x];
                            let c = if c == KOSONG { c } else { petakan[c as usize] };
                            hitung[c as usize] += 1;
                            if hitung[c as usize] > hitung[menang as usize] {
                                menang = c
                            }
                        }
                    }
                    menang
                })
                .collect()
        })
        .collect();
    let k = Kisi { w: kw, frame };
    let mut o = format!("{}x{}", p.w, p.h);
    if p.n > 1 {
        o.push_str(&format!(" {} frame", p.n))
    }
    if kecil > 1 {
        o.push_str(&format!(", 1 sel = {kecil} piksel, x dan y dalam sel"))
    }
    // tanpa pengecilan koordinatnya tetap koordinat resep, termasuk kalau dipotong
    let asal = if kecil > 1 {
        (x0 / kecil, y0 / kecil)
    } else {
        (x0, y0)
    };
    if (w, h) != (p.w, p.h) {
        o.push_str(&format!(", kotak {x0},{y0},{w},{h}"))
    }
    if petakan.len() > banyak {
        o.push_str(&format!(", warna disederhanakan jadi {banyak}"))
    }
    o.push('\n');
    let mut pakai = [false; 256];
    k.frame
        .iter()
        .flatten()
        .for_each(|c| pakai[*c as usize] = true);
    let mut legenda = vec![];
    for (i, c) in p
        .warna
        .iter()
        .take(banyak)
        .enumerate()
        .filter(|(i, _)| pakai[*i])
    {
        let bening = if c.a < 255 {
            format!("{:02x}", c.a)
        } else {
            String::new()
        };
        legenda.push(format!("{}{}{bening}", HURUF[i] as char, oklab::hex(c.rgb)));
    }
    o.push_str(&legenda.join(" "));
    for f in 0..k.frame.len() {
        let kosong = vec![KOSONG; k.w * kh];
        if f == 0 {
            baris(&mut o, &k, &k.frame[0], &kosong, asal);
            continue;
        }
        if let Some(s) = (0..f).find(|s| k.frame[*s] == k.frame[f]) {
            o.push_str(&format!("\nf{} = f{}", f + 1, s + 1));
            continue;
        }
        // dari frame sebelumnya atau frame pertama, mana yang lebih pendek
        let mut pilihan = vec![f - 1];
        if f > 1 {
            pilihan.push(0)
        }
        let pendek = pilihan
            .into_iter()
            .map(|s| {
                let mut t = format!("\nf{} = f{} kecuali", f + 1, s + 1);
                baris(&mut t, &k, &k.frame[f], &k.frame[s], asal);
                t
            })
            .min_by_key(String::len);
        o.push_str(&pendek.unwrap_or_default());
    }
    o
}

/// tulis bagian `isi` yang berbeda dari `dasar`, baris yang sama berturut-turut digabung
fn baris(o: &mut String, k: &Kisi, isi: &[u8], dasar: &[u8], asal: (usize, usize)) {
    let mut lalu: Option<(usize, usize, String)> = None;
    let mut simpan = |l: Option<(usize, usize, String)>| {
        if let Some((a, b, t)) = l {
            let (a, b) = (a + asal.1, b + asal.1);
            o.push_str(&if a == b {
                format!("\n{a} {t}")
            } else {
                format!("\n{a}-{b} {t}")
            });
        }
    };
    for (y, (i, d)) in isi.chunks(k.w).zip(dasar.chunks(k.w)).enumerate() {
        let beda = |x: &usize| i[*x] != d[*x];
        let (Some(a), Some(b)) = ((0..k.w).find(beda), (0..k.w).rev().find(beda)) else {
            continue;
        };
        let t = format!("{}:{}", a + asal.0, runtun(&i[a..=b]));
        match &mut lalu {
            Some(l) if l.1 + 1 == y && l.2 == t => l.1 = y,
            _ => simpan(lalu.replace((y, y, t))),
        }
    }
    simpan(lalu)
}

fn runtun(c: &[u8]) -> String {
    c.chunk_by(|a, b| a == b)
        .map(|r| {
            let h = if r[0] == KOSONG {
                '.'
            } else {
                HURUF[r[0] as usize] as char
            };
            if r.len() == 1 {
                h.to_string()
            } else {
                format!("{}{h}", r.len())
            }
        })
        .collect()
}

#[cfg(test)]
mod uji {
    use super::*;

    const R: &str = "art a size=8 frames=3\nrect color=#ff0000 at=1,1 size=6,4\nrect color=#0000ff at=3,2 size=2,2 frames=2\n";

    /// baca kembali teksnya menjadi piksel: bukti bahwa tidak ada yang hilang
    fn baca(t: &str, w: usize, h: usize) -> Vec<Vec<char>> {
        let mut o: Vec<Vec<char>> = vec![vec!['.'; w * h]];
        for b in t.lines().skip(2) {
            if let Some((_, s)) = b.split_once(" = f") {
                let n: usize = s.split(' ').next().unwrap().parse().unwrap();
                o.push(o[n - 1].clone());
                continue;
            }
            let (y, r) = b.split_once(' ').unwrap();
            let (x, r) = r.split_once(':').unwrap();
            let (a, b) = y.split_once('-').unwrap_or((y, y));
            for y in a.parse::<usize>().unwrap()..=b.parse().unwrap() {
                let (mut x, mut n) = (x.parse::<usize>().unwrap(), 0);
                for c in r.chars() {
                    if let Some(d) = c.to_digit(10) {
                        n = n * 10 + d as usize;
                        continue;
                    }
                    for _ in 0..n.max(1) {
                        o.last_mut().unwrap()[y * w + x] = c;
                        x += 1
                    }
                    n = 0
                }
            }
        }
        o
    }

    #[test]
    fn bentuknya_ringkas() {
        let t = teks(R, Path::new("."), &Opsi::default()).unwrap();
        assert_eq!(
            t,
            "8x8 3 frame\na#ff0000 b#0000ff\n1-4 1:6a\nf2 = f1 kecuali\n2-3 3:2b\nf3 = f1"
        );
    }

    #[test]
    fn bisa_dibaca_kembali_tanpa_kehilangan() {
        for c in crate::bangun::CONTOH
            .iter()
            .filter(|c| ["hati", "koin_putar", "rumput", "slime"].contains(&c.0))
        {
            let t = teks(c.2, Path::new("."), &Opsi::default()).unwrap();
            let b = kritik::siapkan(c.2, Path::new(".")).unwrap();
            let p = &b.peta;
            let hasil = baca(&t, p.w, p.h);
            assert_eq!(hasil.len(), p.n);
            for (f, px) in p.frame.iter().enumerate() {
                let asli: Vec<char> = px
                    .iter()
                    .map(|c| {
                        if *c == KOSONG {
                            '.'
                        } else {
                            HURUF[*c as usize] as char
                        }
                    })
                    .collect();
                assert_eq!(hasil[f], asli, "{} frame {}", c.0, f + 1);
            }
        }
    }

    #[test]
    fn potong_dan_perkecil() {
        let o = Opsi::baca(Some("3,2,4,4"), 1).unwrap();
        let t = teks(R, Path::new("."), &o).unwrap();
        assert!(
            t.contains("kotak 3,2,4,4") && t.contains("\n2-4 3:4a"),
            "{t}"
        );
        let t = teks(R, Path::new("."), &Opsi::baca(None, 2).unwrap()).unwrap();
        assert!(t.contains("1 sel = 2 piksel"), "{t}");
        assert!(Opsi::baca(Some("1,2,3"), 1).is_err());
        assert!(teks(R, Path::new("."), &Opsi::baca(Some("9,0,1,1"), 1).unwrap()).is_err());
        let besar = "art a size=512\nnoise color=#ff0000 density=.5\n";
        assert!(teks(besar, Path::new("."), &Opsi::default()).unwrap().len() <= MAKS_HURUF);
    }
}
