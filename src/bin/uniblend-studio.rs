//! Aplikasi desktop: studio di jendelanya sendiri, tanpa jendela konsol.
//! Pilihan: `uniblend-studio [FOLDER] [--ekspor-ke FOLDER]`
#![cfg_attr(windows, windows_subsystem = "windows")]
use std::path::PathBuf;
use uniblend::jendela;

fn main() {
    let (mut root, mut luar) = (None, None);
    let mut a = std::env::args_os().skip(1);
    while let Some(x) = a.next() {
        if x == "--ekspor-ke" {
            luar = a.next().and_then(|f| f.into_string().ok());
        } else {
            root = Some(PathBuf::from(x));
        }
    }
    let root = root.unwrap_or_else(jendela::folder_bawaan);
    if let Err(e) = jendela::jalankan(&root, luar.as_deref()) {
        jendela::pesan(&format!("UniBlend tidak bisa dibuka.\n\n{e}"));
        std::process::exit(1)
    }
}
