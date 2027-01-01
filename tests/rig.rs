//! Rig 2D (`joint=`, `anim`). Kesamaannya dengan editor diperiksa `tests/rig2d.mjs`.
use std::collections::BTreeSet;
use std::path::PathBuf;
use uniblend::bangun::{self, CONTOH};
use uniblend::tokoh;

struct Folder(PathBuf);
impl Folder {
    fn baru(n: &str) -> Self {
        let p = std::env::temp_dir().join(format!("uniblend-rig-{}-{n}", std::process::id()));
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
/// lebar satu frame, semua frame, dan isi .aseprite
fn buat(nama: &str, resep: &str) -> (usize, Vec<Frame>, Vec<u8>) {
    let d = Folder::baru(nama);
    let l = bangun::bangun("a", resep, &d.0).unwrap_or_else(|e| panic!("{resep}{e}"));
    let f = std::io::BufReader::new(std::fs::File::open(d.0.join("a.png")).unwrap());
    let mut r = png::Decoder::new(f).read_info().unwrap();
    let mut o = vec![0; r.output_buffer_size().unwrap()];
    let i = r.next_frame(&mut o).unwrap();
    let (lebar, w) = (i.width as usize, i.width as usize / l.frames);
    let px = |f: usize, k: usize| {
        let j = ((k / w) * lebar + f * w + k % w) * 4;
        [o[j], o[j + 1], o[j + 2], o[j + 3]]
    };
    let frame = (0..l.frames)
        .map(|f| (0..w * i.height as usize).map(|k| px(f, k)).collect())
        .collect();
    (w, frame, std::fs::read(d.0.join("a.aseprite")).unwrap())
}
fn contoh(n: &str) -> &'static str {
    CONTOH.iter().find(|c| c.0 == n).unwrap().2
}
/// gambar diam satu frame dari contoh yang sudah bergerak
fn diam(n: &str) -> String {
    let b = contoh(n)
        .lines()
        .filter(|b| !b.starts_with("tag ") && !b.starts_with("anim "));
    let b = b.map(|b| {
        let buang = [
            "joint=", "parent=", "tip=", "bend=", "sole=", "move=", "frames=", "ms=",
        ];
        let w: Vec<&str> = b
            .split_whitespace()
            .filter(|t| !buang.iter().any(|k| t.starts_with(k)))
            .collect();
        w.join(" ") + "\n"
    });
    b.collect()
}
fn warna(f: &[Frame]) -> BTreeSet<[u8; 4]> {
    f.iter().flatten().copied().collect()
}
fn gubah(resep: &str, aksi: &[&str]) -> String {
    aksi.iter().fold(resep.to_string(), |r, a| {
        tokoh::gubah_dari(&r, &std::env::temp_dir(), a)
            .unwrap_or_else(|e| panic!("{a}: {e}"))
            .0
    })
}

const ORANG: &str = "art o size=32 frames=4\nlayer badan joint=16,20\nrect color=#3050c0 at=12,12 size=8,9\nlayer lengan parent=badan joint=13.5,13.5\nrect color=#c04030 at=12,12 size=3,8\n";

#[test]
fn contoh_bisa_dibuat_ulang_dari_gambar_diam() {
    for (n, aksi) in [
        ("pengelana", &["diam", "jalan", "serang"][..]),
        ("rubah", &["diam", "jalan"]),
    ] {
        let baru = gubah(&diam(n), aksi);
        let asli: Vec<&str> = contoh(n).lines().collect();
        assert_eq!(baru.lines().collect::<Vec<_>>(), asli, "{n}");
    }
}

#[test]
fn pose_tidak_menambah_warna() {
    for n in ["pengelana", "rubah"] {
        let d = warna(&buat(&format!("d{n}"), &diam(n)).1);
        let g = warna(&buat(&format!("g{n}"), contoh(n)).1);
        // layer yang tertutup boleh tampak, tapi hanya warna dari resepnya
        for c in g.difference(&d) {
            let h = format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
            assert!(contoh(n).contains(&h), "{n}: {h}")
        }
    }
}

#[test]
fn telapak_yang_menapak_tidak_tergelincir() {
    // sepatu berwarna sendiri di kaki depan; selama menapak ia mundur tepat 3 piksel per frame
    let (w, f, _) = buat("tapak", contoh("pengelana"));
    let kiri = |f: &Frame| {
        let isi = (43 * w..44 * w).filter(|i| f[*i][..3] == [0x9c, 0x66, 0x44]);
        isi.map(|i| i % w).max().unwrap()
    };
    let x: Vec<usize> = (6..11).map(|i| kiri(&f[i])).collect();
    assert!(x.windows(2).all(|p| p[0] == p[1] + 3), "{x:?}");
    // dasar gambar tidak pernah naik atau turun selama jalan
    for f in &f[..14] {
        let dasar = (0..f.len()).rfind(|i| f[*i][3] > 0).unwrap() / w;
        assert_eq!(dasar, 44);
    }
}

#[test]
fn sendi_tidak_robek_di_semua_sudut() {
    for putar in (-180..=180).step_by(5) {
        let (w, f, _) = buat(
            "robek",
            &format!("{ORANG}anim all layer=lengan 1:{putar}\n"),
        );
        let isi: Vec<usize> = (0..f[0].len()).filter(|i| f[0][*i][3] > 0).collect();
        let (mut sudah, mut antre) = (BTreeSet::from([isi[0]]), vec![isi[0]]);
        while let Some(i) = antre.pop() {
            for j in [i + 1, i - 1, i + w, i - w] {
                if f[0][j][3] > 0 && sudah.insert(j) {
                    antre.push(j)
                }
            }
        }
        assert_eq!(sudah.len(), isi.len(), "sudut {putar}");
        // panjang lengan tetap: luasnya tidak menyusut
        let lengan = f[0].iter().filter(|p| p[0] == 0xc0).count();
        assert!((20..=30).contains(&lengan), "sudut {putar}: {lengan}");
    }
}

#[test]
fn sudut_hampir_sama_memakai_gambar_yang_sama() {
    let (_, f, _) = buat(
        "stabil",
        &format!("{ORANG}anim all layer=lengan 1:45 2:46 3:44 4:47\n"),
    );
    assert!(f.windows(2).all(|p| p[0] == p[1]));
}

#[test]
fn urutan_dan_gambar_pengganti() {
    // lengan pindah ke belakang badan di frame 2, lalu memakai gambar kepal di frame 3
    let r = format!(
        "{ORANG}layer kepal visible=0 joint=13.5,13.5\nrect color=#40c060 at=12,12 size=3,8\nanim all layer=lengan 1:0 2:0,0,0,-1 3:0@kepal 4:0\n"
    );
    let (w, f, ase) = buat("urut", &r);
    let di = |n: usize| f[n][14 * w + 13];
    assert_eq!(di(0)[..3], [0xc0, 0x40, 0x30]);
    assert_eq!(di(1)[..3], [0x30, 0x50, 0xc0]);
    assert_eq!(di(2)[..3], [0x40, 0xc0, 0x60]);
    assert_eq!(f[0], f[3]);
    // z-index di potongan cel .aseprite: layer 1, x, y, opacity 255, jenis 2, lalu -1
    let cel = [1, 0, 0, 0, 0, 0, 255, 2, 0, 255, 255];
    assert_eq!(ase.windows(cel.len()).filter(|p| *p == cel).count(), 1);
}

#[test]
fn rig_tanpa_gerak_tidak_mengubah_gambar() {
    let polos = contoh("kesatria")
        .replace("size=32 ", "size=32 ")
        .to_string();
    let bersendi = polos
        .replace("layer badan ", "layer badan joint=16,24 ")
        .replace("layer kepala ", "layer kepala parent=badan joint=16,15 ");
    assert_eq!(buat("a", &polos).1, buat("b", &bersendi).1);
}

#[test]
fn kesalahan_dijelaskan() {
    for (tambah, harus) in [
        ("anim jalan layer=lengan 1:0", "tag 'jalan' tidak ada"),
        ("anim all layer=lengn 1:0", "Maksudnya 'lengan'"),
        ("anim all layer=lengan", "minimal satu kunci"),
        ("anim all layer=lengan 1:0 9:0", "di luar 'all'"),
        ("anim all layer=lengan 3:0 2:0", "harus naik"),
        ("anim all layer=lengan 1:x", "bilangan bulat"),
        ("anim all layer=lengan type=reach 1:0,0", "butuh tip="),
        (
            "anim all layer=lengan 1:0\nanim all layer=lengan 2:0",
            "dua baris anim",
        ),
        ("layer a parent=b\nlayer b parent=a", "berputar kembali"),
        ("layer a joint=1.3,2", "setengah piksel"),
        ("layer a tip=1,2", "butuh joint="),
    ] {
        let e = bangun::cek("a", &format!("{ORANG}{tambah}\n")).expect_err(tambah);
        assert!(e.contains(harus), "{tambah}: {e}")
    }
    let halus = ORANG.replace("frames=4", "frames=4 smooth=1");
    assert!(bangun::cek("a", &halus).unwrap_err().contains("smooth=1"));
}

#[test]
fn semua_gerak_jadi_untuk_berbagai_tokoh() {
    let tanpa_nama = "art x size=32\nlayer a\nrect color=#885522 at=12,22 size=3,8\nlayer b\nrect color=#885522 at=17,22 size=3,8\nlayer c\nrect color=#3366aa at=11,12 size=10,11\nlayer d\ncircle color=#ffcc99 at=16,8 radius=5\n";
    let kiri = diam("pengelana").replace("kanan", "right");
    for (n, r) in [("p", kiri), ("r", diam("rubah")), ("x", tanpa_nama.into())] {
        for a in &tokoh::AKSI[1..] {
            let baru = gubah(&r, &[a]);
            let l = bangun::cek("a", &baru).unwrap_or_else(|e| panic!("{n} {a}: {e}\n{baru}"));
            assert!(
                l.frames > 4 && baru.contains("type=reach") == (*a != "diam"),
                "{n} {a}\n{baru}"
            );
            // membuat lagi mengganti, bukan menumpuk
            assert_eq!(gubah(&baru, &[a]), baru, "{n} {a}");
        }
    }
    let e = tokoh::gubah_dari(tanpa_nama, &std::env::temp_dir(), "jaln").unwrap_err();
    assert!(e.contains("Maksudnya 'jalan'"), "{e}");
}
