//! Semua contoh resep harus jadi, dan resep yang salah harus ditolak dengan nomor baris.
use std::process::Command;
fn jalan(berkas: &str, isi: Option<&str>) -> (bool, String) {
    let d = std::env::temp_dir().join(format!("uniblend-uji-{}-{berkas}", std::process::id())); std::fs::create_dir_all(&d).unwrap();
    let r = match isi { Some(t) => { let p = d.join("salah.resep"); std::fs::write(&p, t).unwrap(); p } None => format!("{}/../contoh/{berkas}.resep", env!("CARGO_MANIFEST_DIR")).into() };
    let o = Command::new(env!("CARGO_BIN_EXE_resep")).arg(r).arg(&d).output().unwrap(); (o.status.success(), String::from_utf8_lossy(&o.stdout).into())
}
#[test] fn semua_contoh_jadi() { for n in ["tong", "peti", "pohon", "budi", "sari", "joko", "tema"] { let (ok, t) = jalan(n, None); assert!(ok && t.contains("OK"), "{n}: {t}") } }
#[test] fn hasil_sama_tiap_dijalankan() { let baca = |k: &str| { let d = std::env::temp_dir().join(format!("uniblend-ulang-{}-{k}", std::process::id())); std::fs::create_dir_all(&d).unwrap(); Command::new(env!("CARGO_BIN_EXE_resep")).arg(format!("{}/../contoh/peti.resep", env!("CARGO_MANIFEST_DIR"))).arg(&d).output().unwrap(); std::fs::read(d.join("peti.glb")).unwrap() }; assert!(baca("a") == baca("b")) }
#[test] fn salah_disebut_barisnya() {
    let (ok, t) = jalan("bahan", Some("mat kayu #8f5a2e\nbox a kayuu s=1,1,1\n")); assert!(!ok && t.contains("baris 2") && t.contains("yang ada: kayu"), "{t}");
    let (ok, t) = jalan("perintah", Some("mat kayu #8f5a2e\nkubus a kayu s=1,1,1\n")); assert!(!ok && t.contains("baris 2") && t.contains("kubus"), "{t}");
}
#[test] fn dua_mesin_sepakat() { let c = |n: &str| format!("{}/../contoh/{n}.resep", env!("CARGO_MANIFEST_DIR")); let o = Command::new(env!("CARGO_BIN_EXE_ujimesin")).args([c("tong"), c("peti")]).output().unwrap(); assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stdout)) }
