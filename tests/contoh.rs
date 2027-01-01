//! Contoh harus jadi, resep salah harus ditolak dengan nomor baris, dan file lama tidak boleh rusak.
use std::path::PathBuf;
use uniblend::bangun::{self, CONTOH};

struct Folder(PathBuf);
impl Folder {
    fn baru(n: &str) -> Self {
        let p = std::env::temp_dir().join(format!("uniblend-uji-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        Folder(p)
    }
    fn isi(&self) -> Vec<String> {
        let mut l: Vec<String> = std::fs::read_dir(&self.0)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        l.sort();
        l
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
const KAYU: &str = "mat kayu #8f5a2e\n";
fn ditolak(resep: &str, harus: &[&str]) {
    let e = bangun::cek("uji", resep).expect_err(resep);
    for h in harus {
        assert!(
            e.contains(h),
            "resep {resep:?}\npesan: {e}\nharus berisi: {h}"
        )
    }
    assert!(
        !e.contains("di dalam UniBlend"),
        "harus ditolak dengan rapi, bukan panik: {resep:?}"
    );
}

#[test]
fn semua_contoh_jadi() {
    for (n, _, r) in CONTOH {
        let d = Folder::baru(n);
        let l = bangun::bangun(n, r, &d.0).unwrap_or_else(|e| panic!("{n}: {e}"));
        assert!(l.ringkas.starts_with("OK"), "{n}: {}", l.ringkas);
        assert_eq!(d.isi(), l.file, "{n}")
    }
}

#[test]
fn inggris_dan_indonesia_sama_persis() {
    for (n, _, inggris) in CONTOH {
        let Ok(indonesia) = std::fs::read_to_string(format!(
            "{}/tests/data/{n}.resep",
            env!("CARGO_MANIFEST_DIR")
        )) else {
            // contoh yang lahir sesudah kata kunci Inggris tidak punya versi Indonesia
            continue;
        };
        let (a, b) = (
            Folder::baru(&format!("en-{n}")),
            Folder::baru(&format!("id-{n}")),
        );
        bangun::bangun(n, inggris, &a.0).unwrap();
        bangun::bangun(n, &indonesia, &b.0).unwrap();
        for f in a.isi() {
            let x = std::fs::read(a.0.join(&f)).unwrap();
            // nama klip dan sprite mengikuti kata yang ditulis pengguna (walk/jalan)
            let f2 = f.replace("_walk", "_jalan");
            if f.ends_with(".glb") && matches!(*n, "budi" | "sari" | "joko") {
                continue;
            }
            if f.ends_with(".json") && matches!(*n, "budi" | "sari" | "joko") {
                let s1 = String::from_utf8(x).unwrap().replace("walk", "jalan");
                let s2 = std::fs::read_to_string(b.0.join(&f2)).unwrap();
                assert_eq!(s1, s2, "{f} berbeda");
                continue;
            }
            assert!(x == std::fs::read(b.0.join(&f2)).unwrap(), "{f} berbeda")
        }
    }
}

#[test]
fn hasil_sama_tiap_dijalankan() {
    let (a, b) = (Folder::baru("u-a"), Folder::baru("u-b"));
    for d in [&a, &b] {
        bangun::bangun("peti", CONTOH[1].2, &d.0).unwrap();
    }
    for f in a.isi() {
        assert!(
            std::fs::read(a.0.join(&f)).unwrap() == std::fs::read(b.0.join(&f)).unwrap(),
            "{f}"
        )
    }
}

#[test]
fn salah_ketik_ditolak_dengan_saran() {
    ditolak(
        &format!("{KAYU}box a kayu size=1,1,1 bevl=.1\n"),
        &["baris 2", "bevl", "bevel"],
    );
    ditolak(
        &format!("{KAYU}bx a kayu size=1,1,1\n"),
        &["baris 2", "'box'"],
    );
    ditolak(
        &format!("{KAYU}box a kayuu size=1,1,1\n"),
        &["baris 2", "yang ada: kayu"],
    );
    ditolak("character x nosee=1\n", &["baris 1", "nose"]);
    ditolak("orang x hidugn=1\n", &["baris 1", "hidung"]);
}

#[test]
fn banyak_kesalahan_dikumpulkan() {
    ditolak(
        &format!("{KAYU}box a kayu size=1,1\nbox b kayu size=1,1,1 bevel=x\n"),
        &["baris 2", "baris 3"],
    );
}

#[test]
fn nilai_berlebihan_dan_rusak_ditolak() {
    for (r, h) in [
        ("lathe a kayu p=0,0;1,1 seg=100000", "di luar batas"),
        ("box a kayu size=1,1,1 n=1000000", "di luar batas"),
        ("box a kayu size=1,1,1 n=1024 x=1,2,3", "salinan"),
        (
            "lathe a kayu p=0,0;1,1;1,2;0,3 seg=256 n=1024",
            "terlalu berat",
        ),
        ("box a kayu size=1,1,1 at=nan,0,0", "di luar batas"),
        ("box a kayu size=-1,1,1", "di luar batas"),
        ("lathe a kayu p=.1,0;.1,1 thickness=.5", "lebih kecil"),
        ("lathe a kayu p=1,0", "2 sampai 64"),
        ("box a kayu", "size="),
        ("box a kayu size=1,1,1 size=2,2,2", "dua kali"),
        ("", "belum punya bentuk"),
    ] {
        ditolak(&format!("{KAYU}{r}\n"), &[h])
    }
    ditolak("song bpm=1\nchords 1\n", &["di luar batas"]);
    ditolak(
        &format!("song\nchords {}\n", "1 ".repeat(400)),
        &["5 menit"],
    );
    ditolak("song\nchords 9\n", &["1-7"]);
    ditolak("song\nchords 1\nmelody 99999999 . . . . . . .\n", &["-14"]);
    ditolak("character x detail=9\n", &["di luar batas"]);
    ditolak("character x\nsprite walk size=100000\n", &["di luar batas"]);
    ditolak(&"# x\n".repeat(3000), &["2000 baris"]);
}

/// potongan acak dari resep yang benar: boleh ditolak, tidak boleh panik
#[test]
fn resep_rusak_tidak_membuat_panik() {
    let kata = [
        "",
        "0",
        "-1",
        "1",
        "a",
        "=",
        ",",
        ";",
        ":",
        "#",
        "x=",
        "n=0",
        "seg=3",
        "p=0,0;0,1",
        "0:0",
    ];
    let mut acak = 12345u64;
    let mut a = |n: usize| {
        acak ^= acak << 13;
        acak ^= acak >> 7;
        acak ^= acak << 17;
        (acak % n as u64) as usize
    };
    for (_, _, r) in CONTOH
        .iter()
        .filter(|c| matches!(c.0, "tong" | "peti" | "tema"))
    {
        for _ in 0..150 {
            let mut t: Vec<Vec<&str>> = r.lines().map(|b| b.split_whitespace().collect()).collect();
            let i = a(t.len());
            let j = a(t[i].len());
            match a(3) {
                0 => {
                    t[i].remove(j);
                }
                1 => t[i][j] = kata[a(kata.len())],
                _ => t[i].push(kata[a(kata.len())]),
            }
            let s = t.iter().map(|b| b.join(" ")).collect::<Vec<_>>().join("\n");
            if let Err(e) = bangun::cek("acak", &s) {
                assert!(!e.contains("di dalam UniBlend"), "panik pada:\n{s}")
            }
        }
    }
}

#[test]
fn kalau_gagal_file_lama_utuh() {
    let d = Folder::baru("utuh");
    bangun::bangun("peti", CONTOH[1].2, &d.0).unwrap();
    let lama = std::fs::read(d.0.join("peti.glb")).unwrap();
    let isi = d.isi();
    bangun::bangun(
        "peti",
        &format!("{}box z kayuu size=1,1,1\n", CONTOH[1].2),
        &d.0,
    )
    .unwrap_err();
    assert_eq!(d.isi(), isi);
    assert!(std::fs::read(d.0.join("peti.glb")).unwrap() == lama);
}

#[test]
fn ubah_menjaga_komentar() {
    let r =
        "mat kayu #8f5a2e\n# catatan\nbox badan kayu size=1,1,1 # alas\ncut badan size=.5,.5,.5\n";
    let b = uniblend::ubah::ubah(
        r,
        &[
            "badan.bevel=.05".into(),
            "kayu.color=#112233".into(),
            "cut:badan.size=.4,.4,.4".into(),
        ],
        "",
        &[],
    )
    .unwrap();
    assert_eq!(
        b,
        "mat kayu #112233\n# catatan\nbox badan kayu size=1,1,1 bevel=.05 # alas\ncut badan size=.4,.4,.4\n"
    );
    assert!(uniblend::ubah::ubah(r, &["tidakada.x=1".into()], "", &[]).is_err());
}

fn ukuran(resep: &str) -> String {
    bangun::cek("uji", resep)
        .unwrap_or_else(|e| panic!("{resep}: {e}"))
        .ringkas
}

#[test]
fn putar_memiringkan_bentuk() {
    assert!(ukuran(&format!("{KAYU}box a kayu size=2,1,1\n")).contains("2.00x1.00x1.00"));
    assert!(
        ukuran(&format!("{KAYU}box a kayu size=2,1,1 rotate=0,0,90\n")).contains("1.00x2.00x1.00")
    );
}

#[test]
fn garis_luar_cekung_tertutup_dan_bisa_dipotong() {
    // bentuk L, searah dan berlawanan jarum jam
    for p in [
        "0,0;2,0;2,1;1,1;1,2;0,2",
        "0,2;1,2;1,1;2,1;2,0;0,0",
        "0,0;1,0;2,0;2,1;0,1",
    ] {
        ukuran(&format!(
            "{KAYU}extrude a kayu p={p} depth=.2\ncut a size=.2,.2,1 at=.5,.5,0\n"
        ));
    }
    ditolak(
        &format!("{KAYU}extrude a kayu p=0,0;1,1;1,0;0,1 depth=.2\n"),
        &["bersilangan"],
    );
    ditolak(
        &format!("{KAYU}extrude a kayu p=0,0;1,0;2,0 depth=.2\n"),
        &["baris 2"],
    );
}

#[test]
fn pipa_dan_lebur_jadi() {
    ukuran(&format!(
        "{KAYU}pipe a kayu path=0,0,0;0,1,0;1,1,0 radius=.1,.02 smooth=4\n"
    ));
    ukuran(&format!("{KAYU}pipe a kayu path=0,0,0;0,0,1 radius=.1\n"));
    ukuran(&format!(
        "{KAYU}blob a kayu pieces=0,.5,0,.3;0,.6,.2,.2,0,.9,.4,.1 blend=.08\n"
    ));
    ditolak(&format!("{KAYU}blob a kayu pieces=0,0,0\n"), &["x,y,z,r"]);
    ditolak(
        &format!("{KAYU}{}", "blob a kayu pieces=0,0,0,1\n".repeat(17)),
        &["paling banyak 16"],
    );
}

#[test]
fn daun_pohon_ikut_dipindah() {
    let pohon = "mat k #6b4a32\nmat d #4f8f3a\ntree p k leaves=d crown=.7,.6,.7 center=0,1.9,0 triangles=600";
    let (a, b) = (Folder::baru("pohon-a"), Folder::baru("pohon-b"));
    let x = bangun::bangun("p", &format!("{pohon}\n"), &a.0)
        .unwrap()
        .ringkas;
    let y = bangun::bangun("p", &format!("{pohon} at=5,0,0\n"), &b.0)
        .unwrap()
        .ringkas;
    // ukuran tidak berubah kalau batang dan daun pindah bersama; kalau daun tertinggal, lebarnya jadi lebih dari 5 m
    let lebar = |s: &str| {
        s.split("ukuran ")
            .nth(1)
            .unwrap()
            .split('x')
            .next()
            .unwrap()
            .to_string()
    };
    assert_eq!(lebar(&x), lebar(&y), "{x} / {y}");
}

#[test]
fn gambar_2d_frame_dan_batasnya() {
    let l = bangun::cek("a", "art a size=16 frames=2\nrect color=#ff0000 at=0,0 size=16,16 frames=2\nrect color=#00ff00 at=2,2 size=4,4\n").unwrap();
    assert!(
        l.ringkas.contains("16x16") && l.frames == 2,
        "{}",
        l.ringkas
    );
    ditolak("art a size=9999\nrect color=#000000\n", &["di luar batas"]);
    ditolak(
        "art a size=512 frames=32 smooth=1\nnoise color=#000000\nnoise color=#000000\n",
        &["terlalu berat"],
    );
    ditolak("art a\nrect at=0,0\n", &["color="]);
    ditolak("art a\ncircel color=#000000\n", &["circle"]);
}

#[test]
fn efek_suara_dan_batasnya() {
    assert!(
        bangun::cek("e", "sfx e\ntone freq=200,800 time=.25\n")
            .unwrap()
            .ringkas
            .contains("0.25 detik")
    );
    ditolak("sfx e\n", &["belum punya bunyi"]);
    ditolak("sfx e\ntone time=60\n", &["di luar batas"]);
    ditolak(
        &format!("sfx e\n{}", "tone\n".repeat(33)),
        &["paling banyak 32"],
    );
}

#[test]
fn satu_klip_boleh_menggerakkan_banyak_engsel() {
    let r = CONTOH.iter().find(|c| c.0 == "robot").unwrap().2;
    let d = Folder::baru("robot");
    bangun::bangun(
        "robot",
        &format!("{r}anim jalan hinge=bahu_kiri type=move 0:0 .5:.05 1:0\n"),
        &d.0,
    )
    .unwrap();
    let glb = std::fs::read(d.0.join("robot.glb")).unwrap();
    let panjang = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
    let j: serde_json::Value = serde_json::from_slice(&glb[20..20 + panjang]).unwrap();
    assert_eq!(j["animations"].as_array().unwrap().len(), 1);
    assert_eq!(j["animations"][0]["channels"].as_array().unwrap().len(), 5);
    ditolak(
        &format!("{r}anim jalan hinge=bahu_kiri 0:0 1:1\n"),
        &["sudah menggerakkan"],
    );
}

#[test]
fn gerak_karakter_baru() {
    let l = bangun::cek(
        "k",
        "character k detail=0\nmotion run jump punch\nsprite jump frames=4 size=64\n",
    )
    .unwrap();
    assert!(l.ringkas.contains("run,jump,punch"), "{}", l.ringkas);
}

#[test]
fn pixel_art_layer_palet_dan_tag() {
    let d = Folder::baru("pixel");
    let resep = "art a size=8 frames=3 ms=120\npalette colors=#ff0000,#00ff00,#0000ff strict=1\nlayer latar\nrect color=#ff0000 at=0,0 size=8,8\nfill color=#00ff00 at=3,3 frames=2\nlayer depan\ndither color=#0000ff at=0,0 size=4,4 density=.5\npixel color=#00ff00 p=7,7\ntag jalan frames=2,3 ms=200 direction=pingpong\n";
    let l = bangun::bangun("a", resep, &d.0).unwrap();
    assert_eq!(l.file, ["a.aseprite", "a.json", "a.png"]);
    assert!(l.ringkas.contains("2 layer"), "{}", l.ringkas);
    let ase = std::fs::read(d.0.join("a.aseprite")).unwrap();
    let w = |i: usize| u16::from_le_bytes([ase[i], ase[i + 1]]);
    assert_eq!(
        u32::from_le_bytes(ase[0..4].try_into().unwrap()) as usize,
        ase.len()
    );
    assert_eq!((w(4), w(6), w(8), w(10), w(12)), (0xA5E0, 3, 8, 8, 32));
    let json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(d.0.join("a.json")).unwrap()).unwrap();
    assert_eq!(json["frames"][0]["ms"], 120);
    assert_eq!(json["frames"][2]["ms"], 200);
    assert_eq!(json["tags"][0]["direction"], "pingpong");
}

#[test]
fn pixel_art_blend_dan_piksel_yatim() {
    // merah dikali hijau jadi hitam; satu titik sendirian dilaporkan
    let l = bangun::cek(
        "a",
        "art a size=8\nrect color=#ff0000 at=0,0 size=2,2\nlayer b blend=multiply\nrect color=#00ff00 at=0,0 size=2,2\npixel color=#00ff00 p=6,6\n",
    )
    .unwrap();
    assert!(l.ringkas.contains("2 warna"), "{}", l.ringkas);
    assert!(
        l.peringatan[0].starts_with("1 piksel"),
        "{:?}",
        l.peringatan
    );
}

#[test]
fn pixel_art_yang_ditolak() {
    ditolak(
        "art a\npalette colors=#000000 strict=1\nrect color=#ffffff\n",
        &["baris 3", "tidak ada di palet"],
    );
    ditolak(
        "art a smooth=1\npalette colors=#000000 strict=1\nrect color=#000000\n",
        &["palet ketat"],
    );
    ditolak(
        "art a\nrect color=#000000\ntag t frames=1,2\n",
        &["hanya punya 1"],
    );
    ditolak(
        "art a\nlayer x\nlayer x\nrect color=#000000\n",
        &["sudah dipakai"],
    );
    ditolak(
        "art a size=512 frames=32\nlayer a\nrect color=#000000\nlayer b\nrect color=#000000\n",
        &["terlalu berat"],
    );
}

fn piksel(p: &std::path::Path) -> Vec<u8> {
    let f = std::io::BufReader::new(std::fs::File::open(p).unwrap());
    let mut r = png::Decoder::new(f).read_info().unwrap();
    let mut o = vec![0; r.output_buffer_size().unwrap()];
    r.next_frame(&mut o).unwrap();
    o
}

/// `asli.tangan.aseprite` (indexed, dengan tilemap) dan `asli.png` ditulis oleh kode Aseprite sendiri
#[test]
fn lukisan_dari_aseprite_asli() {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let d = Folder::baru("asli");
    let resep = "art a size=32\nlayer Layer_1 file=asli.tangan.aseprite\n";
    bangun::bangun_dari("a", resep, &d.0, &data).unwrap();
    assert_eq!(piksel(&d.0.join("a.png")), piksel(&data.join("asli.png")));

    let ubin = "art b size=32\nlayer GroundTiles file=asli.tangan.aseprite\n";
    bangun::bangun_dari("b", ubin, &d.0, &data).unwrap();
    let p = piksel(&d.0.join("b.png"));
    let pekat: Vec<usize> = (0..32 * 32).filter(|i| p[i * 4 + 3] > 0).collect();
    assert_eq!(pekat.len(), 64, "satu ubin 8x8");
    assert!(pekat.iter().all(|i| i % 32 < 8 && i / 32 < 8));
}

#[test]
fn lukisan_yang_ditolak() {
    for f in [
        "../x.tangan.aseprite",
        "C:/x.tangan.aseprite",
        "x.aseprite",
        "x.png",
    ] {
        ditolak(&format!("art a\nlayer x file={f}\n"), &["harus berbentuk"]);
    }
    ditolak(
        "art a\nlayer x file=tidak_ada.tangan.aseprite\n",
        &["tidak ada"],
    );
    ditolak(
        "art a\nlayer x file=x.tangan.aseprite\nrect color=#000000\n",
        &["baris 3", "layer lain"],
    );
    ditolak(
        "art a frames=3 ms=100,200\nrect color=#000000\n",
        &["ms berisi 2"],
    );
}
