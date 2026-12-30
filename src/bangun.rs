//! Resep menjadi file. Semua ditulis ke folder sementara dulu; kalau ada yang gagal, file lama tidak disentuh.
use crate::geo::Cek as DaftarCek;
use crate::resep::{Adegan, Sprite};
use crate::tabel::{self, MAKS_SEGITIGA, Macam};
use glam::DVec3;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug)]
pub struct Laporan {
    pub ringkas: String,
    pub rinci: Vec<String>,
    pub peringatan: Vec<String>,
    pub file: Vec<String>,
}

/// nama aset jadi nama file, jadi dibatasi ketat
pub fn nama_sah(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 64
        && n.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

pub struct Sementara(pub PathBuf);
impl Sementara {
    pub fn baru(di: &Path) -> Result<Self, String> {
        static URUT: AtomicUsize = AtomicUsize::new(0);
        let p = di.join(format!(
            ".uniblend-tmp-{}-{}",
            std::process::id(),
            URUT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&p)
            .map_err(|e| format!("tidak bisa menulis di {}: {e}", di.display()))?;
        Ok(Sementara(p))
    }
}
impl Drop for Sementara {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn aman<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| {
        Err("kesalahan di dalam UniBlend. Tolong laporkan resep ini sebagai bug".into())
    })
}

/// terapkan token dari file `game.dna` terdekat ($base, $accent, $wear, dll.) ke dalam resep
pub fn terapkan_dna(teks: &str, folder: Option<&Path>) -> String {
    let Some(dir) = folder else {
        return teks.to_string();
    };
    let kandidat = [dir.join("game.dna"), dir.parent().map_or_else(|| dir.join("game.dna"), |p| p.join("game.dna"))];
    let Some(dna_txt) = kandidat.iter().find_map(|p| std::fs::read_to_string(p).ok()) else {
        return teks.to_string();
    };
    let mut pasangan: Vec<(String, String)> = vec![];
    for baris in dna_txt.lines() {
        let trim = baris.trim();
        if trim.is_empty() || trim.starts_with('#') {
            continue;
        }
        for tok in trim.split_whitespace() {
            if let Some((k, v)) = tok.split_once('=') {
                if !k.is_empty() && !v.is_empty() {
                    pasangan.push((format!("${k}"), v.to_string()));
                }
            }
        }
    }
    // urutkan kunci terpanjang dulu agar $primary_dark tidak tertimpa oleh $primary
    pasangan.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
    let mut hasil = teks.to_string();
    for (k, v) in pasangan {
        hasil = hasil.replace(&k, &v);
    }
    hasil
}

/// periksa dan hitung semua hasil di `folder`, tanpa memindahkan apa pun
fn hasilkan(nama: &str, teks: &str, folder: &Path) -> Result<Laporan, String> {
    let teks_dna = terapkan_dna(teks, Some(folder));
    let teks = teks_dna.as_str();
    let seragam = tabel::seragamkan(teks)?;
    let ke = |x: &str| {
        folder
            .join(format!("{nama}{x}"))
            .to_string_lossy()
            .into_owned()
    };
    let mut l = Laporan {
        ringkas: String::new(),
        rinci: vec![],
        peringatan: vec![],
        file: vec![],
    };
    match tabel::macam(teks) {
        Macam::Lagu => l.ringkas = crate::lagu::buat(&seragam, &ke(".wav"))?,
        Macam::Sfx => l.ringkas = crate::lagu::buat_sfx(&seragam, &ke(".wav"))?,
        Macam::Vfx => l.ringkas = crate::vfx::buat(&seragam, nama, &ke(".png"), &ke(".json"))?,
        Macam::Cel2d => l.ringkas = crate::sprite2d::buat(&seragam, nama, &ke(".png"), &ke(".json"))?,
        Macam::Orang => {
            let (_, s) = crate::orang::baca(&seragam)?;
            for q in &s.sprite {
                if !nama_sah(&q.anim) {
                    return Err(format!("nama gerak '{}' tidak sah", q.anim));
                }
            }
            let (baris, cacat) = crate::orang::glb(&s, &ke(".glb"));
            if cacat > 0 {
                return Err(format!("mesh cacat, tidak ada file yang ditulis: {baris}"));
            }
            l.ringkas = baris;
            for q in &s.sprite {
                let png_path = ke(&format!("_{}.png", q.anim));
                l.rinci.push(crate::orang::sprite(&s, q, &png_path));
                tulis_sprite_meta(nama, q, &ke(&format!("_{}.json", q.anim)))?;
            }
        }
        Macam::Benda => benda(nama, &crate::resep::baca(&seragam)?, &ke, &mut l)?,
    }
    let mut f: Vec<String> = std::fs::read_dir(folder)
        .map_err(|e| e.to_string())?
        .filter_map(|e| Some(e.ok()?.file_name().to_string_lossy().into_owned()))
        .collect();
    f.sort();
    l.file = f;
    Ok(l)
}

fn benda(
    nama: &str,
    d: &Adegan,
    ke: &dyn Fn(&str) -> String,
    l: &mut Laporan,
) -> Result<(), String> {
    if d.bagian.is_empty() {
        return Err("resep belum punya bentuk".into());
    }
    if let Some(s) = d.sprite.iter().find(|s| !nama_sah(&s.anim)) {
        return Err(format!(
            "nama sprite '{}' hanya boleh a-z, 0-9, dan _",
            s.anim
        ));
    }
    let (mut lo, mut hi, mut t) = (DVec3::MAX, DVec3::MIN, 0);
    for b in &d.bagian {
        let c: DaftarCek = b.mesh.cek();
        for p in &b.mesh.v {
            if !p.is_finite() {
                return Err(format!("bagian '{}': ada titik tak wajar", b.nama));
            }
            lo = lo.min(*p);
            hi = hi.max(*p)
        }
        t += c.segitiga;
        if c.segitiga == 0 {
            return Err(format!(
                "bagian '{}' kosong, mungkin habis terpotong",
                b.nama
            ));
        }
        if c.terbuka + c.nonmanifold + c.arah_salah > 0 {
            return Err(format!(
                "bagian '{}' cacat: terbuka {}, nonmanifold {}, arah {}. Tidak ada file yang ditulis",
                b.nama, c.terbuka, c.nonmanifold, c.arah_salah
            ));
        }
        if c.gepeng > 0 {
            l.peringatan
                .push(format!("bagian '{}': {} segitiga gepeng", b.nama, c.gepeng))
        }
        l.rinci.push(format!(
            "{} x{}: {} segitiga, {}/{} sisi segi empat, volume {:.3}",
            b.nama, b.salinan, c.segitiga, c.quad, c.poligon, c.volume
        ));
    }
    if t > MAKS_SEGITIGA {
        return Err(format!("{t} segitiga, lebih dari batas {MAKS_SEGITIGA}"));
    }
    let s = hi - lo;
    let bita = crate::keluar::glb(d, &ke(".glb"), 1.0);
    for (i, r) in [(1, 0.5), (2, 0.2)] {
        crate::keluar::glb(d, &ke(&format!("_lod{i}.glb")), r);
    }
    l.ringkas = format!(
        "OK {nama}: ukuran {:.2}x{:.2}x{:.2} m, {t} segitiga, {} KB",
        s.x,
        s.y,
        s.z,
        bita / 1024
    );
    for sp in &d.sprite {
        l.rinci.push(crate::keluar::sprite(
            d,
            sp,
            &ke(&format!("_{}.png", sp.anim)),
        ));
        tulis_sprite_meta(nama, sp, &ke(&format!("_{}.json", sp.anim)))?;
    }
    Ok(())
}

fn tulis_sprite_meta(nama: &str, sp: &Sprite, jalur: &str) -> Result<(), String> {
    let meta = serde_json::json!({
        "image": format!("{nama}_{}.png", sp.anim),
        "normal_map": format!("{nama}_{}_normal.png", sp.anim),
        "animation": sp.anim,
        "frames": sp.frame,
        "frame_width": sp.ukuran,
        "frame_height": sp.ukuran,
        "fps": 8,
        "columns": sp.frame,
        "rows": 1
    });
    let isi = serde_json::to_string_pretty(&meta).map_err(|e| e.to_string())?;
    std::fs::write(jalur, isi).map_err(|e| format!("tidak bisa menulis {jalur}: {e}"))
}

/// periksa tanpa menulis ke proyek
pub fn cek(nama: &str, teks: &str) -> Result<Laporan, String> {
    let s = Sementara::baru(&std::env::temp_dir())?;
    aman(|| hasilkan(nama, teks, &s.0))
}

/// buat semua hasil di `folder`
pub fn bangun(nama: &str, teks: &str, folder: &Path) -> Result<Laporan, String> {
    if !nama_sah(nama) {
        return Err(format!(
            "nama '{nama}' hanya boleh a-z, 0-9, dan _, paling panjang 64"
        ));
    }
    std::fs::create_dir_all(folder)
        .map_err(|e| format!("tidak bisa membuat {}: {e}", folder.display()))?;
    let s = Sementara::baru(folder)?;
    let l = aman(|| hasilkan(nama, teks, &s.0))?;
    for f in &l.file {
        std::fs::rename(s.0.join(f), folder.join(f))
            .map_err(|e| format!("tidak bisa menulis {f}: {e}"))?;
    }
    Ok(l)
}

/// gambar PNG kecil untuk dilihat orang atau AI
pub fn gambar(teks: &str, dari: &str, ukuran: usize) -> Result<Vec<u8>, String> {
    if dari == "grid" {
        return gambar_grid(teks, ukuran);
    }
    let kamera = match dari {
        "depan" => (0., 0.),
        "samping" => (90., 0.),
        "belakang" => (180., 0.),
        "atas" => (0., 90.),
        "putar" => (30., 25.),
        x => {
            return Err(format!(
                "dari '{x}' tidak ada, yang ada: depan, samping, belakang, atas, putar, grid"
            ));
        }
    };
    let s = Sementara::baru(&std::env::temp_dir())?;
    let ke = s.0.join("lihat.png");
    let ke_s = ke.to_string_lossy().into_owned();
    let seragam = tabel::seragamkan(teks)?;
    let q = Sprite {
        anim: "diam".into(),
        frame: 1,
        ukuran: ukuran.clamp(64, 512),
        kamera,
        warna: 8,
    };
    aman(|| {
        match tabel::macam(teks) {
            Macam::Lagu | Macam::Sfx => return Err("resep audio tidak punya gambar".into()),
            Macam::Vfx => {
                crate::vfx::buat(&seragam, "vfx", &ke_s, &s.0.join("vfx.json").to_string_lossy())?;
            }
            Macam::Cel2d => {
                crate::sprite2d::buat(&seragam, "cel2d", &ke_s, &s.0.join("cel2d.json").to_string_lossy())?;
            }
            Macam::Orang => {
                let (_, sifat) = crate::orang::baca(&seragam)?;
                crate::orang::sprite(&sifat, &q, &ke_s);
            }
            Macam::Benda => {
                let d = crate::resep::baca(&seragam)?;
                if d.bagian.is_empty() {
                    return Err("resep belum punya bentuk".into());
                }
                crate::keluar::pratinjau(
                    &d,
                    &Sprite {
                        anim: String::new(),
                        ..q.clone()
                    },
                    &ke_s,
                );
            }
        }
        Ok(())
    })?;
    std::fs::read(&ke).map_err(|e| e.to_string())
}

/// gabungkan 4 sudut (depan, samping, belakang, putar) dalam satu PNG grid 2x2
fn gambar_grid(teks: &str, ukuran: usize) -> Result<Vec<u8>, String> {
    let sel = (ukuran / 2).clamp(64, 256);
    let total = sel * 2;
    let mut kanvas = vec![0u8; total * total * 4];
    let sudut = [("depan", 0, 0), ("samping", sel, 0), ("belakang", 0, sel), ("putar", sel, sel)];
    for (dari, ox, oy) in sudut {
        let bytes = gambar(teks, dari, sel)?;
        let mut dec = png::Decoder::new(std::io::Cursor::new(&bytes));
        dec.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
        let mut reader = dec.read_info().map_err(|e| format!("gagal baca png {dari}: {e}"))?;
        let mut buf = vec![0u8; reader.output_buffer_size().unwrap_or(sel * sel * 4)];
        let info = reader.next_frame(&mut buf).map_err(|e| format!("gagal frame png {dari}: {e}"))?;
        let bpp = match info.color_type {
            png::ColorType::Rgba => 4,
            png::ColorType::Rgb => 3,
            _ => return Err(format!("format png {dari} tidak didukung")),
        };
        let w = (info.width as usize).min(sel);
        let h = (info.height as usize).min(sel);
        for y in 0..h {
            for x in 0..w {
                let si = (y * info.width as usize + x) * bpp;
                let di = ((oy + y) * total + (ox + x)) * 4;
                kanvas[di] = buf[si];
                kanvas[di + 1] = buf[si + 1];
                kanvas[di + 2] = buf[si + 2];
                kanvas[di + 3] = if bpp == 4 { buf[si + 3] } else { 255 };
            }
        }
    }
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, total as u32, total as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().map_err(|e| e.to_string())?;
        w.write_image_data(&kanvas).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

#[cfg(test)]
mod uji_fase1 {
    use super::*;

    #[test]
    fn bom_utf8_terbaca() {
        let resep = "\u{feff}mat kayu #8f5a2e\nbox badan kayu size=1,1,1\n";
        let l = cek("uji_bom", resep).expect("resep dengan UTF-8 BOM harus lolos");
        assert!(l.ringkas.starts_with("OK uji_bom"));
    }

    #[test]
    fn sprite_meta_json_terbuat() {
        let resep = include_str!("../contoh/peti.resep");
        let s = Sementara::baru(&std::env::temp_dir()).unwrap();
        let l = bangun("peti", resep, &s.0).expect("peti harus berhasil dibangun");
        assert!(l.file.iter().any(|f| f == "peti_buka.json"), "harus ada peti_buka.json: {:?}", l.file);
        let json_txt = std::fs::read_to_string(s.0.join("peti_buka.json")).unwrap();
        let v: serde_json::Value = serde_json::from_str(&json_txt).unwrap();
        assert_eq!(v["image"], "peti_buka.png");
        assert_eq!(v["animation"], "buka");
        assert!(v["frames"].as_u64().unwrap() >= 1);
    }

    #[test]
    fn gambar_grid_menghasilkan_png() {
        let resep = "mat kayu #8f5a2e\nbox badan kayu size=1,1,1\n";
        let png = gambar(resep, "grid", 256).expect("grid preview harus berhasil");
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    }

    #[test]
    fn emissive_dan_hirarki_engsel() {
        let resep = "\
mat kayu #6e4526 roughness=0.8
mat kristal #00b8ff emissive=#00ffff roughness=0.2
box bahu kayu size=0.4,0.6,0.4 at=0,1.0,0
box lengan kayu size=0.3,0.6,0.3 at=0,0.4,0
box permata kristal size=0.25,0.25,0.25 at=0,0.0,0
hinge atas at=0,1.3,0 axis=x parts=bahu
hinge bawah at=0,0.7,0 axis=x parent=atas parts=lengan,permata
anim ayun hinge=bawah 0:0 0.5:45 1:0
";
        let s = Sementara::baru(&std::env::temp_dir()).unwrap();
        let l = bangun("lengan_sihir", resep, &s.0).expect("model hierarki + emissive harus lolos");
        assert!(l.ringkas.starts_with("OK lengan_sihir"));
        let glb_bytes = std::fs::read(s.0.join("lengan_sihir.glb")).unwrap();
        let json_len = u32::from_le_bytes(glb_bytes[12..16].try_into().unwrap()) as usize;
        let gltf: serde_json::Value =
            serde_json::from_slice(&glb_bytes[20..20 + json_len]).unwrap();
        assert!(gltf["materials"][1].get("emissiveFactor").is_some(), "emissiveFactor harus ada");
        let atas = gltf["nodes"].as_array().unwrap().iter().find(|n| n["name"] == "atas").unwrap();
        assert!(atas["children"].as_array().unwrap().len() == 1, "engsel atas harus punya 1 anak (bawah)");
    }

    #[test]
    fn vertex_ao_dan_easing_anim() {
        let resep = "\
mat kayu #8f5a2e
box tiang kayu size=0.4,1.2,0.4 at=0,0.6,0
hinge poros at=0,0,0 axis=z parts=tiang
anim ayun hinge=poros ease=out 0:0 1:90
";
        let s = Sementara::baru(&std::env::temp_dir()).unwrap();
        let l = bangun("tiang_ease", resep, &s.0).expect("easing + vertex AO harus lolos");
        assert!(l.ringkas.starts_with("OK tiang_ease"));
        let glb_bytes = std::fs::read(s.0.join("tiang_ease.glb")).unwrap();
        let json_len = u32::from_le_bytes(glb_bytes[12..16].try_into().unwrap()) as usize;
        let gltf: serde_json::Value =
            serde_json::from_slice(&glb_bytes[20..20 + json_len]).unwrap();
        assert!(
            gltf["meshes"][0]["primitives"][0]["attributes"].get("COLOR_0").is_some(),
            "COLOR_0 (Vertex AO + Gradient) harus diekspor"
        );
        let input_acc = gltf["animations"][0]["samplers"][0]["input"].as_u64().unwrap() as usize;
        let kf_count = gltf["accessors"][input_acc]["count"].as_u64().unwrap();
        assert_eq!(kf_count, 9, "ease=out harus sub-sample 1 segmen menjadi 9 keyframe halus");
    }

    #[test]
    fn vfx_flipbook_dan_json() {
        let resep = "vfx api style=burst color=#ff5500 core=#fff0a0 frames=8 size=64 seed=7\n";
        let s = Sementara::baru(&std::env::temp_dir()).unwrap();
        let l = bangun("api_ledak", resep, &s.0).expect("vfx harus berhasil dibangun");
        assert!(l.ringkas.starts_with("OK vfx api_ledak"));
        assert!(s.0.join("api_ledak.png").exists());
        assert!(s.0.join("api_ledak.json").exists());
    }

    #[test]
    fn lagu_humanize_berhasil() {
        let resep = "\
song bpm=120 key=D scale=minor humanize=0.25
chords 1
melody 1 - 3 5 6 5 3 2
drum k.h.s.h.k.k.s.h.
";
        let s = Sementara::baru(&std::env::temp_dir()).unwrap();
        let l = bangun("bgm_pro", resep, &s.0).expect("lagu dengan humanize harus berhasil");
        assert!(l.ringkas.starts_with("OK lagu:"));
        assert!(s.0.join("bgm_pro.wav").exists());
    }

    #[test]
    fn loft_berongga_dan_gerigi_lolos() {
        let resep = "\
mat jubah #243b70
loft badan jubah p=0.42,0.38,0.20,0;0.34,0.30,0.85,0;0.24,0.22,1.20,0 seg=12 thick=0.05 jagged=0.14 teeth=6
cut badan size=0.35,0.40,0.40 at=0,1.0,0.22 rot=15,0,0
";
        let l = cek("jubah_loft", resep).expect("loft berongga + gerigi + cut rot harus lolos 0 cacat");
        assert!(l.ringkas.starts_with("OK jubah_loft"));
    }

    #[test]
    fn sculpt_shell_dan_cut_lolos() {
        let resep = "\
mat tudung #f5b82e
sculpt tudung_kuning tudung p=0,1.4,0,0.42 shell=0.06 cut=0,1.34,0.32,0.28 blend=0.04 triangles=1600
";
        let l = cek("tudung_sdf", resep).expect("sculpt shell + smooth_subtract harus lolos 0 cacat");
        assert!(l.ringkas.starts_with("OK tudung_sdf"));
    }

    #[test]
    fn cel2d_sprite_dan_slash() {
        let resep = "\
cel2d knight size=128 frames=4 fps=12 outline=#0d0f18 thickness=3.0
poly jubah #3b4b6b p=35,52;65,52;74,84;58,78;50,86;42,78;26,84 shade=#232d42 wave=3.5,0
oval topeng #f4f2eb at=50,36 r=17,14 shade=#d8d4c8 bob=1.5,0
slash tebasan #a8ecff at=58,56 r=36,20 arc=-65,65 core=#ffffff vis=1,2
";
        let s = Sementara::baru(&std::env::temp_dir()).unwrap();
        let l = bangun("knight_cel", resep, &s.0).expect("cel2d harus berhasil dibangun");
        assert!(l.ringkas.starts_with("OK cel2d knight_cel"));
        assert!(s.0.join("knight_cel.png").exists());
        assert!(s.0.join("knight_cel.json").exists());
    }

    #[test]
    fn pbr_tekstur_dan_spatial_mates() {
        let resep = "\
mat beton #586070 tex=concrete wear=0.35
mat baja #444e5e tex=metal wear=0.3 metallic=0.8 roughness=0.3
box dasar beton size=10,0.5,10 at=0,-0.25,0
box menara baja size=2,3,2 on=dasar.top at=3.5,0,3.5 symmetry=xz
";
        let s = Sementara::baru(&std::env::temp_dir()).unwrap();
        let l = bangun("uji_pbr", resep, &s.0).expect("PBR + spatial mates + symmetry harus lolos");
        assert!(l.ringkas.starts_with("OK uji_pbr"));
        let glb_bytes = std::fs::read(s.0.join("uji_pbr.glb")).unwrap();
        let json_len = u32::from_le_bytes(glb_bytes[12..16].try_into().unwrap()) as usize;
        let gltf: serde_json::Value =
            serde_json::from_slice(&glb_bytes[20..20 + json_len]).unwrap();
        assert_eq!(gltf["images"].as_array().unwrap().len(), 4, "2 material x (albedo + normal) = 4 embedded PNG");
        assert!(gltf["materials"][0].get("normalTexture").is_some(), "normalTexture harus tertanam");
    }

    #[test]
    fn voronoi_fracture_watertight() {
        let resep = "\
mat beton #586070 tex=concrete wear=0.4
box cover beton size=2.4,1.2,0.5 bevel=0.04 at=0,0.6,0 fracture=6 seed=7
";
        let s = Sementara::baru(&std::env::temp_dir()).unwrap();
        let l = bangun("cover_pecah", resep, &s.0).expect("voronoi fracture harus 100% watertight 0 cacat");
        assert!(l.ringkas.starts_with("OK cover_pecah"));
        let glb_bytes = std::fs::read(s.0.join("cover_pecah.glb")).unwrap();
        let json_len = u32::from_le_bytes(glb_bytes[12..16].try_into().unwrap()) as usize;
        let gltf: serde_json::Value =
            serde_json::from_slice(&glb_bytes[20..20 + json_len]).unwrap();
        let nodes = gltf["nodes"].as_array().unwrap();
        assert!(nodes.len() >= 6, "harus ada >= 6 node pecahan independen, dapat {}", nodes.len());
    }

    #[test]
    fn game_dna_style_lock() {
        let s = Sementara::baru(&std::env::temp_dir()).unwrap();
        std::fs::write(
            s.0.join("game.dna"),
            "dna cyber\npalette wall=#1a2233 neon=#00e5ff\nsurface wear=0.45\n",
        )
        .unwrap();
        let resep = "mat dinding $wall tex=concrete wear=$wear\nmat lampu $neon emissive=$neon\nbox b dinding size=2,2,1\n";
        let l = bangun("uji_dna", resep, &s.0).expect("resep memakai token $game.dna harus lolos");
        assert!(l.ringkas.starts_with("OK uji_dna"));
    }

    #[test]
    fn dead_cells_2d_normal_map_dan_collider() {
        let resep = include_str!("../contoh/peti.resep");
        let s = Sementara::baru(&std::env::temp_dir()).unwrap();
        let l = bangun("peti", resep, &s.0).expect("peti harus berhasil");
        assert!(
            l.file.iter().any(|f| f == "peti_buka_normal.png"),
            "Dead Cells 2D normal map harus otomatis diekspor: {:?}",
            l.file
        );

        let map_resep = "mat beton #555a64\nbox lantai beton size=10,0.5,10 collider=mesh\n";
        let s2 = Sementara::baru(&std::env::temp_dir()).unwrap();
        bangun("arena_col", map_resep, &s2.0).expect("arena collider harus berhasil");
        let glb = std::fs::read(s2.0.join("arena_col.glb")).unwrap();
        let jlen = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let gltf: serde_json::Value = serde_json::from_slice(&glb[20..20 + jlen]).unwrap();
        assert!(
            gltf["nodes"].as_array().unwrap().iter().any(|n| n["name"] == "badan-col"),
            "node Godot -col harus dibuat otomatis"
        );
    }

    #[test]
    fn adaptive_music_stems_terbuat() {
        let resep = "\
song bpm=128 key=D scale=minor humanize=0.2 stems=yes
chords 1
melody 1 - 3 5 6 5 3 2
drum k.h.s.h.k.k.s.h.
";
        let s = Sementara::baru(&std::env::temp_dir()).unwrap();
        let l = bangun("tema_adaptif", resep, &s.0).expect("adaptive stems harus berhasil");
        assert!(l.ringkas.contains("adaptive stems"));
        for suf in ["_calm.wav", "_combat.wav", "_boss.wav"] {
            assert!(
                s.0.join(format!("tema_adaptif{suf}")).exists(),
                "stem {suf} harus terbuat"
            );
        }
    }
}

/// contoh yang ikut di dalam program
pub const CONTOH: &[(&str, &str, &str)] = &[
    (
        "tong",
        "tong kayu dengan gelang besi",
        include_str!("../contoh/tong.resep"),
    ),
    (
        "peti",
        "peti harta yang bisa dibuka, dengan sprite",
        include_str!("../contoh/peti.resep"),
    ),
    (
        "pohon",
        "pohon rindang",
        include_str!("../contoh/pohon.resep"),
    ),
    (
        "budi",
        "karakter kartun, rambut acak",
        include_str!("../contoh/budi.resep"),
    ),
    (
        "sari",
        "karakter kartun, rambut bob",
        include_str!("../contoh/sari.resep"),
    ),
    (
        "joko",
        "karakter kartun, badan besar",
        include_str!("../contoh/joko.resep"),
    ),
    (
        "tema",
        "musik latar yang bisa diulang",
        include_str!("../contoh/tema.resep"),
    ),
];

pub const PANDUAN: &str = include_str!("../PANDUAN.md");
