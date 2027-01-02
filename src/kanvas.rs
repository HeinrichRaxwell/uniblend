//! Ukuran kanvas dan ganti warna untuk gambar `art`, tanpa merusak resepnya: koordinat bentuk
//! digeser di tempatnya, `$nama`, komentar, spasi, dan baris lain tidak disentuh. Bentuk yang jadi
//! di luar gambar tetap ada di resep, jadi memperbesar lagi mengembalikannya.
//!
//! Yang bergantung posisi mutlak:
//! - `dither` dan `noise` mendapat `origin=`, titik awal polanya, jadi polanya ikut bergeser.
//!   `noise` tetap memenuhi seluruh gambar: bagian yang baru ikut terisi.
//! - `fill` yang titiknya terpotong dipindah ke piksel lain di daerah yang sama. Kalau sesudah
//!   kanvas membesar catnya akan bocor ke luar, `within=` menahannya di kotak kanvas lama.
use crate::ase::{self, Berkas};
use crate::bangun::{self, TANGAN};
use crate::cetak;
use crate::dna::Dna;
use crate::lukis::{self, Susunan, berkas_lukisan, nama_kunci, nilai, perintah};
use crate::seni::{self, Tujuan};
use crate::tabel::{self, Jenis, Macam};
use serde_json::{Value, json};
use std::path::Path;

const TERKECIL: i64 = 4;
const TERBESAR: i64 = 512;
/// piksel yang boleh dihitung ulang untuk memeriksa `fill`; lebih dari itu titiknya hanya digeser
const MAKS_PERIKSA: usize = 24_000_000;
const MAKS_EMBER_TAMBAHAN: usize = 8;

/// kanvas baru, dan letak isi lama di dalamnya
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ukuran {
    pub w: i64,
    pub h: i64,
    pub dx: i64,
    pub dy: i64,
}
impl Ukuran {
    fn sah(self) -> Result<Self, String> {
        let muat = |v: i64| (TERKECIL..=TERBESAR).contains(&v);
        if !muat(self.w) || !muat(self.h) {
            return Err("ukuran gambar harus 4 sampai 512 piksel".into());
        }
        if self.dx.abs() > TERBESAR || self.dy.abs() > TERBESAR {
            return Err("geseran kanvas terlalu jauh".into());
        }
        Ok(self)
    }
}

/// angka ditambah bilangan bulat, dengan banyak desimal yang sama
fn tambah(s: &str, d: i64) -> String {
    let x: f64 = s.parse().unwrap_or(0.);
    let desimal = match s.split_once('.') {
        Some((_, k)) if k.bytes().all(|b| b.is_ascii_digit()) => k.len().min(9),
        None if s.bytes().all(|b| b.is_ascii_digit() || b"+-".contains(&b)) => 0,
        _ => return format!("{}", x + d as f64),
    };
    let t = format!("{:.*}", desimal, x + d as f64);
    match t.strip_prefix('-') {
        Some(p) if p.bytes().all(|b| b"0.".contains(&b)) => p.into(),
        _ => t,
    }
}

/// Geser daftar titik `x,y;x,y`. `mentah` boleh berisi `$nama`, `isi` sudah terisi; yang tidak
/// berubah tetap ditulis seperti aslinya.
fn geser_titik(mentah: &str, isi: &str, d: [i64; 2]) -> String {
    let (a, b): (Vec<&str>, Vec<&str>) = (mentah.split(';').collect(), isi.split(';').collect());
    let sejajar = a.len() == b.len();
    let satu = |(i, t): (usize, &&str)| {
        let angka: Vec<&str> = t.split(',').collect();
        let asli: Vec<&str> = if sejajar {
            a[i].split(',').collect()
        } else {
            vec![]
        };
        let ada = asli.len() == angka.len();
        let baru = angka.iter().enumerate().map(|(k, v)| match d.get(k) {
            Some(d) if *d != 0 => tambah(v, *d),
            _ if ada => asli[k].to_string(),
            _ => v.to_string(),
        });
        baru.collect::<Vec<_>>().join(",")
    };
    b.iter().enumerate().map(satu).collect::<Vec<_>>().join(";")
}

/// letak nilai satu kunci di baris mentah
fn rentang(baris: &str, kunci: [&str; 2]) -> Option<(usize, usize)> {
    let isi = tabel::tanpa_komentar(baris);
    let mut i = 0;
    for t in isi.split(char::is_whitespace) {
        if let Some((k, _)) = t.split_once('=')
            && kunci.contains(&k)
        {
            return Some((i + k.len() + 1, i + t.len()));
        }
        i += t.len() + isi[i + t.len()..].chars().next().map_or(0, char::len_utf8);
    }
    None
}
/// ganti nilai satu kunci di tempatnya; kalau belum ada, ditulis sebelum komentar. None menghapus
fn taruh(baris: &str, id: &str, baru: Option<String>) -> String {
    let Some(p) = perintah(baris) else {
        return baris.into();
    };
    let n = nama_kunci(p, id);
    let isi = tabel::tanpa_komentar(baris).trim_end();
    match (rentang(baris, n), baru) {
        (Some((a, b)), Some(v)) => format!("{}{v}{}", &baris[..a], &baris[b..]),
        (Some((a, b)), None) => {
            let awal = baris[..a].rfind(char::is_whitespace).unwrap_or(0);
            format!("{}{}", &baris[..awal], &baris[b..])
        }
        (None, Some(v)) => {
            let inggris = isi.split_whitespace().next() == Some(p.en);
            let k = n[inggris as usize];
            format!("{isi} {k}={v}{}", &baris[isi.len()..])
        }
        (None, None) => baris.into(),
    }
}

/// Satu baris dengan koordinat yang sudah digeser. `dna` mengisi `$nama` untuk dibaca.
fn geser_baris(baris: &str, u: &Ukuran, dna: &Dna) -> String {
    let Some(p) = perintah(baris) else {
        return baris.into();
    };
    let d = [u.dx, u.dy];
    if d == [0, 0] {
        return baris.into();
    }
    let penuh = dna.baris(baris);
    let geser = |b: String, id: &str, bawaan: Option<&str>| {
        let mentah = nilai(&b, p, id);
        let isi = nilai(&penuh, p, id);
        match (mentah, isi, bawaan) {
            (Some(m), Some(i), _) => taruh(&b, id, Some(geser_titik(&m, &i, d))),
            (_, _, Some(x)) => taruh(&b, id, Some(geser_titik(x, x, d))),
            _ => b,
        }
    };
    let b = baris.to_string();
    let pola = |b: String, ulang: Option<i64>| {
        let lama = nilai(&penuh, p, "asal").unwrap_or("0,0".into());
        let l: Vec<i64> = lama
            .split(',')
            .filter_map(|x| x.parse::<f64>().ok())
            .map(|x| x.floor() as i64)
            .collect();
        let baru = [0, 1].map(|i| {
            let v = l.get(i).unwrap_or(&0) + d[i];
            ulang.map_or(v, |n| v.rem_euclid(n))
        });
        if baru[..] == l[..] {
            return b;
        }
        let v = (baru != [0, 0]).then(|| format!("{},{}", baru[0], baru[1]));
        taruh(&b, "asal", v)
    };
    match p.id {
        "kotak" | "bulat" => geser(b, "di", Some("0,0")),
        "poli" | "garis" | "titik" => geser(b, "p", None),
        "tekstur" => geser(geser(b, "di", None), "p", None),
        "ember" => geser(geser(b, "di", None), "dalam", None),
        "lapis" => ["tumpu", "sendi", "ujung"]
            .into_iter()
            .fold(b, |b, k| geser(b, k, None)),
        "bintik" => pola(b, None),
        "arsir" => {
            // pola bayer berulang tiap 4 piksel
            let acak = nilai(&penuh, p, "pola").as_deref() == Some("random");
            pola(geser(b, "di", Some("0,0")), (!acak).then_some(4))
        }
        _ => b,
    }
}

/// keadaan satu layer tepat sebelum dan sesudah sebuah baris, di semua frame
struct Uji {
    kepala: String,
    w: usize,
    h: usize,
}
impl Uji {
    fn gambar(&self, bentuk: &[String], dna: &Dna) -> Option<Vec<Vec<u8>>> {
        // titik pertama tidak menggambar apa pun; hanya supaya layernya tidak pernah kosong
        let mut t = format!("{}\nlapis x\ntitik warna=none p=0,0\n", self.kepala);
        for b in bentuk {
            t += &dna.baris(b);
            t.push('\n')
        }
        let t = tabel::seragamkan(&t).ok()?;
        let muat = |_: &str| Err(String::new());
        let g = seni::gambar_untuk(&t, &muat, Tujuan::Diam).ok()?;
        g.isi.lapis.into_iter().next().map(|l| l.cel)
    }
}

/// Jaga hasil satu `fill` tetap sama di bagian yang masih tampil. `lama` dan `baru`: baris bentuk
/// layer itu sampai dengan fill-nya. Mengembalikan pengganti baris fill yang baru.
fn jaga_ember(
    lama: &[String],
    baru: &[String],
    a: &Uji,
    b: &Uji,
    u: &Ukuran,
    dna: &Dna,
) -> Option<Vec<String>> {
    let (asli, sebelum) = (lama.last()?, &lama[..lama.len() - 1]);
    let (kini, awalan) = (baru.last()?, &baru[..baru.len() - 1]);
    let (kosong, penuh) = (a.gambar(sebelum, dna)?, a.gambar(lama, dna)?);
    let p = perintah(asli)?;
    let isi = nilai(&dna.baris(asli), p, "di")?;
    let titik: Vec<i64> = isi
        .split(',')
        .filter_map(|x| x.parse::<f64>().ok())
        .map(|x| x.floor() as i64)
        .collect();
    let (w, h) = (a.w as i64, a.h as i64);
    // piksel daerah cat yang masih tampil, beserta nomornya di kanvas baru
    let tampak = |x: i64, y: i64| {
        let (x, y) = (x + u.dx, y + u.dy);
        (x >= 0 && y >= 0 && x < u.w && y < u.h).then(|| (y * u.w + x) as usize)
    };
    let px = |c: &[u8], i: usize| [c[i * 4], c[i * 4 + 1], c[i * 4 + 2], c[i * 4 + 3]];
    let daerah = |f: usize, i: usize| px(&kosong[f], i) != px(&penuh[f], i);
    let n = penuh.len();
    let calon = |syarat: &dyn Fn(usize, usize, usize) -> bool| {
        let mut baik: Option<((usize, i64), i64, i64)> = None;
        for y in 0..h {
            for x in 0..w {
                let Some(j) = tampak(x, y) else { continue };
                let i = (y * w + x) as usize;
                let banyak = (0..n).filter(|f| daerah(*f, i) && syarat(*f, i, j)).count();
                let jauh = (x - titik[0]).pow(2) + (y - titik[1]).pow(2);
                if banyak > 0 && baik.is_none_or(|b| (banyak, -jauh) > b.0) {
                    baik = Some(((banyak, -jauh), x, y))
                }
            }
        }
        baik.map(|b| (b.1 + u.dx, b.2 + u.dy))
    };
    let di = |b: &str, t: (i64, i64)| taruh(b, "di", Some(format!("{},{}", t.0, t.1)));
    let kotak = format!("{},{},{w},{h}", u.dx, u.dy);
    let mut hasil = vec![kini.clone()];
    if tampak(titik[0], titik[1]).is_none() {
        match calon(&|_, _, _| true) {
            Some(t) => hasil[0] = di(kini, t),
            None => {
                // tidak ada yang tampil; `within=` membuat titik di luar gambar tetap sah
                if nilai(kini, p, "dalam").is_none() {
                    hasil[0] = taruh(kini, "dalam", Some(kotak))
                }
                return Some(hasil);
            }
        }
    }
    let coba = |ember: &[String]| {
        let mut l = awalan.to_vec();
        l.extend(ember.iter().cloned());
        b.gambar(&l, dna)
    };
    let sama = |c: &[Vec<u8>]| {
        (0..n).all(|f| {
            (0..h).all(|y| {
                (0..w).all(|x| {
                    tampak(x, y).is_none_or(|j| px(&c[f], j) == px(&penuh[f], (y * w + x) as usize))
                })
            })
        })
    };
    let mut c = coba(&hasil)?;
    if sama(&c) {
        return Some(hasil);
    }
    // bocor ke tempat yang tadinya di balik tepi kanvas
    if nilai(&hasil[0], p, "dalam").is_none() {
        let ditahan = vec![taruh(&hasil[0], "dalam", Some(kotak))];
        let d = coba(&ditahan)?;
        let bocor = (0..n).any(|f| {
            (0..h).any(|y| {
                (0..w).any(|x| {
                    let i = (y * w + x) as usize;
                    tampak(x, y).is_some_and(|j| !daerah(f, i) && px(&c[f], j) != px(&penuh[f], i))
                })
            })
        });
        if bocor {
            (hasil, c) = (ditahan, d)
        }
    }
    // daerahnya terbelah oleh tepi baru: satu ember lagi untuk tiap sisanya
    while hasil.len() <= MAKS_EMBER_TAMBAHAN && !sama(&c) {
        let Some(t) = calon(&|f, i, j| px(&c[f], j) != px(&penuh[f], i)) else {
            break;
        };
        let polos = tabel::tanpa_komentar(&hasil[0]).trim_end().to_string();
        hasil.push(di(&polos, t));
        c = coba(&hasil)?
    }
    Some(hasil)
}

/// resep dengan kanvas berukuran `u`; isi lama jatuh di (dx, dy)
pub fn geser_resep(resep: &str, folder: &Path, u: Ukuran) -> Result<String, String> {
    let u = u.sah()?;
    let dna = Dna::buka(resep, folder)?;
    dna.terapkan(resep)?;
    // benda 3D yang dipaskan otomatis akan berubah ukuran bersama kanvasnya, jadi dibekukan dulu
    let letak = if cetak::aset_dipakai(resep).is_empty() {
        vec![]
    } else {
        cetak::sprite::letak(&tabel::seragamkan(&dna.terapkan(resep)?)?, folder)?
    };
    let mut o: Vec<String> = vec![];
    // baris bentuk layer yang sedang dibaca, sebelum dan sesudah digeser
    let (mut lama, mut baru): (Vec<String>, Vec<String>) = (vec![], vec![]);
    let mut uji: Option<(Uji, Uji)> = None;
    let mut ada = false;
    let ember = |b: &&str| perintah(b).is_some_and(|p| p.id == "ember");
    let banyak_ember = resep.lines().filter(ember).count();
    for b in resep.lines() {
        let Some(p) = perintah(b) else {
            o.push(b.into());
            continue;
        };
        if p.id == "gambar" {
            ada = true;
            let penuh = dna.baris(b);
            let s = nilai(&penuh, p, "s").unwrap_or("64".into());
            let s: Vec<usize> = s
                .split(',')
                .filter_map(|x| x.parse::<f64>().ok())
                .map(|x| x as usize)
                .collect();
            let (w, h) = (s[0], *s.get(1).unwrap_or(&s[0]));
            let bilang = |k: &str| nilai(&penuh, p, k).and_then(|x| x.parse::<f64>().ok());
            let n = bilang("frame").unwrap_or(1.) as usize;
            let halus = bilang("halus").unwrap_or(0.) as usize;
            let kepala = |w, h, halus| format!("gambar x s={w},{h} frame={n} halus={halus}");
            let berat = w * h + (u.w * u.h) as usize;
            if berat * n * banyak_ember * (1 + 15 * halus) <= MAKS_PERIKSA {
                uji = Some((
                    Uji {
                        kepala: kepala(w, h, halus),
                        w,
                        h,
                    },
                    Uji {
                        kepala: kepala(u.w as usize, u.h as usize, halus),
                        w: u.w as usize,
                        h: u.h as usize,
                    },
                ))
            }
            if (w as i64, h as i64) == (u.w, u.h) {
                o.push(b.into())
            } else {
                let s = if u.w == u.h {
                    u.w.to_string()
                } else {
                    format!("{},{}", u.w, u.h)
                };
                o.push(taruh(b, "s", Some(s)))
            }
            continue;
        }
        let mut g = geser_baris(b, &u, &dna);
        let nama = b.split_whitespace().nth(1);
        if p.id == "lapis"
            && let Some((_, skala, [x, y])) = letak.iter().find(|l| Some(&l.0[..]) == nama)
        {
            let at = format!("{x},{y}");
            g = taruh(&g, "skala", Some(skala.to_string()));
            g = taruh(&g, "di", Some(geser_titik(&at, &at, [u.dx, u.dy])))
        }
        if p.id == "lapis" {
            lama.clear();
            baru.clear()
        }
        if matches!(p.id, "lapis" | "palet" | "tag") {
            o.push(g);
            continue;
        }
        lama.push(b.into());
        baru.push(g);
        if p.id == "ember"
            && let Some((a, c)) = &uji
            && let Some(ganti) = jaga_ember(&lama, &baru, a, c, &u, &dna)
        {
            baru.pop();
            o.extend(ganti.iter().cloned());
            baru.extend(ganti);
            continue;
        }
        o.extend(baru.last().cloned())
    }
    if !ada {
        return Err("resep gambar harus dimulai dengan art".into());
    }
    let o = o.join("\n") + "\n";
    tabel::seragamkan(&dna.terapkan(&o)?)?;
    Ok(o)
}

/// (lama, baru), huruf kecil semua
type Peta = Vec<(String, String)>;

/// Ganti warna di semua baris. Nilai `$nama` yang kena ditulis sebagai warna biasa di baris itu,
/// jadi game.dna dan aset lain tidak ikut berubah.
pub fn warnai_resep(resep: &str, folder: &Path, peta: &Peta) -> Result<String, String> {
    let dna = Dna::buka(resep, folder)?;
    dna.terapkan(resep)?;
    let cari = |v: &str| {
        let v = v.to_ascii_lowercase();
        peta.iter().find(|p| p.0 == v).map(|p| p.1.clone())
    };
    let baris = |b: &str| {
        let Some(p) = perintah(b) else {
            return b.to_string();
        };
        let mut o = b.to_string();
        let penuh = dna.baris(b);
        let berwarna = |j| matches!(j, Jenis::Warna | Jenis::Cat | Jenis::Palet);
        for k in p.kunci.iter().filter(|k| berwarna(k.jenis)) {
            let (Some(mentah), Some(isi)) = (nilai(b, p, k.id), nilai(&penuh, p, k.id)) else {
                continue;
            };
            if !isi.split(',').any(|c| cari(c).is_some()) {
                continue;
            }
            // tiap `$nama` dibiarkan kalau isinya tidak kena
            let mut baru: Vec<String> = vec![];
            for t in mentah.split(',') {
                let nilainya = dna.baris(t);
                let kena = nilainya.split(',').any(|c| cari(c).is_some());
                if !kena {
                    baru.push(t.into());
                    continue;
                }
                baru.extend(
                    nilainya
                        .split(',')
                        .map(|c| cari(c).unwrap_or_else(|| c.into())),
                )
            }
            // dua warna palet yang jadi sama cukup ditulis sekali
            let mut l: Vec<String> = vec![];
            for c in baru {
                if !matches!(k.jenis, Jenis::Palet) || !l.contains(&c) {
                    l.push(c)
                }
            }
            o = taruh(&o, k.id, Some(l.join(",")))
        }
        o
    };
    Ok(resep.lines().map(baris).collect::<Vec<_>>().join("\n") + "\n")
}

fn warna(s: &str) -> Result<String, String> {
    if !tabel::warna_sah(s) {
        return Err(format!("warna '{s}' salah, contoh #8f5a2e"));
    }
    Ok(s.to_ascii_lowercase())
}

/// Dokumen editor dengan kanvas atau warna baru, dihitung tanpa menyimpan apa pun.
/// `resize` = [dx, dy], `recolor` = [[lama, baru], ...]; ukuran dan lukisan tangan di dokumennya
/// sudah baru, resep di `source` masih lama. Balasan: `source` baru dan piksel layer bentuknya.
/// pengaturan benda 3D yang dikirim editor: ukurannya dibekukan, letaknya ikut kanvas
fn geser_cetak(d: &mut Value, folder: &Path, u: Ukuran) -> Result<(), String> {
    // semua layer dikirim sekaligus: benda dan bayangannya dipaskan sebagai satu kelompok
    let daftar = d["layers"].as_array().into_iter().flatten();
    let cetakan: Vec<Value> = daftar
        .filter(|l| l["render"].is_object())
        .map(|l| json!({"name": l["name"], "render": l["render"]}))
        .collect();
    if cetakan.is_empty() {
        return Ok(());
    }
    let jadi = cetak::sprite::ulang(
        &json!({
            "width": d["before"][0], "height": d["before"][1], "tags": d["tags"], "outline": d["outline"],
            "frames": d["ms"].as_array().map_or(1, Vec::len), "layers": cetakan,
        }),
        folder,
    )?;
    let lapis = d["layers"].as_array_mut().into_iter().flatten();
    let lapis = lapis.filter(|l| l["render"].is_object());
    for (l, b) in lapis.zip(jadi["layers"].as_array().into_iter().flatten()) {
        l["render"]["scale"] = b["scale"].clone();
        let at = b["at"].as_str().unwrap_or("0,0");
        l["render"]["at"] = json!(geser_titik(at, at, [u.dx, u.dy]));
    }
    Ok(())
}

pub fn pratinjau(nama: &str, d: &Value, folder: &Path) -> Result<Value, String> {
    if !bangun::nama_sah(nama) {
        return Err("nama aset tidak sah".into());
    }
    let mut sumber = d["source"]
        .as_str()
        .ok_or("'source' belum ada")?
        .to_string();
    let mut baru = d.clone();
    if let Some(g) = d["resize"].as_array() {
        let b = |v: Option<&Value>| v.and_then(Value::as_i64).ok_or("'resize' harus [dx, dy]");
        let u = Ukuran {
            w: b(Some(&d["width"]))?,
            h: b(Some(&d["height"]))?,
            dx: b(g.first())?,
            dy: b(g.get(1))?,
        };
        sumber = geser_resep(&sumber, folder, u)?;
        geser_cetak(&mut baru, folder, u)?
    }
    if let Some(l) = d["recolor"].as_array() {
        let satu = |v: &Value| {
            let c = |i: usize| warna(v[i].as_str().unwrap_or(""));
            Ok((c(0)?, c(1)?))
        };
        let peta = l.iter().map(satu).collect::<Result<Peta, String>>()?;
        sumber = warnai_resep(&sumber, folder, &peta)?
    }
    baru["source"] = json!(sumber);
    let s = lukis::susun(nama, &baru, folder)?;
    let muat = |b: &str| match b.strip_prefix(cetak::TANDA) {
        Some(b) => cetak::muat(b, folder),
        None => ase::baca(s.tangan.as_ref().ok_or("lukisan tidak ada")?),
    };
    let mut b = lukis::buka_dengan(&s.resep, folder, &muat)?;
    let bentuk: Vec<Value> = b["layers"]
        .as_array_mut()
        .into_iter()
        .flatten()
        .filter(|l| l["hand"] != json!(true))
        .map(Value::take)
        .collect();
    Ok(json!({
        "source": sumber,
        "layers": bentuk,
        "outlineCels": b["outlineCels"],
        "outlineStill": b["outlineStill"],
        "warnings": b["warnings"],
    }))
}

const JANGKAR: [&str; 9] = [
    "kiri_atas",
    "atas",
    "kanan_atas",
    "kiri",
    "tengah",
    "kanan",
    "kiri_bawah",
    "bawah",
    "kanan_bawah",
];

/// kotak isi di semua frame dan semua layer, yang diam maupun yang sudah bergerak
fn kotak_isi(seragam: &str, folder: &Path) -> Result<Option<[i64; 4]>, String> {
    let muat = |b: &str| bangun::lukisan(folder, b);
    let mut k: Option<[i64; 4]> = None;
    for t in [Tujuan::Diam, Tujuan::Lapis] {
        let g = seni::gambar_untuk(seragam, &muat, t)?;
        let w = g.isi.w as i64;
        for c in g.isi.lapis.iter().flat_map(|l| &l.cel) {
            for (i, _) in c
                .as_chunks::<4>()
                .0
                .iter()
                .enumerate()
                .filter(|(_, p)| p[3] > 0)
            {
                let (x, y) = (i as i64 % w, i as i64 / w);
                let b = k.unwrap_or([x, y, x, y]);
                k = Some([b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)])
            }
        }
    }
    Ok(k)
}
/// satu sumbu dari `pas`: isi a..=b diberi pinggir m, paling sedikit 4 piksel
fn pas_sumbu(a: i64, b: i64, m: i64) -> (i64, i64) {
    let n = b - a + 1;
    let sisi = (n + 2 * m).clamp(TERKECIL.max(n), TERBESAR);
    (sisi, (sisi - n) / 2 - a)
}

/// `lebar,tinggi[,jangkar]` atau `pas[,pinggir]`
fn baca_ukuran(s: &str, seragam: &str, folder: &Path) -> Result<Ukuran, String> {
    let b: Vec<&str> = s.split(',').map(str::trim).collect();
    if matches!(b[0], "pas" | "fit") {
        let m = b.get(1).map_or(Ok(0), |m| m.parse::<i64>());
        let m = m.ok().filter(|m| (0..=64).contains(m) && b.len() < 3);
        let m = m.ok_or("kanvas=pas,PINGGIR: pinggir 0 sampai 64")?;
        let [x0, y0, x1, y1] = kotak_isi(seragam, folder)?.ok_or("gambarnya masih kosong")?;
        let ((w, dx), (h, dy)) = (pas_sumbu(x0, x1, m), pas_sumbu(y0, y1, m));
        return Ukuran { w, h, dx, dy }.sah();
    }
    let angka: Vec<i64> = b.iter().take(2).filter_map(|x| x.parse().ok()).collect();
    let jangkar = b.get(2).copied().unwrap_or("tengah");
    let j = JANGKAR.iter().position(|j| *j == jangkar);
    let (Some(j), 2, 2..=3) = (j, angka.len(), b.len()) else {
        return Err(format!(
            "kanvas='{s}' harus lebar,tinggi,jangkar atau pas,pinggir. Jangkar: {}",
            JANGKAR.join(", ")
        ));
    };
    let g = seni::gambar_untuk(seragam, &|b| bangun::lukisan(folder, b), Tujuan::Diam)?;
    let sisa = |baru: i64, lama: usize, k: usize| ((baru - lama as i64) * k as i64).div_euclid(2);
    Ukuran {
        w: angka[0],
        h: angka[1],
        dx: sisa(angka[0], g.isi.w, j % 3),
        dy: sisa(angka[1], g.isi.h, j / 3),
    }
    .sah()
}

/// ubah kanvas dan warna satu aset di disk, untuk AI agent; lukisan tangannya ikut
pub fn ubah(
    nama: &str,
    resep: &str,
    folder: &Path,
    kanvas: Option<&str>,
    warnanya: &[String],
) -> Result<Susunan, String> {
    if tabel::macam(resep) != Macam::Gambar {
        return Err("kanvas dan warna hanya untuk art".into());
    }
    let seragam = |r: &str| tabel::seragamkan(&crate::dna::terapkan(r, folder)?);
    let peta = warnanya
        .iter()
        .map(|s| {
            let (a, b) = s
                .split_once('=')
                .ok_or_else(|| format!("warna '{s}' harus #lama=#baru"))?;
            Ok((warna(a)?, warna(b)?))
        })
        .collect::<Result<Peta, String>>()?;
    let mut hasil = resep.to_string();
    let mut ukuran = None;
    if let Some(k) = kanvas {
        let u = baca_ukuran(k, &seragam(resep)?, folder)?;
        hasil = geser_resep(&hasil, folder, u)?;
        ukuran = Some(u)
    }
    if !peta.is_empty() {
        hasil = warnai_resep(&hasil, folder, &peta)?
    }
    let milik = format!("{nama}{TANGAN}");
    let berkas = berkas_lukisan(&crate::dna::terapkan(resep, folder)?);
    if let Some(b) = berkas.iter().find(|b| **b != milik) {
        return Err(format!(
            "lukisan {b} milik aset lain. Buka dan simpan aset ini sekali di studio dulu"
        ));
    }
    if berkas.is_empty() {
        return Ok(Susunan {
            resep: hasil,
            tangan: None,
        });
    }
    let mut b = bangun::lukisan(folder, &milik)?;
    if let Some(u) = ukuran {
        geser_berkas(&mut b, &u)
    }
    let peta: Vec<[[u8; 3]; 2]> = peta
        .iter()
        .map(|(a, b)| {
            let c = |s: &str| [1, 3, 5].map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap_or(0));
            [c(a), c(b)]
        })
        .collect();
    let mut kena = false;
    for p in b
        .lapis
        .iter_mut()
        .flat_map(|l| &mut l.cel)
        .flat_map(|c| c.as_chunks_mut::<4>().0)
    {
        if p[3] > 0
            && let Some(m) = peta.iter().find(|m| m[0] == p[..3])
        {
            p[..3].copy_from_slice(&m[1]);
            kena = true
        }
    }
    if !peta.is_empty() && !kena && hasil == resep {
        return Err("warna itu tidak dipakai di gambar ini".into());
    }
    b.palet = vec![];
    Ok(Susunan {
        resep: hasil,
        tangan: Some(ase::tulis(&b)?),
    })
}

fn geser_berkas(b: &mut Berkas, u: &Ukuran) {
    let (w, h) = (b.w as i64, b.h as i64);
    for c in b.lapis.iter_mut().flat_map(|l| &mut l.cel) {
        let mut o = vec![0u8; (u.w * u.h * 4) as usize];
        let (x0, x1) = (0.max(-u.dx), w.min(u.w - u.dx));
        for y in 0.max(-u.dy)..h.min(u.h - u.dy) {
            if x0 < x1 {
                let (dari, ke) = ((y * w + x0) * 4, ((y + u.dy) * u.w + x0 + u.dx) * 4);
                let n = ((x1 - x0) * 4) as usize;
                o[ke as usize..][..n].copy_from_slice(&c[dari as usize..][..n])
            }
        }
        *c = o
    }
    (b.w, b.h) = (u.w as usize, u.h as usize)
}

#[cfg(test)]
mod uji {
    use super::*;

    fn geser(r: &str, w: i64, h: i64, dx: i64, dy: i64) -> String {
        geser_resep(r, Path::new("tidak-ada"), Ukuran { w, h, dx, dy }).unwrap()
    }
    fn cel(r: &str) -> (usize, Vec<Vec<u8>>) {
        let t = tabel::seragamkan(r).unwrap();
        let g = seni::gambar(&t, &|_| Err("".into()), true).unwrap();
        let mut o = vec![];
        for l in g.isi.lapis {
            o.extend(l.cel)
        }
        (g.isi.w, o)
    }
    /// piksel yang tampil di kedua kanvas harus sama
    fn cocok(a: &str, b: &str, dx: i64, dy: i64) {
        let ((wa, a), (wb, c)) = (cel(a), cel(b));
        assert_eq!(a.len(), c.len());
        for (f, (a, c)) in a.iter().zip(&c).enumerate() {
            for i in 0..a.len() / 4 {
                let (x, y) = ((i % wa) as i64 + dx, (i / wa) as i64 + dy);
                let hb = (c.len() / 4 / wb) as i64;
                if x >= 0 && y >= 0 && x < wb as i64 && y < hb {
                    let j = (y as usize * wb + x as usize) * 4;
                    assert_eq!(a[i * 4..][..4], c[j..][..4], "cel {f} di {x},{y}\n{b}");
                }
            }
        }
    }

    #[test]
    fn hanya_koordinat_yang_berubah() {
        let r = "# judul\nart a  size=16   frames=2 # kecil\nlayer b anchor=3,4 # tumpu\nrect color=#112233 size=4,4   # tanpa at\n  circle color=#112233 at=.5,7.25 radius=2\n\npoly color=none p=1,1;9,1;5,-8\ntag x frames=1,2\n";
        assert_eq!(
            geser(r, 20, 18, 2, -1),
            "# judul\nart a  size=20,18   frames=2 # kecil\nlayer b anchor=5,3 # tumpu\nrect color=#112233 size=4,4 at=2,-1   # tanpa at\n  circle color=#112233 at=2.5,6.25 radius=2\n\npoly color=none p=3,0;11,0;7,-9\ntag x frames=1,2\n"
        );
        // bolak-balik kembali ke nilai semula
        assert_eq!(geser(&geser(r, 20, 18, 2, -1), 16, 16, -2, 1), {
            r.replace("size=4,4   #", "size=4,4 at=0,0   #")
                .replace("at=.5", "at=0.5")
        });
        assert_eq!(geser(r, 16, 16, 0, 0), r);
    }

    #[test]
    fn variabel_dipertahankan_kalau_bisa() {
        let d = std::env::temp_dir().join(format!("uniblend-kanvas-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(
            d.join("game.dna"),
            "x=3 titik=1,2 c=#aa0000 dua=#aa0000,#00bb00\n",
        )
        .unwrap();
        let r = "art a size=16\npalette colors=$dua,#0000cc\nrect color=$c at=$x,4 size=2,2\nrect color=$c at=$titik size=2,2 # $x\n";
        let u = |dx, dy| Ukuran {
            w: 16,
            h: 16,
            dx,
            dy,
        };
        let g = geser_resep(r, &d, u(0, 1)).unwrap();
        assert!(g.contains("color=$c at=$x,5 ") && g.contains("at=1,3 size=2,2 # $x"));
        assert!(geser_resep(r, &d, u(2, 0)).unwrap().contains("at=5,4"));
        let peta = vec![("#0000cc".to_string(), "#0000dd".to_string())];
        assert_eq!(
            warnai_resep(r, &d, &peta).unwrap(),
            r.replace("#0000cc", "#0000dd")
        );
        let peta = vec![("#aa0000".to_string(), "#00bb00".to_string())];
        let w = warnai_resep(r, &d, &peta).unwrap();
        assert!(w.contains("colors=#00bb00,#0000cc") && w.contains("color=#00bb00 at=$x,4"));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn pola_ikut_bergeser() {
        for p in ["bayer", "random seed=4"] {
            let r = format!(
                "art a size=16\nlayer n\nnoise color=#ffffff density=.3 seed=9\nlayer d\ndither color=#ff0000 color2=#00ff00 at=2,3 size=9,8 density=.4 pattern={p}\n"
            );
            for (w, h, dx, dy) in [(20, 24, 3, 5), (9, 11, -4, -3), (30, 30, 8, 4)] {
                let b = geser(&r, w, h, dx, dy);
                cocok(&r, &b, dx, dy);
                let c = geser(&b, 16, 16, -dx, -dy);
                cocok(&r, &c, 0, 0);
                assert!(!c.contains("origin"), "{c}");
            }
        }
    }

    #[test]
    fn ember_tidak_bocor_dan_tidak_hilang() {
        // pot terbuka di tepi bawah kanvas, dan cat yang titiknya terpotong
        let r = "art a size=16 frames=2\nlayer pot\nline color=#000000 p=3,2;3,17 width=1\nline color=#000000 p=12,2;12,17 width=1\nline color=#000000 p=3,2;12,2 width=1\nfill color=#ff0000 at=7,9 # isi\nrect color=none at=5,5 size=1,1 frames=2\nlayer langit\nfill color=#0000ff at=0,0\n";
        let b = geser(r, 24, 24, 4, 4);
        assert!(b.contains("at=11,13 within=4,4,16,16 # isi"), "{b}");
        assert!(b.contains("fill color=#0000ff at=4,4\n"), "{b}");
        cocok(r, &b, 4, 4);
        cocok(r, &geser(&b, 16, 16, -4, -4), 0, 0);
        for (w, h, dx, dy) in [
            (6, 16, -10, 0),
            (16, 5, 0, -11),
            (8, 8, -8, -8),
            (4, 4, 0, 0),
        ] {
            let b = geser(r, w, h, dx, dy);
            cocok(r, &b, dx, dy);
            cocok(r, &geser(&b, 16, 16, -dx, -dy), 0, 0);
        }
        // daerah cat terbelah dua oleh tepi baru
        let u = "art a size=12\nrect color=#111111 at=4,0 size=4,8\nfill color=#ff0000 at=1,1\n";
        let b = geser(u, 12, 6, 0, 0);
        assert_eq!(b.matches("fill").count(), 2, "{b}");
        cocok(u, &b, 0, 0);
    }

    #[test]
    fn ukuran_dibaca_dengan_jangkar() {
        let r = tabel::seragamkan("art a size=16\nrect color=#111111 at=3,5 size=4,2\n").unwrap();
        let b = |s: &str| baca_ukuran(s, &r, Path::new("."));
        let u = |w, h, dx, dy| Ok(Ukuran { w, h, dx, dy });
        assert_eq!(b("32,20"), u(32, 20, 8, 2));
        assert_eq!(b("32,20,kanan_bawah"), u(32, 20, 16, 4));
        assert_eq!(b("8,8,kiri_atas"), u(8, 8, 0, 0));
        assert_eq!(b("pas"), u(4, 4, -3, -4));
        assert_eq!(b("pas,2"), u(8, 6, -1, -3));
        for s in ["3,9", "600,9", "8", "8,8,tenga", "pas,-1", "pas,1,2", ""] {
            assert!(b(s).is_err(), "{s}");
        }
    }
}
