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

    // penjagaan: host asing, asal asing, bukan JSON, jalur keluar folder
    assert_eq!(
        minta(p, "GET / HTTP/1.1\r\nHost: jahat.example", b"").0,
        403
    );
    let asing = format!(
        "POST /api/build HTTP/1.1\r\nHost: 127.0.0.1:{p}\r\nContent-Type: application/json\r\nOrigin: http://jahat.example"
    );
    assert_eq!(minta(p, &asing, b"{}").0, 403);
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
