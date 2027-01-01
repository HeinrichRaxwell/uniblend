//! Pengelola aset di folder proyek: daftar, gambar sampul, ganti nama, gandakan, buang, pulihkan.
//! Tidak ada yang dihapus permanen; aset yang dibuang pindah ke folder `.sampah`.
use crate::bangun::{self, TANGAN};
use crate::lukis;
use crate::proyek::Proyek;
use crate::tabel;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::UNIX_EPOCH;

const SAMPAH: &str = ".sampah";
const MAKS_SAMPUL: usize = 400;

/// gambar kecil untuk kartu aset. Hasilnya diingat menurut isi resep dan lukisannya.
pub fn sampul(resep: &str, sumber: &Path) -> Result<Vec<u8>, String> {
    static INGAT: Mutex<BTreeMap<u64, Vec<u8>>> = Mutex::new(BTreeMap::new());
    let mut h = DefaultHasher::new();
    (lukis::versi(resep, sumber), sumber).hash(&mut h);
    let kunci = h.finish();
    let ingat = || INGAT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = ingat().get(&kunci) {
        return Ok(p.clone());
    }
    let png = bangun::sampul(resep, sumber)?;
    let mut i = ingat();
    if i.len() >= MAKS_SAMPUL {
        i.clear()
    }
    i.insert(kunci, png.clone());
    Ok(png)
}

/// gambar sampul contoh bawaan; bendanya diambil dari contoh juga, bukan dari proyek
pub fn sampul_contoh(nama: &str) -> Result<Vec<u8>, String> {
    static INGAT: Mutex<BTreeMap<String, Vec<u8>>> = Mutex::new(BTreeMap::new());
    let ingat = || INGAT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = ingat().get(nama) {
        return Ok(p.clone());
    }
    let c = bangun::CONTOH.iter().find(|c| c.0 == nama);
    let c = c.ok_or_else(|| format!("tidak ada contoh '{nama}'"))?;
    let s = bangun::Sementara::baru(&std::env::temp_dir())?;
    bangun::taruh_bahan(c.2, &s.0)?;
    let png = bangun::sampul(c.2, &s.0)?;
    ingat().insert(nama.into(), png.clone());
    Ok(png)
}

impl Proyek {
    /// Aset baru `nama` dari sebuah contoh. Benda 3D yang ditautnya ikut dibuat kalau belum ada;
    /// kalau nama itu sudah dipakai aset lain, bendanya mendapat nama baru dan tautannya ikut.
    pub fn siapkan_contoh(&self, nama: &str, resep: &str) -> Result<String, String> {
        let mut resep = resep.to_string();
        for (n, _, isi) in bangun::bahan_contoh(&resep) {
            let pakai = (1..)
                .map(|i| {
                    if i == 1 {
                        n.to_string()
                    } else {
                        format!("{n}_{i}")
                    }
                })
                .find(|x| {
                    x != nama
                        && match self.baca(x) {
                            Ok(r) => r.replace('\r', "") == isi.replace('\r', ""),
                            Err(_) => true,
                        }
                })
                .ok_or("nama benda habis")?;
            if !self.ada(&pakai)? {
                self.simpan(&pakai, isi)?;
            }
            resep = crate::cetak::ganti_tautan(&resep, n, &pakai).unwrap_or(resep)
        }
        Ok(resep)
    }

    /// semua aset, yang terakhir diubah lebih dulu
    pub fn pustaka(&self) -> Value {
        let mut l: Vec<(u64, String, Value)> = self
            .daftar()
            .into_iter()
            .filter_map(|n| {
                let resep = self.baca(&n).ok()?;
                let waktu = std::fs::metadata(self.root.join(format!("{n}.resep")))
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_secs());
                let v = json!({"name": n, "kind": tabel::macam(&resep).nama(), "modified": waktu, "version": lukis::versi(&resep, &self.root)});
                Some((waktu, n, v))
            })
            .collect();
        l.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        l.into_iter().map(|x| x.2).collect()
    }

    fn kosong(&self, nama: &str) -> Result<(), String> {
        if self.ada(nama)? {
            return Err(format!("aset '{nama}' sudah ada"));
        }
        Ok(())
    }

    /// file milik aset ini: resep, lukisan, dan hasil yang pernah dibuat
    fn milik(&self, nama: &str) -> Result<Vec<String>, String> {
        let resep = self.baca(nama)?;
        let lain = self.daftar();
        let mut f = vec![format!("{nama}.resep"), format!("{nama}{TANGAN}")];
        if let Ok(l) = bangun::cek_dari(nama, &resep, &self.root) {
            // hasil yang namanya sama dengan aset lain bukan milik aset ini
            f.extend(l.file.into_iter().filter(|x| {
                let dasar = x.split('.').next().unwrap_or("");
                dasar == nama || !lain.iter().any(|n| n == dasar)
            }))
        }
        f.retain(|x| self.root.join(x).is_file());
        Ok(f)
    }

    /// salin resep dan lukisannya ke nama baru, lalu buat hasilnya
    pub fn gandakan(&self, nama: &str, ke: &str) -> Result<(), String> {
        let resep = self.baca(nama)?;
        self.kosong(ke)?;
        let (lama, baru) = (format!("{nama}{TANGAN}"), format!("{ke}{TANGAN}"));
        let tangan = match bangun::lukisan_mentah(&self.root, &lama) {
            Ok(d) if resep.contains(&lama) => Some(d),
            _ => None,
        };
        let resep = if tangan.is_some() {
            resep.replace(&format!("={lama}"), &format!("={baru}"))
        } else {
            resep
        };
        self.simpan_lukisan(ke, &lukis::Susunan { resep, tangan })?;
        Ok(())
    }

    pub fn ganti_nama(&self, nama: &str, ke: &str) -> Result<(), String> {
        self.gandakan(nama, ke)?;
        self.pindahkan_tautan(nama, ke)?;
        self.buang(nama).map(|_| ())
    }

    /// pindahkan aset ke `.sampah`; balasannya tanda untuk memulihkan
    pub fn buang(&self, nama: &str) -> Result<String, String> {
        let f = self.milik(nama)?;
        let sampah = self.root.join(SAMPAH);
        std::fs::create_dir_all(&sampah)
            .map_err(|e| format!("tidak bisa membuat {SAMPAH}: {e}"))?;
        let (tanda, folder) = (1..)
            .map(|i| (format!("{nama}-{i}"), sampah.join(format!("{nama}-{i}"))))
            .find(|(_, p)| !p.exists())
            .ok_or("folder sampah penuh")?;
        std::fs::create_dir(&folder).map_err(|e| e.to_string())?;
        // resep terakhir: kalau ada yang gagal, asetnya masih terdaftar
        for x in f.iter().rev() {
            std::fs::rename(self.root.join(x), folder.join(x))
                .map_err(|e| format!("tidak bisa memindah {x}: {e}"))?;
        }
        Ok(tanda)
    }

    pub fn pulihkan(&self, tanda: &str) -> Result<String, String> {
        let (nama, no) = tanda.rsplit_once('-').ok_or("tanda sampah salah")?;
        if !bangun::nama_sah(nama) || no.parse::<u32>().is_err() {
            return Err("tanda sampah salah".into());
        }
        self.kosong(nama)?;
        let folder: PathBuf = self.root.join(SAMPAH).join(tanda);
        let isi = std::fs::read_dir(&folder).map_err(|_| "aset itu tidak ada di sampah")?;
        let mut f: Vec<_> = isi.flatten().map(|e| e.file_name()).collect();
        f.sort_by_key(|n| n.to_string_lossy().ends_with(".resep"));
        for n in f {
            if !self.root.join(&n).exists() {
                std::fs::rename(folder.join(&n), self.root.join(&n)).map_err(|e| e.to_string())?;
            }
        }
        let _ = std::fs::remove_dir(&folder);
        Ok(nama.into())
    }
}
