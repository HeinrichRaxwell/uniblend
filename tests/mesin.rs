//! Ekspor Godot lewat proyek sungguhan di folder sementara.
use serde_json::Value;
use std::path::{Path, PathBuf};
use uniblend::mesin::{Ekspor, Target};
use uniblend::proyek::Proyek;

const SLIME: &str = "art slime size=8 frames=4 ms=100,50,200,100\nrect color=#33aa55 at=1,1 size=5,4\nrect color=#ffffff at=2,2 size=1,1 frames=2\ntag idle frames=1,3 direction=pingpong\ntag serang frames=1,3 direction=pingpong\ntag mundur frames=3,4 direction=reverse\n";
const LAMPU: &str = "mat besi #888888\nbox badan besi size=1,1,1\nbox kepala besi size=.4,.4,.4 at=0,1,0\nhinge leher at=0,.8,0 axis=y parts=kepala\nanim putar hinge=leher 0:0 .5:40 1:0\nanim buka hinge=leher 0:0 1:90\nsprite putar frames=4 size=32\n";

struct Uji(PathBuf);
impl Uji {
    fn baru(nama: &str) -> Uji {
        let p = std::env::temp_dir().join(format!("uniblend-mesin-{nama}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        Uji(p)
    }
    fn resep(&self, nama: &str, isi: &str) {
        self.tulis(&format!("{nama}.resep"), isi)
    }
    fn tulis(&self, f: &str, isi: &str) {
        let p = self.0.join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, isi).unwrap()
    }
    fn baca(&self, f: &str) -> String {
        std::fs::read_to_string(self.0.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"))
    }
    fn ekspor(&self, nama: &[&str]) -> Result<Ekspor, String> {
        let nama: Vec<String> = nama.iter().map(|n| n.to_string()).collect();
        Proyek::buka(&self.0)?.ekspor(&nama, "gd", Target::Godot)
    }
}
impl Drop for Uji {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn kepala(t: &str) -> &str {
    t.lines().next().unwrap()
}
fn glb(p: &Path) -> Value {
    let d = std::fs::read(p).unwrap();
    let n = u32::from_le_bytes(d[12..16].try_into().unwrap()) as usize;
    assert_eq!(
        u32::from_le_bytes(d[8..12].try_into().unwrap()) as usize,
        d.len()
    );
    serde_json::from_slice(&d[20..20 + n]).unwrap()
}

#[test]
fn isi_spriteframes_dan_scene() {
    let u = Uji::baru("sprite");
    u.resep("slime", SLIME);
    let e = u.ekspor(&["slime"]).unwrap();
    assert_eq!(
        e.file,
        ["slime/slime.png", "slime/slime.tres", "slime/slime.tscn"]
    );
    let t = u.baca("gd/slime/slime.tres");
    let gerak: Vec<&str> = t.split("\"frames\": [").skip(1).collect();
    let urut = |g: &str| -> Vec<String> {
        g.split("SubResource(\"frame_0_")
            .skip(1)
            .map(|x| x[..1].to_string())
            .collect()
    };
    assert_eq!(urut(gerak[0]), ["0", "1", "2", "1"]);
    assert_eq!(urut(gerak[1]), ["0", "1", "2", "1", "0"]);
    assert_eq!(urut(gerak[2]), ["3", "2"]);
    // 100, 50, 200 ms = 2, 1, 4 satuan dari 1/20 detik
    assert!(gerak[0].contains("\"duration\": 4.0") && gerak[0].contains("\"speed\": 20.0"));
    assert!(gerak[0].contains("\"loop\": true") && gerak[1].contains("\"loop\": false"));
    assert!(t.contains("region = Rect2(16, 0, 8, 8)") && !t.contains("filter_clip"));
    let s = u.baca("gd/slime/slime.tscn");
    assert!(s.contains("texture_filter = 1\n") && s.contains("autoplay = \"idle\""));
    // baris piksel terbawah yang terisi adalah baris ke-5
    assert!(s.contains("offset = Vector2(-4, -5)"), "{s}");
}

#[test]
fn model_suara_dan_tileset() {
    let u = Uji::baru("lain");
    u.resep("lampu", LAMPU);
    u.resep(
        "lagu",
        "song bpm=180 key=D scale=minor stems=yes\nchords 1\ndrum k.h.s.h.k.k.s.h.\n",
    );
    u.resep("klik", "sfx klik kind=hit\n");
    u.resep(
        "tebing",
        "tileset tebing size=16 variations=1\nterrain batu color=#8a6a55 depth=2\ncap rumput color=#63b04a\n",
    );
    u.ekspor(&["lampu", "lagu", "klik", "tebing"]).unwrap();
    let g = glb(&u.0.join("gd/lampu/lampu.glb"));
    let klip: Vec<&str> = g["animations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["name"].as_str().unwrap())
        .collect();
    assert_eq!(klip, ["putar-loop", "buka"]);
    assert!(!u.0.join("gd/lampu/lampu_lod1.glb").exists());
    let t = u.baca("gd/lampu/lampu_sprite.tres");
    assert!(t.contains("normal_texture = ExtResource(\"0n\")"));
    assert!(t.contains("atlas = SubResource(\"kanvas_0\")"));

    let w = std::fs::read(u.0.join("gd/lagu/lagu_calm.wav")).unwrap();
    let n = |i: usize| u32::from_le_bytes(w[i..i + 4].try_into().unwrap());
    let smpl = 44 + n(40) as usize;
    assert_eq!(&w[smpl..smpl + 4], b"smpl");
    assert_eq!(n(4) as usize, w.len() - 8);
    assert_eq!((n(smpl + 52), n(smpl + 56)), (0, n(40) / 2));
    let t = u.baca("gd/lagu/lagu.tres");
    assert!(t.contains("stream_count = 3") && t.contains("stream_2/volume = -60.0"));
    assert!(u.baca("gd/klik/klik.tres").contains("random_pitch = 1.06"));

    let t = u.baca("gd/tebing/tebing.tres");
    assert!(t.contains("physics_layer_0/collision_layer = 1") && kepala(&t).contains("uid=\""));
}

#[test]
fn ekspor_ulang_hanya_yang_berubah() {
    let u = Uji::baru("ulang");
    u.resep("slime", SLIME);
    u.resep("lampu", LAMPU);
    u.ekspor(&["slime", "lampu"]).unwrap();
    let (manifes, uid) = (
        u.baca("gd/uniblend.json"),
        kepala(&u.baca("gd/slime/slime.tres")).to_string(),
    );
    // file user dan buatan Godot di folder yang sama
    u.tulis("gd/slime/slime.png.import", "x");
    u.tulis("gd/slime/catatan.txt", "x");
    let e = u.ekspor(&["slime", "lampu"]).unwrap();
    assert!(e.ditulis.is_empty() && e.dihapus.is_empty(), "{e:?}");
    assert_eq!(u.baca("gd/uniblend.json"), manifes);

    u.resep("slime", &SLIME.replace("size=8 ", "size=10 "));
    u.resep(
        "lampu",
        &LAMPU.replace("sprite putar frames=4 size=32\n", ""),
    );
    let e = u.ekspor(&["slime", "lampu"]).unwrap();
    assert!(e.ditulis.contains(&"slime/slime.png".to_string()));
    assert!(!e.ditulis.contains(&"lampu/lampu.glb".to_string()));
    assert_eq!(
        e.dihapus,
        [
            "lampu/lampu_putar.png",
            "lampu/lampu_putar_normal.png",
            "lampu/lampu_sprite.tres",
            "lampu/lampu_sprite.tscn"
        ]
    );
    assert!(!u.0.join("gd/lampu/lampu_sprite.tres").exists());
    assert_eq!(kepala(&u.baca("gd/slime/slime.tres")), uid);
    assert!(u.0.join("gd/slime/slime.png.import").exists());
    assert!(u.0.join("gd/slime/catatan.txt").exists());
    // aset yang tidak ikut diekspor tetap tercatat
    u.ekspor(&["slime"]).unwrap();
    assert!(u.baca("gd/uniblend.json").contains("lampu.glb"));
}

#[test]
fn perubahan_user_dihormati() {
    let u = Uji::baru("user");
    u.resep("slime", SLIME);
    u.ekspor(&["slime"]).unwrap();
    let scene = u.baca("gd/slime/slime.tscn") + "\n[node name=\"Bayangan\" parent=\".\"]\n";
    let tres = u
        .baca("gd/slime/slime.tres")
        .replace("\"loop\": true", "\"loop\": false")
        .replacen(
            kepala(&u.baca("gd/slime/slime.tres")),
            "[gd_resource type=\"SpriteFrames\" format=3 uid=\"uid://abc123\"]",
            1,
        );
    u.tulis("gd/slime/slime.tscn", &scene);
    u.tulis("gd/slime/slime.tres", &tres);
    // asetnya sama: dua-duanya dibiarkan
    let e = u.ekspor(&["slime"]).unwrap();
    assert!(e.ditulis.is_empty(), "{e:?}");
    assert_eq!(u.baca("gd/slime/slime.tres"), tres);
    // asetnya berubah: .tres ditimpa dengan uid yang sama, scene tidak
    u.resep("slime", &SLIME.replace("size=8 ", "size=10 "));
    let e = u.ekspor(&["slime"]).unwrap();
    assert_eq!(e.ditulis, ["slime/slime.png", "slime/slime.tres"]);
    assert_eq!(e.catatan.len(), 2, "{e:?}");
    assert_eq!(u.baca("gd/slime/slime.tscn"), scene);
    assert!(kepala(&u.baca("gd/slime/slime.tres")).contains("uid://abc123"));
}

#[test]
fn file_asing_dan_manifes_jahat_ditolak() {
    let u = Uji::baru("asing");
    u.resep("slime", SLIME);
    u.tulis("gd/slime/slime.png", "gambar milik user");
    let e = u.ekspor(&["slime"]).unwrap_err();
    assert!(e.contains("slime/slime.png"), "{e}");
    assert_eq!(u.baca("gd/slime/slime.png"), "gambar milik user");
    assert!(!u.0.join("gd/slime/slime.tres").exists() && !u.0.join("gd/uniblend.json").exists());

    std::fs::remove_dir_all(u.0.join("gd")).unwrap();
    u.tulis("penting.png", "x");
    for jahat in ["../../penting.png", "..\\\\..\\\\penting.png"] {
        let m = format!(
            "{{\"uniblend\":1,\"target\":\"godot\",\"assets\":{{\"slime\":{{\"version\":\"1\",\"files\":{{\"{jahat}\":\"0\"}}}}}}}}"
        );
        u.tulis("gd/uniblend.json", &m);
        assert!(u.ekspor(&["slime"]).is_err());
        assert_eq!(u.baca("gd/uniblend.json"), m);
    }
    assert!(u.0.join("penting.png").exists());
    let p = Proyek::buka(&u.0).unwrap();
    for ke in ["../luar", "a/../../luar", "/luar"] {
        assert!(p.ekspor(&["slime".into()], ke, Target::Godot).is_err());
    }
}

/// folder aset yang ternyata tautan ke luar proyek
#[test]
fn tautan_ke_luar_ditolak() {
    let (u, luar) = (Uji::baru("tautan"), Uji::baru("luar"));
    u.resep("slime", SLIME);
    std::fs::create_dir_all(u.0.join("gd")).unwrap();
    let tautan = u.0.join("gd").join("slime");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&luar.0, &tautan).unwrap();
    // junction tidak butuh hak admin, berbeda dengan symlink
    #[cfg(windows)]
    assert!(
        std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&tautan)
            .arg(&luar.0)
            .output()
            .unwrap()
            .status
            .success()
    );
    let e = u.ekspor(&["slime"]).unwrap_err();
    assert!(e.contains("di luar folder proyek"), "{e}");
    assert_eq!(std::fs::read_dir(&luar.0).unwrap().count(), 0);
    let _ = std::fs::remove_dir(&tautan);
}

#[test]
fn ekspor_ke_folder_luar_hanya_pilihan_pengguna() {
    use uniblend::{mesin::Target, proyek::Proyek};
    let dasar = std::env::temp_dir().join(format!("uniblend-luar-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dasar);
    let (aset, game) = (dasar.join("aset"), dasar.join("game"));
    std::fs::create_dir_all(&game).unwrap();
    let p = Proyek::buka(&aset)
        .unwrap()
        .ekspor_ke(game.to_str())
        .unwrap();
    p.simpan("a", "art a size=8\nrect color=#ff0000\n").unwrap();
    let n = ["a".to_string()];
    p.ekspor(&n, "seni", Target::Godot).unwrap();
    assert!(game.join("seni/a/a.tres").exists() && !aset.join("seni").exists());
    // keluar dari folder itu, atau ekspor mentah yang bisa menimpa, tetap ditolak
    assert!(p.ekspor(&n, "../x", Target::Godot).is_err());
    assert!(p.ekspor(&n, "seni", Target::Mentah).is_err());
    assert!(
        Proyek::buka(&aset)
            .unwrap()
            .ekspor_ke(Some("tidak/ada"))
            .is_err()
    );
    std::fs::remove_dir_all(&dasar).unwrap();
}
