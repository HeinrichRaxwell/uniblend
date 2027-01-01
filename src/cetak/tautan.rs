//! Tautan antar aset di satu proyek: siapa memakai siapa, dan apa yang terjadi kalau sumbernya
//! berganti nama atau berubah.
use super::*;
use crate::proyek::Proyek;

/// kunci yang menyebut aset lain, menurut jenis resepnya: render= di gambar, from= di tileset
fn kunci_tautan(resep: &str) -> &'static [&'static str] {
    match tabel::macam(resep) {
        Macam::Gambar => &["render", "cetak"],
        Macam::Ubin => &["from", "dari"],
        _ => &[],
    }
}
/// resep dengan nama aset `lama` diganti `baru`; None kalau tidak menautnya
pub fn ganti(resep: &str, lama: &str, baru: &str) -> Option<String> {
    let kunci = kunci_tautan(resep);
    let mut berubah = false;
    let baris: Vec<String> = resep
        .split('\n')
        .map(|b| {
            let isi = tabel::tanpa_komentar(b);
            let mut o = String::new();
            for t in isi.split_inclusive(char::is_whitespace) {
                let kata = t.trim_end();
                match kata.split_once('=') {
                    Some((k, v)) if kunci.contains(&k) && v == lama => {
                        berubah = true;
                        o += &format!("{k}={baru}{}", &t[kata.len()..])
                    }
                    _ => o += t,
                }
            }
            o + &b[isi.len()..]
        })
        .collect();
    berubah.then(|| baris.join("\n"))
}

/// salin resep benda yang ditaut ke folder kerja sementara
pub fn bawa(resep: &str, dari: &Path, ke: &Path) -> Result<(), String> {
    for n in aset_dipakai(resep).iter().filter(|n| bangun::nama_sah(n)) {
        let Ok(t) = std::fs::read_to_string(dari.join(format!("{n}.resep"))) else {
            continue; // pesan kesalahannya datang dari yang membacanya
        };
        let t = crate::dna::terapkan(&t, dari)?;
        std::fs::write(ke.join(format!("{n}.resep")), t).map_err(|e| e.to_string())?
    }
    Ok(())
}

impl Proyek {
    /// aset yang memakai `nama`, dengan resepnya
    fn penaut(&self, nama: &str) -> Vec<(String, String)> {
        let l = self.daftar().into_iter().filter(|n| n != nama);
        l.filter_map(|n| Some((n.clone(), self.baca(&n).ok()?)))
            .filter(|(_, r)| ganti(r, nama, nama).is_some())
            .collect()
    }
    pub fn dipakai_oleh(&self, nama: &str) -> Vec<String> {
        self.penaut(nama).into_iter().map(|x| x.0).collect()
    }
    /// Sesudah ganti nama: tautan ikut ke nama baru. Hasilnya tidak berubah, jadi hanya resepnya
    /// yang ditulis.
    pub(crate) fn pindahkan_tautan(&self, lama: &str, baru: &str) -> Result<(), String> {
        for (n, r) in self.penaut(lama) {
            let Some(r) = ganti(&r, lama, baru) else {
                continue;
            };
            let s = bangun::Sementara::baru(&self.root)?;
            let t = s.0.join("resep");
            std::fs::write(&t, r)
                .and_then(|_| std::fs::rename(&t, self.root.join(format!("{n}.resep"))))
                .map_err(|e| format!("tautan di '{n}' tidak bisa diganti: {e}"))?
        }
        Ok(())
    }
    /// Benda 3D baru saja disimpan: PNG sprite yang menautnya dibuat ulang. Sprite yang tidak
    /// bisa dibuat lagi hanya disebut; bendanya tetap tersimpan.
    pub(crate) fn segarkan_penaut(&self, nama: &str, l: &mut bangun::Laporan) {
        for (n, r) in self.penaut(nama) {
            if tabel::macam(&r) == Macam::Gambar
                && let Err(e) = bangun::bangun(&n, &r, &self.root)
            {
                l.peringatan
                    .push(format!("sprite '{n}' tidak ikut diperbarui: {e}"))
            }
        }
    }
}
