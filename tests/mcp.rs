//! Server MCP dijalankan sebagai proses sungguhan lewat stdio.
use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};

fn kirim(root: &std::path::Path, pesan: &[Value]) -> Vec<Value> {
    let mut p = Command::new(env!("CARGO_BIN_EXE_uniblend"))
        .args(["mcp", "--root"])
        .arg(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut i = p.stdin.take().unwrap();
    for m in pesan {
        writeln!(i, "{m}").unwrap()
    }
    drop(i);
    let o = p.wait_with_output().unwrap();
    assert!(o.status.success());
    String::from_utf8(o.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).expect("stdout hanya boleh JSON"))
        .collect()
}
fn panggil(id: u32, n: &str, a: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":n,"arguments":a}})
}
fn teks(v: &Value) -> &str {
    v["result"]["content"][0]["text"].as_str().unwrap_or("")
}
fn galat(v: &Value) -> bool {
    v["result"]["isError"] == json!(true)
}

#[test]
fn alur_lengkap() {
    let root = std::env::temp_dir().join(format!("uniblend-mcp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let resep = "mat kayu #8f5a2e\nbox badan kayu size=1,1,1\n";
    let r = kirim(
        &root,
        &[
            json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
            panggil(2, "buat", json!({"nama":"kotak","resep":resep})),
            panggil(3, "buat", json!({"nama":"kotak","resep":resep})),
            panggil(
                4,
                "ubah",
                json!({"nama":"kotak","ganti":["badan.size=2,1,1"]}),
            ),
            panggil(5, "ubah", json!({"nama":"kotak","ganti":["badan.bevl=1"]})),
            panggil(6, "lihat", json!({"nama":"kotak"})),
            panggil(7, "lihat", json!({"nama":"kotak","gambar":true})),
            panggil(8, "ekspor", json!({"nama":["kotak"],"ke":"Assets/Aset"})),
            panggil(9, "ekspor", json!({"nama":["kotak"],"ke":"../luar"})),
            panggil(10, "buat", json!({"nama":"../x","resep":resep})),
            panggil(11, "contoh", json!({"cari":"peti"})),
            json!({"jsonrpc":"2.0","id":12,"method":"tidak/ada"}),
        ],
    );
    assert_eq!(r.len(), 13, "pemberitahuan tidak dibalas");
    assert_eq!(r[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(r[1]["result"]["tools"].as_array().unwrap().len(), 9);
    assert!(teks(&r[2]).starts_with("OK"), "{}", r[2]);
    assert!(galat(&r[3]) && teks(&r[3]).contains("sudah ada"));
    assert!(teks(&r[4]).contains("2.00x1.00x1.00"), "{}", r[4]);
    assert!(galat(&r[5]) && teks(&r[5]).contains("bevel"), "{}", r[5]);
    assert!(
        teks(&r[6]).contains("size=2,1,1") && !teks(&r[6]).contains("bevl"),
        "ubah gagal tidak boleh menyimpan"
    );
    assert_eq!(r[7]["result"]["content"][0]["mimeType"], "image/png");
    assert!(
        r[7]["result"]["content"][0]["data"]
            .as_str()
            .unwrap()
            .starts_with("iVBOR")
    );
    assert!(root.join("Assets/Aset/kotak.glb").exists(), "{}", r[8]);
    assert!(galat(&r[9]) && !root.parent().unwrap().join("luar").exists());
    assert!(galat(&r[10]));
    assert!(teks(&r[11]).contains("hinge"));
    assert_eq!(r[12]["error"]["code"], -32601);

    let bola = "art bola size=32 outline=#000000\ncircle color=#3050c0 at=16.5,16.5 radius=10\n";
    let setuju = bola
        .replace("#000000", "#101840")
        .replace("16.5,16.5", "16,16");
    let r = kirim(
        &root,
        &[
            panggil(1, "buat", json!({"nama":"bola","resep":bola})),
            panggil(2, "buat", json!({"nama":"setuju","resep":setuju})),
            panggil(3, "periksa", json!({"nama":"bola"})),
            panggil(4, "gaya", json!({"nama":["setuju"]})),
            panggil(5, "periksa", json!({"nama":"bola"})),
            panggil(6, "lihat", json!({"nama":"bola","teks":true})),
            panggil(
                7,
                "lihat",
                json!({"nama":"bola","teks":true,"kotak":"0,0,8,x"}),
            ),
            panggil(8, "periksa", json!({"nama":"kotak"})),
            panggil(9, "gaya", json!({"nama":[]})),
            panggil(10, "buat", json!({"nama":"gaya","resep":bola})),
        ],
    );
    assert!(teks(&r[2]).contains("tonjol f1 16,6 1x1"), "{}", r[2]);
    assert!(!teks(&r[2]).contains("gaya_garis"));
    assert!(teks(&r[3]).starts_with("OK gaya dari 1 aset"), "{}", r[3]);
    assert!(teks(&r[4]).contains("gaya_garis") && teks(&r[4]).contains("outline=#"));
    assert!(
        teks(&r[5]).starts_with("32x32\na#3050c0 b#000000\n"),
        "{}",
        r[5]
    );
    for r in &r[6..] {
        assert!(galat(r), "{r}");
    }

    let godot = json!({"nama":["kotak"],"ke":"gd","target":"godot"});
    let r = kirim(
        &root,
        &[
            panggil(1, "ekspor", godot.clone()),
            panggil(2, "ekspor", godot),
            panggil(
                3,
                "ekspor",
                json!({"nama":["kotak"],"ke":"gd","target":"unity"}),
            ),
        ],
    );
    assert!(teks(&r[0]).contains("ditulis: kotak/kotak.glb"), "{}", r[0]);
    assert!(teks(&r[1]).contains("0 file ditulis, 1 sama"), "{}", r[1]);
    assert!(galat(&r[2]) && root.join("gd/uniblend.json").exists());
    // musik dan efek suara: periksa dan gubah
    let lagu = "song bpm=90 # pelan\nchords 1 4 1 5\nbass 4.......\n";
    let r = kirim(
        &root,
        &[
            panggil(1, "buat", json!({"nama":"bgm","resep":lagu})),
            panggil(2, "periksa", json!({"nama":"bgm"})),
            panggil(
                3,
                "gubah",
                json!({"nama":"bgm","apa":"akor","suasana":"sedih","seed":3}),
            ),
            panggil(4, "gubah", json!({"nama":"bgm","apa":"melodi"})),
            panggil(5, "lihat", json!({"nama":"bgm"})),
            panggil(
                6,
                "buat",
                json!({"nama":"pukul","resep":"sfx pukul kind=hit\n"}),
            ),
            panggil(7, "gubah", json!({"nama":"pukul","apa":"variasi"})),
            panggil(8, "lihat", json!({"nama":"pukul"})),
            panggil(
                9,
                "gubah",
                json!({"nama":"pukul","apa":"variasi","pilih":2}),
            ),
            panggil(10, "gubah", json!({"nama":"pukul","apa":"melodi"})),
            panggil(11, "gubah", json!({"nama":"../x","apa":"melodi"})),
        ],
    );
    assert!(teks(&r[1]).contains("bass_bentrok [bass]"), "{}", r[1]);
    assert!(teks(&r[2]).contains("scale=minor") && teks(&r[2]).contains("chords 1"));
    assert!(teks(&r[3]).starts_with("melody "), "{}", r[3]);
    let t = teks(&r[4]);
    assert!(
        t.contains("song bpm=90 scale=minor # pelan\n") && t.contains(teks(&r[3])),
        "{t}"
    );
    let pilihan = teks(&r[6]);
    assert_eq!(pilihan.lines().count(), 7, "{pilihan}");
    assert_eq!(
        teks(&r[7]),
        "sfx pukul kind=hit\n",
        "melihat tidak menyimpan"
    );
    let dua = pilihan.lines().nth(2).unwrap().strip_prefix("2: ").unwrap();
    assert_eq!(teks(&r[8]), dua);
    assert!(galat(&r[9]) && galat(&r[10]));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(std::env::temp_dir(), root.join("keluar")).unwrap();
        let r = kirim(
            &root,
            &[panggil(
                1,
                "ekspor",
                json!({"nama":["kotak"],"ke":"keluar/sub"}),
            )],
        );
        assert!(galat(&r[0]), "{}", r[0]);
    }
    // kanvas dan warna: resep dan lukisan tangan berubah bersama, atau tidak sama sekali
    let art = "art ikon size=8 # kecil\nrect color=#aa0000 at=2,3 size=3,2\n";
    let r = kirim(
        &root,
        &[
            panggil(1, "buat", json!({"nama":"ikon","resep":art})),
            panggil(
                2,
                "ubah",
                json!({"nama":"ikon","kanvas":"12,10,bawah","warna":["#AA0000=#00aa00"]}),
            ),
            panggil(3, "lihat", json!({"nama":"ikon"})),
            panggil(4, "ubah", json!({"nama":"ikon","kanvas":"pas,1"})),
            panggil(5, "lihat", json!({"nama":"ikon"})),
            panggil(6, "ubah", json!({"nama":"ikon","kanvas":"2,2"})),
            panggil(7, "ubah", json!({"nama":"ikon","warna":["merah=#000000"]})),
            panggil(8, "ubah", json!({"nama":"kotak","kanvas":"pas"})),
        ],
    );
    let t = teks(&r[2]);
    assert!(
        t.contains("size=12,10 # kecil\nrect color=#00aa00 at=4,5 size=3,2\n"),
        "{t}"
    );
    assert!(teks(&r[4]).contains("size=5,4 # kecil\nrect color=#00aa00 at=1,1"));
    assert!(galat(&r[5]) && galat(&r[6]) && galat(&r[7]));
    std::fs::remove_dir_all(&root).unwrap();
}
