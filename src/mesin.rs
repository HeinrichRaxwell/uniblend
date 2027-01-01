//! Ekspor siap pakai untuk mesin game. Sekarang: Godot 4.
//!
//! Satu aset menjadi satu folder `<tujuan>/<aset>/`. Manifes `uniblend.json` di folder tujuan
//! mencatat semua file yang dibuat di sini beserta sidik isinya, jadi ekspor ulang hanya menulis
//! yang berubah, membuang yang tidak dipakai lagi, dan tidak menyentuh file milik user.
use crate::bangun;
use crate::proyek::Proyek;
use crate::tabel::{self, Macam};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::{Path, PathBuf};

pub const MANIFES: &str = "uniblend.json";
const MAKS_MANIFES: u64 = 8 << 20;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target {
    /// salinan hasil apa adanya
    Mentah,
    Godot,
}
impl Target {
    pub fn baca(s: &str) -> Result<Target, String> {
        match s {
            "" | "mentah" => Ok(Target::Mentah),
            "godot" => Ok(Target::Godot),
            x => Err(format!("target '{x}' tidak ada, yang ada: mentah, godot")),
        }
    }
}

/// jalur file ditulis terhadap folder tujuan, misalnya `slime/slime.tres`
#[derive(Debug, Default)]
pub struct Ekspor {
    pub ke: String,
    /// semua file milik aset yang diekspor, termasuk yang tidak berubah
    pub file: Vec<String>,
    pub ditulis: Vec<String>,
    pub dihapus: Vec<String>,
    pub catatan: Vec<String>,
}
impl Ekspor {
    pub fn ringkas(&self) -> String {
        let mut t = format!(
            "OK diekspor ke {}: {} file ditulis, {} sama",
            self.ke,
            self.ditulis.len(),
            self.file.len().saturating_sub(self.ditulis.len())
        );
        for (judul, l) in [("ditulis", &self.ditulis), ("dihapus", &self.dihapus)] {
            if !l.is_empty() {
                let _ = write!(t, "\n{judul}: {}", l.join(", "));
            }
        }
        for c in &self.catatan {
            let _ = write!(t, "\ncatatan: {c}");
        }
        t
    }
}

type Isi = Vec<(String, Vec<u8>)>;

// ---------------------------------------------------------------- manifes

fn fnv(isi: &[u8]) -> u64 {
    isi.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ *b as u64).wrapping_mul(0x100_0000_01b3)
    })
}
/// Sidik isi file. Untuk teks, yang tidak dianggap perubahan: akhir baris, karena git di Windows bisa
/// mengubahnya, dan uid di kepala, karena itu milik proyek Godot-nya.
fn sidik(nama: &str, isi: &[u8]) -> String {
    let h = if nama.ends_with(".tres") || nama.ends_with(".tscn") {
        let t = String::from_utf8_lossy(isi).replace("\r\n", "\n");
        let t = match uid_dari(isi) {
            Some(u) => t.replacen(&format!(" uid=\"{u}\""), "", 1),
            None => t,
        };
        fnv(t.as_bytes())
    } else {
        fnv(isi)
    };
    format!("{h:016x}")
}

/// nama file yang mungkin dibuat di sini. Manifes bisa diubah orang, jadi tidak dipercaya begitu saja
fn berkas_sah(n: &str) -> bool {
    n.split_once('.').is_some_and(|(dasar, ujung)| {
        !dasar.is_empty()
            && dasar
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            && matches!(ujung, "png" | "tres" | "tscn" | "glb" | "wav")
    })
}

#[derive(Default, Clone, PartialEq, Debug)]
struct Catatan {
    versi: String,
    /// nama file -> sidik isi yang terakhir dibuat
    file: BTreeMap<String, String>,
}
#[derive(Default, PartialEq, Debug)]
struct Manifes(BTreeMap<String, Catatan>);

impl Manifes {
    fn baca(folder: &Path) -> Result<Manifes, String> {
        let p = folder.join(MANIFES);
        let Ok(m) = p.symlink_metadata() else {
            return Ok(Manifes::default());
        };
        if !m.is_file() || m.len() > MAKS_MANIFES {
            return Err(format!("{MANIFES} bukan file biasa atau terlalu besar"));
        }
        let teks = std::fs::read_to_string(&p).map_err(|e| format!("{MANIFES}: {e}"))?;
        Manifes::urai(&teks).ok_or_else(|| {
            format!(
                "{} bukan manifes ekspor yang utuh. Pulihkan atau pindahkan dulu",
                p.display()
            )
        })
    }
    fn urai(teks: &str) -> Option<Manifes> {
        let v: Value = serde_json::from_str(teks).ok()?;
        if v["uniblend"] != json!(1) || v["target"] != json!("godot") {
            return None;
        }
        let mut o = BTreeMap::new();
        for (aset, a) in v["assets"].as_object()? {
            let mut c = Catatan {
                versi: a["version"].as_str()?.into(),
                file: BTreeMap::new(),
            };
            for (f, s) in a["files"].as_object()? {
                if !berkas_sah(f) {
                    return None;
                }
                c.file.insert(f.clone(), s.as_str()?.into());
            }
            if !bangun::nama_sah(aset) {
                return None;
            }
            o.insert(aset.clone(), c);
        }
        Some(Manifes(o))
    }
    fn teks(&self) -> String {
        let aset: serde_json::Map<String, Value> = self
            .0
            .iter()
            .map(|(n, c)| (n.clone(), json!({"version": c.versi, "files": c.file})))
            .collect();
        let v = json!({"uniblend": 1, "target": "godot", "assets": aset});
        format!("{v:#}\n")
    }
}

/// apakah folder ini tujuan ekspor mesin
pub fn punya_manifes(folder: &Path) -> bool {
    Manifes::baca(folder).is_ok_and(|m| !m.0.is_empty())
}

// ---------------------------------------------------------------- uid

/// UID Godot: bilangan 63 bit, ditulis dengan a-y dan 0-8
fn uid(benih: &str) -> String {
    // FNV dari teks pendek kurang teracak di bit atas, jadi diaduk sekali lagi
    let mut x = fnv(&fnv(benih.as_bytes()).to_le_bytes()) >> 2;
    let mut o = vec![];
    while x > 0 {
        let c = (x % 34) as u8;
        o.push(if c < 25 { b'a' + c } else { b'0' + c - 25 });
        x /= 34
    }
    o.reverse();
    format!("uid://{}", String::from_utf8_lossy(&o))
}
/// uid di kepala file .tres atau .tscn
fn uid_dari(isi: &[u8]) -> Option<String> {
    let baris = String::from_utf8_lossy(isi.split(|b| *b == b'\n').next()?).into_owned();
    let (_, ekor) = baris.split_once(" uid=\"uid://")?;
    let (u, _) = ekor.split_once('"')?;
    let sah = (1..=13).contains(&u.len())
        && u.bytes()
            .all(|b| (b'a'..=b'y').contains(&b) || (b'0'..=b'8').contains(&b));
    sah.then(|| format!("uid://{u}"))
}

// ---------------------------------------------------------------- menulis ke folder tujuan

/// isi file biasa, None kalau belum ada. Symlink ditolak
fn isi_kini(p: &Path) -> Result<Option<Vec<u8>>, String> {
    match p.symlink_metadata() {
        Err(_) => Ok(None),
        Ok(m) if m.is_file() => std::fs::read(p)
            .map(Some)
            .map_err(|e| format!("{}: {e}", p.display())),
        Ok(_) => Err(format!("{} bukan file biasa, ditolak", p.display())),
    }
}

pub(crate) fn ekspor(p: &Proyek, nama: &[String], ke: &str) -> Result<Ekspor, String> {
    let tujuan = p.di_dalam(ke)?;
    let mut manifes = Manifes::baca(&tujuan)?;
    let semula = manifes.teks();
    let nama: BTreeSet<&String> = nama.iter().collect();
    let resep = nama
        .into_iter()
        .map(|n| Ok((n, p.baca(n)?)))
        .collect::<Result<Vec<_>, String>>()?;
    // `aset` dan `./aset/` ditulis sama, karena menjadi benih uid
    let rel = Path::new(ke)
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(x) => Some(x.to_string_lossy()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/");
    let mut o = Ekspor {
        ke: tujuan
            .strip_prefix(&p.tujuan)
            .unwrap_or(&tujuan)
            .display()
            .to_string(),
        ..Default::default()
    };
    let (mut tulis, mut hapus): (Vec<(PathBuf, Vec<u8>)>, Vec<PathBuf>) = (vec![], vec![]);
    let mut bentrok = vec![];
    // semua dihitung dan diperiksa dulu, baru ada yang ditulis
    for (n, r) in &resep {
        let folder = p.di_dalam(&format!("{ke}/{n}"))?;
        let lama = manifes.0.remove(*n).unwrap_or_default();
        let uid_file = |f: &str| {
            lama.file
                .contains_key(f)
                .then(|| isi_kini(&folder.join(f)).ok().flatten())
                .flatten()
                .and_then(|d| uid_dari(&d))
                .unwrap_or_else(|| uid(&format!("{rel}/{n}/{f}")))
        };
        let isi = godot(n, r, &p.root, &uid_file, &mut o.catatan)
            .map_err(|e| format!("aset '{n}': {e}"))?;
        let mut baru = Catatan {
            versi: crate::lukis::versi(r, &p.root),
            file: BTreeMap::new(),
        };
        for (f, d) in isi {
            let (jalur, tampil) = (folder.join(&f), format!("{n}/{f}"));
            let mut s = sidik(&f, &d);
            let dulu = lama.file.get(&f);
            let kini = isi_kini(&jalur)?.map(|k| sidik(&f, &k));
            match (dulu, kini) {
                (_, Some(k)) if k == s => {}
                (None, Some(_)) => {
                    bentrok.push(tampil.clone());
                    continue;
                }
                // diubah user, sedangkan asetnya tidak berubah
                (Some(l), Some(k)) if *l != k && *l == s => o
                    .catatan
                    .push(format!("{tampil} diubah di luar, dibiarkan")),
                (Some(l), Some(k)) if *l != k && f.ends_with(".tscn") => {
                    o.catatan.push(format!(
                        "{tampil} diubah di luar, dibiarkan walaupun asetnya berubah"
                    ));
                    s = l.clone()
                }
                (l, k) => {
                    if k.is_some() && l != k.as_ref() {
                        o.catatan.push(format!(
                            "{tampil} pernah diubah di luar, tertimpa karena asetnya berubah"
                        ))
                    }
                    tulis.push((jalur, d));
                    o.ditulis.push(tampil.clone())
                }
            }
            baru.file.insert(f, s);
            o.file.push(tampil)
        }
        for (f, l) in lama.file.iter().filter(|f| !baru.file.contains_key(f.0)) {
            let (jalur, tampil) = (folder.join(f), format!("{n}/{f}"));
            match isi_kini(&jalur)?.map(|k| sidik(f, &k)) {
                None => {}
                Some(k) if k == *l => {
                    hapus.push(jalur);
                    o.dihapus.push(tampil)
                }
                Some(_) => o.catatan.push(format!(
                    "{tampil} tidak dipakai lagi tapi pernah diubah di luar, dibiarkan"
                )),
            }
        }
        manifes.0.insert(n.to_string(), baru);
    }
    if !bentrok.is_empty() {
        return Err(format!(
            "file ini sudah ada di {} dan bukan buatan ekspor: {}. Tidak ada yang ditulis; pindahkan dulu atau pilih folder lain",
            o.ke,
            bentrok.join(", ")
        ));
    }
    for n in manifes.0.keys() {
        if !p.ada(n)? {
            o.catatan.push(format!(
                "aset '{n}' pernah diekspor tapi resepnya sudah tidak ada; foldernya dibiarkan"
            ))
        }
    }
    let gagal = |j: &Path, e: std::io::Error| format!("tidak bisa menulis {}: {e}", j.display());
    std::fs::create_dir_all(&tujuan).map_err(|e| gagal(&tujuan, e))?;
    let s = bangun::Sementara::baru(&tujuan)?;
    for (i, (_, d)) in tulis.iter().enumerate() {
        let t = s.0.join(i.to_string());
        std::fs::write(&t, d).map_err(|e| gagal(&t, e))?
    }
    for (i, (j, _)) in tulis.iter().enumerate() {
        let folder = j.parent().unwrap_or(&tujuan);
        std::fs::create_dir_all(folder).map_err(|e| gagal(folder, e))?;
        std::fs::rename(s.0.join(i.to_string()), j).map_err(|e| gagal(j, e))?
    }
    for j in &hapus {
        std::fs::remove_file(j).map_err(|e| gagal(j, e))?
    }
    let teks = manifes.teks();
    if teks != semula || !tujuan.join(MANIFES).exists() {
        let t = s.0.join(MANIFES);
        std::fs::write(&t, teks)
            .and_then(|_| std::fs::rename(&t, tujuan.join(MANIFES)))
            .map_err(|e| gagal(&tujuan.join(MANIFES), e))?
    }
    Ok(o)
}

// ---------------------------------------------------------------- isi untuk Godot

/// gerak yang selesai sekali jalan; gerak lain berulang
const SEKALI: &[&str] = &[
    "attack",
    "serang",
    "serangan",
    "slash",
    "tebas",
    "tebasan",
    "punch",
    "pukul",
    "kick",
    "tendang",
    "shoot",
    "tembak",
    "cast",
    "jump",
    "lompat",
    "land",
    "mendarat",
    "dash",
    "roll",
    "guling",
    "hit",
    "hurt",
    "luka",
    "sakit",
    "die",
    "death",
    "dead",
    "mati",
    "open",
    "buka",
    "close",
    "tutup",
    "break",
    "pecah",
    "explode",
    "explosion",
    "ledak",
    "ledakan",
    "burst",
    "spawn",
    "muncul",
    "vanish",
    "hilang",
    "pickup",
    "ambil",
    "wave",
    "lambai",
];
fn sekali(nama: &str) -> bool {
    nama.to_lowercase()
        .split(|c: char| !c.is_ascii_alphabetic())
        .any(|k| SEKALI.contains(&k))
}

fn kutip(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// gambar hasil, hanya untuk dibaca
struct Lembar {
    w: usize,
    h: usize,
    px: Vec<u8>,
}
impl Lembar {
    fn baca(isi: &[u8]) -> Result<Lembar, String> {
        let mut r = png::Decoder::new(std::io::Cursor::new(isi))
            .read_info()
            .map_err(|e| e.to_string())?;
        let mut px = vec![0; r.output_buffer_size().ok_or("gambar terlalu besar")?];
        let i = r.next_frame(&mut px).map_err(|e| e.to_string())?;
        if (i.color_type, i.bit_depth) != (png::ColorType::Rgba, png::BitDepth::Eight) {
            return Err("gambar harus RGBA 8 bit".into());
        }
        Ok(Lembar {
            w: i.width as usize,
            h: i.height as usize,
            px,
        })
    }
    /// baris di bawah piksel terakhir yang terisi, yaitu letak kaki; tinggi penuh kalau kosong
    fn kaki(&self) -> usize {
        self.px
            .chunks(self.w * 4)
            .rposition(|b| b.chunks(4).any(|c| c[3] > 0))
            .map_or(self.h, |y| y + 1)
    }
    fn frame_sama(&self, a: usize, b: usize, w: usize) -> bool {
        self.px
            .chunks(self.w * 4)
            .all(|r| r[a * w * 4..(a + 1) * w * 4] == r[b * w * 4..(b + 1) * w * 4])
    }
}

/// satu file gambar dengan frame berjajar mendatar
struct Sumber {
    png: String,
    normal: Option<String>,
    /// ukuran satu frame dan letak kakinya
    w: usize,
    h: usize,
    kaki: usize,
}
struct Gerak {
    nama: String,
    ulang: bool,
    /// (sumber, frame, milidetik)
    frame: Vec<(usize, usize, f64)>,
}
struct Sprite {
    sumber: Vec<Sumber>,
    gerak: Vec<Gerak>,
    halus: bool,
    /// titik asal di kaki; kalau tidak, di tengah gambar
    di_kaki: bool,
}

fn bagi(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { bagi(b, a % b) }
}

impl Sprite {
    /// ukuran sel bersama, dan letak garis kaki di dalamnya
    fn sel(&self) -> (usize, usize, usize) {
        let maks = |f: &dyn Fn(&Sumber) -> usize| self.sumber.iter().map(f).max().unwrap_or(0);
        let kaki = maks(&|s| s.kaki);
        (maks(&|s| s.w), maks(&|s| kaki - s.kaki + s.h), kaki)
    }

    fn tres(&self, uid: &str) -> String {
        let (w, h, kaki) = self.sel();
        let mut o = format!("[gd_resource type=\"SpriteFrames\" format=3 uid=\"{uid}\"]\n\n");
        for (i, s) in self.sumber.iter().enumerate() {
            let _ = writeln!(
                o,
                "[ext_resource type=\"Texture2D\" path=\"{}\" id=\"{i}\"]",
                s.png
            );
            if let Some(n) = &s.normal {
                let _ = writeln!(
                    o,
                    "[ext_resource type=\"Texture2D\" path=\"{n}\" id=\"{i}n\"]"
                );
            }
        }
        for (i, s) in self.sumber.iter().enumerate() {
            if s.normal.is_some() {
                let _ = write!(
                    o,
                    "\n[sub_resource type=\"CanvasTexture\" id=\"kanvas_{i}\"]\ndiffuse_texture = ExtResource(\"{i}\")\nnormal_texture = ExtResource(\"{i}n\")\n"
                );
            }
        }
        let dipakai: BTreeSet<(usize, usize)> = self
            .gerak
            .iter()
            .flat_map(|g| g.frame.iter().map(|f| (f.0, f.1)))
            .collect();
        for (i, f) in dipakai {
            let s = &self.sumber[i];
            let atlas = if s.normal.is_some() {
                format!("SubResource(\"kanvas_{i}\")")
            } else {
                format!("ExtResource(\"{i}\")")
            };
            let _ = write!(
                o,
                "\n[sub_resource type=\"AtlasTexture\" id=\"frame_{i}_{f}\"]\natlas = {atlas}\nregion = Rect2({}, 0, {}, {})\n",
                f * s.w,
                s.w,
                s.h
            );
            // lembar yang ukurannya berbeda dirapikan supaya tengah dan kakinya sejajar
            let tepi = ((w - s.w) / 2, kaki - s.kaki, w - s.w, h - s.h);
            if tepi != (0, 0, 0, 0) {
                let _ = writeln!(
                    o,
                    "margin = Rect2({}, {}, {}, {})",
                    tepi.0, tepi.1, tepi.2, tepi.3
                );
            }
            // tanpa ini filter halus mengambil warna frame sebelahnya
            if self.halus {
                o.push_str("filter_clip = true\n")
            }
        }
        let gerak: Vec<String> = self
            .gerak
            .iter()
            .map(|g| {
                // satuan waktu terbesar yang membagi semua frame, jadi durasinya bilangan bulat
                let ms = g.frame.iter().map(|f| f.2);
                let satuan = if ms.clone().all(|m| m.fract() == 0.) {
                    ms.fold(0, |a, m| bagi(a, m as u64)).max(1) as f64
                } else {
                    g.frame[0].2
                };
                let isi: Vec<String> = g
                    .frame
                    .iter()
                    .map(|(i, f, ms)| {
                        format!(
                            "{{\n\"duration\": {:?},\n\"texture\": SubResource(\"frame_{i}_{f}\")\n}}",
                            ms / satuan
                        )
                    })
                    .collect();
                format!(
                    "{{\n\"frames\": [{}],\n\"loop\": {},\n\"name\": &{},\n\"speed\": {:?}\n}}",
                    isi.join(", "),
                    g.ulang,
                    kutip(&g.nama),
                    1000. / satuan
                )
            })
            .collect();
        let _ = write!(o, "\n[resource]\nanimations = [{}]\n", gerak.join(", "));
        o
    }

    fn tscn(&self, aset: &str, tres: &str, uid: &str) -> String {
        let (w, h, kaki) = self.sel();
        let awal = self
            .gerak
            .iter()
            .find(|g| matches!(g.nama.as_str(), "idle" | "diam"))
            .or_else(|| self.gerak.iter().find(|g| g.ulang))
            .unwrap_or(&self.gerak[0]);
        let awal = kutip(&awal.nama);
        // geseran bulat, jadi piksel tidak jatuh di antara dua piksel layar
        let y = if self.di_kaki { kaki } else { h / 2 };
        format!(
            "[gd_scene format=3 uid=\"{uid}\"]\n\n[ext_resource type=\"SpriteFrames\" path=\"{tres}\" id=\"1\"]\n\n[node name=\"{aset}\" type=\"AnimatedSprite2D\"]\ntexture_filter = {}\nsprite_frames = ExtResource(\"1\")\nanimation = &{awal}\nautoplay = {awal}\ncentered = false\noffset = Vector2({}, {})\n",
            if self.halus { 2 } else { 1 },
            -((w / 2) as i64),
            -(y as i64)
        )
    }
}

/// ubah klip yang berulang supaya importir Godot mengulangnya: akhiran `-loop` dibuang lagi saat impor.
/// Balasannya nama semua klip, dan apakah berulang
fn ulangi_klip(glb: &mut Vec<u8>) -> Result<BTreeMap<String, bool>, String> {
    let salah = || "GLB tidak terbaca".to_string();
    let angka = |d: &[u8], i: usize| -> Option<usize> {
        Some(u32::from_le_bytes(d.get(i..i + 4)?.try_into().ok()?) as usize)
    };
    let panjang = angka(glb, 12).ok_or_else(salah)?;
    let mut g: Value = serde_json::from_slice(glb.get(20..20 + panjang).ok_or_else(salah)?)
        .map_err(|_| salah())?;
    let sisa = glb[20 + panjang..].to_vec();
    let bin = sisa.get(8..).unwrap_or(&[]);
    // nilai kunci pertama dan terakhir sama, jadi klip menyambung saat diulang
    let menyambung = |no: &Value| -> Option<bool> {
        let a = &g["accessors"][no.as_u64()? as usize];
        let lebar = 4 * if a["type"] == "VEC4" { 4 } else { 3 };
        let v = &g["bufferViews"][a["bufferView"].as_u64()? as usize];
        let awal = v["byteOffset"].as_u64()? as usize;
        let akhir = awal + (a["count"].as_u64()? as usize).checked_sub(1)? * lebar;
        let nilai = |o: usize| -> Option<Vec<f32>> {
            Some(
                bin.get(o..o + lebar)?
                    .chunks(4)
                    .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                    .collect(),
            )
        };
        let (a, b) = (nilai(awal)?, nilai(akhir)?);
        Some(a.iter().zip(&b).all(|(a, b)| (a - b).abs() < 1e-3))
    };
    let mut o = BTreeMap::new();
    for a in g["animations"].as_array().into_iter().flatten() {
        let nama = a["name"].as_str().unwrap_or("");
        let sambung = a["samplers"]
            .as_array()
            .into_iter()
            .flatten()
            .all(|s| menyambung(&s["output"]) == Some(true));
        o.insert(nama.to_string(), sambung && !sekali(nama));
    }
    for a in g["animations"].as_array_mut().into_iter().flatten() {
        let nama = a["name"].as_str().unwrap_or("").to_string();
        if o[&nama] {
            a["name"] = json!(format!("{nama}-loop"))
        }
    }
    let mut j = serde_json::to_vec(&g).map_err(|e| e.to_string())?;
    while !j.len().is_multiple_of(4) {
        j.push(b' ')
    }
    glb.truncate(8);
    glb.extend((20 + j.len() as u32 + sisa.len() as u32).to_le_bytes());
    glb.extend((j.len() as u32).to_le_bytes());
    glb.extend(b"JSON");
    glb.extend(j);
    glb.extend(sisa);
    Ok(o)
}

/// Tambahkan titik ulang (potongan `smpl`) di seluruh lagu. Godot membacanya saat impor, jadi
/// pengaturan impor user tidak perlu ditimpa.
fn ulangi_wav(wav: &mut Vec<u8>) -> Result<(), String> {
    let d = |i: usize| {
        wav.get(i..i + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    };
    let (Some(b"data"), Some(laju), Some(byte)) = (wav.get(36..40), d(24), d(40)) else {
        return Err("WAV tidak terbaca".into());
    };
    let sampel = byte / 2;
    // Menurut standar, titik akhir ikut dimainkan (sampel - 1). Godot 4.7 tidak memainkannya, dan
    // akan melompati satu sampel di setiap ulangan. File ini khusus Godot, jadi ikut Godot.
    let potong = [
        0,
        0,
        1_000_000_000 / laju.max(1),
        60,
        0,
        0,
        0,
        1,
        0, // satu ulangan
        0,
        0,
        0,
        sampel,
        0,
        0,
    ];
    wav.extend(b"smpl");
    wav.extend((potong.len() as u32 * 4).to_le_bytes());
    for x in potong {
        wav.extend(x.to_le_bytes())
    }
    let isi = wav.len() as u32 - 8;
    wav[4..8].copy_from_slice(&isi.to_le_bytes());
    Ok(())
}

/// semua file satu aset untuk Godot, urut nama
fn godot(
    nama: &str,
    resep: &str,
    sumber: &Path,
    uid: &dyn Fn(&str) -> String,
    catatan: &mut Vec<String>,
) -> Result<Isi, String> {
    let s = bangun::Sementara::baru(&std::env::temp_dir())?;
    let l = bangun::bangun_dari(nama, resep, &s.0, sumber)?;
    let ambil = |f: &str| std::fs::read(s.0.join(f)).map_err(|e| format!("{f}: {e}"));
    let keterangan = |f: &str| -> Result<Value, String> {
        serde_json::from_slice(&ambil(f)?).map_err(|e| format!("{f}: {e}"))
    };
    let seragam = tabel::seragamkan(&crate::dna::terapkan(resep, sumber)?)?;
    let (png, tres, tscn) = (
        format!("{nama}.png"),
        format!("{nama}.tres"),
        format!("{nama}.tscn"),
    );
    let mut o: Isi = vec![];
    let macam = tabel::macam(resep);
    match macam {
        Macam::Gambar | Macam::Vfx | Macam::Cel2d => {
            let isi = ambil(&png)?;
            let lembar = Lembar::baca(&isi)?;
            let k = keterangan(&format!("{nama}.json"))?;
            let sp = if macam == Macam::Gambar {
                gambar(nama, &k, &lembar, &seragam, &l.file, catatan)
            } else {
                let sisi = k["frame_width"].as_u64().unwrap_or(1) as usize;
                let ms = 1000. / k["fps"].as_f64().unwrap_or(12.).max(1.);
                let ulang = match k["style"].as_str() {
                    Some(gaya) => matches!(gaya, "fire" | "aura"),
                    None => !sekali(nama),
                };
                Sprite {
                    gerak: vec![Gerak {
                        nama: "default".into(),
                        ulang,
                        frame: (0..lembar.w / sisi).map(|f| (0, f, ms)).collect(),
                    }],
                    sumber: vec![Sumber {
                        png: png.clone(),
                        normal: None,
                        w: sisi,
                        h: lembar.h,
                        kaki: lembar.kaki(),
                    }],
                    halus: true,
                    di_kaki: macam == Macam::Cel2d,
                }
            };
            o.push((tscn.clone(), sp.tscn(nama, &tres, &uid(&tscn)).into()));
            o.push((tres.clone(), sp.tres(&uid(&tres)).into()));
            o.push((png, isi));
            let normal = format!("{nama}_normal.png");
            if l.file.contains(&normal) {
                let isi = ambil(&normal)?;
                o.push((normal, isi))
            }
        }
        Macam::Benda => {
            // LOD dibuat importir Godot sendiri, jadi _lod1 dan _lod2 tidak ikut
            let glb = format!("{nama}.glb");
            let mut isi = ambil(&glb)?;
            let klip = ulangi_klip(&mut isi)?;
            o.push((glb, isi));
            sprite_3d(nama, &seragam, &l.file, &klip, &ambil, uid, &mut o)?;
        }
        Macam::Lagu => {
            let lapis: Vec<String> = ["calm", "combat", "boss"]
                .iter()
                .map(|x| format!("{nama}_{x}.wav"))
                .filter(|f| l.file.contains(f))
                .collect();
            if !lapis.is_empty() {
                // tiap file sudah campuran penuh, jadi hanya satu yang terdengar; pindah suasana
                // dengan menukar volumenya
                let mut t = format!(
                    "[gd_resource type=\"AudioStreamSynchronized\" format=3 uid=\"{}\"]\n\n",
                    uid(&tres)
                );
                for (i, f) in lapis.iter().enumerate() {
                    let _ = writeln!(
                        t,
                        "[ext_resource type=\"AudioStream\" path=\"{f}\" id=\"{i}\"]"
                    );
                }
                let _ = write!(t, "\n[resource]\nstream_count = {}\n", lapis.len());
                for i in 0..lapis.len() {
                    let _ = writeln!(
                        t,
                        "stream_{i}/stream = ExtResource(\"{i}\")\nstream_{i}/volume = {:?}",
                        if i == 0 { 0. } else { -60. }
                    );
                }
                o.push((tres, t.into()))
            }
            for f in std::iter::once(format!("{nama}.wav")).chain(lapis) {
                let mut isi = ambil(&f)?;
                ulangi_wav(&mut isi)?;
                o.push((f, isi))
            }
        }
        Macam::Efek => {
            let wav = format!("{nama}.wav");
            let t = format!(
                "[gd_resource type=\"AudioStreamRandomizer\" format=3 uid=\"{}\"]\n\n[ext_resource type=\"AudioStream\" path=\"{wav}\" id=\"0\"]\n\n[resource]\nrandom_pitch = 1.06\nstreams_count = 1\nstream_0/stream = ExtResource(\"0\")\n",
                uid(&tres)
            );
            o.push((tres, t.into()));
            o.push((wav.clone(), ambil(&wav)?));
        }
        Macam::Ubin => {
            let mut u = bangun::tileset(&seragam, sumber)?;
            u.nama = nama.into();
            let t = crate::ubin::tres(&u, true).replacen(
                " format=3]",
                &format!(" format=3 uid=\"{}\"]", uid(&tres)),
                1,
            );
            let sc = format!(
                "[gd_scene format=3 uid=\"{}\"]\n\n[ext_resource type=\"TileSet\" path=\"{tres}\" id=\"1\"]\n\n[node name=\"{nama}\" type=\"TileMapLayer\"]\ntexture_filter = 1\ntile_set = ExtResource(\"1\")\n",
                uid(&tscn)
            );
            o.push((tres, t.into()));
            o.push((tscn, sc.into()));
            o.push((png.clone(), ambil(&png)?));
        }
    }
    o.sort();
    Ok(o)
}

fn gambar(
    nama: &str,
    k: &Value,
    lembar: &Lembar,
    seragam: &str,
    file: &[String],
    catatan: &mut Vec<String>,
) -> Sprite {
    // hanya gambar dengan layer benda 3D yang punya normal map dan pasti berdiri di lantai
    let normal = format!("{nama}_normal.png");
    let normal = file.contains(&normal).then_some(normal);
    let angka = |v: &Value| v.as_u64().unwrap_or(0) as usize;
    let ms: Vec<f64> = (k["frames"].as_array().into_iter().flatten())
        .map(|f| f["ms"].as_f64().unwrap_or(100.))
        .collect();
    let tag = k["tags"].as_array().cloned().unwrap_or_default();
    let ambil = |urut: Vec<usize>| urut.into_iter().map(|f| (0, f, ms[f])).collect();
    let mut gerak: Vec<Gerak> = tag
        .iter()
        .map(|t| {
            let nama = t["name"].as_str().unwrap_or("").to_string();
            let (dari, sampai) = (angka(&t["from"]), angka(&t["to"]).min(ms.len() - 1));
            let ulang = !sekali(&nama);
            let mut urut: Vec<usize> = (dari..=sampai).collect();
            match t["direction"].as_str() {
                Some("reverse") => urut.reverse(),
                // saat diulang, frame ujung tidak dimainkan dua kali
                Some("pingpong") => {
                    let akhir = if ulang { dari + 1 } else { dari };
                    urut.extend((akhir..sampai).rev())
                }
                _ => {}
            }
            Gerak {
                nama,
                ulang,
                frame: ambil(urut),
            }
        })
        .collect();
    let lepas: Vec<String> = (0..ms.len())
        .filter(|f| !gerak.iter().any(|g| g.frame.iter().any(|x| x.1 == *f)))
        .map(|f| (f + 1).to_string())
        .collect();
    if gerak.is_empty() {
        gerak.push(Gerak {
            nama: "default".into(),
            ulang: !sekali(nama),
            frame: ambil((0..ms.len()).collect()),
        })
    } else if !lepas.is_empty() {
        catatan.push(format!(
            "{nama}: frame {} tidak ikut tag mana pun, jadi tidak ada di animasi",
            lepas.join(", ")
        ))
    }
    Sprite {
        gerak,
        halus: seragam
            .lines()
            .find(|b| b.starts_with("gambar"))
            .is_some_and(|b| b.contains(" halus=1")),
        di_kaki: !tag.is_empty() || normal.is_some(),
        sumber: vec![Sumber {
            png: format!("{nama}.png"),
            normal,
            w: angka(&k["width"]),
            h: angka(&k["height"]),
            kaki: lembar.kaki(),
        }],
    }
}

/// semua sprite dari satu model menjadi satu SpriteFrames, satu animasi per sprite
fn sprite_3d(
    nama: &str,
    seragam: &str,
    file: &[String],
    klip: &BTreeMap<String, bool>,
    ambil: &dyn Fn(&str) -> Result<Vec<u8>, String>,
    uid: &dyn Fn(&str) -> String,
    o: &mut Isi,
) -> Result<(), String> {
    let mut sp = Sprite {
        sumber: vec![],
        gerak: vec![],
        halus: false,
        di_kaki: true,
    };
    for f in file.iter().filter(|f| f.ends_with(".json")) {
        let k: Value = serde_json::from_slice(&ambil(f)?).map_err(|e| format!("{f}: {e}"))?;
        let (Some(anim), Some(png)) = (k["animation"].as_str(), k["image"].as_str()) else {
            continue;
        };
        let isi = ambil(png)?;
        let lembar = Lembar::baca(&isi)?;
        let w = k["frame_width"].as_u64().unwrap_or(1) as usize;
        let ms = 1000. / k["fps"].as_f64().unwrap_or(8.).max(1.);
        let ulang = klip.get(anim).copied().unwrap_or(!sekali(anim));
        let mut n = lembar.w / w;
        // klip yang menyambung berakhir di pose awalnya; diulang, pose itu akan tampil dua kali
        if ulang && n > 2 && lembar.frame_sama(0, n - 1, w) {
            n -= 1
        }
        let normal = k["normal_map"]
            .as_str()
            .filter(|x| file.iter().any(|f| f == x));
        sp.gerak.push(Gerak {
            nama: anim.into(),
            ulang,
            frame: (0..n).map(|f| (sp.sumber.len(), f, ms)).collect(),
        });
        sp.sumber.push(Sumber {
            png: png.into(),
            normal: normal.map(String::from),
            w,
            h: lembar.h,
            kaki: lembar.kaki(),
        });
        if let Some(x) = normal {
            o.push((x.into(), ambil(x)?))
        }
        o.push((png.into(), isi));
    }
    if sp.gerak.is_empty() {
        return Ok(());
    }
    // dilihat dari atas, benda tidak punya kaki
    sp.di_kaki = !seragam
        .lines()
        .filter(|b| b.starts_with("sprite"))
        .flat_map(str::split_whitespace)
        .filter_map(|t| match t.split_once('=')? {
            ("kamera", v) => v.split_once(',')?.1.parse::<f64>().ok(),
            ("tunduk", v) => v.parse().ok(),
            _ => None,
        })
        .any(|tunduk| tunduk.abs() > 60.);
    let (tres, tscn) = (format!("{nama}_sprite.tres"), format!("{nama}_sprite.tscn"));
    o.push((tres.clone(), sp.tres(&uid(&tres)).into()));
    o.push((tscn.clone(), sp.tscn(nama, &tres, &uid(&tscn)).into()));
    Ok(())
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn uid_sah_dan_tetap() {
        let u = uid("aset/slime/slime.tres");
        assert_eq!(u, uid("aset/slime/slime.tres"));
        assert_ne!(u, uid("aset/slime/slime.tscn"));
        let kepala = format!("[gd_resource type=\"SpriteFrames\" format=3 uid=\"{u}\"]\nx");
        assert_eq!(uid_dari(kepala.as_bytes()), Some(u));
        // z dan 9 tidak ada di uid Godot
        for buruk in [
            "[gd_scene uid=\"uid://abz\"]",
            "[gd_scene uid=\"uid://a9\"]",
            "",
        ] {
            assert_eq!(uid_dari(buruk.as_bytes()), None)
        }
    }

    #[test]
    fn sidik_tidak_peduli_akhir_baris_teks() {
        assert_eq!(sidik("a.tres", b"x\r\ny"), sidik("a.tres", b"x\ny"));
        assert_ne!(sidik("a.png", b"x\r\ny"), sidik("a.png", b"x\ny"));
        let t = |u: &str| sidik("a.tres", format!("[gd_resource{u}]\n").as_bytes());
        assert_eq!(t(" uid=\"uid://abc\""), t(""));
    }

    #[test]
    fn manifes_bolak_balik_dan_menolak_jalur_asing() {
        let mut m = Manifes::default();
        let file = [("a.png".to_string(), "00".to_string())].into();
        m.0.insert(
            "a".into(),
            Catatan {
                versi: "1".into(),
                file,
            },
        );
        assert_eq!(Manifes::urai(&m.teks()), Some(m));
        for (aset, f) in [
            ("a", "../a.png"),
            ("a", "x/a.png"),
            ("a", "x\\a.png"),
            ("a", "project.godot"),
            ("..", "a.png"),
        ] {
            let t = json!({"uniblend":1,"target":"godot","assets":{aset:{"version":"1","files":{f:"0"}}}});
            assert_eq!(Manifes::urai(&t.to_string()), None, "{aset} {f}")
        }
        assert_eq!(Manifes::urai("{\"image\":\"uniblend.png\"}"), None);
    }

    #[test]
    fn nama_gerak_sekali_jalan() {
        for (n, s) in [
            ("serang_2", true),
            ("Jump", true),
            ("jalan", false),
            ("hitam", false),
        ] {
            assert_eq!(sekali(n), s, "{n}")
        }
    }
}
