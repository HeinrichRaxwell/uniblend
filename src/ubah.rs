//! Ganti beberapa nilai di resep tanpa menulis ulang seluruhnya. Komentar dan susunan baris tetap.
use crate::tabel::{self, Macam};

fn cocok(m: Macam, w: &[&str], nama: &str) -> bool {
    match m {
        // "badan" = bentuk bernama badan; "lubang:badan" atau "cut:badan" = baris potongnya
        Macam::Benda => match nama.split_once(':') {
            Some((p, n)) => {
                tabel::daftar_perintah(m)
                    .iter()
                    .any(|x| (x.id == p || x.en == p) && (w[0] == x.id || w[0] == x.en))
                    && w.get(1) == Some(&n)
            }
            None => !matches!(w[0], "lubang" | "cut" | "sprite") && w.get(1) == Some(&nama),
        },
        // karakter dan musik: nama karakter, atau nama perintahnya (warna, sprite, lagu, ...)
        _ => {
            tabel::daftar_perintah(m)
                .iter()
                .any(|x| (x.id == nama || x.en == nama) && (w[0] == x.id || w[0] == x.en))
                || (w.get(1) == Some(&nama) && !nama.contains('='))
        }
    }
}

/// `ganti`: "nama.kunci=nilai". `hapus`: nama bagian. `tambah`: baris baru di akhir.
pub fn ubah(
    teks: &str,
    ganti: &[String],
    tambah: &str,
    hapus: &[String],
) -> Result<String, String> {
    let m = tabel::macam(teks);
    let mut baris: Vec<String> = teks.lines().map(String::from).collect();
    for h in hapus {
        let sebelum = baris.len();
        baris.retain(|b| {
            let w: Vec<&str> = tabel::tanpa_komentar(b).split_whitespace().collect();
            w.is_empty() || w.get(1) != Some(&h.as_str())
        });
        if baris.len() == sebelum {
            return Err(format!("tidak ada bagian '{h}'"));
        }
    }
    for g in ganti {
        let (kiri, nilai) = g
            .split_once('=')
            .ok_or_else(|| format!("'{g}' harus nama.kunci=nilai"))?;
        let (nama, kunci) = kiri
            .rsplit_once('.')
            .ok_or_else(|| format!("'{g}' harus nama.kunci=nilai"))?;
        if nilai.is_empty() || nilai.chars().any(char::is_whitespace) {
            return Err(format!("nilai di '{g}' tidak boleh kosong atau berspasi"));
        }
        let i = baris
            .iter()
            .position(|b| {
                let w: Vec<&str> = tabel::tanpa_komentar(b).split_whitespace().collect();
                !w.is_empty() && cocok(m, &w, nama)
            })
            .ok_or_else(|| format!("tidak ada '{nama}' di resep"))?;
        let isi = tabel::tanpa_komentar(&baris[i]).to_string();
        let komentar = baris[i][isi.len()..].to_string();
        let mut w: Vec<String> = isi.split_whitespace().map(String::from).collect();
        let p = tabel::daftar_perintah(m)
            .iter()
            .find(|p| p.id == w[0] || p.en == w[0])
            .ok_or_else(|| format!("perintah '{}' tidak dikenal", w[0]))?;
        let berwarna = p.id == "mat" || (m == Macam::Cel2d && p.id != "cel2d");
        if berwarna && matches!(kunci, "warna" | "color") {
            if w.len() < 3 {
                return Err(format!("'{nama}' belum punya warna"));
            }
            w[2] = nilai.into();
        } else {
            let alias: Vec<&str> = p
                .kunci
                .iter()
                .find(|k| k.id == kunci || k.en == kunci)
                .map_or(vec![kunci], |k| vec![k.id, k.en]);
            match w
                .iter()
                .position(|t| t.split_once('=').is_some_and(|(n, _)| alias.contains(&n)))
            {
                Some(j) => {
                    let n = w[j]
                        .split_once('=')
                        .map(|x| x.0.to_string())
                        .unwrap_or_default();
                    w[j] = format!("{n}={nilai}")
                }
                None => w.push(format!("{kunci}={nilai}")),
            }
        }
        baris[i] = if komentar.is_empty() {
            w.join(" ")
        } else {
            format!("{} {komentar}", w.join(" "))
        };
    }
    baris.extend(tambah.lines().map(String::from));
    Ok(baris.join("\n") + "\n")
}
