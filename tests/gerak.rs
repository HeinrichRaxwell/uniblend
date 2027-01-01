//! Gerak layer (`move=`). Kesamaannya dengan editor diperiksa `tests/gerak.mjs`.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use uniblend::bangun::{self, CONTOH};

struct Folder(PathBuf);
impl Folder {
    fn baru(n: &str) -> Self {
        let p = std::env::temp_dir().join(format!("uniblend-gerak-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        Folder(p)
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

type Frame = Vec<[u8; 4]>;
fn baca(p: &Path, n: usize) -> (usize, Vec<Frame>) {
    let f = std::io::BufReader::new(std::fs::File::open(p).unwrap());
    let mut r = png::Decoder::new(f).read_info().unwrap();
    let mut o = vec![0; r.output_buffer_size().unwrap()];
    let i = r.next_frame(&mut o).unwrap();
    let (lebar, w) = (i.width as usize, i.width as usize / n);
    let px = |f: usize, k: usize| {
        let j = ((k / w) * lebar + f * w + k % w) * 4;
        [o[j], o[j + 1], o[j + 2], o[j + 3]]
    };
    let frame = (0..n).map(|f| (0..w * i.height as usize).map(|k| px(f, k)).collect());
    (w, frame.collect())
}
fn frame(nama: &str, resep: &str) -> (usize, Vec<Frame>) {
    let d = Folder::baru(nama);
    let l = bangun::bangun("a", resep, &d.0).unwrap_or_else(|e| panic!("{resep}{e}"));
    baca(&d.0.join("a.png"), l.frames)
}
/// kotak isi: kiri, atas, kanan, bawah
fn kotak(w: usize, f: &Frame) -> [usize; 4] {
    let isi = || (0..f.len()).filter(|i| f[*i][3] > 0);
    [
        isi().map(|i| i % w).min().unwrap(),
        isi().map(|i| i / w).min().unwrap(),
        isi().map(|i| i % w).max().unwrap(),
        isi().map(|i| i / w).max().unwrap(),
    ]
}
fn sidik(f: &[Frame]) -> u64 {
    f.iter()
        .flatten()
        .flatten()
        .fold(0xcbf29ce484222325, |h, b| {
            (h ^ *b as u64).wrapping_mul(0x100000001b3)
        })
}
fn contoh(n: &str) -> &'static str {
    CONTOH.iter().find(|c| c.0 == n).unwrap().2
}

const ORANG: &str = "circle color=#c04030 at=16,9 radius=5,5\nrect color=#3050c0 at=11,14 size=10,9\nrect color=#203080 at=12,23 size=3,6\nrect color=#203080 at=17,23 size=3,6\n";

#[test]
fn tanpa_gerak_hasilnya_tidak_berubah() {
    // dihitung dengan versi sebelum ada move=
    for (n, harus) in [
        ("hati", 0xd15f_86c4_e28e_21cdu64),
        ("slime", 0xf088_9b1b_cb44_6b71),
        ("tombol", 0x2559_008b_8b06_d24d),
        ("rumput", 0x047f_3e57_1f7c_0ef6),
        ("koin_putar", 0xf896_e4fb_e9bb_8a4d),
    ] {
        assert_eq!(sidik(&frame(n, contoh(n)).1), harus, "{n}");
    }
}

/// Nilai tetap: kalau berubah, `src/studio/gerak.js` juga harus berubah
#[test]
fn hasil_gerak_tetap() {
    for (n, harus) in [
        ("kesatria", 0xc5a5_afc4_4858_9657u64),
        ("slime_lompat", 0x9344_bcc9_f5e8_0df4),
    ] {
        assert_eq!(sidik(&frame(n, contoh(n)).1), harus, "{n}");
    }
    for (g, harus) in [
        ("blink", 0x2cbd_4f65_4e72_a415u64),
        ("swing,8,1", 0x50e4_4612_5508_73a5),
        ("sway,4", 0x40e0_27bc_f6f7_9165),
        ("wave,3", 0x5af2_563a_edea_260d),
        ("breathe,2", 0x2893_bbad_ecdd_cf95),
        ("hop,9", 0x048d_0aab_134c_68bd),
        ("bob,2", 0xeaab_795b_a539_00e5),
        ("float,3,2", 0x34d0_4856_7217_50e5),
        ("shake,3", 0xa9b5_615a_4fdc_a2e5),
    ] {
        let r = format!(
            "art a size=32,40 frames=8 outline=#101010\nlayer o move={g}\n{}layer m move={g}\nrect color=#ffffff at=13,8 size=2,3\n",
            ORANG
        );
        assert_eq!(sidik(&frame(&g.replace(',', "_"), &r).1), harus, "{g}");
    }
}

#[test]
fn gerak_menjaga_warna_kaki_dan_isi() {
    let buat = |g: &str, n: usize| {
        let r = format!("art a size=32,40 frames={n}\nlayer o move={g}\n{ORANG}");
        frame(&format!("jaga{n}{}", g.replace([',', ';'], "_")), &r)
    };
    let (w, diam) = frame("diam", &format!("art a size=32,40\nlayer o\n{ORANG}"));
    let warna: BTreeSet<_> = diam[0].iter().collect();
    let (k0, luas) = (kotak(w, &diam[0]), |f: &Frame| {
        f.iter().filter(|p| p[3] > 0).count() as f64
    });
    for n in 2..=12 {
        for g in [
            "swing,5",
            "sway,3",
            "wave,3",
            "breathe,2",
            "hop,6",
            "bob",
            "float,3",
            "shake,3",
        ] {
            let (_, f) = buat(g, n);
            assert!(
                f.iter().flatten().all(|p| warna.contains(p)),
                "{g}: warna baru"
            );
            for (i, f) in f.iter().enumerate() {
                let beda = (luas(f) / luas(&diam[0]) - 1.).abs();
                assert!(beda < 0.2, "{g} {n} frame {i}: isi berubah {beda}");
            }
        }
        // kaki tidak bergeser, dan puncaknya memang bergerak
        for g in ["breathe,2", "sway,3"] {
            let (_, f) = buat(g, n);
            assert!(f.iter().all(|f| kotak(w, f)[3] == k0[3]), "{g} {n}: dasar");
            let dasar = |f: &Frame| f[k0[3] * w..(k0[3] + 1) * w].to_vec();
            assert!(f.iter().all(|f| dasar(f) == dasar(&diam[0])), "{g} {n}");
            assert!(f.iter().any(|f| *f != diam[0]), "{g} {n}: diam");
        }
    }
    // lompat: mendarat di tanah yang sama, gepeng dan melebar, puncaknya setinggi yang diminta
    let (_, f) = buat("hop,6", 8);
    let k: Vec<_> = f.iter().map(|f| kotak(w, f)).collect();
    assert_eq!((k[0][3], k[6][3]), (k0[3], k0[3]));
    assert!(k[6][1] > k0[1]);
    assert_eq!(k.iter().map(|k| k[3]).min(), Some(k0[3] - 6));
    // badan lebar yang gepeng juga melebar; yang kurus tidak, supaya isinya tetap
    let (w, f) = frame("gepeng", contoh("slime_lompat"));
    let (puncak, darat) = (kotak(w, &f[3]), kotak(w, &f[6]));
    assert!(darat[2] - darat[0] > puncak[2] - puncak[0]);
    assert!(darat[3] - darat[1] < puncak[3] - puncak[1]);
}

#[test]
fn layer_bergerak_sama_adalah_satu_badan() {
    // mata di layer sendiri harus tetap menempel: hasilnya sama dengan semuanya di satu layer
    let mata = "rect color=#ffffff at=13,8 size=2,3\nrect color=#ffffff at=18,8 size=2,3\n";
    for g in ["breathe,2", "hop,6", "sway,3", "float;wave,2"] {
        let satu = format!("art a size=32,40 frames=8\nlayer o move={g}\n{ORANG}{mata}");
        let dua =
            format!("art a size=32,40 frames=8\nlayer o move={g}\n{ORANG}layer m move={g}\n{mata}");
        let (w, a) = frame("satu", &satu);
        let b = frame("dua", &dua).1;
        for f in 0..8 {
            let putih = |f: &Frame| f.iter().filter(|p| **p == [255; 4]).count();
            assert_eq!(kotak(w, &a[f]), kotak(w, &b[f]), "{g}");
            assert!(putih(&b[f]) >= 8, "{g}: mata terjepit");
        }
    }
}

#[test]
fn kedip_tag_dan_garis_tepi() {
    let r = format!(
        "gambar a s=32,40 frame=8 tepi=#101010\nlapis o gerak=napas,1@diam\n{}lapis m gerak=kedip,2,1\nrect color=#ffffff at=13,8 size=2,3\ntag diam frames=1,4\ntag lain frames=5,8\n",
        ""
    );
    // perintah bentuknya Inggris, perintah lain Indonesia: keduanya boleh bercampur
    let (w, f) = frame("kedip", &r.replace("lapis m", &format!("{ORANG}lapis m")));
    let putih: Vec<usize> = f
        .iter()
        .map(|f| f.iter().filter(|p| **p == [255; 4]).count())
        .collect();
    assert_eq!(putih, [2, 6, 6, 6, 6, 6, 6, 2], "tertutup dua frame");
    // di luar tag badannya diam, di dalamnya garis tepi ikut naik
    assert!(f[4..7].iter().all(|x| *x == f[4]));
    assert_eq!(kotak(w, &f[4])[1] - kotak(w, &f[2])[1], 1);
}

#[test]
fn ekspor_aseprite_berisi_cel_yang_sudah_bergerak() {
    let d = Folder::baru("ase");
    let r = "art a size=32,40 frames=6\nlayer o move=hop,6\n";
    bangun::bangun("a", &format!("{r}{ORANG}"), &d.0).unwrap();
    std::fs::rename(d.0.join("a.aseprite"), d.0.join("x.tangan.aseprite")).unwrap();
    let b = "art b size=32,40 frames=6\nlayer o file=x.tangan.aseprite\n";
    bangun::bangun("b", b, &d.0).unwrap();
    let (a, b) = (baca(&d.0.join("a.png"), 6), baca(&d.0.join("b.png"), 6));
    assert!(a == b);
    // lukisan yang hanya ada di satu frame dipakai semua frame, dan filenya tidak disentuh
    let satu = format!("art c size=32,40\nlayer o\n{ORANG}");
    bangun::bangun("c", &satu, &d.0).unwrap();
    std::fs::rename(d.0.join("c.aseprite"), d.0.join("y.tangan.aseprite")).unwrap();
    let asli = std::fs::read(d.0.join("y.tangan.aseprite")).unwrap();
    let c = r.replace("move", "file=y.tangan.aseprite move");
    bangun::bangun("d", &c, &d.0).unwrap();
    assert!(baca(&d.0.join("d.png"), 6) == a);
    assert_eq!(std::fs::read(d.0.join("y.tangan.aseprite")).unwrap(), asli);
}

#[test]
fn gerak_yang_salah_ditolak_dengan_petunjuk() {
    for (baris, harus) in [
        ("move=breath", "Maksudnya 'breathe'"),
        ("move=hop,0", "1 sampai 32"),
        ("move=hop,2.5", "bilangan bulat"),
        ("move=hop,2,40", "0 sampai 31"),
        ("move=hop,1,1,1", "jenis,kekuatan,tunda"),
        ("move=hop;lompat,2", "dua kali"),
        ("move=hop@", "kosong"),
        ("move=hop@idl", "Maksudnya 'idle'"),
        ("move=hop;bob;float;shake;sway", "paling banyak 4"),
        ("anchor=1", "2 angka"),
    ] {
        let r = format!(
            "art a size=16 frames=4\nlayer x {baris}\nrect color=#000000\ntag idle frames=1,4\n"
        );
        let e = bangun::cek("a", &r).err().unwrap_or_else(|| panic!("{r}"));
        assert!(e.contains(harus), "{baris}: {e}");
    }
    let e = bangun::cek("a", "art a\nlayer x move=hop\nrect color=#000000\n");
    assert!(e.err().unwrap().contains("frames=4"), "satu frame");
    // yang masih jadi tapi kurang berguna: peringatan
    let peringatan = |r: &str| bangun::cek("a", r).unwrap().peringatan.join("\n");
    let r = "art a size=16 frames=4\nlayer x move=float,9\nrect color=#000000 at=4,4 size=6,6\n";
    assert!(peringatan(r).contains("keluar dari gambar di frame"));
    let r = "art a size=16 frames=4\nlayer x move=blink\nrect color=#000000 at=2,2 size=12,12\n";
    assert!(peringatan(r).contains("berbentuk mata"));
}
