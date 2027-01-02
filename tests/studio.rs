//! Studio dijalankan sungguhan di port acak, lalu diajak bicara lewat HTTP.
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::TcpStream;
use uniblend::studio::Studio;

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
fn get(p: u16, j: &str) -> (u16, Vec<u8>) {
    minta(p, &format!("GET {j} HTTP/1.1\r\nHost: 127.0.0.1:{p}"), b"")
}
fn post(p: u16, j: &str, v: Value) -> (u16, Value) {
    let k = format!("POST {j} HTTP/1.1\r\nHost: localhost:{p}\r\nContent-Type: application/json");
    let (s, b) = minta(p, &k, v.to_string().as_bytes());
    (s, serde_json::from_slice(&b).unwrap())
}

/// piksel kosong kecuali satu titik merah, dikemas seperti kiriman editor
fn cel(w: usize, h: usize, titik: usize) -> String {
    let mut px = vec![0u8; w * h * 4];
    px[titik * 4..][..4].copy_from_slice(&[255, 0, 0, 255]);
    let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::fast());
    z.write_all(&px).unwrap();
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::new();
    for c in z.finish().unwrap().chunks(3) {
        let n = c.iter().fold(0u32, |n, b| n << 8 | *b as u32) << (8 * (3 - c.len()));
        for i in 0..=c.len() {
            o.push(A[(n >> (18 - 6 * i)) as usize & 63] as char)
        }
    }
    o
}

#[test]
fn editor_gambar_menyimpan_lukisan_tanpa_menulis_ulang_resep() {
    let root = std::env::temp_dir().join(format!("uniblend-lukis-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let s = Studio::baru(&root, 0).unwrap();
    let p = s.alamat().port();
    std::thread::spawn(move || s.jalan());
    let resep = "# catatan\nart a size=8 frames=2 ms=120 # kecil\nlayer badan opacity=.5\nrect color=#00ff00 at=1,1 size=2,2 frames=2 # kaki\n";
    post(p, "/api/build", json!({"name":"a","recipe":resep}));
    let buka = || -> Value { serde_json::from_slice(&get(p, "/api/art?name=a").1).unwrap() };

    let mut d = buka();
    let layer = d["layers"].as_array_mut().unwrap();
    layer[0]["from"] = json!("badan");
    d["name"] = json!("a");
    d["source"] = d["recipe"].clone();
    d["frameMap"] = json!([0, 1]);
    let (st, r) = post(p, "/api/art", d.clone());
    assert_eq!((st, &r["recipe"]), (200, &json!(resep)), "{r}");

    // lukisan jadi satu baris; baris bentuk dan komentarnya tetap
    let tangan = json!({"name":"poles","cels":[cel(8, 8, 0), null]});
    d["layers"].as_array_mut().unwrap().push(tangan);
    let (st, r) = post(p, "/api/art", d.clone());
    assert_eq!(st, 200, "{r}");
    assert_eq!(
        r["recipe"],
        json!(format!("{resep}layer poles file=a.tangan.aseprite\n"))
    );
    let lama = d["version"].take();
    d["version"] = r["version"].clone();

    // frame disisipkan di depan: frames= milik resep ikut bergeser
    d["ms"] = json!([120, 120, 120]);
    d["frameMap"] = json!([null, 0, 1]);
    d["layers"][1]["cels"] = json!([null, cel(8, 8, 0), null]);
    let (_, r) = post(p, "/api/art", d.clone());
    let baru = r["recipe"].as_str().unwrap();
    assert!(
        baru.contains("frames=3 ms=120 # kecil") && baru.contains("size=2,2 frames=3 # kaki"),
        "{baru}"
    );

    // versi lama ditolak, dan tidak ada yang tertimpa
    d["version"] = lama;
    assert_eq!(post(p, "/api/art", d.clone()).0, 409);
    assert_eq!(buka()["recipe"], json!(baru));
    // kiriman rusak tidak mengubah file
    d["version"] = r["version"].clone();
    d["layers"][1]["cels"][1] = json!("AAAA");
    assert_eq!(post(p, "/api/art", d.clone()).0, 422);
    d["layers"][1]["cels"][1] = Value::Null;
    d["layers"][1]["name"] = json!("x file=y");
    assert_eq!(post(p, "/api/art", d).0, 422);
    assert_eq!(buka()["version"], r["version"]);

    // ekspor ikut membawa lukisan
    assert_eq!(
        post(p, "/api/export", json!({"name":"a","to":"keluar"})).0,
        200
    );
    assert_eq!(
        std::fs::read(root.join("keluar/a.png")).unwrap(),
        std::fs::read(root.join("a.png")).unwrap()
    );
    assert_eq!(get(p, "/file/a.aseprite").0, 200);
    assert_eq!(get(p, "/file/a.tangan.aseprite").0, 404);
    assert_eq!(post(p, "/api/import", json!({"data":"AAAA"})).0, 400);
    std::fs::remove_dir_all(&root).unwrap();
}

/// kanvas dan warna dihitung mesin tanpa menyimpan; menyimpan dengan `exact` mengembalikan teks persis
#[test]
fn kanvas_dan_warna_dihitung_tanpa_menyimpan() {
    let root = std::env::temp_dir().join(format!("uniblend-kanvas2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let s = Studio::baru(&root, 0).unwrap();
    let p = s.alamat().port();
    std::thread::spawn(move || s.jalan());
    // palette di bawah: susunan dari editor memindahkannya ke atas, `exact` tidak
    let resep = "art a size=8\nlayer badan\nrect color=#00ff00 at=6,1 size=6,2 # kaki\npalette colors=#00ff00,#0000ff\n";
    post(p, "/api/build", json!({"name":"a","recipe":resep}));
    let buka = || -> Value { serde_json::from_slice(&get(p, "/api/art?name=a").1).unwrap() };
    let mut d = buka();
    d["layers"][0]["from"] = json!("badan");
    d["name"] = json!("a");
    d["source"] = d["recipe"].clone();
    d["frameMap"] = json!([0]);
    let asal = d.clone();

    (d["width"], d["height"]) = (json!(12), json!(6));
    d["resize"] = json!([-2, 1]);
    d["recolor"] = json!([["#00ff00", "#ff0000"]]);
    d["palette"] = json!(["#ff0000", "#0000ff"]);
    let (st, r) = post(p, "/api/canvas", d.clone());
    assert_eq!(st, 200, "{r}");
    assert_eq!(
        r["source"],
        json!(
            "art a size=12,6\nlayer badan\nrect color=#ff0000 at=4,2 size=6,2 # kaki\npalette colors=#ff0000,#0000ff\n"
        )
    );
    assert!(r["layers"][0]["cels"][0].is_string());
    assert_eq!(buka()["recipe"], json!(resep), "belum ada yang disimpan");

    d["source"] = r["source"].clone();
    let (st, r) = post(p, "/api/art", d.clone());
    assert_eq!(st, 200, "{r}");
    let mut kembali = asal;
    kembali["version"] = r["version"].clone();
    kembali["exact"] = json!(resep);
    let (st, r) = post(p, "/api/art", kembali);
    assert_eq!((st, &r["recipe"]), (200, &json!(resep)), "{r}");
    // ukuran di luar batas ditolak
    d["width"] = json!(600);
    assert_eq!(post(p, "/api/canvas", d).0, 422);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn alur_studio_dan_penjagaannya() {
    let root = std::env::temp_dir().join(format!("uniblend-studio-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let s = Studio::baru(&root, 0).unwrap();
    let p = s.alamat().port();
    std::thread::spawn(move || s.jalan());

    for j in [
        "/",
        "/app.js",
        "/penampil.js",
        "/lukis.js",
        "/gerak.js",
        "/suara.js",
        "/rangka.js",
        "/putar.js",
        "/cetak.js",
        "/gaya.css",
        "/ikon.js",
        "/api/examples",
        "/api/folder",
    ] {
        assert_eq!(get(p, j).0, 200, "{j}");
    }
    assert_eq!(get(p, "/api/assets").1, b"[]");

    let resep = "mat kayu #8f5a2e\nbox a kayu size=1,1,1\n";
    let baru = json!({"name":"kotak","recipe":resep,"new":true});
    let (st, r) = post(p, "/api/build", baru.clone());
    assert!(st == 200 && r["ok"] == json!(true), "{r}");
    assert_eq!(post(p, "/api/build", baru).0, 409, "tidak boleh menimpa");
    assert_eq!(get(p, "/api/assets").1, br#"["kotak"]"#);
    assert_eq!(&get(p, "/file/kotak.glb?v=1").1[..4], b"glTF");

    let (st, r) = post(
        p,
        "/api/build",
        json!({"name":"kotak","recipe":"mat k #000000\nbx a k\n"}),
    );
    assert!(
        st == 200 && r["ok"] == json!(false) && r["error"].as_str().unwrap().contains("'box'"),
        "{r}"
    );
    let (_, b) = get(p, "/api/asset?name=kotak");
    assert!(
        String::from_utf8_lossy(&b).contains("size=1,1,1"),
        "resep gagal tidak disimpan"
    );

    let (st, r) = post(p, "/api/export", json!({"name":"kotak","to":"Assets"}));
    assert!(st == 200 && root.join("Assets/kotak.glb").exists(), "{r}");
    assert_eq!(
        post(p, "/api/export", json!({"name":"kotak","to":"../x"})).0,
        400
    );

    let gd = |target: &str| {
        let isi = json!({"name":"kotak","to":"gd","target":target});
        post(p, "/api/export", isi)
    };
    let (st, r) = gd("godot");
    assert!(st == 200 && r["files"] == json!(["kotak/kotak.glb"]), "{r}");
    let (_, r) = gd("godot");
    assert!(
        r["files"] == json!(["kotak/kotak.glb"]) && r["written"] == json!([]),
        "{r}"
    );
    assert_eq!(gd("unity").0, 400);

    // kritik dan gaya
    let bola = "art bola size=32\ncircle color=#3050c0 at=16.5,16.5 radius=10\n";
    post(p, "/api/build", json!({"name":"bola","recipe":bola}));
    let (st, b) = get(p, "/api/critique?name=bola");
    let t: Value = serde_json::from_slice(&b).unwrap();
    let t = t.as_array().unwrap().iter().find(|t| t["code"] == "tonjol");
    let t = t.expect("tonjol");
    assert_eq!(
        (st, &t["severity"], &t["frame"]),
        (200, &json!("medium"), &json!(1))
    );
    assert!(t["fix"].as_str().unwrap().contains("radius=") && t["w"] == json!(1));
    assert_eq!(get(p, "/api/critique?name=kotak").0, 422, "bukan art");
    assert_eq!(get(p, "/api/critique?name=../x").0, 404);
    let (st, r) = post(p, "/api/style", json!({"names":["bola"]}));
    assert!(st == 200 && r["style"]["aset"] == json!(["bola"]), "{r}");
    assert!(root.join("gaya.json").exists());
    assert_eq!(post(p, "/api/style", json!({"names":"bola"})).0, 400);
    assert_eq!(post(p, "/api/style", json!({"names":["tidak_ada"]})).0, 422);

    // penjagaan: host asing, asal asing, bukan JSON, jalur keluar folder
    assert_eq!(
        minta(p, "GET / HTTP/1.1\r\nHost: jahat.example", b"").0,
        403
    );
    let asing = format!(
        "POST /api/build HTTP/1.1\r\nHost: 127.0.0.1:{p}\r\nContent-Type: application/json\r\nOrigin: http://jahat.example"
    );
    assert_eq!(minta(p, &asing, b"{}").0, 403);
    let gaya = asing.replace("/api/build", "/api/style");
    assert_eq!(minta(p, &gaya, b"{}").0, 403);
    for j in ["/api/sound", "/api/compose"] {
        assert_eq!(minta(p, &asing.replace("/api/build", j), b"{}").0, 403);
        let teks = format!("POST {j} HTTP/1.1\r\nHost: 127.0.0.1:{p}\r\nContent-Type: text/plain");
        assert_eq!(minta(p, &teks, b"{}").0, 415);
    }
    let formulir =
        format!("POST /api/build HTTP/1.1\r\nHost: 127.0.0.1:{p}\r\nContent-Type: text/plain");
    assert_eq!(minta(p, &formulir, b"{}").0, 415);
    for j in [
        "/file/../Cargo.toml",
        "/file/%2e%2e%2fx.png",
        "/file/kotak.resep",
        "/api/asset?name=../x",
    ] {
        assert_eq!(get(p, j).0, 404, "{j}");
    }
    assert_eq!(
        post(p, "/api/build", json!({"name":"../x","recipe":resep})).0,
        400
    );
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn editor_suara_menyimpan_tanpa_menulis_ulang_resep() {
    let root = std::env::temp_dir().join(format!("uniblend-suara-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let s = Studio::baru(&root, 0).unwrap();
    let p = s.alamat().port();
    std::thread::spawn(move || s.jalan());
    std::fs::write(root.join("game.dna"), "x tempo=140\n").unwrap();
    let resep = "# bgm\nsong bpm=$tempo stems=yes # cepat\nchords 1 4\nmelody 5 - 3 . 1 - . . | 4 - 6 . 1 - . .\ndrum k.h.\n";
    post(p, "/api/build", json!({"name":"a","recipe":resep}));
    let buka = |n: &str| -> Value {
        let (st, b) = get(p, &format!("/api/sound?name={n}"));
        assert_eq!(st, 200);
        let mut d: Value = serde_json::from_slice(&b).unwrap();
        d["source"] = d["recipe"].clone();
        d["name"] = json!(n);
        d
    };
    let mut d = buka("a");
    assert_eq!((&d["kind"], &d["bpm"]), (&json!("song"), &json!(140.0)));
    let (st, r) = post(p, "/api/sound", d.clone());
    assert_eq!((st, &r["recipe"]), (200, &json!(resep)), "{r}");

    d["tracks"][0]["steps"][3] = json!(2);
    let lama = d["version"].clone();
    let (st, r) = post(p, "/api/sound", d.clone());
    assert_eq!(st, 200, "{r}");
    assert_eq!(
        r["recipe"],
        json!(resep.replace("3 . 1 - . . |", "3 2 1 - . . |"))
    );
    assert!(
        r["files"]
            .as_array()
            .unwrap()
            .contains(&json!("a_boss.wav"))
    );
    assert_eq!(get(p, "/file/a.wav").0, 200);

    // versi lama ditolak; kiriman rusak tidak mengubah file
    d["version"] = lama;
    assert_eq!(post(p, "/api/sound", d.clone()).0, 409);
    d["version"] = r["version"].clone();
    d["key"] = json!("H");
    assert_eq!(post(p, "/api/sound", d.clone()).0, 422);
    d["key"] = json!("C");
    d["bpm"] = json!(1);
    assert_eq!(post(p, "/api/sound", d.clone()).0, 422);
    assert_eq!(buka("a")["version"], r["version"]);

    // usul tidak menyimpan apa pun dan selalu sama untuk seed yang sama
    d["bpm"] = json!(140);
    let usul = |d: &Value, a: &str, seed: u32| {
        let mut d = d.clone();
        (d["action"], d["seed"], d["mood"]) = (json!(a), json!(seed), json!("tegang"));
        post(p, "/api/compose", d)
    };
    let (st, m) = usul(&d, "melody", 1);
    assert_eq!((st, m["steps"].as_array().unwrap().len()), (200, 16));
    assert_eq!(m, usul(&d, "melody", 1).1);
    assert_ne!(m, usul(&d, "melody", 2).1);
    assert_eq!(usul(&d, "chords", 1).1["scale"], json!("minor"));
    assert_eq!(usul(&d, "variations", 1).0, 422);
    assert_eq!(usul(&d, "x", 1).0, 422);
    assert_eq!(buka("a")["version"], r["version"]);

    post(
        p,
        "/api/build",
        json!({"name":"e","recipe":"sfx e # x\ntone wave=sine freq=50 # dum\n"}),
    );
    let (st, b) = get(p, "/api/critique?name=e");
    let t: Value = serde_json::from_slice(&b).unwrap();
    assert_eq!(
        (st, &t[0]["code"], &t[0]["y"]),
        (200, &json!("terlalu_rendah"), &json!(1))
    );
    let mut d = buka("e");
    let (_, v) = usul(&d, "variations", 4);
    let v = v["variations"].as_array().unwrap();
    assert!(v.len() == 6 && v[0]["wav"].as_str().unwrap().starts_with("UklGR"));
    d["tones"][0]["freq"] = v[0]["tones"][0]["freq"].clone();
    let (st, r) = post(p, "/api/sound", d);
    assert!(
        st == 200 && r["recipe"].as_str().unwrap().contains(" # dum\n"),
        "{r}"
    );
    post(
        p,
        "/api/build",
        json!({"name":"g","recipe":"art g size=8\nrect color=#00ff00 at=1,1 size=2,2\n"}),
    );
    assert_eq!(get(p, "/api/sound?name=g").0, 422);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn studio_tahu_kapan_halamannya_ditutup() {
    use std::sync::atomic::Ordering::Relaxed;
    let root = std::env::temp_dir().join(format!("uniblend-buka-{}", std::process::id()));
    let s = Studio::baru(&root, 0).unwrap();
    let (p, terbuka) = (s.alamat().port(), s.terbuka());
    std::thread::spawn(move || s.jalan());
    let tunggu = |n: usize| {
        (0..80).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(100));
            terbuka.load(Relaxed) == n
        })
    };
    let mut h = TcpStream::connect(("127.0.0.1", p)).unwrap();
    write!(h, "GET /api/open HTTP/1.1\r\nHost: 127.0.0.1:{p}\r\n\r\n").unwrap();
    assert!(tunggu(1));
    drop(h);
    assert!(tunggu(0));
    assert_eq!(get(p, "/uniblend.png").0, 200);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn pustaka_mengelola_aset_tanpa_menghapus_permanen() {
    let root = std::env::temp_dir().join(format!("uniblend-pustaka-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let s = Studio::baru(&root, 0).unwrap();
    let p = s.alamat().port();
    std::thread::spawn(move || s.jalan());
    let doc = json!({"name":"a","version":null,"source":"art a\n","width":8,"height":8,"ms":[100],"frameMap":[0],
        "outline":null,"tags":[],"layers":[{"name":"poles","cels":[cel(8, 8, 5)]}]});
    assert_eq!(post(p, "/api/art", doc).0, 200);
    let atur = |v: Value| post(p, "/api/manage", v);
    let nama = || -> Vec<String> {
        let v: Value = serde_json::from_slice(&get(p, "/api/library").1).unwrap();
        let mut n: Vec<String> = v
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a["name"].as_str().unwrap().into())
            .collect();
        n.sort();
        n
    };
    let gambar = std::fs::read(root.join("a.png")).unwrap();
    assert_eq!(get(p, "/api/thumb?name=a").0, 200);
    assert_eq!(
        get(p, "/api/thumb?example=koin").0,
        404,
        "suara tidak punya sampul"
    );

    assert_eq!(
        atur(json!({"action":"duplicate","name":"a","to":"b"})).0,
        200
    );
    assert_eq!(
        atur(json!({"action":"duplicate","name":"a","to":"b"})).0,
        400,
        "tidak menimpa"
    );
    assert_eq!(atur(json!({"action":"rename","name":"a","to":"c"})).0, 200);
    assert_eq!(nama(), ["b", "c"]);
    assert!(!root.join("a.png").exists() && !root.join("a.tangan.aseprite").exists());
    assert_eq!(
        std::fs::read(root.join("c.png")).unwrap(),
        gambar,
        "lukisan ikut pindah"
    );

    let (_, r) = atur(json!({"action":"delete","name":"c"}));
    assert_eq!(nama(), ["b"]);
    assert_eq!(atur(json!({"action":"restore","trash":r["trash"]})).0, 200);
    assert_eq!(nama(), ["b", "c"]);
    assert_eq!(std::fs::read(root.join("c.png")).unwrap(), gambar);
    for t in ["../b-1", "b", "x-1", "..-1"] {
        assert_eq!(atur(json!({"action":"restore","trash":t})).0, 400, "{t}");
    }
    assert_eq!(
        atur(json!({"action":"rename","name":"b","to":"../x"})).0,
        400
    );
    assert_eq!(
        post(p, "/api/export", json!({"names":["b","c"],"to":"keluar"})).0,
        200
    );
    assert!(root.join("keluar/b.png").exists() && root.join("keluar/c.png").exists());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn gerak_layer_lewat_editor() {
    let root = std::env::temp_dir().join(format!("uniblend-gerak-studio-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let s = Studio::baru(&root, 0).unwrap();
    let p = s.alamat().port();
    std::thread::spawn(move || s.jalan());
    let resep = "art a size=8 frames=4 # kecil\nrect color=#00ff00 at=2,4 size=3,3\n";
    post(p, "/api/build", json!({"name":"a","recipe":resep}));
    let buka = || -> Value { serde_json::from_slice(&get(p, "/api/art?name=a").1).unwrap() };
    let mut d = buka();
    (d["name"], d["source"]) = (json!("a"), json!(resep));
    d["frameMap"] = json!([0, 1, 2, 3]);
    d["layers"][0]["from"] = json!("dasar");
    d["layers"][0]["move"] = json!("float,2");
    let tangan =
        json!({"name":"poles","move":"sway,1","anchor":[3,7],"cels":[cel(8, 8, 9),null,null,null]});
    d["layers"].as_array_mut().unwrap().push(tangan);
    let (st, r) = post(p, "/api/art", d.clone());
    assert_eq!(st, 200, "{r}");
    assert_eq!(
        r["recipe"],
        json!(
            "art a size=8 frames=4 # kecil\nlayer dasar move=float,2\nrect color=#00ff00 at=2,4 size=3,3\nlayer poles move=sway,1 anchor=3,7 file=a.tangan.aseprite\n"
        )
    );
    // yang dibuka kembali tetap pose asli
    let b = buka();
    assert_eq!(b["layers"][1]["move"], json!("sway,1"));
    assert_eq!(b["layers"][1]["anchor"], json!([3, 7]));
    assert!(b["layers"][1]["cels"][0].is_string() && b["layers"][1]["cels"][1].is_null());
    assert_eq!(b["layers"][0]["cels"][0], b["layers"][0]["cels"][2]);
    // gerak tidak bisa dipakai untuk menyelipkan baris atau kunci lain
    d["version"] = r["version"].clone();
    for jahat in ["hop@a\nrect", "hop@a b=1", "hop@a#", "jahat", ""] {
        d["layers"][1]["move"] = json!(jahat);
        assert_eq!(post(p, "/api/art", d.clone()).0, 422, "{jahat:?}");
    }
    d["layers"][1]["move"] = Value::Null;
    d["layers"][1]["anchor"] = json!([3, 9000]);
    assert_eq!(post(p, "/api/art", d).0, 422);
    std::fs::remove_dir_all(&root).unwrap();
}
