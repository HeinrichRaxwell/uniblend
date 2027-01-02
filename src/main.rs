use std::path::{Path, PathBuf};
use uniblend::bangun::{self, CONTOH, PANDUAN};
use uniblend::cetak::sprite::Opsi;
use uniblend::gaya::Gaya;
use uniblend::kritik;
use uniblend::mesin::Target;
use uniblend::proyek::Proyek;
use uniblend::studio::Studio;

const BANTUAN: &str = "uniblend - aset game dari resep teks

  uniblend                                             (atau klik dua kali) buka studio
  uniblend buat <file.resep> [--ke FOLDER] [--rinci]   buat semua hasil
  uniblend cek <file.resep>                            periksa saja, tanpa menulis
  uniblend lihat <file.resep> --png FILE [--dari depan|samping|belakang|atas|putar|grid]
  uniblend lihat <file.resep> --teks [--kotak X,Y,L,T] [--kecil N]   piksel art sebagai teks
  uniblend periksa <file.resep>                        kritik terukur untuk art, song, dan sfx
  uniblend gubah <file.resep> akor|melodi [--suasana S] [--seed N]   tulis usul ke song
  uniblend gubah <file.resep> variasi [--seed N] [--pilih 1..6]      variasi sfx
  uniblend rig <file.resep> tebak|jalan|lari|diam|serang|lompat|sakit
                                                       pasang sendi ke tokoh art, lalu tulis geraknya
  uniblend gaya <file.resep>...                        pelajari gaya proyek dari art yang disetujui
  uniblend sprite <benda.resep> [--nama N] [--pandang iso] [--arah 4|8] [--klip K] [--frame N per arah] [--ukuran 48] [--bayangan]
                                                       benda 3D jadi aset pixel art yang tetap tertaut
  uniblend ubah <file.resep> NAMA.KUNCI=NILAI...       ganti nilai
  uniblend ekspor <folder> [ASET...] --ke FOLDER [--target mentah|godot]
                                                       salin aset (bawaan: semua) ke FOLDER di dalam <folder>
  uniblend contoh [NAMA]                               daftar contoh, atau isinya
  uniblend studio [--root FOLDER] [--port 7878]        buka studio di browser
  --ekspor-ke FOLDER di ekspor, studio, atau mcp: dasar tujuan ekspor Godot di luar folder aset
  uniblend panduan                                     bahasa resep
  uniblend mcp --root FOLDER                           server untuk AI agent
";

/// (kode keluar, pesan). 1 resep salah, 2 cara memanggil salah, 4 file
type Gagal = (i32, String);

fn opsi(a: &mut Vec<String>, n: &str) -> Result<Option<String>, Gagal> {
    let Some(i) = a.iter().position(|x| x == n) else {
        return Ok(None);
    };
    if i + 1 >= a.len() {
        return Err((2, format!("{n} butuh nilai")));
    }
    let v = a.remove(i + 1);
    a.remove(i);
    Ok(Some(v))
}
fn baca(p: &str) -> Result<(String, String), Gagal> {
    let m = std::fs::metadata(p).map_err(|e| (4, format!("{p}: {e}")))?;
    if m.len() > uniblend::tabel::MAKS_BYTE as u64 {
        return Err((
            1,
            format!(
                "GAGAL resep lebih dari {} KB",
                uniblend::tabel::MAKS_BYTE / 1024
            ),
        ));
    }
    let t = std::fs::read_to_string(p).map_err(|e| (4, format!("{p}: {e}")))?;
    let nama = Path::new(p)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("aset")
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .take(64)
        .collect();
    Ok((nama, t))
}
/// folder resep, tempat file lukisan tangan
fn asal(p: &str) -> &Path {
    Path::new(p).parent().unwrap_or(Path::new("."))
}
fn gagal(e: String) -> Gagal {
    (
        1,
        e.lines()
            .map(|l| format!("GAGAL {l}"))
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

fn jalan(mut a: Vec<String>) -> Result<(), Gagal> {
    if a.is_empty() {
        // misalnya diklik dua kali
        let root = uniblend::jendela::folder_bawaan();
        return uniblend::jendela::jalankan(&root, None).map_err(|e| (4, e));
    }
    let perintah = a.remove(0);
    let ke = opsi(&mut a, "--ke")?;
    let png = opsi(&mut a, "--png")?;
    let dari = opsi(&mut a, "--dari")?;
    let root = opsi(&mut a, "--root")?;
    let port = opsi(&mut a, "--port")?;
    let rinci = a.iter().any(|x| x == "--rinci");
    a.retain(|x| x != "--rinci");
    let kotak = opsi(&mut a, "--kotak")?;
    let kecil = opsi(&mut a, "--kecil")?;
    let target = opsi(&mut a, "--target")?;
    let luar = opsi(&mut a, "--ekspor-ke")?;
    let suasana = opsi(&mut a, "--suasana")?;
    let seed = opsi(&mut a, "--seed")?;
    let pilih = opsi(&mut a, "--pilih")?;
    let nama = opsi(&mut a, "--nama")?;
    let pandang = opsi(&mut a, "--pandang")?;
    let arah = opsi(&mut a, "--arah")?;
    let klip = opsi(&mut a, "--klip")?;
    let frame = opsi(&mut a, "--frame")?;
    let ukuran = opsi(&mut a, "--ukuran")?;
    let bayangan = a.iter().any(|x| x == "--bayangan");
    a.retain(|x| x != "--bayangan");
    let teks = a.iter().any(|x| x == "--teks");
    a.retain(|x| x != "--teks");
    if let Some(x) = a
        .iter()
        .find(|x| x.starts_with("--") && !matches!(x.as_str(), "--help" | "--version"))
    {
        return Err((2, format!("opsi '{x}' tidak dikenal")));
    }
    let satu = |a: &[String]| a.first().cloned().ok_or((2, BANTUAN.to_string()));
    match perintah.as_str() {
        "buat" | "cek" => {
            let p = satu(&a)?;
            let (nama, t) = baca(&p)?;
            let l = if perintah == "cek" {
                bangun::cek_dari(&nama, &t, asal(&p))
            } else {
                bangun::bangun_dari(
                    &nama,
                    &t,
                    &PathBuf::from(ke.unwrap_or_else(|| ".".into())),
                    asal(&p),
                )
            }
            .map_err(gagal)?;
            if rinci {
                for r in &l.rinci {
                    println!("{r}")
                }
            }
            for p in &l.peringatan {
                println!("peringatan: {p}")
            }
            println!("{}", l.ringkas);
            if perintah == "buat" {
                println!("file: {}", l.file.join(", "))
            }
        }
        "lihat" => {
            let p = satu(&a)?;
            let (_, t) = baca(&p)?;
            if teks {
                let kecil = kecil
                    .map_or(Ok(1), |k| k.parse())
                    .map_err(|_| (2, "--kecil harus angka 1 sampai 16".to_string()))?;
                let o = uniblend::mata::Opsi::baca(kotak.as_deref(), kecil).map_err(|e| (2, e))?;
                println!("{}", uniblend::mata::teks(&t, asal(&p), &o).map_err(gagal)?);
                return Ok(());
            }
            let ke = png.ok_or((2, "lihat butuh --png FILE atau --teks".to_string()))?;
            let g = bangun::gambar(&t, dari.as_deref().unwrap_or("putar"), 384, asal(&p))
                .map_err(gagal)?;
            std::fs::write(&ke, g).map_err(|e| (4, format!("{ke}: {e}")))?;
            println!("OK {ke}");
        }
        "periksa" => {
            let p = satu(&a)?;
            let (_, t) = baca(&p)?;
            let gaya = Gaya::muat(asal(&p)).map_err(gagal)?;
            let hasil = kritik::periksa(&t, asal(&p), gaya.as_ref()).map_err(gagal)?;
            println!("{}", kritik::ringkas(&hasil));
        }
        "gubah" => {
            let p = satu(&a)?;
            let apa = a
                .get(1)
                .ok_or((2, "gubah butuh akor, melodi, atau variasi".into()))?;
            let (nama, t) = baca(&p)?;
            let angka = |v: Option<String>, n: &str| {
                v.map(|v| v.parse::<u64>())
                    .transpose()
                    .map_err(|_| (2, format!("{n} harus bilangan bulat")))
            };
            let minta = uniblend::gubah::Permintaan {
                apa,
                suasana: suasana.as_deref(),
                seed: angka(seed, "--seed")?.unwrap_or(1),
                pilih: angka(pilih, "--pilih")?,
            };
            let (baru, kabar) = uniblend::gubah::gubah(&t, asal(&p), &minta).map_err(gagal)?;
            println!("{kabar}");
            if let Some(baru) = baru {
                let l = bangun::cek_dari(&nama, &baru, asal(&p)).map_err(gagal)?;
                std::fs::write(&p, baru).map_err(|e| (4, format!("{p}: {e}")))?;
                println!("{}", l.ringkas);
            }
        }
        "rig" => {
            let p = satu(&a)?;
            if a.len() < 2 {
                return Err((
                    2,
                    format!("rig butuh aksi: {}", uniblend::tokoh::AKSI.join(", ")),
                ));
            }
            let (nama, mut t) = baca(&p)?;
            for aksi in &a[1..] {
                let (baru, kabar) =
                    uniblend::tokoh::gubah_dari(&t, asal(&p), aksi).map_err(gagal)?;
                println!("{kabar}");
                t = baru
            }
            let l = bangun::cek_dari(&nama, &t, asal(&p)).map_err(gagal)?;
            std::fs::write(&p, t).map_err(|e| (4, format!("{p}: {e}")))?;
            for p in &l.peringatan {
                println!("peringatan: {p}")
            }
            println!("{}", l.ringkas);
        }
        "gaya" => {
            let folder = asal(&satu(&a)?).to_path_buf();
            if a.iter().any(|p| asal(p) != folder) {
                return Err((2, "semua resep harus di satu folder".into()));
            }
            let aset = a
                .iter()
                .map(|p| baca(p).map(|(n, t)| (n, t, folder.as_path())))
                .collect::<Result<Vec<_>, Gagal>>()?;
            let g = uniblend::gaya::belajar(&aset).map_err(gagal)?;
            let di = if folder.as_os_str().is_empty() {
                Path::new(".")
            } else {
                &folder
            };
            g.simpan(di).map_err(|e| (4, e))?;
            println!("{}", g.ringkas());
            println!("file: {}", di.join(uniblend::gaya::BERKAS).display());
        }
        "sprite" => {
            let p = satu(&a)?;
            let (aset, _) = baca(&p)?;
            let angka = |v: Option<String>, n: &str, bawaan: usize| {
                v.map_or(Ok(bawaan), |v| v.parse())
                    .map_err(|_| (2, format!("{n} harus bilangan bulat")))
            };
            let bawaan = Opsi::default();
            let arah = angka(arah, "--arah", 1)?;
            let sisi = angka(ukuran, "--ukuran", bawaan.w)?;
            let o = Opsi {
                frame: angka(frame, "--frame", if klip.is_some() { 4 } else { 1 })?,
                pandang: pandang.unwrap_or(bawaan.pandang.clone()),
                aset: aset.clone(),
                w: sisi,
                h: sisi,
                arah,
                klip,
                bayangan,
                ..bawaan
            };
            let folder = match asal(&p) {
                f if f.as_os_str().is_empty() => Path::new("."),
                f => f,
            };
            let nama = nama.unwrap_or(format!("{aset}_sprite"));
            let l = Proyek::buka(folder)
                .map_err(|e| (4, e))
                .and_then(|p| uniblend::cetak::sprite::buat(&p, &nama, &o).map_err(gagal))?;
            println!("{}", l.ringkas);
            println!("file: {nama}.resep, {}", l.file.join(", "))
        }
        "ubah" => {
            let p = satu(&a)?;
            let (nama, t) = baca(&p)?;
            if a.len() < 2 {
                return Err((2, "ubah butuh NAMA.KUNCI=NILAI".into()));
            }
            let baru = uniblend::ubah::ubah(&t, &a[1..], "", &[]).map_err(gagal)?;
            let l = bangun::cek_dari(&nama, &baru, asal(&p)).map_err(gagal)?;
            std::fs::write(&p, baru).map_err(|e| (4, format!("{p}: {e}")))?;
            println!("{}", l.ringkas);
        }
        "ekspor" => {
            let folder = PathBuf::from(satu(&a)?);
            let ke = ke.ok_or((2, "ekspor butuh --ke FOLDER".to_string()))?;
            let target = Target::baca(target.as_deref().unwrap_or("")).map_err(|e| (2, e))?;
            if !folder.is_dir() {
                return Err((4, format!("folder {} tidak ada", folder.display())));
            }
            let p = Proyek::buka(&folder)
                .and_then(|p| p.ekspor_ke(luar.as_deref()))
                .map_err(|e| (4, e))?;
            let nama = if a.len() > 1 {
                a[1..].to_vec()
            } else {
                p.daftar()
            };
            if nama.is_empty() {
                return Err((1, format!("GAGAL tidak ada resep di {}", folder.display())));
            }
            println!("{}", p.ekspor(&nama, &ke, target).map_err(gagal)?.ringkas());
        }
        "contoh" => match a.first() {
            None => {
                for c in CONTOH {
                    println!("{}: {}", c.0, c.1)
                }
            }
            Some(n) => print!(
                "{}",
                CONTOH
                    .iter()
                    .find(|c| c.0 == n)
                    .ok_or((2, format!("tidak ada contoh '{n}'")))?
                    .2
            ),
        },
        "panduan" => print!("{PANDUAN}"),
        "studio" => {
            let port: u16 = port
                .map_or(Ok(7878), |p| p.parse())
                .map_err(|_| (2, "--port harus angka 0 sampai 65535".to_string()))?;
            let root = root.unwrap_or_else(|| ".".into());
            let s = Studio::dengan_tujuan(Path::new(&root), port, luar.as_deref())
                .map_err(|e| (4, e))?;
            println!("Studio di http://{} (Ctrl+C untuk berhenti)", s.alamat());
            s.jalan();
        }
        "mcp" => {
            let root = root.ok_or((2, "mcp butuh --root FOLDER".to_string()))?;
            let s = uniblend::mcp::Server::baru(Path::new(&root), luar.as_deref())
                .map_err(|e| (4, e))?;
            s.jalan(std::io::stdin().lock(), std::io::stdout().lock())
                .map_err(|e| (4, e.to_string()))?;
        }
        "help" | "--help" | "-h" => print!("{BANTUAN}"),
        "--version" | "-V" => println!("uniblend {}", env!("CARGO_PKG_VERSION")),
        x => return Err((2, format!("perintah '{x}' tidak dikenal\n\n{BANTUAN}"))),
    }
    Ok(())
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let diklik = a.is_empty();
    if let Err((kode, pesan)) = jalan(a) {
        eprintln!("{pesan}");
        if diklik {
            // supaya jendelanya tidak langsung hilang sebelum pesannya terbaca
            eprintln!("Tekan Enter untuk menutup.");
            let _ = std::io::stdin().read_line(&mut String::new());
        }
        std::process::exit(kode)
    }
}
