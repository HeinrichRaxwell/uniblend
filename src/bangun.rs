//! Resep menjadi file. Semua ditulis ke folder sementara dulu; kalau ada yang gagal, file lama tidak disentuh.
use crate::geo::Cek as DaftarCek;
use crate::resep::{Adegan, Sprite};
use crate::tabel::{self, MAKS_SEGITIGA, Macam};
use glam::DVec3;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug)]
pub struct Laporan {
    pub ringkas: String,
    pub rinci: Vec<String>,
    pub peringatan: Vec<String>,
    pub file: Vec<String>,
    /// jumlah frame gambar 2D; 0 untuk jenis lain
    pub frames: usize,
}

/// nama aset jadi nama file, jadi dibatasi ketat
pub fn nama_sah(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 64
        && n.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

pub struct Sementara(pub PathBuf);
impl Sementara {
    pub fn baru(di: &Path) -> Result<Self, String> {
        static URUT: AtomicUsize = AtomicUsize::new(0);
        let p = di.join(format!(
            ".uniblend-tmp-{}-{}",
            std::process::id(),
            URUT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&p)
            .map_err(|e| format!("tidak bisa menulis di {}: {e}", di.display()))?;
        Ok(Sementara(p))
    }
}
impl Drop for Sementara {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn aman<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| {
        Err("kesalahan di dalam UniBlend. Tolong laporkan resep ini sebagai bug".into())
    })
}

/// akhiran file lukisan tangan. Bertitik, jadi tidak mungkin tertimpa hasil aset lain
pub const TANGAN: &str = ".tangan.aseprite";
const MAKS_LUKISAN: u64 = 32 << 20;

/// isi mentah file lukisan tangan di folder resep
pub fn lukisan_mentah(sumber: &Path, berkas: &str) -> Result<Vec<u8>, String> {
    if !berkas.strip_suffix(TANGAN).is_some_and(nama_sah) {
        return Err(format!("file '{berkas}' harus berbentuk nama{TANGAN}"));
    }
    let p = sumber.join(berkas);
    let m = p
        .symlink_metadata()
        .map_err(|_| format!("file lukisan {berkas} tidak ada di folder resep"))?;
    if !m.is_file() || m.len() > MAKS_LUKISAN {
        return Err(format!("{berkas} bukan file biasa atau terlalu besar"));
    }
    std::fs::read(&p).map_err(|e| format!("{berkas}: {e}"))
}
pub fn lukisan(sumber: &Path, berkas: &str) -> Result<crate::ase::Berkas, String> {
    crate::ase::baca(&lukisan_mentah(sumber, berkas)?).map_err(|e| format!("{berkas}: {e}"))
}

/// tileset dari resep seragam; bahannya boleh aset 2D lain di folder resep
fn tileset(seragam: &str, sumber: &Path) -> Result<crate::ubin::Ubin, String> {
    crate::ubin::baca(seragam, &|aset| {
        if !nama_sah(aset) {
            return Err(format!("nama aset '{aset}' tidak sah"));
        }
        let p = sumber.join(format!("{aset}.resep"));
        let m = p
            .symlink_metadata()
            .map_err(|_| format!("aset '{aset}' tidak ada di folder resep"))?;
        if !m.is_file() || m.len() > tabel::MAKS_BYTE as u64 {
            return Err(format!("{aset}.resep bukan file biasa atau terlalu besar"));
        }
        let teks = std::fs::read_to_string(&p).map_err(|e| format!("{aset}.resep: {e}"))?;
        if tabel::macam(&teks) != Macam::Gambar {
            return Err(format!("aset '{aset}' bukan gambar 2D (art)"));
        }
        tabel::seragamkan(&teks)
            .and_then(|t| crate::seni::gambar(&t, &|b| lukisan(sumber, b), false))
            .map_err(|e| format!("aset '{aset}': {e}"))
    })
}

/// periksa dan hitung semua hasil di `folder`, tanpa memindahkan apa pun
fn hasilkan(nama: &str, teks: &str, folder: &Path, sumber: &Path) -> Result<Laporan, String> {
    let seragam = tabel::seragamkan(teks)?;
    let ke = |x: &str| {
        folder
            .join(format!("{nama}{x}"))
            .to_string_lossy()
            .into_owned()
    };
    let mut l = Laporan {
        ringkas: String::new(),
        rinci: vec![],
        peringatan: vec![],
        file: vec![],
        frames: 0,
    };
    match tabel::macam(teks) {
        Macam::Lagu => l.ringkas = crate::lagu::buat(&seragam, &ke(".wav"))?,
        Macam::Efek => {
            let (detik, wav) = crate::efek::buat(&seragam)?;
            std::fs::write(ke(".wav"), &wav).map_err(|e| e.to_string())?;
            l.ringkas = format!("OK efek {nama}: {detik:.2} detik, {} KB", wav.len() / 1024);
        }
        Macam::Gambar => {
            let g = crate::seni::gambar(&seragam, &|b| lukisan(sumber, b), false)?;
            let tulis = |x: &str, isi: &[u8]| std::fs::write(ke(x), isi).map_err(|e| e.to_string());
            tulis(
                ".png",
                &crate::seni::png(g.isi.w * g.n, g.isi.h, &g.piksel)?,
            )?;
            tulis(".aseprite", &crate::ase::tulis(&g.isi)?)?;
            tulis(
                ".json",
                crate::seni::keterangan(&g, &format!("{nama}.png")).as_bytes(),
            )?;
            l.frames = g.n;
            l.ringkas = format!(
                "OK gambar {nama}: {}x{} piksel, {} frame, {} layer, {} warna",
                g.isi.w,
                g.isi.h,
                g.n,
                g.isi.lapis.len(),
                g.warna
            );
            if g.yatim > 0 {
                l.peringatan
                    .push(format!("{} piksel berdiri sendiri tanpa tetangga", g.yatim))
            }
            l.peringatan.extend(g.isi.peringatan);
        }
        Macam::Ubin => {
            let mut u = tileset(&seragam, sumber)?;
            u.nama = nama.into();
            let h = crate::ubin::hasilkan(&u)?;
            let tulis = |x: &str, isi: &[u8]| std::fs::write(ke(x), isi).map_err(|e| e.to_string());
            tulis(".png", &h.png)?;
            tulis(".json", h.json.as_bytes())?;
            tulis(".tres", h.tres.as_bytes())?;
            tulis("_peta.png", &h.peta)?;
            l.ringkas = format!(
                "OK tileset {nama}: {} ubin x {} variasi, {s}x{s} piksel, {} warna",
                h.banyak,
                u.variasi,
                h.warna,
                s = u.s
            );
            l.peringatan.append(&mut u.peringatan);
        }
        Macam::Orang => {
            let (_, s) = crate::orang::baca(&seragam)?;
            for q in &s.sprite {
                if !nama_sah(&q.anim) {
                    return Err(format!("nama gerak '{}' tidak sah", q.anim));
                }
            }
            let (baris, cacat) = crate::orang::glb(&s, &ke(".glb"));
            if cacat > 0 {
                return Err(format!("mesh cacat, tidak ada file yang ditulis: {baris}"));
            }
            l.ringkas = baris;
            for q in &s.sprite {
                l.rinci.push(crate::orang::sprite(
                    &s,
                    q,
                    &ke(&format!("_{}.png", q.anim)),
                ))
            }
        }
        Macam::Benda => benda(nama, &crate::resep::baca(&seragam)?, &ke, &mut l)?,
    }
    let mut f: Vec<String> = std::fs::read_dir(folder)
        .map_err(|e| e.to_string())?
        .filter_map(|e| Some(e.ok()?.file_name().to_string_lossy().into_owned()))
        .collect();
    f.sort();
    l.file = f;
    Ok(l)
}

fn benda(
    nama: &str,
    d: &Adegan,
    ke: &dyn Fn(&str) -> String,
    l: &mut Laporan,
) -> Result<(), String> {
    if d.bagian.is_empty() {
        return Err("resep belum punya bentuk".into());
    }
    if let Some(s) = d.sprite.iter().find(|s| !nama_sah(&s.anim)) {
        return Err(format!(
            "nama sprite '{}' hanya boleh a-z, 0-9, dan _",
            s.anim
        ));
    }
    let (mut lo, mut hi, mut t) = (DVec3::MAX, DVec3::MIN, 0);
    for b in &d.bagian {
        let c: DaftarCek = b.mesh.cek();
        for p in &b.mesh.v {
            if !p.is_finite() {
                return Err(format!("bagian '{}': ada titik tak wajar", b.nama));
            }
            lo = lo.min(*p);
            hi = hi.max(*p)
        }
        t += c.segitiga;
        if c.segitiga == 0 {
            return Err(format!(
                "bagian '{}' kosong, mungkin habis terpotong",
                b.nama
            ));
        }
        if c.terbuka + c.nonmanifold + c.arah_salah > 0 {
            return Err(format!(
                "bagian '{}' cacat: terbuka {}, nonmanifold {}, arah {}. Tidak ada file yang ditulis",
                b.nama, c.terbuka, c.nonmanifold, c.arah_salah
            ));
        }
        if c.gepeng > 0 {
            l.peringatan
                .push(format!("bagian '{}': {} segitiga gepeng", b.nama, c.gepeng))
        }
        l.rinci.push(format!(
            "{} x{}: {} segitiga, {}/{} sisi segi empat, volume {:.3}",
            b.nama, b.salinan, c.segitiga, c.quad, c.poligon, c.volume
        ));
    }
    if t > MAKS_SEGITIGA {
        return Err(format!("{t} segitiga, lebih dari batas {MAKS_SEGITIGA}"));
    }
    let s = hi - lo;
    let bita = crate::keluar::glb(d, &ke(".glb"), 1.0);
    for (i, r) in [(1, 0.5), (2, 0.2)] {
        crate::keluar::glb(d, &ke(&format!("_lod{i}.glb")), r);
    }
    l.ringkas = format!(
        "OK {nama}: ukuran {:.2}x{:.2}x{:.2} m, {t} segitiga, {} KB",
        s.x,
        s.y,
        s.z,
        bita / 1024
    );
    for sp in &d.sprite {
        l.rinci.push(crate::keluar::sprite(
            d,
            sp,
            &ke(&format!("_{}.png", sp.anim)),
        ))
    }
    Ok(())
}

/// periksa tanpa menulis ke proyek
pub fn cek(nama: &str, teks: &str) -> Result<Laporan, String> {
    cek_dari(nama, teks, Path::new("."))
}
/// `sumber`: folder resep, tempat file lukisan tangan
pub fn cek_dari(nama: &str, teks: &str, sumber: &Path) -> Result<Laporan, String> {
    let s = Sementara::baru(&std::env::temp_dir())?;
    aman(|| hasilkan(nama, teks, &s.0, sumber))
}

/// buat semua hasil di `folder`
pub fn bangun(nama: &str, teks: &str, folder: &Path) -> Result<Laporan, String> {
    bangun_dari(nama, teks, folder, folder)
}
pub fn bangun_dari(
    nama: &str,
    teks: &str,
    folder: &Path,
    sumber: &Path,
) -> Result<Laporan, String> {
    if !nama_sah(nama) {
        return Err(format!(
            "nama '{nama}' hanya boleh a-z, 0-9, dan _, paling panjang 64"
        ));
    }
    std::fs::create_dir_all(folder)
        .map_err(|e| format!("tidak bisa membuat {}: {e}", folder.display()))?;
    let s = Sementara::baru(folder)?;
    let l = aman(|| hasilkan(nama, teks, &s.0, sumber))?;
    for f in &l.file {
        std::fs::rename(s.0.join(f), folder.join(f))
            .map_err(|e| format!("tidak bisa menulis {f}: {e}"))?;
    }
    Ok(l)
}

/// gambar PNG kecil untuk dilihat orang atau AI
pub fn gambar(teks: &str, dari: &str, ukuran: usize, sumber: &Path) -> Result<Vec<u8>, String> {
    let kamera = match dari {
        "depan" => (0., 0.),
        "samping" => (90., 0.),
        "atas" => (0., 90.),
        "putar" => (30., 25.),
        x => {
            return Err(format!(
                "dari '{x}' tidak ada, yang ada: depan, samping, atas, putar"
            ));
        }
    };
    let s = Sementara::baru(&std::env::temp_dir())?;
    if tabel::macam(teks) == Macam::Gambar {
        let g = crate::seni::gambar(&tabel::seragamkan(teks)?, &|b| lukisan(sumber, b), false)?;
        return crate::seni::png(g.isi.w * g.n, g.isi.h, &g.piksel);
    }
    if tabel::macam(teks) == Macam::Ubin {
        let u = tileset(&tabel::seragamkan(teks)?, sumber)?;
        return aman(|| crate::ubin::peta_contoh(&u));
    }
    let ke = s.0.join("lihat.png");
    let ke_s = ke.to_string_lossy().into_owned();
    let seragam = tabel::seragamkan(teks)?;
    let q = Sprite {
        anim: "diam".into(),
        frame: 1,
        ukuran: ukuran.clamp(64, 512),
        kamera,
        warna: 8,
    };
    aman(|| {
        match tabel::macam(teks) {
            Macam::Lagu | Macam::Efek => return Err("resep suara tidak punya gambar".into()),
            Macam::Gambar | Macam::Ubin => {}
            Macam::Orang => {
                let (_, sifat) = crate::orang::baca(&seragam)?;
                crate::orang::sprite(&sifat, &q, &ke_s);
            }
            Macam::Benda => {
                let d = crate::resep::baca(&seragam)?;
                if d.bagian.is_empty() {
                    return Err("resep belum punya bentuk".into());
                }
                crate::keluar::sprite(
                    &d,
                    &Sprite {
                        anim: String::new(),
                        ..q.clone()
                    },
                    &ke_s,
                );
            }
        }
        Ok(())
    })?;
    std::fs::read(&ke).map_err(|e| e.to_string())
}

/// contoh yang ikut di dalam program
pub const CONTOH: &[(&str, &str, &str)] = &[
    (
        "tong",
        "tong kayu dengan gelang besi",
        include_str!("../contoh/tong.resep"),
    ),
    (
        "peti",
        "peti harta yang bisa dibuka, dengan sprite",
        include_str!("../contoh/peti.resep"),
    ),
    (
        "pohon",
        "pohon rindang",
        include_str!("../contoh/pohon.resep"),
    ),
    (
        "budi",
        "karakter kartun, rambut acak",
        include_str!("../contoh/budi.resep"),
    ),
    (
        "sari",
        "karakter kartun, rambut bob",
        include_str!("../contoh/sari.resep"),
    ),
    (
        "joko",
        "karakter kartun, badan besar",
        include_str!("../contoh/joko.resep"),
    ),
    (
        "tema",
        "musik latar yang bisa diulang",
        include_str!("../contoh/tema.resep"),
    ),
    (
        "pedang",
        "pedang dari garis luar (extrude)",
        include_str!("../contoh/pedang.resep"),
    ),
    (
        "kucing",
        "hewan dari bentuk lebur (blob) dan pipa",
        include_str!("../contoh/kucing.resep"),
    ),
    (
        "koin",
        "efek suara ambil koin",
        include_str!("../contoh/koin.resep"),
    ),
    (
        "lompat",
        "efek suara lompat",
        include_str!("../contoh/lompat.resep"),
    ),
    (
        "ledakan",
        "efek suara ledakan",
        include_str!("../contoh/ledakan.resep"),
    ),
    ("hati", "ikon hati 2D", include_str!("../contoh/hati.resep")),
    (
        "slime",
        "pixel art beranimasi dengan layer, palet, dan tag (.aseprite)",
        include_str!("../contoh/slime.resep"),
    ),
    (
        "tombol",
        "tombol menu 2D",
        include_str!("../contoh/tombol.resep"),
    ),
    (
        "rumput",
        "tile rumput 2D",
        include_str!("../contoh/rumput.resep"),
    ),
    (
        "koin_putar",
        "animasi 2D koin berputar",
        include_str!("../contoh/koin_putar.resep"),
    ),
    (
        "robot",
        "robot yang berjalan, contoh gerak banyak engsel",
        include_str!("../contoh/robot.resep"),
    ),
    (
        "padang",
        "tileset rumput di atas tanah, 47 ubin, siap untuk Godot",
        include_str!("../contoh/padang.resep"),
    ),
    (
        "tebing",
        "tileset platformer: batu dengan tudung rumput",
        include_str!("../contoh/tebing.resep"),
    ),
    (
        "jalan",
        "tileset jalan setapak 16 ubin",
        include_str!("../contoh/jalan.resep"),
    ),
];

pub const PANDUAN: &str = include_str!("../PANDUAN.md");
