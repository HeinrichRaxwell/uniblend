//! Benda 3D di gambar 2D (`render=`): tautannya, pikselnya, dan jalannya lewat studio.
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use uniblend::bangun::{self, CONTOH};
use uniblend::proyek::Proyek;
use uniblend::studio::Studio;

struct Folder(PathBuf);
impl Folder {
    /// folder proyek berisi contoh-contoh ini
    fn baru(n: &str, contoh: &[&str]) -> Self {
        let p = std::env::temp_dir().join(format!("uniblend-cetak-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        let f = Folder(p);
        contoh.iter().for_each(|c| f.tulis(c, isi_contoh(c)));
        f
    }
    fn tulis(&self, n: &str, isi: &str) {
        std::fs::write(self.0.join(format!("{n}.resep")), isi).unwrap()
    }
    fn file(&self, f: &str) -> Vec<u8> {
        std::fs::read(self.0.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"))
    }
    fn teks(&self, f: &str) -> String {
        String::from_utf8(self.file(f)).unwrap()
    }
    /// bangun resep dan kembalikan (lebar lembar, tinggi, piksel RGBA)
    fn gambar(&self, resep: &str) -> (usize, usize, Vec<u8>) {
        bangun::bangun_dari("uji", resep, &self.0, &self.0)
            .unwrap_or_else(|e| panic!("{e}\n{resep}"));
        png(&self.file("uji.png"))
    }
    fn ditolak(&self, resep: &str, harus: &[&str]) {
        let e = bangun::cek_dari("uji", resep, &self.0).expect_err(resep);
        for h in harus {
            assert!(e.contains(h), "{resep}\npesan: {e}\nharus berisi: {h}")
        }
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn isi_contoh(n: &str) -> &'static str {
    CONTOH.iter().find(|c| c.0 == n).unwrap().2
}
fn png(d: &[u8]) -> (usize, usize, Vec<u8>) {
    let mut r = png::Decoder::new(std::io::Cursor::new(d))
        .read_info()
        .unwrap();
    let mut px = vec![0; r.output_buffer_size().unwrap()];
    let i = r.next_frame(&mut px).unwrap();
    (i.width as usize, i.height as usize, px)
}

#[test]
fn bagian_terpisah_ditumpuk_sama_persis_dengan_utuh() {
    let f = Folder::baru("bagian", &["peti", "robot"]);
    for (aset, bagian, klip) in [
        ("peti", "poros", "buka"),
        ("robot", "bahu_kiri,mata", "jalan"),
    ] {
        for (sisi, pandang) in [(24, "three"), (40, "iso"), (64, "top")] {
            let a = format!("art a size={sisi} frames=4\n");
            let l = format!("render={aset} clip={klip} view={pandang}");
            let utuh = f.gambar(&format!("{a}layer x {l}\n"));
            let dua = f.gambar(&format!(
                "{a}layer badan {l} part=-{bagian}\nlayer lepas {l} part={bagian}\n"
            ));
            assert!(utuh == dua, "{aset} {sisi} {pandang}");
            let satu = f.gambar(&format!("{a}layer lepas {l} part={bagian}\n"));
            assert!(satu != utuh && satu.2.iter().any(|v| *v > 0));
        }
    }
}

#[test]
fn benda_simetris_bersiluet_simetris_dan_tidak_bergoyang() {
    let f = Folder::baru("simetri", &["peti", "robot", "tong", "pedang"]);
    for aset in ["peti", "robot", "tong", "pedang"] {
        for pandang in ["front", "top"] {
            for n in [24, 32, 48, 64] {
                let (w, h, px) = f.gambar(&format!(
                    "art a size={n}\nlayer x render={aset} view={pandang}\n"
                ));
                let isi = |x: usize, y: usize| px[(y * w + x) * 4 + 3];
                for y in 0..h {
                    for x in 0..w / 2 {
                        assert_eq!(
                            isi(x, y),
                            isi(w - 1 - x, y),
                            "{aset} {pandang} {n}: {x},{y}"
                        )
                    }
                }
            }
        }
    }
    // badan peti diam, jadi sepertiga bawahnya sama di semua frame
    let (w, h, px) = f.gambar("art a size=48 frames=6\nlayer x render=peti clip=buka view=front\n");
    for y in h * 3 / 4..h {
        for x in 0..48 {
            let di = |f: usize| &px[(y * w + f * 48 + x) * 4..][..4];
            assert!((1..6).all(|g| di(g) == di(0)), "{x},{y}")
        }
    }
}

#[test]
fn kesalahan_disebut_dengan_jelas() {
    let f = Folder::baru("salah", &["peti", "tong", "hati"]);
    f.tulis("rusak", "mat a #ffffff\nbox b c size=1,1,1\n");
    let r = |s: &str| format!("art a size=32 frames=4\nlayer x {s}\ntag satu frames=1,2\n");
    for (s, harus) in [
        ("render=patung", &["'x'", "'patung' tidak ada"][..]),
        ("render=hati", &["berjenis art", "hanya untuk benda 3D"]),
        ("render=uji", &["'uji' tidak ada"]),
        ("render=../peti", &["tidak sah"]),
        ("render=rusak", &["benda 'rusak'", "baris 2"]),
        ("render=peti clip=buk", &["'buk' tidak ada", "buka"]),
        ("render=tong clip=x", &["belum punya gerakan"]),
        ("render=peti clip=buka@dua", &["tag 'dua'"]),
        ("render=peti part=tutop", &["'tutop'", "'tutup'"]),
        ("render=peti view=miring", &["iso", "putar,tunduk"]),
        ("render=peti file=uji.tangan.aseprite", &["salah satu"]),
        ("view=iso", &["hanya untuk layer dengan render="]),
        (
            "render=peti\nrect color=#ff0000 size=2,2",
            &["benda 3D", "layer lain"],
        ),
    ] {
        f.ditolak(&r(s), harus)
    }
}

#[test]
fn palet_ketat_dipatuhi() {
    let f = Folder::baru("palet", &["peti"]);
    let palet = ["1d1b2a", "5c4033", "a8713f", "e8b04a", "8296b4"];
    let (.., px) = f.gambar(&format!(
        "art a size=40 frames=3\npalette colors=#{} strict=1\nlayer x render=peti clip=buka view=iso\n",
        palet.join(",#")
    ));
    for p in px.chunks(4).filter(|p| p[3] > 0) {
        let c = format!("{:02x}{:02x}{:02x}", p[0], p[1], p[2]);
        assert!(p[3] == 255 && palet.contains(&c.as_str()), "{c}")
    }
}

#[test]
fn arah_hadap_jadi_tag_dan_klip_mengikuti_tag() {
    let f = Folder::baru("arah", &["robot", "peti"]);
    f.gambar("art a size=24 frames=32\nlayer x render=robot clip=jalan view=iso turn=8\n");
    let k: Value = serde_json::from_slice(&f.file("uji.json")).unwrap();
    let tag = |i: usize| {
        let t = &k["tags"][i];
        (
            t["name"].as_str().unwrap(),
            t["from"].as_u64().unwrap(),
            t["to"].as_u64().unwrap(),
        )
    };
    assert_eq!(k["tags"].as_array().unwrap().len(), 8);
    assert_eq!(tag(0), ("jalan_barat_daya", 0, 3));
    assert_eq!(tag(1), ("jalan_selatan", 4, 7));
    assert_eq!(tag(3), ("jalan_timur", 12, 15));

    // klip di satu tag; frame lain memakai pose diam, dan detik tertentu membekukan pose
    let (w, h, px) = f.gambar(
        "art a size=32 frames=5\nlayer x render=peti clip=buka@buka view=front\ntag diam frames=1,2\ntag buka frames=3,5\n",
    );
    let satu = |f: usize| -> Vec<u8> {
        (0..h)
            .flat_map(|y| px[(y * w + f * 32) * 4..][..32 * 4].to_vec())
            .collect()
    };
    assert!(satu(0) == satu(1) && satu(1) == satu(2) && satu(2) != satu(4));
    let diam = f.gambar("art a size=32\nlayer x render=peti view=front scale=18 at=16,28\n");
    let beku = "art a size=32\nlayer x render=peti view=front scale=18 at=16,28 clip=buka,0.62\n";
    assert!(f.gambar(beku) != diam);
}

#[test]
fn bayangan_dan_normal_map_mengikuti_piksel_akhir() {
    let f = Folder::baru("normal", &["peti", "hati"]);
    let (w, h, px) = f.gambar(
        "art a size=48\nlayer b render=peti shadow=1 opacity=0.35\nlayer x render=peti\nlayer cat\nrect color=#ff0000 at=20,30 size=3,3\n",
    );
    let (nw, nh, n) = png(&f.file("uji_normal.png"));
    assert_eq!((w, h), (nw, nh));
    for (p, n) in px.chunks(4).zip(n.chunks(4)) {
        assert_eq!(p[3] > 0, n[3] > 0)
    }
    // cat di atas benda memakai arah permukaan di bawahnya, bukan datar ke kamera
    let di = (31 * w + 21) * 4;
    assert_eq!(&px[di..di + 3], &[255, 0, 0]);
    assert_ne!(&n[di..di + 3], &[128, 128, 255]);
    assert!(px.chunks(4).any(|p| p[3] == 89), "bayangan tembus pandang");
    // gambar biasa tidak mendapat file baru
    let l = bangun::bangun("hati", isi_contoh("hati"), &f.0).unwrap();
    assert!(!l.file.iter().any(|f| f.contains("normal")), "{:?}", l.file);
}

#[test]
fn benda_berubah_gambar_ikut_dan_namanya_boleh_diganti() {
    let f = Folder::baru("taut", &["peti", "padang"]);
    let p = Proyek::buka(&f.0).unwrap();
    p.simpan(
        "s",
        "art s size=32\nlayer x render=peti # benda\nlayer y\npixel color=#ff00ff p=3,3\n",
    )
    .unwrap();
    let lama = f.file("s.png");
    // menyimpan bendanya membuat ulang PNG gambar yang menautnya; lukisan di atasnya tetap
    p.simpan("peti", &isi_contoh("peti").replace("#8f5a2e", "#3f8a4e"))
        .unwrap();
    let baru = f.file("s.png");
    assert!(lama != baru);
    let (w, _, px) = png(&baru);
    assert_eq!(&px[(3 * w + 3) * 4..][..4], &[255, 0, 255, 255]);

    assert_eq!(p.dipakai_oleh("peti"), ["s"]);
    p.ganti_nama("peti", "kotak").unwrap();
    assert!(f.teks("s.resep").contains("layer x render=kotak # benda\n"));
    p.ganti_nama("s", "t").unwrap();
    assert!(f.file("t.png") == baru);
    p.gandakan("t", "u").unwrap();
    assert!(f.teks("u.resep").contains("render=kotak"));
}

// ---------------------------------------------------------------- lewat studio

fn minta(port: u16, kepala: &str, badan: &[u8]) -> (u16, Vec<u8>) {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(s, "{kepala}\r\nContent-Length: {}\r\n\r\n", badan.len()).unwrap();
    s.write_all(badan).unwrap();
    let mut o = vec![];
    s.read_to_end(&mut o).unwrap();
    let i = o.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
    let status = String::from_utf8_lossy(&o[9..12]).parse().unwrap();
    (status, o[i + 4..].to_vec())
}
fn ambil(p: u16, j: &str) -> (u16, Vec<u8>) {
    minta(p, &format!("GET {j} HTTP/1.1\r\nHost: 127.0.0.1:{p}"), b"")
}
fn kirim(p: u16, j: &str, v: Value) -> (u16, Value) {
    let k = format!("POST {j} HTTP/1.1\r\nHost: localhost:{p}\r\nContent-Type: application/json");
    let (s, b) = minta(p, &k, v.to_string().as_bytes());
    (s, serde_json::from_slice(&b).unwrap())
}
fn studio(d: &Path) -> u16 {
    let s = Studio::baru(d, 0).unwrap();
    let p = s.alamat().port();
    std::thread::spawn(move || s.jalan());
    p
}
fn json_dari(p: u16, j: &str) -> Value {
    serde_json::from_slice(&ambil(p, j).1).unwrap()
}
/// dokumen seperti yang dikirim editor
fn dokumen(p: u16, nama: &str) -> Value {
    let mut d = json_dari(p, &format!("/api/art?name={nama}"));
    d["name"] = json!(nama);
    d["source"] = d["recipe"].take();
    d["frameMap"] = (0..d["ms"].as_array().unwrap().len()).collect();
    for l in d["layers"].as_array_mut().unwrap() {
        if l["hand"] == json!(false) {
            l["from"] = l["name"].clone();
            l["cels"] = Value::Null
        }
    }
    d
}

#[test]
fn dialog_membuat_aset_tertaut_yang_disimpan_sama_persis() {
    let f = Folder::baru("studio", &["peti"]);
    let p = studio(&f.0);
    let minta = json!({"asset":"peti","view":"iso","width":32,"height":32,"clip":"buka","frames":4,"shadow":true});
    let mut coba = minta.clone();
    coba["preview"] = json!(true);
    let (st, lihat) = kirim(p, "/api/sprite", coba);
    assert_eq!(st, 200, "{lihat}");
    assert!(!f.0.join("sprite.resep").exists());

    let mut baru = minta.clone();
    baru["name"] = json!("peti_2d");
    let (st, r) = kirim(p, "/api/sprite", baru.clone());
    assert_eq!(st, 200, "{r}");
    assert_eq!(kirim(p, "/api/sprite", baru).0, 422, "nama sudah dipakai");
    let d = json_dari(p, "/api/art?name=peti_2d");
    for i in 0..2 {
        assert_eq!(d["layers"][i]["cels"], lihat["layers"][i]["cels"])
    }
    assert_eq!(d["layers"][1]["render"]["render"], "peti");
    assert_eq!(d["layers"][2]["hand"], true);

    // menyimpan tanpa perubahan tidak menyentuh satu byte pun
    let (resep, gambar) = (f.file("peti_2d.resep"), f.file("peti_2d.png"));
    let (st, r) = kirim(p, "/api/art", dokumen(p, "peti_2d"));
    assert_eq!(st, 200, "{r}");
    assert!(f.file("peti_2d.resep") == resep && f.file("peti_2d.png") == gambar);

    // pandangan diganti: cel dari /api/render sama dengan yang dihitung saat disimpan
    let mut d = dokumen(p, "peti_2d");
    for i in 0..2 {
        d["layers"][i]["render"]["view"] = json!("top");
    }
    let (st, r) = kirim(
        p,
        "/api/render",
        json!({"width":32,"height":32,"frames":4,"tags":[],"fit":true,"layers":[d["layers"][0], d["layers"][1]]}),
    );
    assert_eq!(st, 200, "{r}");
    for i in 0..2 {
        for k in ["scale", "at"] {
            d["layers"][i]["render"][k] = r["layers"][i][k].clone()
        }
    }
    let (st, s) = kirim(p, "/api/art", d);
    assert_eq!(st, 200, "{s}");
    let d = json_dari(p, "/api/art?name=peti_2d");
    for i in 0..2 {
        assert_eq!(d["layers"][i]["cels"], r["layers"][i]["cels"]);
        assert_eq!(d["layers"][i]["stamp"], r["layers"][i]["stamp"])
    }

    // versi berubah kalau bendanya berubah, jadi editor yang terbuka memuat ulang
    let versi = || json_dari(p, "/api/version?name=peti_2d");
    let sebelum = versi();
    f.tulis("peti", &isi_contoh("peti").replace("#8f5a2e", "#3f8a4e"));
    assert_ne!(sebelum, versi());

    // dilepas jadi lukisan: pikselnya tetap, kunci bendanya hilang
    let asli = json_dari(p, "/api/art?name=peti_2d");
    let mut d = dokumen(p, "peti_2d");
    d["layers"][1]["from"] = Value::Null;
    d["layers"][1]["render"] = Value::Null;
    d["layers"][1]["cels"] = asli["layers"][1]["cels"].clone();
    let (st, r) = kirim(p, "/api/art", d);
    assert_eq!(st, 200, "{r}");
    let baris = f.teks("peti_2d.resep");
    let baris = baris
        .lines()
        .find(|b| b.starts_with("layer peti "))
        .unwrap();
    assert_eq!(baris, "layer peti file=peti_2d.tangan.aseprite");
    let d = json_dari(p, "/api/art?name=peti_2d");
    assert_eq!(d["layers"][1]["cels"], asli["layers"][1]["cels"]);

    let (_, r) = kirim(p, "/api/manage", json!({"action":"delete","name":"peti"}));
    assert_eq!(r["linked"], json!(["peti_2d"]));
}

#[test]
fn tag_otomatis_tidak_ditulis_ke_resep() {
    let f = Folder::baru("otomatis", &["robot"]);
    let p = studio(&f.0);
    let r = "art a size=24 frames=8\nlayer x render=robot view=iso turn=8\n";
    assert_eq!(
        kirim(p, "/api/build", json!({"name":"a","recipe":r})).1["ok"],
        true
    );
    let (st, s) = kirim(p, "/api/art", dokumen(p, "a"));
    assert_eq!(st, 200, "{s}");
    assert_eq!(f.teks("a.resep"), r);
}

#[test]
fn contoh_tertaut_membawa_bendanya() {
    let f = Folder::baru("contoh", &[]);
    // nama 'peti' sudah dipakai benda lain
    f.tulis("peti", "mat a #ff0000\nbox b a size=1,1,1\n");
    let p = studio(&f.0);
    let (st, g) = ambil(p, "/api/thumb?example=peti_sprite");
    assert!(st == 200 && g.starts_with(b"\x89PNG"));
    let r = isi_contoh("peti_sprite");
    let (_, a) = kirim(
        p,
        "/api/build",
        json!({"name":"x","recipe":r,"new":true,"example":true}),
    );
    assert_eq!(a["ok"], true, "{a}");
    assert!(a["recipe"].as_str().unwrap().contains("render=peti_2 "));
    assert_eq!(f.teks("peti_2.resep"), isi_contoh("peti"));
    // yang kedua memakai benda yang sama
    let (_, a) = kirim(
        p,
        "/api/build",
        json!({"name":"y","recipe":r,"new":true,"example":true}),
    );
    assert!(
        a["recipe"].as_str().unwrap().contains("render=peti_2 "),
        "{a}"
    );
    assert!(!f.0.join("peti_3.resep").exists());
    assert!(f.file("x.png") == f.file("y.png"));
}

#[test]
fn klip_satu_arah_menjadi_animasi_bernama() {
    let f = Folder::baru("tag_klip", &["peti"]);
    f.gambar("art a size=32 frames=4\nlayer x render=peti clip=buka\n");
    let j: Value = serde_json::from_str(&f.teks("uji.json")).unwrap();
    assert_eq!(j["tags"][0]["name"], "buka");
    assert_eq!(j["tags"][0]["to"], 3);
}
