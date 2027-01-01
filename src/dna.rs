//! `game.dna`: nilai bersama satu proyek. `$nama` di resep diganti isinya saat aset dibuat;
//! resep yang tersimpan tetap memakai `$nama`.
use crate::tabel::{self, MAKS_BYTE};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const BERKAS: &str = "game.dna";

#[derive(Default)]
pub struct Dna {
    nilai: BTreeMap<String, String>,
    ada: bool,
}

/// game.dna di folder resep, atau di folder induknya
fn cari(sumber: &Path) -> Option<PathBuf> {
    let asal = if sumber.as_os_str().is_empty() {
        Path::new(".")
    } else {
        sumber
    };
    // dijadikan mutlak dulu supaya folder induk dari "." ikut ketemu
    let asal = asal.canonicalize().unwrap_or_else(|_| asal.into());
    asal.ancestors()
        .take(2)
        .map(|f| f.join(BERKAS))
        .find(|p| p.symlink_metadata().is_ok())
}

fn mentah(p: &Path) -> Result<Vec<u8>, String> {
    let m = p.symlink_metadata().map_err(|e| format!("{BERKAS}: {e}"))?;
    if !m.is_file() || m.len() > MAKS_BYTE as u64 {
        return Err(format!(
            "{BERKAS} bukan file biasa atau lebih dari {} KB",
            MAKS_BYTE / 1024
        ));
    }
    std::fs::read(p).map_err(|e| format!("{BERKAS}: {e}"))
}

/// isi game.dna yang berlaku di folder ini, untuk sidik versi
pub fn isi(sumber: &Path) -> Option<Vec<u8>> {
    mentah(&cari(sumber)?).ok()
}

fn huruf(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// potongan teks biasa dan nama variabel, berselang-seling
fn potong(baris: &str) -> Vec<(&str, Option<&str>)> {
    let mut o = vec![];
    let mut sisa = baris;
    while let Some(i) = sisa.find('$') {
        let ekor = &sisa[i + 1..];
        let n = ekor.find(|c| !huruf(c)).unwrap_or(ekor.len());
        if n == 0 {
            o.push((&sisa[..=i], None));
        } else {
            o.push((&sisa[..i], Some(&ekor[..n])));
        }
        sisa = &ekor[n..];
    }
    o.push((sisa, None));
    o
}

impl Dna {
    /// baca game.dna hanya kalau resepnya memakai `$nama`
    pub fn buka(resep: &str, sumber: &Path) -> Result<Dna, String> {
        let pakai = resep.lines().any(|b| {
            potong(tabel::tanpa_komentar(b))
                .iter()
                .any(|p| p.1.is_some())
        });
        match cari(sumber) {
            Some(p) if pakai => Dna::baca(&mentah(&p)?),
            _ => Ok(Dna::default()),
        }
    }

    fn baca(data: &[u8]) -> Result<Dna, String> {
        let teks = std::str::from_utf8(data).map_err(|_| format!("{BERKAS} bukan teks UTF-8"))?;
        let mut d = Dna {
            ada: true,
            ..Dna::default()
        };
        for (no, baris) in teks.trim_start_matches('\u{feff}').lines().enumerate() {
            for t in tabel::tanpa_komentar(baris).split_whitespace() {
                let Some((k, v)) = t.split_once('=') else {
                    continue;
                };
                let salah = |p: &str| Err(format!("{BERKAS} baris {}: {p}", no + 1));
                if k.is_empty() || !k.chars().all(huruf) {
                    return salah(&format!("nama '{k}' hanya boleh huruf, angka, _ dan -"));
                }
                if v.is_empty() || v.contains('$') {
                    return salah(&format!("nilai '{k}' kosong atau memakai $"));
                }
                if let Some(c) = v
                    .split([',', ';'])
                    .find(|c| c.starts_with('#') && !tabel::warna_sah(c))
                {
                    return salah(&format!("warna '{c}' salah, contoh #8f5a2e"));
                }
                // nama yang ditulis lebih dulu yang berlaku
                d.nilai.entry(k.into()).or_insert_with(|| v.into());
            }
        }
        Ok(d)
    }

    /// satu baris dengan variabelnya terisi; yang tidak dikenal dibiarkan
    pub fn baris(&self, baris: &str) -> String {
        self.isi_baris(baris).0
    }

    fn isi_baris<'a>(&self, baris: &'a str) -> (String, Option<&'a str>) {
        let kode = tabel::tanpa_komentar(baris);
        let (mut o, mut hilang) = (String::with_capacity(baris.len()), None);
        for (teks, nama) in potong(kode) {
            o.push_str(teks);
            let Some(n) = nama else { continue };
            match self.nilai.get(n) {
                Some(v) => o.push_str(v),
                None => {
                    hilang = hilang.or(Some(n));
                    o.push('$');
                    o.push_str(n)
                }
            }
        }
        o.push_str(&baris[kode.len()..]);
        (o, hilang)
    }

    /// seluruh resep dengan variabel terisi; nomor barisnya tidak berubah
    pub fn terapkan(&self, resep: &str) -> Result<String, String> {
        let (mut o, mut salah) = (String::with_capacity(resep.len()), vec![]);
        for (no, baris) in resep.lines().enumerate() {
            let (b, hilang) = self.isi_baris(baris);
            if let Some(n) = hilang
                && salah.len() < 5
            {
                salah.push(if self.ada {
                    format!(
                        "baris {}: '${n}' tidak ada di {BERKAS}{}",
                        no + 1,
                        tabel::saran(n, self.nilai.keys().map(String::as_str))
                    )
                } else {
                    format!(
                        "baris {}: '${n}' butuh file {BERKAS} di folder resep",
                        no + 1
                    )
                })
            }
            o.push_str(&b);
            o.push('\n');
            // isi variabel bisa jauh lebih panjang dari namanya
            if o.len() > MAKS_BYTE.max(resep.len() + 1) {
                return Err(format!("resep lebih dari {} KB", MAKS_BYTE / 1024));
            }
        }
        if salah.is_empty() {
            Ok(o)
        } else {
            Err(salah.join("\n"))
        }
    }
}

/// resep siap dibuat: `$nama` diganti isi game.dna di folder `sumber`
pub fn terapkan(resep: &str, sumber: &Path) -> Result<String, String> {
    Dna::buka(resep, sumber)?.terapkan(resep)
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn variabel_diganti_utuh_dan_komentar_dibiarkan() {
        let d = Dna::baca(b"dna x\n# catatan a=1\npalette p=#112233 p_tua=#000000 # gelap z=9\nsurface w=.3 w=.9\n").unwrap();
        assert_eq!(
            d.terapkan("mat a $p_tua wear=$w # $p\nbox b a size=$w,$w,1")
                .unwrap(),
            "mat a #000000 wear=.3 # $p\nbox b a size=.3,.3,1\n"
        );
        let e = d.terapkan("x\nmat a $z\nmat b $p_tu").unwrap_err();
        assert!(
            e.contains("baris 2: '$z'") && e.contains("Maksudnya 'p_tua'"),
            "{e}"
        );
        assert!(Dna::baca(b"a=#12").is_err() && Dna::baca(b"a=$b").is_err());
        let besar = Dna::baca(format!("a={}", "1".repeat(1000)).as_bytes()).unwrap();
        assert!(besar.terapkan(&"$a\n".repeat(500)).is_err());
    }
}
