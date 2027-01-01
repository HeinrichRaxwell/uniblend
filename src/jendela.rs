//! Studio sebagai aplikasi: server lokal dan satu jendela tanpa tab dari Edge atau Chrome yang
//! sudah terpasang. Program berhenti sendiri sesudah jendelanya ditutup.
use crate::studio::Studio;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const FOLDER_LAMA: &str = "UniBlend-Aset";
const PORT: std::ops::Range<u16> = 7878..7898;

/// folder aset kalau pengguna tidak memilih: yang sudah ada di sini, lalu Documents/UniBlend
pub fn folder_bawaan() -> PathBuf {
    let sini = PathBuf::from(FOLDER_LAMA);
    let rumah = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"));
    let dokumen = rumah.map(|r| Path::new(&r).join("Documents"));
    match dokumen {
        Some(d) if !sini.is_dir() && d.is_dir() => d.join("UniBlend"),
        _ => sini,
    }
}

/// studio lain yang sedang membuka folder yang sama
fn sudah_jalan(root: &Path) -> Option<SocketAddr> {
    let cari = serde_json::json!(root.display().to_string()).to_string();
    PORT.map(|p| SocketAddr::from(([127, 0, 0, 1], p)))
        .find(|a| tanya(a, "/api/folder").is_some_and(|b| b.ends_with(&cari)))
}
fn tanya(a: &SocketAddr, jalur: &str) -> Option<String> {
    let batas = Duration::from_millis(400);
    let mut s = TcpStream::connect_timeout(a, batas).ok()?;
    s.set_read_timeout(Some(batas)).ok()?;
    s.set_write_timeout(Some(batas)).ok()?;
    write!(s, "GET {jalur} HTTP/1.1\r\nHost: {a}\r\n\r\n").ok()?;
    let mut o = String::new();
    s.take(64 * 1024).read_to_string(&mut o).ok()?;
    Some(o)
}

fn browser() -> Vec<PathBuf> {
    if cfg!(windows) {
        let dasar = ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"];
        let mut o = vec![];
        for app in [
            "Microsoft/Edge/Application/msedge.exe",
            "Google/Chrome/Application/chrome.exe",
        ] {
            o.extend(
                dasar
                    .iter()
                    .filter_map(std::env::var_os)
                    .map(|d| Path::new(&d).join(app))
                    .filter(|p| p.is_file()),
            )
        }
        o
    } else if cfg!(target_os = "macos") {
        ["Google Chrome", "Microsoft Edge", "Chromium"]
            .iter()
            .map(|n| PathBuf::from(format!("/Applications/{n}.app/Contents/MacOS/{n}")))
            .filter(|p| p.is_file())
            .collect()
    } else {
        [
            "google-chrome",
            "microsoft-edge",
            "chromium",
            "chromium-browser",
        ]
        .iter()
        .map(PathBuf::from)
        .collect()
    }
}

/// tempat setelan jendela, terpisah dari browser sehari-hari pengguna
fn profil(root: &Path) -> Option<PathBuf> {
    let dasar = if cfg!(windows) {
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
    } else {
        Path::new(&std::env::var_os("HOME")?).join(".cache")
    };
    let mut h = DefaultHasher::new();
    root.hash(&mut h);
    let p = dasar
        .join("UniBlend")
        .join(format!("jendela-{:08x}", h.finish() as u32));
    std::fs::create_dir_all(&p).ok()?;
    Some(p)
}

fn diam(c: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // tanpa jendela konsol
    }
    c.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
}

/// jendela aplikasi; None kalau tidak ada browser yang bisa, jadi dibuka di browser biasa
fn buka(alamat: &str, root: &Path) -> Option<Child> {
    if let Some(p) = profil(root) {
        for b in browser() {
            let mut c = Command::new(b);
            c.arg(format!("--app={alamat}"))
                .arg(format!("--user-data-dir={}", p.display()))
                .args(["--no-first-run", "--no-default-browser-check"])
                .args(["--disable-background-mode", "--disable-extensions"])
                .arg("--window-size=1400,900");
            if let Ok(anak) = diam(&mut c).spawn() {
                return Some(anak);
            }
        }
    }
    let mut c = if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.args(["/C", "start", "", alamat]);
        c
    } else if cfg!(target_os = "macos") {
        let mut c = Command::new("open");
        c.arg(alamat);
        c
    } else {
        let mut c = Command::new("xdg-open");
        c.arg(alamat);
        c
    };
    let _ = diam(&mut c).status();
    None
}

/// Buka studio untuk folder ini dan tunggu sampai jendelanya ditutup.
pub fn jalankan(root: &Path, ekspor_ke: Option<&str>) -> Result<(), String> {
    std::fs::create_dir_all(root).map_err(|e| format!("{}: {e}", root.display()))?;
    let root = root
        .canonicalize()
        .map_err(|e| format!("{}: {e}", root.display()))?;
    // dibuka dua kali: cukup jendela baru ke studio yang sama
    if let Some(a) = sudah_jalan(&root) {
        buka(&format!("http://{a}"), &root);
        return Ok(());
    }
    let mut hasil = Err("tidak ada port kosong".to_string());
    for port in PORT {
        hasil = Studio::dengan_tujuan(&root, port, ekspor_ke);
        if hasil.is_ok() {
            break;
        }
    }
    let s = hasil?;
    let alamat = format!("http://{}", s.alamat());
    println!("UniBlend Studio: {alamat}");
    println!("Aset disimpan di: {}", root.display());
    println!("Tutup jendela UniBlend untuk berhenti.");
    let terbuka = s.terbuka();
    std::thread::spawn(move || s.jalan());
    let mut anak = buka(&alamat, &root);

    let mulai = Instant::now();
    let (mut pernah, mut sejak) = (false, Instant::now());
    loop {
        std::thread::sleep(Duration::from_millis(500));
        if terbuka.load(std::sync::atomic::Ordering::Relaxed) > 0 {
            pernah = true;
            sejak = Instant::now();
            continue;
        }
        // memuat ulang halaman juga memutus sebentar, jadi ditunggu dulu
        let sepi = sejak.elapsed();
        let tertutup = anak
            .as_mut()
            .is_none_or(|a| !matches!(a.try_wait(), Ok(None)));
        if pernah && (sepi.as_secs() >= 60 || tertutup && sepi.as_secs() >= 5) {
            return Ok(());
        }
        if !pernah && mulai.elapsed().as_secs() >= 120 {
            return Err(format!(
                "jendela tidak terbuka. Coba buka {alamat} di browser saat UniBlend berjalan"
            ));
        }
    }
}

/// pesan untuk program tanpa konsol
pub fn pesan(teks: &str) {
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn MessageBoxW(w: isize, teks: *const u16, judul: *const u16, jenis: u32) -> i32;
        }
        let lebar = |s: &str| -> Vec<u16> { s.encode_utf16().chain([0]).collect() };
        let (t, j) = (lebar(teks), lebar("UniBlend"));
        // SAFETY: kedua teks berakhir nol dan hidup sampai panggilannya selesai
        unsafe { MessageBoxW(0, t.as_ptr(), j.as_ptr(), 0x10) };
    }
    #[cfg(not(windows))]
    eprintln!("{teks}");
}
