//! Animasi 3D: sumbu bebas, tulang karakter, dan bolak-balik lewat editor studio.
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::TcpStream;
use uniblend::bangun::{self, CONTOH};
use uniblend::studio::Studio;

struct Folder(std::path::PathBuf);
impl Folder {
    fn baru(n: &str) -> Self {
        let p = std::env::temp_dir().join(format!("uniblend-rangka-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        Folder(p)
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn kirim(p: u16, metode: &str, jalur: &str, badan: &str) -> (u16, Value) {
    let mut s = TcpStream::connect(("127.0.0.1", p)).unwrap();
    write!(s, "{metode} {jalur} HTTP/1.1\r\nHost: 127.0.0.1:{p}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{badan}", badan.len()).unwrap();
    let mut o = String::new();
    s.read_to_string(&mut o).unwrap();
    let (k, b) = o.split_once("\r\n\r\n").unwrap();
    (k[9..12].parse().unwrap(), serde_json::from_str(b).unwrap())
}
/// klip di GLB: (nama, banyak saluran, waktu terakhir)
fn klip(p: &std::path::Path) -> Vec<(String, usize)> {
    let d = std::fs::read(p).unwrap();
    let n = u32::from_le_bytes(d[12..16].try_into().unwrap()) as usize;
    let g: Value = serde_json::from_slice(&d[20..20 + n]).unwrap();
    let a = g["animations"].as_array().cloned().unwrap_or_default();
    a.iter()
        .map(|a| {
            let n = a["name"].as_str().unwrap().to_string();
            (n, a["channels"].as_array().unwrap().len())
        })
        .collect()
}

const BENDA: &str = "mat a #808080\nbox badan a size=1,1,1\nbox tutup a size=1,.2,1 at=0,.6,0 # atap\nhinge poros at=0,.5,-.5 axis=x parts=tutup\nanim buka hinge=poros 0:0 1:-90 # pelan\n";

#[test]
fn beberapa_sumbu_menjadi_satu_saluran() {
    let d = Folder::baru("sumbu");
    let r = format!(
        "{BENDA}anim buka hinge=poros axis=z 0:0 .5:20 1:0\nanim buka hinge=poros axis=y type=move 0:0 1:.2\n"
    );
    bangun::bangun("a", &r, &d.0).unwrap();
    assert_eq!(klip(&d.0.join("a.glb")), [("buka".into(), 2)]);
    let e = bangun::cek(
        "a",
        &format!("{BENDA}anim buka hinge=poros axis=x 0:0 1:5\n"),
    )
    .unwrap_err();
    assert!(e.contains("di sumbu itu"), "{e}");
}

#[test]
fn karakter_punya_gerakan_sendiri() {
    let d = Folder::baru("orang");
    let r = "character a\nmotion idle\nanim hormat bone=arm_r axis=z 0:38 .4:-60 1:38\nanim hormat bone=arm_r axis=x 0:0 1:0\nanim hormat bone=hips axis=y type=move 0:0 1:0\nsprite hormat frames=4 size=48\n";
    bangun::bangun("a", r, &d.0).unwrap();
    assert_eq!(
        klip(&d.0.join("a.glb")),
        [("idle".into(), 7), ("hormat".into(), 2)]
    );
    assert!(d.0.join("a_hormat.png").exists());
    for (r, pesan) in [
        ("character a\nanim x bone=arm_q 0:0 1:1\n", "arm_r"),
        ("character a\nanim x bone=head type=move 0:0 1:1\n", "hips"),
        (
            "character a\nmotion walk\nanim walk bone=head 0:0 1:1\n",
            "ganti nama",
        ),
        ("character a\nsprite terbang\n", "terbang"),
        ("character a\nanim x bone=head 0:0\n", "minimal dua"),
    ] {
        let e = bangun::cek("a", r).unwrap_err();
        assert!(e.contains(pesan), "{r}: {e}");
    }
}

#[test]
fn editor_menulis_balik_tanpa_menyentuh_baris_lain() {
    let d = Folder::baru("editor");
    let s = Studio::baru(&d.0, 0).unwrap();
    let p = s.alamat().port();
    std::thread::spawn(move || s.jalan());
    let buat = |n: &str, r: &str| {
        kirim(
            p,
            "POST",
            "/api/build",
            &json!({"name":n,"recipe":r}).to_string(),
        )
    };
    let buka = |n: &str| kirim(p, "GET", &format!("/api/rig?name={n}"), "").1;
    let simpan = |n: &str, mut v: Value| {
        v["name"] = json!(n);
        v["source"] = v["recipe"].clone();
        kirim(p, "POST", "/api/rig", &v.to_string())
    };
    // tanpa perubahan, resep semua contoh tetap persis
    for (n, _, r) in CONTOH
        .iter()
        .filter(|c| c.2.contains("hinge ") || c.2.starts_with("character"))
    {
        buat(n, r);
        let (st, j) = simpan(n, buka(n));
        assert_eq!((st, j["recipe"].as_str().unwrap()), (200, *r), "{n}");
    }

    for r in [BENDA.replace('\n', "\r\n"), format!("\u{feff}{BENDA}")] {
        buat("b", &r);
        assert_eq!(simpan("b", buka("b")).1["recipe"], json!(r));
    }

    buat("a", BENDA);
    let mut v = buka("a");
    v["clips"][0]["tracks"][0]["keys"] = json!([[0, 0], [0.5, -45.5], [1, -90]]);
    v["clips"][0]["tracks"].as_array_mut().unwrap().push(
        json!({"target":"poros","axis":"z","move":false,"ease":"inout","keys":[[0,0],[1,10]]}),
    );
    v["targets"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name":"kaki","at":[0,0.5,0],"axis":"y","parent":null,"parts":["badan"]}));
    v["clips"].as_array_mut().unwrap().push(
        json!({"name":"putar","tracks":[{"target":"kaki","axis":"y","keys":[[0,0],[2,360]]}]}),
    );
    let (st, r) = simpan("a", v);
    assert_eq!(st, 200, "{r}");
    let baru = BENDA
        .replace("0:0 1:-90 #", "0:0 0.5:-45.5 1:-90 #")
        .replace(
            "anim buka",
            "hinge kaki at=0,0.5,0 axis=y parts=badan\nanim buka",
        )
        + "anim buka hinge=poros axis=z ease=inout 0:0 1:10\nanim putar hinge=kaki 0:0 2:360\n";
    assert_eq!(r["recipe"], json!(baru));

    // ganti nama dan hapus
    let mut v = buka("a");
    v["clips"][0]["name"] = json!("bongkar");
    v["clips"].as_array_mut().unwrap().truncate(1);
    let (_, r) = simpan("a", v);
    let t = r["recipe"].as_str().unwrap();
    assert!(
        t.contains("anim bongkar hinge=poros 0:0") && t.contains("# pelan") && !t.contains("putar"),
        "{t}"
    );

    // yang salah ditolak tanpa mengubah apa pun
    let baik = buka("a");
    for (i, rusak) in [
        json!([[0, 0]]),
        json!([[0, 0], [0, 1]]),
        json!([[0, 0], [1, 1e9]]),
    ]
    .iter()
    .enumerate()
    {
        let mut v = baik.clone();
        v["clips"][0]["tracks"][0]["keys"] = rusak.clone();
        assert_eq!(simpan("a", v).0, 422, "{i}");
    }
    let mut v = baik.clone();
    v["clips"][0]["name"] = json!("x hinge=y");
    assert_eq!(simpan("a", v).0, 422);
    let mut v = baik.clone();
    v["version"] = json!("lama");
    assert_eq!(simpan("a", v).0, 409);
    assert_eq!(buka("a")["version"], baik["version"]);

    // gerakan jadi dibuka menjadi keyframe
    buat(
        "o",
        "character o\nmotion idle walk\nsprite walk frames=4 size=48\n",
    );
    let mut v = buka("o");
    assert!(v["presets"]["walk"].as_array().unwrap().len() > 10);
    v["clips"] = json!([{"name":"walk","tracks":v["presets"]["walk"]}]);
    v["motions"] = json!(["idle"]);
    let (st, r) = simpan("o", v);
    let t = r["recipe"].as_str().unwrap();
    assert!(
        st == 200
            && t.contains("motion idle\n")
            && t.contains("sprite walk")
            && t.contains("anim walk bone=thigh_l axis=x "),
        "{r}"
    );
}
