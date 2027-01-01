//! Fitur dari dua cabang yang dipakai bersama: dua cara sfx, game.dna, dan resep campuran.
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use uniblend::bangun;
use uniblend::studio::Studio;

struct Folder(PathBuf);
impl Folder {
    fn baru(n: &str) -> Self {
        let p = std::env::temp_dir().join(format!("uniblend-gabung-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        Folder(p)
    }
    fn baca(&self, n: &str) -> Vec<u8> {
        std::fs::read(self.0.join(n)).unwrap()
    }
    fn tulis(&self, n: &str, isi: &str) {
        std::fs::write(self.0.join(n), isi).unwrap()
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn ok(resep: &str) -> bangun::Laporan {
    bangun::cek("uji", resep).unwrap_or_else(|e| panic!("{resep}\n{e}"))
}
fn ditolak(resep: &str, harus: &[&str]) {
    let e = bangun::cek("uji", resep).expect_err(resep);
    for h in harus {
        assert!(e.contains(h), "{resep}\npesan: {e}\nharus berisi: {h}")
    }
    assert!(!e.contains("di dalam UniBlend"), "panik: {resep}");
}
fn gltf(d: &[u8]) -> Value {
    let n = u32::from_le_bytes(d[12..16].try_into().unwrap()) as usize;
    serde_json::from_slice(&d[20..20 + n]).unwrap()
}
fn simpul<'a>(g: &'a Value, nama: &str) -> (usize, &'a Value) {
    g["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .find(|(_, n)| n["name"] == nama)
        .unwrap_or_else(|| panic!("tidak ada node {nama}"))
}

#[test]
fn dua_cara_menulis_sfx() {
    let satu = ok("sfx tebas kind=slash pitch=1.2 duration=.22 seed=11\n");
    assert!(
        satu.ringkas.contains("slash: 0.22 detik"),
        "{}",
        satu.ringkas
    );
    assert!(
        ok("sfx e\ntone freq=200,800 time=.25\n")
            .ringkas
            .contains("0.25 detik")
    );
    assert!(ok("efek e jenis=hit durasi=.3\n").ringkas.contains("hit"));
    ditolak(
        "sfx e kind=hit\ntone freq=200\n",
        &["baris 2", "tone", "kind="],
    );
    ditolak("sfx e pitch=2\ntone freq=200\n", &["baris 1", "kind="]);
    ditolak(
        "sfx e kind=hit\nsfx f kind=dash\n",
        &["baris 2", "satu sfx"],
    );
    ditolak("sfx e kind=hitt\n", &["yang ada: slash, hit"]);
    ditolak("sfx e kind=hit duraton=1\n", &["duration"]);
}

const CAMPURAN: &str = "\
mat bata #a0523d tex=brick wear=.4
mat besi #8899aa emissive=#102030
extrude dinding bata p=0,0;3,0;3,2;1.5,2.6;0,2 depth=.3 fracture=5 seed=3
pipe pipa besi path=0,0,1;0,1,1;1,1,1 radius=.08 smooth=4
blob batu bata pieces=0,.3,0,.3;.3,.3,0,.2 blend=.1 on=pipa.top symmetry=x
loft rok besi p=.5,.5,0;.3,.3,1 thick=.04 jagged=.1 teeth=5 at=3,0,2
sculpt bola besi p=0,.5,0,.4 cut=0,.5,.4,.25 at=-3,0,0 collider=mesh
hinge poros at=0,0,1 axis=y parts=pipa
hinge ujung at=0,1,1 axis=x parts=batu parent=poros
anim putar hinge=poros ease=out 0:0 1:90
anim putar hinge=ujung type=move ease=inout 0:0 1:.5
sprite putar frames=4 size=48
";

#[test]
fn resep_campuran_jadi_dan_selalu_sama() {
    let (a, b) = (Folder::baru("campur-a"), Folder::baru("campur-b"));
    let l = bangun::bangun("campur", CAMPURAN, &a.0).unwrap();
    bangun::bangun("campur", CAMPURAN, &b.0).unwrap();
    for f in &l.file {
        assert!(a.baca(f) == b.baca(f), "{f} berbeda")
    }
    for f in [
        "campur_putar.png",
        "campur_putar_normal.png",
        "campur_putar.json",
    ] {
        assert!(l.file.iter().any(|x| x == f), "{f} tidak ada: {:?}", l.file)
    }
    let g = gltf(&a.baca("campur.glb"));
    simpul(&g, "dinding_p0");
    simpul(&g, "badan-col");
    assert!(g["materials"][0]["normalTexture"].is_object());
    // ease dan type=move berlaku bersama, di satu klip
    assert_eq!(g["animations"].as_array().unwrap().len(), 1);
    let c = &g["animations"][0]["channels"];
    assert_eq!(c[0]["target"]["path"], "rotation");
    assert_eq!(c[1]["target"]["path"], "translation");
    let s = g["animations"][0]["samplers"][1]["output"]
        .as_u64()
        .unwrap() as usize;
    assert_eq!(g["accessors"][s]["count"], 9);
    // tiap warna titik berpasangan dengan satu titik, juga di LOD
    for f in ["campur.glb", "campur_lod2.glb"] {
        let g = gltf(&a.baca(f));
        for p in g["meshes"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|m| m["primitives"].as_array().unwrap())
        {
            let akses = |n: &str| &g["accessors"][p["attributes"][n].as_u64().unwrap() as usize];
            let c = akses("COLOR_0");
            assert_eq!(c["count"], akses("POSITION")["count"]);
            let v = &g["bufferViews"][c["bufferView"].as_u64().unwrap() as usize];
            assert_eq!(v["byteLength"], c["count"].as_u64().unwrap() * 12, "{f}");
        }
    }
}

#[test]
fn engsel_anak_ikut_induk_juga_di_gerak_geser_dan_sprite() {
    let dasar = "mat a #ff0000\nmat b #0000ff\nbox x a size=.2,.2,.2\nbox y b size=.2,.2,.2 at=1,0,0\nhinge i at=0,0,0 axis=z parts=x\nhinge j at=1,0,0 axis=y parts=y parent=i\n";
    let d = Folder::baru("induk");
    let r = format!("{dasar}anim g hinge=j type=move 0:0 1:.5\n");
    bangun::bangun("m", &r, &d.0).unwrap();
    let glb = d.baca("m.glb");
    let g = gltf(&glb);
    let (j, n) = simpul(&g, "j");
    assert_eq!(n["translation"], json!([1.0, 0.0, 0.0]));
    assert!(
        simpul(&g, "i").1["children"]
            .as_array()
            .unwrap()
            .contains(&json!(j))
    );
    // kunci pertama type=move sama dengan letak diam terhadap induk
    let o = g["animations"][0]["samplers"][0]["output"]
        .as_u64()
        .unwrap() as usize;
    let v = &g["bufferViews"][g["accessors"][o]["bufferView"].as_u64().unwrap() as usize];
    let awal = 28
        + u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize
        + v["byteOffset"].as_u64().unwrap() as usize;
    let x = f32::from_le_bytes(glb[awal..awal + 4].try_into().unwrap());
    assert_eq!(x, 1.0);

    // induk berputar 90 derajat: di sprite, kotak biru pindah dari samping ke atas kotak merah
    let r = format!("{dasar}anim g hinge=i 0:0 1:90\nsprite g frames=2 size=64 camera=0,0\n");
    bangun::bangun("s", &r, &d.0).unwrap();
    let mut p = png::Decoder::new(std::io::Cursor::new(d.baca("s_g.png")))
        .read_info()
        .unwrap();
    let mut px = vec![0; p.output_buffer_size().unwrap()];
    p.next_frame(&mut px).unwrap();
    let biru = |f: usize| {
        let l: Vec<(usize, usize)> = (0..64 * 64)
            .map(|i| (i % 64, i / 64))
            .filter(|(x, y)| {
                let o = (y * 128 + f * 64 + x) * 4;
                px[o + 3] > 0 && px[o + 2] > px[o].saturating_add(60)
            })
            .collect();
        let n = l.len();
        assert!(n > 0, "kotak biru hilang di frame {f}");
        (
            l.iter().map(|p| p.0).sum::<usize>() / n,
            l.iter().map(|p| p.1).sum::<usize>() / n,
        )
    };
    let (a, b) = (biru(0), biru(1));
    assert!(a.0 > b.0 + 15 && a.1 > b.1 + 15, "{a:?} -> {b:?}");
}

#[test]
fn rotate_dan_rot_hanya_beda_urutan_sumbu() {
    let ukuran = |k: &str| {
        let r = ok(&format!("mat a #ffffff\nbox b a size=1,2,3 {k}\n")).ringkas;
        r.split(" m,").next().unwrap().to_string()
    };
    for s in ["90,0,0", "0,90,0", "0,0,90"] {
        assert_eq!(ukuran(&format!("rotate={s}")), ukuran(&format!("rot={s}")));
    }
    // x dulu: 1,2,3 -> 1,3,2 -> (y) 2,3,1. y dulu: 3,2,1 -> (x) 3,1,2
    assert!(ukuran("rotate=90,90,0").contains("2.00x3.00x1.00"));
    assert!(ukuran("rot=90,90,0").contains("3.00x1.00x2.00"));
    ditolak(
        "mat a #ffffff\nbox b a size=1,1,1 rot=1,0,0 rotate=1,0,0\n",
        &["baris 2", "salah satu"],
    );
}

#[test]
fn kunci_baru_diperiksa_tabel() {
    let b = "mat a #ffffff\nbox b a size=1,1,1\n";
    for (r, h) in [
        ("box c a size=1,1,1 on=b.topp", "'top'"),
        ("box c a size=1,1,1 on=b", "bagian.sisi"),
        ("box c a size=1,1,1 on=z.top", "'z' tidak ada"),
        ("box c a size=1,1,1 fracture=999", "di luar batas"),
        ("box c a size=1,1,1 symetry=x", "symmetry"),
        ("box c a size=1,1,1 symmetry=y", "yang ada"),
        ("sculpt c a p=0,0,0,1e300", "di luar batas"),
        ("sculpt c a p=0,0,0", "bola"),
        ("loft c a p=1,1,0", "2 sampai 64"),
        ("loft c a p=nan,1,0;1,1,1", "di luar batas"),
        ("box c a size=1,1,1 fracture=3\ncut c size=.1,.1,.1", "c_p0"),
        ("box c a size=1,1,1 x=1,2 n=1000 symmetry=xz", "salinan"),
        (
            "lathe c a p=1,0;1,1;1,2;.5,3;0,4 seg=256 n=100 fracture=24",
            "fracture terlalu berat",
        ),
    ] {
        ditolak(&format!("{b}{r}\n"), &["baris", h])
    }
    ditolak(
        &format!("{b}{}", "sculpt c a p=0,0,0,1\n".repeat(17)),
        &["paling banyak 16"],
    );
    ditolak(
        &format!("{b}{}", "box c a size=1,1,1 fracture=24\n".repeat(11)),
        &["paling banyak 256"],
    );
    ditolak(
        &format!("{}{b}", "mat t #ffffff tex=wood\n".repeat(33)),
        &["paling banyak 32"],
    );
    for (r, h) in [
        ("oval a at=0,0 r=1,1", "warna"),
        ("poly a #ffffff p=0,0;1,1", "3 sampai 128"),
        ("poly a #ffffff p=0,0;1,1;1e9,0", "di luar batas"),
        ("ovl a #ffffff at=0,0 r=1,1", "'oval'"),
        ("", "belum punya bentuk"),
    ] {
        ditolak(&format!("cel2d c size=32 frames=1\n{r}\n"), &[h])
    }
    ditolak(
        &format!(
            "cel2d c size=512 frames=32\n{}",
            "oval a #ffffff at=50,50 r=9,9\n".repeat(50)
        ),
        &["terlalu berat"],
    );
    ditolak("vfx a style=burst colr=#ffffff\n", &["color"]);
}

#[test]
fn hanya_art_yang_punya_frames() {
    let v = ok("vfx a style=fire frames=6 size=32\n");
    assert_eq!((v.frames, v.frame_lembar), (0, 6));
    let c = ok("cel2d a size=32 frames=3\noval b #ffffff at=50,50 r=20,20\n");
    assert_eq!((c.frames, c.frame_lembar), (0, 3));
    let a = ok("art a size=8 frames=2\nrect color=#ffffff\n");
    assert_eq!((a.frames, a.frame_lembar), (2, 0));
}

/// potongan acak dari resep yang benar: boleh ditolak, tidak boleh panik
#[test]
fn resep_rusak_dengan_perintah_baru_tidak_membuat_panik() {
    let cel = "cel2d c size=32 frames=2\noval a #ffffff at=50,50 r=9,9 rot=20 vis=0,1\ncapsule b #ffffff p=1,2,3,4 r=5,6\npoly d #ffffff p=0,0;50,0;50,50 wave=3,0\nslash e #ffffff at=50,50 r=30,20 arc=-60,60\n";
    let dasar = [
        CAMPURAN,
        cel,
        "vfx a style=aura frames=3 size=16 seed=5\n",
        "sfx s kind=dash duration=.1 pitch=2\n",
        "song bpm=200 humanize=.5 stems=yes\nchords 1\ndrum k.h.\n",
    ];
    let kata = [
        "",
        "0",
        "-1",
        "a",
        "=",
        ",",
        ";",
        "#",
        "$x",
        "n=0",
        "seg=1",
        "p=0,0,0;0,0,0",
        "at=100,0,0",
        "on=pipa.top",
        "symmetry=xz",
        "fracture=2",
        "parent=ujung",
        "0:0",
    ];
    let mut acak = 777u64;
    let mut a = |n: usize| {
        acak ^= acak << 13;
        acak ^= acak >> 7;
        acak ^= acak << 17;
        (acak % n as u64) as usize
    };
    for r in dasar {
        for _ in 0..60 {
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
fn game_dna_lewat_mcp() {
    let d = Folder::baru("dna-mcp");
    d.tulis("game.dna", "palette cat=#3366aa\n");
    let resep = "mat k $cat\nbox b k size=1,1,1\n";
    let pesan: String = [
        ("buat", json!({"nama":"k","resep":resep})),
        ("ubah", json!({"nama":"k","ganti":["b.size=2,1,1"]})),
        ("lihat", json!({"nama":"k"})),
        ("lihat", json!({"nama":"k","gambar":true,"dari":"grid"})),
        ("ekspor", json!({"nama":["k"],"ke":"keluar"})),
    ]
    .into_iter()
    .map(|(n, a)| {
        json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":n,"arguments":a}})
            .to_string()
            + "\n"
    })
    .collect();
    let mut o = vec![];
    uniblend::mcp::Server::baru(&d.0, None)
        .unwrap()
        .jalan(pesan.as_bytes(), &mut o)
        .unwrap();
    let o = String::from_utf8(o).unwrap();
    assert!(o.lines().count() == 5 && !o.contains("isError"), "{o}");
    assert_eq!(
        String::from_utf8(d.baca("k.resep")).unwrap(),
        "mat k $cat\nbox b k size=2,1,1\n"
    );
    assert!(d.baca("k.glb") == d.baca("keluar/k.glb"));
}

fn minta(port: u16, metode: &str, jalur: &str, v: Value) -> (u16, Value) {
    let badan = v.to_string();
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(
        s,
        "{metode} {jalur} HTTP/1.1\r\nHost: localhost:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{badan}",
        badan.len()
    )
    .unwrap();
    let mut o = String::new();
    s.read_to_string(&mut o).unwrap();
    let isi = o.split_once("\r\n\r\n").unwrap().1;
    (
        o[9..12].parse().unwrap(),
        serde_json::from_str(isi).unwrap(),
    )
}
fn studio(d: &Path) -> u16 {
    let s = Studio::baru(d, 0).unwrap();
    let p = s.alamat().port();
    std::thread::spawn(move || s.jalan());
    p
}

#[test]
fn game_dna_di_editor_tidak_menghapus_variabel() {
    let d = Folder::baru("dna");
    let dna = "palette accent=#FF0000 ramp=#00ff00,#0000ff\nukuran w=8 f=2 o=.5\n";
    d.tulis("game.dna", dna);
    let p = studio(&d.0);
    let resep = "art a size=$w frames=$f outline=$accent\npalette colors=$accent,$ramp\nlayer badan opacity=$o # $accent utama\nrect color=$accent at=1,1 size=3,3 frames=$f\n";
    let (_, r) = minta(p, "POST", "/api/build", json!({"name":"a","recipe":resep}));
    assert!(r["ok"] == json!(true) && r["kind"] == "art", "{r}");
    assert_eq!((&r["frames"], &r["sheetFrames"]), (&json!(2), &json!(0)));
    assert_eq!(d.baca("a.resep"), resep.as_bytes());

    let (_, mut e) = minta(p, "GET", "/api/art?name=a", Value::Null);
    assert_eq!(e["recipe"], resep);
    assert_eq!(e["width"], 8);
    assert_eq!(e["palette"], json!(["#ff0000", "#00ff00", "#0000ff"]));
    e["name"] = json!("a");
    e["source"] = e["recipe"].clone();
    e["frameMap"] = json!([0, 1]);
    e["layers"][0]["from"] = json!("badan");

    // disimpan tanpa perubahan: resep persis sama
    let (st, r) = minta(p, "POST", "/api/art", e.clone());
    assert_eq!((st, &r["recipe"]), (200, &json!(resep)), "{r}");
    assert_eq!(d.baca("a.resep"), resep.as_bytes());

    // warna ditambah, layer digambar, waktu diubah: hanya itu yang ditulis
    e["version"] = r["version"].clone();
    e["palette"] = json!(["#ff0000", "#ffffff", "#00ff00", "#0000ff"]);
    e["layers"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name":"poles","cels":[null, null]}));
    e["ms"] = json!([80, 80]);
    let (st, r) = minta(p, "POST", "/api/art", e.clone());
    assert_eq!(st, 200, "{r}");
    let harus = resep
        .replace("outline=$accent", "outline=$accent ms=80")
        .replace("$accent,$ramp", "$accent,#ffffff,$ramp")
        + "layer poles file=a.tangan.aseprite\n";
    assert_eq!(r["recipe"], harus);

    // game.dna berubah: versi ikut berubah, simpanan dari editor lama ditolak
    let (_, v1) = minta(p, "GET", "/api/version?name=a", Value::Null);
    assert_eq!(v1, r["version"]);
    d.tulis("game.dna", &dna.replace("FF0000", "00FFFF"));
    let (_, v2) = minta(p, "GET", "/api/version?name=a", Value::Null);
    assert_ne!(v1, v2);
    e["version"] = v1;
    assert_eq!(minta(p, "POST", "/api/art", e).0, 409);

    let (_, r) = minta(
        p,
        "POST",
        "/api/build",
        json!({"name":"v","recipe":"vfx v color=$accent frames=4 size=32\n"}),
    );
    assert_eq!(
        (&r["kind"], &r["frames"], &r["sheetFrames"]),
        (&json!("vfx"), &json!(0), &json!(4))
    );
    let (_, r) = minta(
        p,
        "POST",
        "/api/build",
        json!({"name":"s","recipe":"sfx s kind=hitt\n"}),
    );
    assert_eq!((&r["ok"], &r["kind"]), (&json!(false), &json!("sfx")));
}

#[test]
fn game_dna_di_semua_perintah_cli() {
    let d = Folder::baru("dna-cli");
    d.tulis("game.dna", "palette cat=#3366aa\nsurface s=.5\n");
    let resep = "mat k $cat roughness=$s # $cat\nbox b k size=1,1,1\n";
    d.tulis("x.resep", resep);
    let jalan = |folder: &Path, a: &[&str]| {
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_uniblend"))
            .current_dir(folder)
            .args(a)
            .output()
            .unwrap();
        let e = String::from_utf8_lossy(&o.stderr).into_owned();
        (o.status.success(), e)
    };
    for a in [
        &["cek", "x.resep"][..],
        &["buat", "x.resep", "--ke", "hasil"],
        &["lihat", "x.resep", "--png", "x.png", "--dari", "grid"],
        &["ubah", "x.resep", "b.size=2,1,1"],
    ] {
        let (ok, e) = jalan(&d.0, a);
        assert!(ok, "{a:?}: {e}");
    }
    assert!(d.0.join("hasil/x.glb").exists());
    assert_eq!(
        String::from_utf8(d.baca("x.resep")).unwrap(),
        resep.replace("size=1,1,1", "size=2,1,1")
    );
    // folder resep di bawah folder proyek memakai game.dna yang sama
    std::fs::create_dir(d.0.join("aset")).unwrap();
    d.tulis("aset/y.resep", resep);
    let (ok, e) = jalan(&d.0.join("aset"), &["cek", "y.resep"]);
    assert!(ok, "{e}");
    d.tulis("x.resep", "mat k $caat\nbox b k size=1,1,1\n");
    let (ok, e) = jalan(&d.0, &["cek", "x.resep"]);
    assert!(!ok && e.contains("baris 1") && e.contains("'cat'"), "{e}");
    ditolak("mat k $cat\n", &["butuh file game.dna"]);
}
