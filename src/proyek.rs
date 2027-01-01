//! Folder proyek: tempat resep dan hasilnya. Dipakai server MCP dan studio,
//! jadi aturan nama dan batas folder hanya ditulis di sini.
use crate::bangun::{self, Laporan};
use crate::gaya::Gaya;
use crate::kritik::{self, Temuan};
use crate::mesin::{Ekspor, MANIFES, Target};
use std::path::{Component, Path, PathBuf};

pub struct Proyek {
    pub root: PathBuf,
    /// dasar tujuan ekspor; sama dengan `root` kecuali pengguna memilih folder lain saat menjalankan
    pub tujuan: PathBuf,
}

impl Proyek {
    pub fn buka(root: &Path) -> Result<Self, String> {
        std::fs::create_dir_all(root).map_err(|e| format!("--root {}: {e}", root.display()))?;
        let root = root
            .canonicalize()
            .map_err(|e| format!("--root {}: {e}", root.display()))?;
        Ok(Proyek {
            tujuan: root.clone(),
            root,
        })
    }

    /// Ekspor ke folder lain, misalnya proyek Godot. Hanya dari baris perintah, jadi
    /// AI agent dan halaman studio tidak bisa memilih folder luar sendiri.
    pub fn ekspor_ke(mut self, folder: Option<&str>) -> Result<Self, String> {
        if let Some(f) = folder {
            let p = Path::new(f)
                .canonicalize()
                .map_err(|e| format!("--ekspor-ke {f}: {e}"))?;
            if !p.is_dir() {
                return Err(format!("--ekspor-ke {f} bukan folder"));
            }
            self.tujuan = p
        }
        Ok(self)
    }

    /// nama aset yang punya resep di folder proyek, urut abjad
    pub fn daftar(&self) -> Vec<String> {
        let mut l: Vec<String> = std::fs::read_dir(&self.root)
            .into_iter()
            .flatten()
            .filter_map(|e| {
                let f = e.ok()?.file_name().into_string().ok()?;
                let n = f.strip_suffix(".resep")?;
                bangun::nama_sah(n).then(|| n.to_string())
            })
            .collect();
        l.sort();
        l
    }

    fn berkas(&self, nama: &str) -> Result<PathBuf, String> {
        if !bangun::nama_sah(nama) {
            return Err(format!(
                "nama '{nama}' hanya boleh a-z, 0-9, dan _, paling panjang 64"
            ));
        }
        let p = self.root.join(format!("{nama}.resep"));
        if p.symlink_metadata()
            .is_ok_and(|m| m.file_type().is_symlink())
        {
            return Err(format!("{nama}.resep adalah symlink, ditolak"));
        }
        Ok(p)
    }

    pub fn ada(&self, nama: &str) -> Result<bool, String> {
        Ok(self.berkas(nama)?.exists())
    }

    pub fn baca(&self, nama: &str) -> Result<String, String> {
        std::fs::read_to_string(self.berkas(nama)?).map_err(|_| format!("aset '{nama}' belum ada"))
    }

    /// buat semua hasil; resep baru disimpan hanya kalau pembuatannya berhasil
    pub fn simpan(&self, nama: &str, resep: &str) -> Result<Laporan, String> {
        let p = self.berkas(nama)?;
        let mut l = bangun::bangun(nama, resep, &self.root)?;
        let s = bangun::Sementara::baru(&self.root)?;
        let t = s.0.join("resep");
        std::fs::write(&t, resep)
            .and_then(|_| std::fs::rename(&t, &p))
            .map_err(|e| format!("tidak bisa menyimpan resep: {e}"))?;
        if crate::tabel::macam(resep) == crate::tabel::Macam::Benda {
            self.segarkan_penaut(nama, &mut l)
        }
        Ok(l)
    }

    /// Simpan hasil editor gambar. Resep dan lukisannya dicoba dulu di folder sementara,
    /// jadi file lama tidak berubah kalau ada yang salah.
    pub fn simpan_lukisan(&self, nama: &str, s: &crate::lukis::Susunan) -> Result<Laporan, String> {
        let p = self.berkas(nama)?;
        let tmp = bangun::Sementara::baru(&self.root)?;
        let tulis = |n: &str, isi: &[u8]| {
            std::fs::write(tmp.0.join(n), isi).map_err(|e| format!("tidak bisa menyimpan: {e}"))
        };
        let tangan = format!("{nama}{}", bangun::TANGAN);
        tulis("resep", s.resep.as_bytes())?;
        if let Some(isi) = &s.tangan {
            tulis(&tangan, isi)?
        }
        // lukisannya ada di folder sementara, tapi game.dna tetap dari folder proyek
        let jadi = crate::dna::terapkan(&s.resep, &self.root)?;
        crate::cetak::bawa(&jadi, &self.root, &tmp.0)?;
        let l = bangun::bangun_dari(nama, &jadi, &self.root, &tmp.0)?;
        let pindah = |dari: &str, ke: &Path| {
            std::fs::rename(tmp.0.join(dari), ke)
                .map_err(|e| format!("tidak bisa menyimpan {}: {e}", ke.display()))
        };
        if s.tangan.is_some() {
            pindah(&tangan, &self.root.join(&tangan))?
        }
        pindah("resep", &p)?;
        Ok(l)
    }

    /// buat ulang beberapa aset ke folder lain di dalam proyek
    pub fn ekspor(&self, nama: &[String], ke: &str, target: Target) -> Result<Ekspor, String> {
        if nama.is_empty() {
            return Err("'nama' belum ada".into());
        }
        if target == Target::Godot {
            return crate::mesin::ekspor(self, nama, ke);
        }
        if self.tujuan != self.root {
            // ekspor mentah menimpa tanpa bertanya, jadi tidak untuk folder di luar proyek
            return Err("folder --ekspor-ke hanya untuk target godot".into());
        }
        let tujuan = self.di_dalam(ke)?;
        // satu-satunya nama yang hasilnya bisa menimpa manifes ekspor mesin
        if nama.iter().any(|n| n == "uniblend") && crate::mesin::punya_manifes(&tujuan) {
            return Err(format!("aset 'uniblend' akan menimpa {MANIFES} di '{ke}'"));
        }
        // semua dibaca dulu, supaya tidak ada yang tersalin setengah
        let resep = nama
            .iter()
            .map(|n| Ok((n, self.baca(n)?)))
            .collect::<Result<Vec<_>, String>>()?;
        let mut file = vec![];
        for (n, r) in resep {
            file.extend(bangun::bangun_dari(n, &r, &tujuan, &self.root)?.file)
        }
        let tampil = tujuan.strip_prefix(&self.root).unwrap_or(&tujuan);
        Ok(Ekspor {
            ke: tampil.display().to_string(),
            ditulis: file.clone(),
            file,
            ..Default::default()
        })
    }

    /// usul musik atau variasi efek; disimpan hanya kalau ada resep barunya
    pub fn gubah(
        &self,
        nama: &str,
        p: &crate::gubah::Permintaan,
    ) -> Result<(Option<Laporan>, String), String> {
        let (baru, kabar) = crate::gubah::gubah(&self.baca(nama)?, &self.root, p)?;
        Ok((baru.map(|r| self.simpan(nama, &r)).transpose()?, kabar))
    }

    /// kritik terukur untuk gambar 2D dan suara; gambar ikut menilai gaya kalau proyek punya `gaya.json`
    pub fn periksa(&self, nama: &str) -> Result<Vec<Temuan>, String> {
        let resep = self.baca(nama)?;
        kritik::periksa(&resep, &self.root, Gaya::muat(&self.root)?.as_ref())
    }

    /// pelajari gaya dari aset yang sudah disetujui, lalu simpan di `gaya.json`
    pub fn pelajari_gaya(&self, nama: &[String]) -> Result<Gaya, String> {
        let aset = nama
            .iter()
            .map(|n| Ok((n.clone(), self.baca(n)?, self.root.as_path())))
            .collect::<Result<Vec<_>, String>>()?;
        let g = crate::gaya::belajar(&aset)?;
        g.simpan(&self.root)?;
        Ok(g)
    }

    /// gambar 2D sebagai teks
    pub fn teks(&self, nama: &str, o: &crate::mata::Opsi) -> Result<String, String> {
        crate::mata::teks(&self.baca(nama)?, &self.root, o)
    }

    /// folder di dalam proyek; `..`, jalur mutlak, dan symlink yang keluar ditolak
    pub(crate) fn di_dalam(&self, rel: &str) -> Result<PathBuf, String> {
        let p = Path::new(rel);
        let keluar = || format!("'{rel}' di luar folder proyek {}", self.tujuan.display());
        if p.components()
            .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
        {
            return Err(keluar());
        }
        let penuh = self.tujuan.join(p);
        let mut ada = penuh.as_path();
        while ada.symlink_metadata().is_err() {
            ada = ada.parent().ok_or_else(keluar)?
        }
        if !ada
            .canonicalize()
            .map_err(|_| keluar())?
            .starts_with(&self.tujuan)
        {
            return Err(keluar());
        }
        Ok(penuh)
    }
}
