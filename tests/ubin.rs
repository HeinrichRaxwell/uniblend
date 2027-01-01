//! Tileset lewat jalur biasa: file yang keluar, bahan dari aset lain, dan resep yang ditolak.
use std::path::PathBuf;
use uniblend::bangun::{self, CONTOH, Laporan};

struct Folder(PathBuf);
impl Folder {
    fn baru(n: &str) -> Self {
        let p = std::env::temp_dir().join(format!("uniblend-ubin-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        Folder(p)
    }
    fn tulis(&self, n: &str, isi: &str) {
        std::fs::write(self.0.join(format!("{n}.resep")), isi).unwrap()
    }
    fn baca(&self, n: &str) -> Vec<u8> {
        std::fs::read(self.0.join(n)).unwrap()
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn contoh(n: &str) -> &'static str {
    CONTOH.iter().find(|c| c.0 == n).unwrap().2
}

#[test]
fn file_yang_keluar_dan_hasil_ulang_sama() {
    for (n, ukuran) in [
        ("padang", (192, 256)),
        ("tebing", (192, 256)),
        ("jalan", (64, 240)),
    ] {
        let (a, b) = (
            Folder::baru(&format!("{n}-a")),
            Folder::baru(&format!("{n}-b")),
        );
        let l: Laporan = bangun::bangun(n, contoh(n), &a.0).unwrap();
        bangun::bangun(n, contoh(n), &b.0).unwrap();
        // lebih dari 0 akan dibuka aplikasi sebagai gambar di editor piksel
        assert_eq!(l.frames, 0);
        let harus = [".json", ".png", ".tres", "_peta.png"].map(|x| format!("{n}{x}"));
        assert_eq!(l.file, harus);
        for f in &l.file {
            assert!(a.baca(f) == b.baca(f), "{f} berbeda saat dibuat ulang");
        }
        let p = a.baca(&format!("{n}.png"));
        let angka = |i: usize| u32::from_be_bytes(p[i..i + 4].try_into().unwrap());
        assert_eq!((angka(16), angka(20)), ukuran);
        let g = bangun::gambar(contoh(n), "putar", 256, &a.0).unwrap();
        assert!(g == a.baca(&format!("{n}_peta.png")));
    }
}

#[test]
fn bahan_dari_aset_lain() {
    let d = Folder::baru("aset");
    d.tulis(
        "lantai",
        "art lantai size=16 frames=2\nrect color=#7a5b9c at=0,0 size=16,16\nrect color=#9c7bc0 at=4,4 size=5,5\npixel color=#ffcc00 p=7,7 frames=2\n",
    );
    d.tulis("miring", "art miring size=16\nrect color=#101010 at=0,0 size=16,16\nrect color=#f0f0f0 at=0,0 size=8,16\nrect color=#808080 at=0,0 size=16,5\n");
    d.tulis(
        "bolong",
        "art bolong size=16\nrect color=#101010 at=0,0 size=8,8\n",
    );
    d.tulis(
        "besar",
        "art besar size=32\nrect color=#101010 at=0,0 size=32,32\n",
    );
    d.tulis("bunyi", "sfx bunyi\ntone wave=sine\n");
    let buat = |a: &str, x: &str| {
        let r = format!("tileset t size=16 variations=2\nterrain m from={a} {x}\n");
        bangun::bangun("t", &r, &d.0)
    };
    let l = buat("lantai", "").unwrap();
    assert!(l.peringatan.is_empty(), "{:?}", l.peringatan);

    // pinggir yang putus diberi tahu, dan bisa dijahit
    let l = buat("miring", "").unwrap();
    assert!(l.peringatan[0].contains("mend=1"), "{:?}", l.peringatan);
    assert!(buat("miring", "mend=1").unwrap().peringatan.is_empty());

    for (a, x, pesan) in [
        ("bolong", "", "piksel kosong"),
        ("besar", "", "harus sama dengan size=16"),
        ("bunyi", "", "bukan gambar 2D"),
        ("hilang", "", "tidak ada di folder resep"),
        ("../lantai", "", "tidak sah"),
        ("lantai", "texture=dirt", "pilih salah satu"),
    ] {
        let e = buat(a, x).unwrap_err();
        assert!(e.contains(pesan) && e.contains("baris 2"), "{a}: {e}");
    }
}

#[test]
fn resep_yang_ditolak() {
    for (r, pesan) in [
        ("tileset a\n", "'terrain'"),
        ("tileset a size=16\nterrain b\n", "color=#rrggbb"),
        (
            "tileset a\nterrain b color=#112233 edge=gras\n",
            "yang ada: grass",
        ),
        (
            "tileset a\nterain b color=#112233\n",
            "Maksudnya 'terrain'?",
        ),
        (
            "tileset a size=8\nterrain b color=#112233 depth=6\n",
            "depth paling besar 2",
        ),
        (
            "tileset a size=8\nterrain b color=#112233 round=9\n",
            "round paling besar 4",
        ),
        (
            "tileset a size=100\nterrain b color=#112233\n",
            "di luar batas 8 sampai 64",
        ),
        (
            "tileset a\nterrain b color=#112233\nterrain c color=#112233\n",
            "satu 'medan'",
        ),
        ("tileset a\nterrain b color=#112233 mend=1\n", "mend hanya"),
        ("terrain b color=#112233\n", "tidak dikenal"),
    ] {
        let e = bangun::cek("a", r).expect_err(r);
        assert!(e.contains(pesan), "{r}\n{e}");
        assert!(!e.contains("di dalam UniBlend"), "{r}\n{e}");
    }
}

#[test]
fn indonesia_dan_inggris_sama() {
    let d = Folder::baru("bahasa");
    let id = "ubin p s=16 variasi=4 seed=3\ndasar tanah warna=#a9764a tekstur=dirt\nmedan rumput warna=#5fa844 tekstur=grass tepi=grass dalam=4 bayang=2\n";
    bangun::bangun("padang", id, &d.0).unwrap();
    let a = d.baca("padang.png");
    bangun::bangun("padang", contoh("padang"), &d.0).unwrap();
    assert!(a == d.baca("padang.png"));
}
