//! Jembatan antara resep `art` dan editor: resep dibuka jadi layer piksel,
//! lalu susunan dari editor ditulis balik ke resep. Baris bentuk milik AI atau orang
//! tidak ditulis ulang, hanya dipindah; lukisan tangan disimpan di file terpisah.
//! Nilai dibaca dengan `$nama` dari game.dna sudah terisi, tapi yang ditulis tetap `$nama`.
use crate::ase::{self, Berkas};
use crate::bangun::{self, TANGAN};
use crate::dna::{self, Dna};
use crate::mcp::base64;
use crate::seni::{self, ARAH, Campur, Layer, Tag, Tujuan};
use crate::tabel::{self, Macam, Perintah};
use crate::tokoh;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Write;
use std::path::Path;

fn hex(c: &[u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

pub(crate) fn kemas(px: &[u8]) -> Result<Value, String> {
    if px.iter().all(|b| *b == 0) {
        return Ok(Value::Null);
    }
    let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::fast());
    z.write_all(px).map_err(|e| e.to_string())?;
    Ok(json!(base64(&z.finish().map_err(|e| e.to_string())?)))
}

pub fn dari_base64(s: &str) -> Result<Vec<u8>, String> {
    let mut o = Vec::with_capacity(s.len() / 4 * 3);
    let (mut n, mut bit) = (0u32, 0);
    for c in s.trim_end_matches('=').bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err("base64 tidak sah".into()),
        };
        n = n << 6 | v as u32;
        bit += 6;
        if bit >= 8 {
            bit -= 8;
            o.push((n >> bit) as u8);
            n &= (1 << bit) - 1;
        }
    }
    Ok(o)
}

/// semua file lukisan yang disebut resep; `$nama` harus sudah terisi
pub(crate) fn berkas_lukisan(resep: &str) -> BTreeSet<String> {
    resep
        .lines()
        .filter_map(|b| {
            let p = perintah(b)?;
            (p.id == "lapis").then(|| nilai(b, p, "berkas"))?
        })
        .collect()
}

/// sidik isi aset di disk, untuk tahu kalau ada yang mengubahnya di luar editor
pub fn versi(resep: &str, sumber: &Path) -> String {
    let mut h = DefaultHasher::new();
    resep.hash(&mut h);
    // game.dna hanya berpengaruh ke resep yang memakai variabelnya
    if resep.contains('$') {
        dna::isi(sumber).hash(&mut h);
    }
    let jadi = dna::terapkan(resep, sumber).unwrap_or_else(|_| resep.into());
    for b in berkas_lukisan(&jadi) {
        bangun::lukisan_mentah(sumber, &b).ok().hash(&mut h);
    }
    for n in crate::cetak::aset_dipakai(&jadi) {
        let isi = bangun::nama_sah(&n)
            .then(|| std::fs::read_to_string(sumber.join(format!("{n}.resep"))).ok())
            .flatten();
        let benda = isi.filter(|r| tabel::macam(r) == Macam::Benda);
        benda.map(|r| versi(&r, sumber)).hash(&mut h);
    }
    // tileset berubah juga kalau aset bahannya berubah
    if tabel::macam(resep) == Macam::Ubin {
        let bahan = jadi
            .split_whitespace()
            .filter_map(|t| t.strip_prefix("from=").or(t.strip_prefix("dari=")))
            .filter(|n| bangun::nama_sah(n));
        for n in bahan {
            let isi = std::fs::read_to_string(sumber.join(format!("{n}.resep"))).ok();
            isi.filter(|r| tabel::macam(r) == Macam::Gambar)
                .map(|r| versi(&r, sumber))
                .hash(&mut h);
        }
    }
    format!("{:016x}", h.finish())
}

fn lapis_json(l: &Layer) -> Result<Value, String> {
    Ok(json!({
        "name": l.nama,
        "hand": l.tangan,
        "opacity": l.pekat as f64 / 255.,
        "blend": l.campur.nama(),
        "visible": l.tampak,
        "cels": l.cel.iter().map(|c| kemas(c)).collect::<Result<Vec<_>, _>>()?,
    }))
}
fn titik_tumpu(s: &str) -> Vec<i64> {
    s.split(',')
        .filter_map(|x| x.parse::<f64>().ok())
        .map(|x| x as i64)
        .collect()
}
fn tag_json(t: &[Tag]) -> Value {
    t.iter()
        .map(|t| json!({"name": t.nama, "from": t.dari, "to": t.sampai, "direction": ARAH[t.arah as usize]}))
        .collect()
}

/// dokumen untuk editor
pub fn buka(resep: &str, sumber: &Path) -> Result<Value, String> {
    buka_dengan(resep, sumber, &|b: &str| bangun::lukisan(sumber, b))
}
/// `muat`: pengambil lukisan tangan, yang bisa saja belum tersimpan
pub fn buka_dengan(resep: &str, sumber: &Path, muat: &seni::Muat) -> Result<Value, String> {
    if tabel::macam(resep) != Macam::Gambar {
        return Err("aset ini bukan gambar 2D".into());
    }
    let seragam = tabel::seragamkan(&dna::terapkan(resep, sumber)?)?;
    // editor melukis di pose asli dan menghitung gerak sendiri, sama seperti mesin
    let g = seni::gambar_untuk(&seragam, muat, Tujuan::Diam)?;
    let jadi = if g.bergerak {
        Some(seni::gambar(&seragam, muat, true)?)
    } else {
        None
    };
    let cel_tepi = |g: &seni::Gambar| {
        let l = g.isi.lapis.iter().find(|l| l.nama == "tepi");
        l.map(lapis_json).transpose()
    };
    let tepi_diam = cel_tepi(&g)?.map(|l| l["cels"].clone());
    let tepi_jadi = match &jadi {
        Some(j) => cel_tepi(j)?.map(|l| l["cels"].clone()),
        None => tepi_diam.clone(),
    };
    let atur = |id: &str, kunci: &str| {
        seragam
            .lines()
            .find(|b| b.split_whitespace().next() == Some(id))
            .and_then(|b| nilai(b, perintah(b)?, kunci))
    };
    let lapis = g.isi.lapis.iter().filter(|l| l.nama != "tepi");
    let lapis = lapis
        .map(|l| {
            let baris = seragam.lines().find(|b| {
                let mut w = b.split_whitespace();
                w.next() == Some("lapis") && w.next() == Some(&l.nama)
            });
            let ambil = |k: &str| baris.and_then(|b| nilai(b, perintah(b)?, k));
            let mut o = lapis_json(l)?;
            o["move"] = json!(ambil("gerak"));
            o["render"] = baris.map_or(Value::Null, crate::cetak::json);
            o["stamp"] = crate::cetak::cap(&o["render"], sumber);
            o["anchor"] = json!(ambil("tumpu").map(|s| titik_tumpu(&s)));
            o["shade"] = json!(ambil("bayang"));
            tokoh::lapis_json(&mut o, &ambil);
            Ok(o)
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(json!({
        "recipe": resep,
        "version": versi(resep, sumber),
        "width": g.isi.w,
        "height": g.isi.h,
        "ms": g.isi.durasi,
        "outline": atur("gambar", "tepi"),
        "light": atur("gambar", "cahaya").map(|s| {
            s.split(',').filter_map(|x| x.parse::<f64>().ok()).collect::<Vec<_>>()
        }),
        "outlineCels": tepi_jadi,
        "outlineStill": tepi_diam,
        "smooth": atur("gambar", "halus").as_deref() == Some("1"),
        "palette": g.isi.palet.iter().map(hex).collect::<Vec<_>>(),
        "paletteFixed": g.palet_resep,
        "strict": atur("palet", "ketat").as_deref() == Some("1"),
        "layers": lapis,
        "tags": tag_json(&g.isi.tag),
        "anims": tokoh::anims_json(&seragam),
        "warnings": jadi.as_ref().unwrap_or(&g).isi.peringatan,
    }))
}

/// dokumen dari file .aseprite; semua layernya jadi lukisan tangan
pub fn impor(data: &[u8]) -> Result<Value, String> {
    let b = ase::baca(data)?;
    Ok(json!({
        "width": b.w,
        "height": b.h,
        "ms": b.durasi,
        "palette": b.palet.iter().map(hex).collect::<Vec<_>>(),
        "layers": b.lapis.iter().map(lapis_json).collect::<Result<Vec<_>, _>>()?,
        "tags": tag_json(&b.tag),
        "warnings": b.peringatan,
    }))
}

pub(crate) fn perintah(baris: &str) -> Option<&'static Perintah> {
    let p = tabel::tanpa_komentar(baris).split_whitespace().next()?;
    tabel::daftar_perintah(Macam::Gambar)
        .iter()
        .find(|x| x.id == p || x.en == p)
}
pub(crate) fn nama_kunci(p: &Perintah, id: &str) -> [&'static str; 2] {
    p.kunci
        .iter()
        .find(|k| k.id == id)
        .map_or(["", ""], |k| [k.id, k.en])
}
pub(crate) fn nilai(baris: &str, p: &Perintah, id: &str) -> Option<String> {
    let n = nama_kunci(p, id);
    tabel::tanpa_komentar(baris)
        .split_whitespace()
        .filter_map(|t| t.split_once('='))
        .find(|(k, _)| n.contains(k))
        .map(|(_, v)| v.to_string())
}
/// ganti, tambah, atau hapus satu kunci; bagian baris yang lain dan komentarnya tetap
pub(crate) fn pasang(
    baris: &str,
    p: &Perintah,
    id: &str,
    baru: Option<String>,
    dna: &Dna,
) -> String {
    if nilai(&dna.baris(baris), p, id) == baru {
        return baris.to_string();
    }
    let isi = tabel::tanpa_komentar(baris);
    let komentar = baris[isi.len()..].trim();
    let n = nama_kunci(p, id);
    let inggris = isi.split_whitespace().next() == Some(p.en);
    let mut w: Vec<String> = isi.split_whitespace().map(String::from).collect();
    let ada = w
        .iter()
        .position(|t| t.split_once('=').is_some_and(|(k, _)| n.contains(&k)));
    match (ada, baru) {
        (Some(i), Some(v)) => {
            let k = w[i].split('=').next().unwrap_or("").to_string();
            w[i] = format!("{k}={v}")
        }
        (Some(i), None) => {
            w.remove(i);
        }
        (None, Some(v)) => w.push(format!("{}={v}", n[inggris as usize])),
        (None, None) => {}
    }
    if !komentar.is_empty() {
        w.push(komentar.into())
    }
    w.join(" ")
}

#[derive(Default)]
struct Blok {
    nama: String,
    /// baris `layer ...`; kosong untuk bentuk sebelum layer pertama
    kepala: Option<String>,
    isi: Vec<String>,
}
#[derive(Default)]
struct Urai {
    awal: Vec<String>,
    kepala: String,
    palet: Option<String>,
    tag: Vec<String>,
    anim: Vec<String>,
    blok: Vec<Blok>,
}

fn nama_baris(baris: &str) -> String {
    tabel::tanpa_komentar(baris)
        .split_whitespace()
        .nth(1)
        .unwrap_or("")
        .into()
}
/// Daftar warna untuk ditulis ke resep. Warna yang berasal dari `$nama` di `lama` tetap ditulis `$nama`.
fn palet_hemat(lama: &str, baru: &[String], dna: &Dna) -> String {
    let mut variabel: Vec<(&str, Vec<String>)> = lama
        .split(',')
        .filter(|t| t.contains('$'))
        .map(|t| {
            let isi = dna.baris(t).to_ascii_lowercase();
            (t, isi.split(',').map(String::from).collect())
        })
        .collect();
    // variabel berisi beberapa warna didahulukan
    variabel.sort_by_key(|v| std::cmp::Reverse(v.1.len()));
    let (mut o, mut i) = (vec![], 0);
    while i < baru.len() {
        match variabel.iter().find(|v| baru[i..].starts_with(&v.1)) {
            Some((nama, isi)) => {
                o.push(*nama);
                i += isi.len()
            }
            None => {
                o.push(&baru[i]);
                i += 1
            }
        }
    }
    o.join(",")
}

fn urai(resep: &str, dna: &Dna) -> Result<Urai, String> {
    let mut u = Urai::default();
    for b in resep.trim_start_matches('\u{feff}').lines() {
        let p = perintah(b);
        if u.kepala.is_empty() {
            match p {
                Some(p) if p.id == "gambar" => {
                    u.kepala = b.into();
                    u.blok.push(Blok {
                        nama: "dasar".into(),
                        ..Blok::default()
                    })
                }
                None => u.awal.push(b.into()),
                _ => return Err("resep gambar harus dimulai dengan art".into()),
            }
            continue;
        }
        match p.map(|p| p.id) {
            Some("palet") => u.palet = Some(b.into()),
            Some("tag") => u.tag.push(b.into()),
            Some("anim") => u.anim.push(b.into()),
            Some("lapis") => u.blok.push(Blok {
                nama: nama_baris(&dna.baris(b)),
                kepala: Some(b.into()),
                isi: vec![],
            }),
            _ => {
                if let Some(k) = u.blok.last_mut() {
                    k.isi.push(b.into())
                }
            }
        }
    }
    if u.kepala.is_empty() {
        return Err("resep gambar harus dimulai dengan art".into());
    }
    Ok(u)
}

/// `peta[baru] = lama`: pindahkan `frames=` di baris bentuk mengikuti susunan frame baru.
/// None berarti bentuknya tidak tampil di frame mana pun lagi.
fn pindah_frame(baris: &str, peta: &[Option<usize>], dna: &Dna) -> Option<String> {
    let Some(p) = perintah(baris) else {
        return Some(baris.into());
    };
    let Some(lama) = nilai(&dna.baris(baris), p, "frame") else {
        return Some(baris.into());
    };
    let lama: Vec<usize> = lama
        .split(',')
        .filter_map(|x| x.parse::<f64>().ok())
        .map(|x| x as usize)
        .collect();
    let baru: Vec<String> = peta
        .iter()
        .enumerate()
        .filter(|(_, l)| l.is_some_and(|l| lama.contains(&(l + 1))))
        .map(|(i, _)| (i + 1).to_string())
        .collect();
    (!baru.is_empty()).then(|| pasang(baris, p, "frame", Some(baru.join(",")), dna))
}

fn larik<'a>(v: &'a Value, n: &str) -> Result<&'a Vec<Value>, String> {
    v[n].as_array().ok_or_else(|| format!("'{n}' harus daftar"))
}
fn bilangan(v: &Value, n: &str) -> Result<usize, String> {
    v.as_u64()
        .map(|x| x as usize)
        .ok_or_else(|| format!("'{n}' harus bilangan bulat"))
}
fn warna_teks(v: &Value) -> Result<String, String> {
    v.as_str()
        .filter(|s| tabel::warna_sah(s))
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| format!("warna {v} salah"))
}

pub struct Susunan {
    pub resep: String,
    /// isi file lukisan tangan, kalau ada layer tangan
    pub tangan: Option<Vec<u8>>,
}

/// Dokumen editor menjadi resep dan file lukisan. `source` adalah resep asal dokumen itu,
/// sumber semua baris bentuk, jadi undo di editor tetap berlaku sesudah resepnya berubah.
pub fn susun(nama: &str, d: &Value, folder: &Path) -> Result<Susunan, String> {
    let sumber = d["source"].as_str().ok_or("'source' belum ada")?;
    let dna = Dna::buka(sumber, folder)?;
    dna.terapkan(sumber)?;
    // nilai dibandingkan sesudah `$nama` terisi; baris yang nilainya sama tidak ditulis ulang
    let nilai = |b: &str, p: &Perintah, id: &str| nilai(&dna.baris(b), p, id);
    let pasang = |b: &str, p: &Perintah, id: &str, v| pasang(b, p, id, v, &dna);
    let mut u = urai(sumber, &dna)?;
    let p = perintah(&u.kepala).ok_or("baris art tidak terbaca")?;
    let inggris = u.kepala.split_whitespace().next() == Some(p.en);
    let (w, h) = (
        bilangan(&d["width"], "width")?,
        bilangan(&d["height"], "height")?,
    );
    if !(4..=512).contains(&w) || !(4..=512).contains(&h) {
        return Err("ukuran gambar harus 4 sampai 512 piksel".into());
    }
    let ms: Vec<u16> = larik(d, "ms")?
        .iter()
        .map(|x| bilangan(x, "ms").map(|x| x.clamp(10, 10_000) as u16))
        .collect::<Result<_, _>>()?;
    let n = ms.len();
    if !(1..=32).contains(&n) {
        return Err("jumlah frame harus 1 sampai 32".into());
    }
    let n_lama = nilai(&u.kepala, p, "frame")
        .and_then(|s| s.parse::<f64>().ok())
        .map_or(1, |x| x as usize);
    let peta: Vec<Option<usize>> = larik(d, "frameMap")?
        .iter()
        .map(|x| x.as_u64().map(|x| x as usize))
        .collect();
    if peta.len() != n {
        return Err("'frameMap' harus sepanjang 'ms'".into());
    }
    let tetap = n == n_lama && peta.iter().enumerate().all(|(i, l)| *l == Some(i));

    // tag: kalau tidak berubah, barisnya dibiarkan persis
    let tag = larik(d, "tags")?
        .iter()
        .map(|t| {
            let asli = t["name"].as_str().unwrap_or("");
            let (dari, sampai) = (bilangan(&t["from"], "from")?, bilangan(&t["to"], "to")?);
            if asli.is_empty() || ase::nama_layer(asli, &[]) != asli {
                return Err(format!("nama animasi '{asli}' tidak sah"));
            }
            if dari > sampai || sampai >= n {
                return Err(format!("rentang frame animasi '{asli}' salah"));
            }
            let arah = t["direction"].as_str().unwrap_or("forward");
            let arah = ARAH
                .iter()
                .position(|a| *a == arah)
                .ok_or("arah animasi salah")?;
            Ok((asli.to_string(), dari, sampai, arah as u8))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let mut ms_lama: Vec<u16> = nilai(&u.kepala, p, "ms")
        .unwrap_or("100".into())
        .split(',')
        .filter_map(|x| x.parse::<f64>().ok())
        .map(|x| x as u16)
        .collect();
    ms_lama.resize(n_lama.max(1), *ms_lama.last().unwrap_or(&100));
    let mut tag_lama = vec![];
    for b in &u.tag {
        let Some(pt) = perintah(b) else { continue };
        let f: Vec<usize> = nilai(b, pt, "frame")
            .unwrap_or_default()
            .split(',')
            .filter_map(|x| x.parse::<f64>().ok())
            .map(|x| (x as usize).max(1) - 1)
            .collect();
        let (dari, sampai) = (
            f.first().copied().unwrap_or(0),
            f.last().copied().unwrap_or(0),
        );
        if let Some(t) = nilai(b, pt, "ms").and_then(|x| x.parse::<f64>().ok())
            && let Some(r) = ms_lama.get_mut(dari..=sampai)
        {
            r.fill(t as u16)
        }
        let arah = nilai(b, pt, "arah").unwrap_or("forward".into());
        tag_lama.push((
            nama_baris(&dna.baris(b)),
            dari,
            sampai,
            ARAH.iter().position(|a| *a == arah).unwrap_or(0) as u8,
        ));
    }
    if u.tag.is_empty() {
        let lapis = u.blok.iter().filter_map(|b| b.kepala.as_ref());
        let lapis =
            lapis.filter_map(|k| tabel::seragamkan(&format!("art x\n{}", dna.baris(k))).ok());
        let lapis: Vec<String> = lapis.collect();
        let baris = lapis.iter().filter_map(|t| t.lines().nth(1));
        for t in crate::cetak::tag_otomatis(baris, n_lama) {
            tag_lama.push((t.nama, t.dari, t.sampai, 0))
        }
    }
    let waktu_tetap = tetap && ms == ms_lama && tag == tag_lama;

    let ukuran = nilai(&u.kepala, p, "s").map(|s| {
        let a: Vec<usize> = s
            .split(',')
            .filter_map(|x| x.parse::<f64>().ok())
            .map(|x| x as usize)
            .collect();
        (a[0], *a.get(1).unwrap_or(&a[0]))
    });
    if ukuran.unwrap_or((64, 64)) != (w, h) {
        let s = if w == h {
            w.to_string()
        } else {
            format!("{w},{h}")
        };
        u.kepala = pasang(&u.kepala, p, "s", Some(s));
    }
    if n != n_lama {
        u.kepala = pasang(&u.kepala, p, "frame", (n > 1).then(|| n.to_string()));
    }
    if !waktu_tetap {
        let s = if ms.iter().all(|m| *m == ms[0]) {
            (ms[0] != 100).then(|| ms[0].to_string())
        } else {
            let s: Vec<String> = ms.iter().map(u16::to_string).collect();
            Some(s.join(","))
        };
        u.kepala = pasang(&u.kepala, p, "ms", s);
    }
    let tepi = match &d["outline"] {
        Value::Null => None,
        v => Some(warna_teks(v)?),
    };
    if nilai(&u.kepala, p, "tepi").map(|s| s.to_ascii_lowercase()) != tepi {
        u.kepala = pasang(&u.kepala, p, "tepi", tepi);
    }
    if let Some(c) = d.get("light") {
        let angka = |s: &str| -> Vec<f64> { s.split(',').filter_map(|x| x.parse().ok()).collect() };
        let baru: Option<Vec<f64>> = c.as_array().map(|l| {
            let l = l.iter().filter_map(Value::as_f64);
            l.map(|x| (x.clamp(-1., 1.) * 100.).round() / 100.)
                .collect()
        });
        if baru.as_ref().is_some_and(|b| b.len() != 2) {
            return Err("'light' harus dua angka".into());
        }
        if nilai(&u.kepala, p, "cahaya").map(|s| angka(&s)) != baru {
            let s = baru.map(|b| format!("{},{}", b[0], b[1]));
            u.kepala = pasang(&u.kepala, p, "cahaya", s);
        }
    }

    let mut o = u.awal;
    o.push(u.kepala);
    let bahasa = |id: &str, en: &str| {
        if inggris {
            en.to_string()
        } else {
            id.to_string()
        }
    };
    let mut palet = vec![];
    if d["paletteFixed"] == json!(true) {
        for c in larik(d, "palette")? {
            let c = warna_teks(c)?;
            if !palet.contains(&c) {
                palet.push(c)
            }
        }
    }
    if !palet.is_empty() {
        let asal = u.palet.unwrap_or_else(|| bahasa("palet", "palette"));
        let pp = perintah(&asal).ok_or("baris palet tidak terbaca")?;
        let lama = nilai(&asal, pp, "daftar").unwrap_or_default();
        let mut b = asal.clone();
        if lama.to_ascii_lowercase() != palet.join(",") {
            let mentah = self::nilai(&asal, pp, "daftar").unwrap_or_default();
            let hemat = palet_hemat(&mentah, &palet, &dna);
            b = pasang(&b, pp, "daftar", Some(hemat));
        }
        let ketat = d["strict"] == json!(true);
        if (nilai(&b, pp, "ketat").as_deref() == Some("1")) != ketat {
            b = pasang(&b, pp, "ketat", ketat.then(|| "1".into()));
        }
        o.push(b)
    }

    let mut tangan: Vec<Layer> = vec![];
    let mut dipakai: Vec<String> = vec![];
    let plapis = tabel::daftar_perintah(Macam::Gambar)
        .iter()
        .find(|p| p.id == "lapis")
        .ok_or("perintah layer tidak ada")?;
    let nama_lapis: Vec<String> = larik(d, "layers")?
        .iter()
        .map(|l| l["name"].as_str().unwrap_or("").into())
        .collect();
    for (i, l) in larik(d, "layers")?.iter().enumerate() {
        let baru = l["name"].as_str().unwrap_or("");
        if baru.is_empty() || ase::nama_layer(baru, &dipakai) != baru {
            return Err(format!("nama layer '{baru}' tidak sah atau kembar"));
        }
        dipakai.push(baru.into());
        let pekat = l["opacity"].as_f64().unwrap_or(1.).clamp(0., 1.);
        let campur = l["blend"].as_str().unwrap_or("normal");
        let tampak = l["visible"] != json!(false);
        let bentuk = l["from"].as_str();
        let asal = u.blok.iter().find(|b| {
            b.nama == bentuk.unwrap_or(baru) && (b.kepala.is_some() || !b.isi.is_empty())
        });
        if let Some(f) = bentuk
            && asal.is_none_or(|a| {
                a.kepala
                    .as_ref()
                    .is_some_and(|k| nilai(k, plapis, "berkas").is_some())
            })
        {
            return Err(format!("layer bentuk '{f}' tidak ada di resep asal"));
        }
        let mut kepala = match asal.and_then(|a| a.kepala.clone()) {
            Some(k) => {
                let isi = tabel::tanpa_komentar(&k).to_string();
                let mut w: Vec<&str> = isi.split_whitespace().collect();
                if nama_baris(&dna.baris(&k)) == baru {
                    k
                } else {
                    w[1] = baru;
                    format!("{} {}", w.join(" "), k[isi.len()..].trim())
                        .trim_end()
                        .to_string()
                }
            }
            None => format!("{} {baru}", bahasa("lapis", "layer")),
        };
        let lama: f64 = nilai(&kepala, plapis, "pekat")
            .and_then(|s| s.parse().ok())
            .unwrap_or(1.);
        // editor menerima opacity yang sudah dibulatkan ke 0..255
        if (lama * 255.).round() != (pekat * 255.).round() {
            let s = format!("{:.2}", pekat);
            let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
            kepala = pasang(&kepala, plapis, "pekat", (pekat < 1.).then_some(s));
        }
        if nilai(&kepala, plapis, "campur").unwrap_or("normal".into()) != campur {
            kepala = pasang(
                &kepala,
                plapis,
                "campur",
                (campur != "normal").then(|| campur.into()),
            );
        }
        if (nilai(&kepala, plapis, "tampak").as_deref() != Some("0")) != tampak {
            kepala = pasang(&kepala, plapis, "tampak", (!tampak).then(|| "0".into()));
        }
        let gerak = match &l["move"] {
            Value::Null => None,
            v => {
                let s = v.as_str().unwrap_or("");
                crate::gerak::baca(s).map_err(|e| format!("layer '{baru}': {e}"))?;
                // pemisah baris dan kunci resep tidak boleh menyelinap lewat nama tag
                if s.contains(|c: char| c.is_whitespace() || c == '=' || c == '#') {
                    return Err(format!("gerak layer '{baru}' tidak sah"));
                }
                Some(s.to_string())
            }
        };
        if nilai(&kepala, plapis, "gerak") != gerak {
            kepala = pasang(&kepala, plapis, "gerak", gerak.clone());
        }
        let tumpu = match &l["anchor"] {
            Value::Null => None,
            _ => {
                let t = larik(l, "anchor")?;
                let t: Vec<i64> = t.iter().filter_map(Value::as_i64).collect();
                if t.len() != 2 || t.iter().any(|x| x.abs() > 1024) {
                    return Err(format!("titik tumpu layer '{baru}' salah"));
                }
                Some(t)
            }
        };
        let lama = nilai(&kepala, plapis, "tumpu").map(|s| titik_tumpu(&s));
        if lama != tumpu {
            let s = tumpu.as_ref().map(|t| format!("{},{}", t[0], t[1]));
            kepala = pasang(&kepala, plapis, "tumpu", s);
        }
        // pengaturan cetak layer 3D; kunci yang tidak berubah tetap seperti di resep
        if bentuk.is_some() && l["render"].is_object() {
            for (id, en) in crate::cetak::KUNCI {
                let baru = crate::cetak::nilai_editor(&l["render"], en)?;
                if nilai(&kepala, plapis, id) != baru {
                    kepala = pasang(&kepala, plapis, id, baru)
                }
            }
        }
        if let Some(v) = l.get("shade") {
            let s = v.as_str();
            if let Some(s) = s {
                crate::cahaya::baca(s).map_err(|e| format!("layer '{baru}': {e}"))?;
            }
            if nilai(&kepala, plapis, "bayang").as_deref() != s {
                kepala = pasang(&kepala, plapis, "bayang", s.map(String::from));
            }
        }
        kepala = tokoh::tulis_lapis(kepala, l, &dna, &nama_lapis)?;
        if bentuk.is_some() {
            let blok = asal.ok_or("layer bentuk tidak ada")?;
            let bawaan = blok.kepala.is_none()
                && i == 0
                && baru == "dasar"
                && pekat == 1.
                && tampak
                && campur == "normal"
                && gerak.is_none()
                && tumpu.is_none()
                && kepala.split_whitespace().count() == 2;
            if !bawaan {
                o.push(kepala)
            }
            for b in &blok.isi {
                if tetap {
                    o.push(b.clone())
                } else {
                    o.extend(pindah_frame(b, &peta, &dna))
                }
            }
            continue;
        }
        // layer 3D yang dilepas jadi lukisan
        for (id, _) in crate::cetak::KUNCI {
            kepala = pasang(&kepala, plapis, id, None)
        }
        o.push(pasang(
            &kepala,
            plapis,
            "berkas",
            Some(format!("{nama}{TANGAN}")),
        ));
        // catatan di bawah layer ikut; bentuknya sudah menyatu di lukisan
        if let Some(a) = asal {
            o.extend(a.isi.iter().filter(|b| perintah(b).is_none()).cloned())
        }
        let cel = larik(l, "cels")?;
        if cel.len() != n {
            return Err(format!("layer '{baru}' harus punya {n} cel"));
        }
        tangan.push(Layer {
            nama: baru.into(),
            pekat: 255,
            campur: Campur::Normal,
            tampak: true,
            tangan: true,
            cel: cel
                .iter()
                .map(|c| match c.as_str() {
                    None => Ok(vec![0; w * h * 4]),
                    Some(s) => ase::buka_zlib(&dari_base64(s)?, w * h * 4),
                })
                .collect::<Result<_, String>>()?,
        });
    }
    if waktu_tetap {
        o.extend(u.tag)
    } else {
        for (nama, dari, sampai, arah) in &tag {
            let mut b = format!("tag {nama} frames={},{}", dari + 1, sampai + 1);
            if *arah > 0 {
                b += &format!(" direction={}", ARAH[*arah as usize])
            }
            o.push(b)
        }
    }
    o.extend(tokoh::tulis_anims(d, &u.anim, &dna)?);
    let tangan = if tangan.is_empty() {
        None
    } else {
        if tangan.len() * n * w * h > seni::MAKS_PIKSEL {
            return Err("gambar terlalu berat: kurangi ukuran, frame, atau layer".into());
        }
        Some(ase::tulis(&Berkas {
            w,
            h,
            durasi: ms,
            palet: vec![],
            lapis: tangan,
            tag: vec![],
            peringatan: vec![],
        })?)
    };
    let mut resep = o.join("\n") + "\n";
    // undo di editor: dokumen yang sama persis kembali ke teks yang sama persis
    if let Some(t) = d["exact"].as_str()
        && dna::terapkan(t, folder).is_ok_and(|t| {
            tabel::macam(&t) == Macam::Gambar
                && berkas_lukisan(&t)
                    .iter()
                    .all(|b| tangan.is_some() && *b == format!("{nama}{TANGAN}"))
        })
    {
        resep = t.into()
    }
    Ok(Susunan { resep, tangan })
}
