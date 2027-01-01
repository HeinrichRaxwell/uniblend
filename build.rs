//! Menanam ikon ke program Windows. File .res ditulis langsung supaya tidak perlu library tambahan.
use std::path::Path;

fn sumber_daya(o: &mut Vec<u8>, tipe: u16, nama: u16, isi: &[u8]) {
    let n = |o: &mut Vec<u8>, v: u32| o.extend(v.to_le_bytes());
    n(o, isi.len() as u32);
    n(o, 32); // panjang kepala
    for v in [0xFFFF, tipe, 0xFFFF, nama] {
        o.extend(u16::to_le_bytes(v));
    }
    n(o, 0);
    o.extend([0x10, 0x10, 0, 0]); // boleh dipindah dan dibuang; bahasa netral
    n(o, 0);
    n(o, 0);
    o.extend(isi);
    o.resize(o.len().next_multiple_of(4), 0);
}

fn main() {
    println!("cargo:rerun-if-changed=aset/uniblend.ico");
    println!("cargo:rerun-if-changed=build.rs");
    let env = |n: &str| std::env::var(n).unwrap_or_default();
    if env("CARGO_CFG_TARGET_OS") != "windows" || env("CARGO_CFG_TARGET_ENV") != "msvc" {
        return;
    }
    let ico = std::fs::read("aset/uniblend.ico").expect("aset/uniblend.ico");
    let banyak = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let mut res = vec![];
    sumber_daya(&mut res, 0, 0, &[]);
    let mut grup = ico[..6].to_vec();
    for i in 0..banyak {
        let e = &ico[6 + i * 16..][..16];
        let angka = |j: usize| u32::from_le_bytes([e[j], e[j + 1], e[j + 2], e[j + 3]]) as usize;
        sumber_daya(&mut res, 3, i as u16 + 1, &ico[angka(12)..][..angka(8)]);
        grup.extend(&e[..12]);
        grup.extend((i as u16 + 1).to_le_bytes());
    }
    sumber_daya(&mut res, 14, 1, &grup);
    let ke = Path::new(&env("OUT_DIR")).join("ikon.res");
    std::fs::write(&ke, res).expect("menulis ikon.res");
    println!("cargo:rustc-link-arg-bins={}", ke.display());
}
