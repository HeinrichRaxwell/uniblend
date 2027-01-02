//! Studio: halaman web lokal untuk melihat, mengubah, dan mengekspor aset.
//! Server HTTP kecil yang hanya mendengarkan di 127.0.0.1.
use crate::bangun::{self, CONTOH, Laporan};
use crate::cetak::sprite;
use crate::gubah;
use crate::lukis;
use crate::mesin::Target;
use crate::proyek::Proyek;
use crate::pustaka;
use crate::rangka;
use crate::suara;
use crate::tabel;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const HALAMAN: &str = include_str!("index.html");
const PENAMPIL: &str = include_str!("penampil.js");
const APLIKASI: &str = include_str!("app.js");
const GERAK: &str = include_str!("gerak.js");
const RIG2D: &str = include_str!("rig2d.js");
const EDITOR: &str = include_str!("lukis.js");
const KUAS: &str = include_str!("kuas.js");
const PUTAR: &str = include_str!("putar.js");
const PILIHAN: &str = include_str!("pilihan.js");
const KANVAS: &str = include_str!("kanvas.js");
const WARNA: &str = include_str!("warna.js");
const RANGKA: &str = include_str!("rangka.js");
const CETAK: &str = include_str!("cetak.js");
const SUARA: &str = include_str!("suara.js");
const TANDA: &[u8] = include_bytes!("../../aset/uniblend.png");
const IKON: &str = include_str!("ikon.js");
const GAYA: &str = include_str!("gaya.css");
const MAKS_BADAN: usize = 128 * 1024;
/// gambar dikirim sebagai piksel, jadi jauh lebih besar dari resep
const MAKS_GAMBAR: usize = 32 << 20;
const MAKS_KEPALA: u64 = 16 * 1024;

pub struct Studio {
    soket: TcpListener,
    proyek: Arc<Mutex<Proyek>>,
    /// banyaknya halaman studio yang sedang terbuka
    terbuka: Arc<AtomicUsize>,
}

struct Balasan {
    status: u16,
    jenis: &'static str,
    isi: Vec<u8>,
}
fn balas(status: u16, jenis: &'static str, isi: impl Into<Vec<u8>>) -> Balasan {
    Balasan {
        status,
        jenis,
        isi: isi.into(),
    }
}
fn json_balas(v: Value) -> Balasan {
    balas(200, "application/json", v.to_string())
}
fn galat(status: u16, pesan: &str) -> Balasan {
    balas(
        status,
        "application/json",
        json!({ "error": pesan }).to_string(),
    )
}

struct Permintaan {
    metode: String,
    jalur: String,
    host: String,
    asal: Option<String>,
    jenis: String,
    badan: Vec<u8>,
}

fn baca(aliran: &mut impl Read) -> Option<Permintaan> {
    let mut r = BufReader::new(aliran);
    let (mut baris, mut panjang) = (String::new(), 0usize);
    let mut p = Permintaan {
        metode: String::new(),
        jalur: String::new(),
        host: String::new(),
        asal: None,
        jenis: String::new(),
        badan: vec![],
    };
    let mut kepala = (&mut r).take(MAKS_KEPALA);
    kepala.read_line(&mut baris).ok()?;
    let mut bagian = baris.split_whitespace();
    p.metode = bagian.next()?.to_string();
    p.jalur = bagian.next()?.to_string();
    loop {
        baris.clear();
        if kepala.read_line(&mut baris).ok()? == 0 {
            return None;
        }
        if baris.trim_end().is_empty() {
            break;
        }
        let (n, v) = baris.split_once(':')?;
        let v = v.trim();
        match n.to_ascii_lowercase().as_str() {
            "content-length" => panjang = v.parse().ok()?,
            "content-type" => p.jenis = v.to_ascii_lowercase(),
            "host" => p.host = v.to_ascii_lowercase(),
            "origin" => p.asal = Some(v.to_ascii_lowercase()),
            _ => {}
        }
    }
    let batas = match p.jalur.as_str() {
        "/api/art" | "/api/canvas" | "/api/rig2d" | "/api/import" | "/api/paint" => MAKS_GAMBAR,
        _ => MAKS_BADAN,
    };
    if panjang > batas {
        return None;
    }
    p.badan = vec![0; panjang];
    r.read_exact(&mut p.badan).ok()?;
    Some(p)
}

/// hanya nama file hasil yang boleh diambil: tanpa folder, ekstensi terbatas
fn jenis_hasil(nama: &str) -> Option<&'static str> {
    let (dasar, ujung) = nama.rsplit_once('.')?;
    let sah = !dasar.is_empty()
        && dasar
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    match ujung {
        "glb" if sah => Some("model/gltf-binary"),
        "png" if sah => Some("image/png"),
        "wav" if sah => Some("audio/wav"),
        "json" if sah => Some("application/json"),
        "aseprite" | "tres" if sah => Some("application/octet-stream"),
        _ => None,
    }
}

fn laporan(nama: &str, resep: String, l: Result<Laporan, String>) -> Value {
    let jenis = tabel::macam(&resep).nama();
    match l {
        Ok(l) => {
            json!({"name": nama, "recipe": resep, "kind": jenis, "ok": true, "summary": l.ringkas, "warnings": l.peringatan, "files": l.file, "frames": l.frames, "sheetFrames": l.frame_lembar})
        }
        Err(e) => {
            json!({"name": nama, "recipe": resep, "kind": jenis, "ok": false, "error": e, "files": []})
        }
    }
}

fn layani(p: &Permintaan, proyek: &Mutex<Proyek>, port: u16) -> Balasan {
    // Host diperiksa supaya situs lain tidak bisa memakai DNS untuk mencapai studio
    if p.host != format!("127.0.0.1:{port}") && p.host != format!("localhost:{port}") {
        return galat(403, "host tidak dikenal");
    }
    let (jalur, tanya) = p.jalur.split_once('?').unwrap_or((&p.jalur, ""));
    if p.metode == "GET" && jalur == "/api/thumb" {
        // bisa lama untuk model berat, jadi tidak menahan proyek
        if let Some(n) = tanya.strip_prefix("example=") {
            return match pustaka::sampul_contoh(n) {
                Ok(d) => balas(200, "image/png", d),
                Err(e) => galat(404, &e),
            };
        }
        let (resep, root) = {
            let q = proyek.lock().unwrap_or_else(|e| e.into_inner());
            let n = tanya.split('&').next().unwrap_or("");
            let r = match n.split_once('=') {
                Some(("name", n)) => q.baca(n).ok(),
                _ => None,
            };
            (r, q.root.clone())
        };
        return match resep.map(|r| pustaka::sampul(&r, &root)) {
            Some(Ok(d)) => balas(200, "image/png", d),
            _ => galat(404, "tidak ada gambar"),
        };
    }
    let proyek = proyek.lock().unwrap_or_else(|e| e.into_inner());
    match (p.metode.as_str(), jalur) {
        ("GET", "/") => balas(200, "text/html; charset=utf-8", HALAMAN),
        ("GET", "/app.js") => balas(200, "text/javascript; charset=utf-8", APLIKASI),
        ("GET", "/penampil.js") => balas(200, "text/javascript; charset=utf-8", PENAMPIL),
        ("GET", "/lukis.js") => balas(200, "text/javascript; charset=utf-8", EDITOR),
        ("GET", "/kuas.js") => balas(200, "text/javascript; charset=utf-8", KUAS),
        ("GET", "/gerak.js") => balas(200, "text/javascript; charset=utf-8", GERAK),
        ("GET", "/rig2d.js") => balas(200, "text/javascript; charset=utf-8", RIG2D),
        ("GET", "/putar.js") => balas(200, "text/javascript; charset=utf-8", PUTAR),
        ("GET", "/pilihan.js") => balas(200, "text/javascript; charset=utf-8", PILIHAN),
        ("GET", "/kanvas.js") => balas(200, "text/javascript; charset=utf-8", KANVAS),
        ("GET", "/warna.js") => balas(200, "text/javascript; charset=utf-8", WARNA),
        ("GET", "/rangka.js") => balas(200, "text/javascript; charset=utf-8", RANGKA),
        ("GET", "/cetak.js") => balas(200, "text/javascript; charset=utf-8", CETAK),
        ("GET", "/suara.js") => balas(200, "text/javascript; charset=utf-8", SUARA),
        ("GET", "/ikon.js") => balas(200, "text/javascript; charset=utf-8", IKON),
        ("GET", "/gaya.css") => balas(200, "text/css; charset=utf-8", GAYA),
        ("GET", "/api/art" | "/api/sound" | "/api/rig") => {
            let nama = tanya.strip_prefix("name=").unwrap_or("");
            let buka = match jalur {
                "/api/art" => lukis::buka,
                "/api/sound" => suara::buka,
                _ => rangka::buka,
            };
            match proyek.baca(nama) {
                Ok(r) => match buka(&r, &proyek.root) {
                    Ok(d) => json_balas(d),
                    Err(e) => galat(422, &e),
                },
                Err(e) => galat(404, &e),
            }
        }
        ("GET", "/api/version") => match proyek.baca(tanya.strip_prefix("name=").unwrap_or("")) {
            Ok(r) => json_balas(json!(lukis::versi(&r, &proyek.root))),
            Err(e) => galat(404, &e),
        },
        ("GET", "/api/critique") => {
            let nama = tanya.strip_prefix("name=").unwrap_or("");
            // musik panjang perlu beberapa detik, jadi proyek tidak ditahan selama itu
            let q = Proyek {
                root: proyek.root.clone(),
                tujuan: proyek.tujuan.clone(),
            };
            drop(proyek);
            match q.baca(nama).map(|_| q.periksa(nama)) {
                Ok(Ok(t)) => json_balas(t.iter().map(|t| t.json()).collect()),
                Ok(Err(e)) => galat(422, &e),
                Err(e) => galat(404, &e),
            }
        }
        ("GET", "/api/open") => json_balas(json!(true)),
        ("GET", "/uniblend.png") => balas(200, "image/png", TANDA),
        ("GET", "/api/folder") => json_balas(json!(proyek.root.display().to_string())),
        ("GET", "/api/export") => json_balas(json!({
            "base": proyek.tujuan.display().to_string(),
            "outside": proyek.tujuan != proyek.root,
        })),
        ("GET", "/api/library") => json_balas(proyek.pustaka()),
        ("GET", "/api/assets") => json_balas(json!(proyek.daftar())),
        ("GET", "/api/examples") => json_balas(json!(
            CONTOH
                .iter()
                .map(|c| json!({"name": c.0, "about": c.1, "recipe": c.2, "kind": tabel::macam(c.2).nama()}))
                .collect::<Vec<_>>()
        )),
        ("GET", "/api/asset") => {
            let nama = tanya.strip_prefix("name=").unwrap_or("");
            match proyek.baca(nama) {
                Ok(r) => {
                    // hanya hasilnya yang dibuat ulang; resepnya tidak disentuh
                    let l = bangun::bangun(nama, &r, &proyek.root);
                    json_balas(laporan(nama, r, l))
                }
                Err(e) => galat(404, &e),
            }
        }
        ("GET", j) if j.starts_with("/file/") => {
            let nama = &j["/file/".len()..];
            let Some(jenis) = jenis_hasil(nama) else {
                return galat(404, "tidak ada");
            };
            let berkas = proyek.root.join(nama);
            let biasa = berkas.symlink_metadata().is_ok_and(|m| m.is_file());
            match biasa.then(|| std::fs::read(&berkas)) {
                Some(Ok(d)) => balas(200, jenis, d),
                _ => galat(404, "tidak ada"),
            }
        }
        ("POST", "/api/build" | "/api/export" | "/api/art" | "/api/canvas" | "/api/sound" | "/api/rig" | "/api/rig2d" | "/api/compose" | "/api/import" | "/api/manage" | "/api/style" | "/api/paint" | "/api/sprite" | "/api/render") => {
            // formulir dari situs lain tidak bisa mengirim JSON tanpa izin CORS
            if !p.jenis.starts_with("application/json") {
                return galat(415, "harus application/json");
            }
            if p.asal
                .as_ref()
                .is_some_and(|a| *a != format!("http://{}", p.host))
            {
                return galat(403, "asal ditolak");
            }
            let Ok(b) = serde_json::from_slice::<Value>(&p.badan) else {
                return galat(400, "JSON tidak terbaca");
            };
            let teks = |n: &str| b[n].as_str().unwrap_or("").to_string();
            let nama = teks("name");
            if jalur == "/api/import" {
                return match lukis::dari_base64(&teks("data")).and_then(|d| lukis::impor(&d)) {
                    Ok(d) => json_balas(d),
                    Err(e) => galat(400, &e),
                };
            }
            if jalur == "/api/paint" {
                // hanya menghitung dari kiriman, jadi proyek dilepas
                drop(proyek);
                return crate::kuas::minta(&b).map_or_else(|e| galat(422, &e), json_balas);
            }
            if jalur == "/api/style" {
                let daftar: Option<Vec<String>> = b["names"]
                    .as_array()
                    .and_then(|l| l.iter().map(|n| n.as_str().map(String::from)).collect());
                let Some(daftar) = daftar else {
                    return galat(400, "'names' harus daftar teks");
                };
                return match proyek.pelajari_gaya(&daftar) {
                    Ok(g) => {
                        json_balas(json!({"ok": true, "summary": g.ringkas(), "style": g.json()}))
                    }
                    Err(e) => galat(422, &e),
                };
            }
            if jalur == "/api/art" {
                return simpan_gambar(&proyek, &nama, &b);
            }
            if jalur == "/api/canvas" {
                // hanya menghitung; yang menyimpan tetap /api/art
                let root = proyek.root.clone();
                drop(proyek);
                return crate::kanvas::pratinjau(&nama, &b, &root)
                    .map_or_else(|e| galat(422, &e), json_balas);
            }
            if jalur == "/api/rig" {
                return simpan_teks(&proyek, &nama, &b, rangka::susun);
            }
            if jalur == "/api/sound" {
                return simpan_teks(&proyek, &nama, &b, suara::susun);
            }
            if jalur == "/api/rig2d" {
                let root = proyek.root.clone();
                drop(proyek);
                return crate::tokoh::usul(&b, &root).map_or_else(|e| galat(422, &e), json_balas);
            }
            if jalur == "/api/compose" {
                // mahal, tapi tidak menyentuh file: proyek dilepas supaya studio tetap lancar
                let root = proyek.root.clone();
                drop(proyek);
                return usul(&b, &root).map_or_else(|e| galat(422, &e), json_balas);
            }
            if jalur == "/api/render" || (jalur == "/api/sprite" && b["preview"] == json!(true)) {
                // hanya menghitung, jadi proyek tidak ditahan
                let root = proyek.root.clone();
                drop(proyek);
                let r = if jalur == "/api/render" {
                    sprite::ulang(&b, &root)
                } else {
                    sprite::Opsi::dari_json(&b).and_then(|o| sprite::pratinjau(&o, &root))
                };
                return r.map_or_else(|e| galat(422, &e), json_balas);
            }
            if jalur == "/api/sprite" {
                let r = sprite::Opsi::dari_json(&b).and_then(|o| sprite::buat(&proyek, &nama, &o));
                return r.map_or_else(
                    |e| galat(422, &e),
                    |l| json_balas(json!({"ok": true, "summary": l.ringkas})),
                );
            }
            if jalur == "/api/manage" {
                let ke = teks("to");
                let r = match b["action"].as_str() {
                    Some("rename") => proyek.ganti_nama(&nama, &ke).map(|_| json!({"name": ke})),
                    Some("duplicate") => proyek.gandakan(&nama, &ke).map(|_| json!({"name": ke})),
                    Some("delete") => {
                        let tertaut = proyek.dipakai_oleh(&nama);
                        proyek.buang(&nama).map(|t| json!({"trash": t, "linked": tertaut}))
                    }
                    Some("restore") => proyek
                        .pulihkan(&teks("trash"))
                        .map(|n| json!({"name": n})),
                    _ => Err("'action' tidak dikenal".into()),
                };
                return r.map_or_else(|e| galat(400, &e), json_balas);
            }
            if jalur == "/api/export" {
                // satu aset (`name`) atau beberapa (`names`)
                let banyak: Vec<String> = match b["names"].as_array() {
                    Some(l) => l.iter().filter_map(|x| x.as_str().map(String::from)).collect(),
                    None => vec![nama],
                };
                let hasil = Target::baca(&teks("target"))
                    .and_then(|t| proyek.ekspor(&banyak, &teks("to"), t));
                return match hasil {
                    Ok(e) => json_balas(json!({
                        "ok": true,
                        "to": e.ke,
                        "files": e.file,
                        "written": e.ditulis,
                        "removed": e.dihapus,
                        "notes": e.catatan,
                    })),
                    Err(e) => galat(400, &e),
                };
            }
            let mut resep = teks("recipe");
            if b["example"] == json!(true) && proyek.ada(&nama) == Ok(false) {
                match proyek.siapkan_contoh(&nama, &resep) {
                    Ok(r) => resep = r,
                    Err(e) => return galat(400, &e),
                }
            }
            match proyek.ada(&nama) {
                Ok(true) if b["new"] == json!(true) => {
                    galat(409, &format!("aset '{nama}' sudah ada"))
                }
                Ok(_) => {
                    let l = proyek.simpan(&nama, &resep);
                    json_balas(laporan(&nama, resep, l))
                }
                Err(e) => galat(400, &e),
            }
        }
        _ => galat(404, "tidak ada"),
    }
}

/// Versi yang dipegang editor harus sama dengan di disk, supaya perubahan AI tidak tertimpa.
fn cek_versi(proyek: &Proyek, nama: &str, b: &Value) -> Result<(), Balasan> {
    let kini = match proyek.ada(nama) {
        Ok(true) => proyek.baca(nama).ok(),
        Ok(false) => None,
        Err(e) => return Err(galat(400, &e)),
    };
    let kini = kini.map(|r| lukis::versi(&r, &proyek.root));
    if kini.as_deref() != b["version"].as_str() {
        return Err(galat(
            409,
            if b["version"].is_null() {
                "nama aset sudah dipakai"
            } else {
                "aset berubah di luar editor"
            },
        ));
    }
    Ok(())
}

/// simpan dokumen editor yang hasilnya hanya resep
fn simpan_teks(
    proyek: &Proyek,
    nama: &str,
    b: &Value,
    susun: fn(&Value, &Path) -> Result<String, String>,
) -> Balasan {
    if let Err(g) = cek_versi(proyek, nama, b) {
        return g;
    }
    let hasil = susun(b, &proyek.root).and_then(|r| proyek.simpan(nama, &r).map(|l| (r, l)));
    match hasil {
        Ok((r, l)) => json_balas(json!({
            "ok": true,
            "version": lukis::versi(&r, &proyek.root),
            "recipe": r,
            "summary": l.ringkas,
            "warnings": l.peringatan,
            "files": l.file,
        })),
        Err(e) => galat(422, &e),
    }
}

/// Usul untuk dokumen editor yang dikirim; tidak ada yang disimpan.
fn usul(b: &Value, root: &Path) -> Result<Value, String> {
    let resep = suara::susun(b, root)?;
    let seragam = suara::seragam(&resep, root)?;
    let seed = b["seed"].as_u64().unwrap_or(1);
    match b["action"].as_str() {
        Some("chords") => {
            let bar = suara::Lagu::baca(&seragam)?.akor.len();
            let (akor, minor) = gubah::akor(b["mood"].as_str().unwrap_or(""), bar, seed)?;
            Ok(json!({"chords": akor, "scale": if minor { "minor" } else { "major" }}))
        }
        Some("melody") => {
            let m = gubah::melodi(&suara::Lagu::baca(&seragam)?.akor, seed);
            Ok(json!({"steps": m.iter().map(|l| l.json()).collect::<Vec<_>>()}))
        }
        Some("variations") => gubah::variasi(&suara::Efek::baca(&seragam)?, seed)
            .iter()
            .map(|e| {
                let wav = gubah::wav_efek(&suara::tulis_efek(&resep, root, e)?, root)?;
                let mut v = e.json();
                v["wav"] = json!(crate::mcp::base64(&wav));
                Ok(v)
            })
            .collect::<Result<Vec<_>, String>>()
            .map(|l| json!({"variations": l})),
        _ => Err("'action' harus chords, melody, atau variations".into()),
    }
}

fn simpan_gambar(proyek: &Proyek, nama: &str, b: &Value) -> Balasan {
    if let Err(g) = cek_versi(proyek, nama, b) {
        return g;
    }
    let hasil = lukis::susun(nama, b, &proyek.root).and_then(|s| {
        let l = proyek.simpan_lukisan(nama, &s)?;
        let tepi = if b["smooth"] == json!(true) {
            let mut d = lukis::buka(&s.resep, &proyek.root)?;
            [d["outlineCels"].take(), d["outlineStill"].take()]
        } else {
            [Value::Null, Value::Null]
        };
        Ok((s, l, tepi))
    });
    match hasil {
        Ok((s, l, [tepi, tepi_diam])) => json_balas(json!({
            "ok": true,
            "version": lukis::versi(&s.resep, &proyek.root),
            "recipe": s.resep,
            "summary": l.ringkas,
            "warnings": l.peringatan,
            "files": l.file,
            "outlineCels": tepi,
            "outlineStill": tepi_diam,
        })),
        Err(e) => galat(422, &e),
    }
}

/// Selama halaman terbuka, sambungan ini tetap hidup; putusnya berarti jendela ditutup.
fn jaga(aliran: &mut TcpStream, terbuka: &AtomicUsize) {
    terbuka.fetch_add(1, Ordering::Relaxed);
    let kepala =
        "HTTP/1.1 200 -\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\n\r\n";
    let mut hidup = aliran.write_all(kepala.as_bytes()).is_ok();
    while hidup {
        std::thread::sleep(Duration::from_secs(1));
        hidup = aliran.write_all(b": \n\n").is_ok();
    }
    terbuka.fetch_sub(1, Ordering::Relaxed);
}

fn sambungan(mut aliran: TcpStream, proyek: &Mutex<Proyek>, port: u16, terbuka: &AtomicUsize) {
    let batas = Some(Duration::from_secs(10));
    if aliran.set_read_timeout(batas).is_err() || aliran.set_write_timeout(batas).is_err() {
        return;
    }
    let b = match baca(&mut aliran) {
        Some(p) => {
            let b = layani(&p, proyek, port);
            if b.status == 200 && p.jalur == "/api/open" {
                return jaga(&mut aliran, terbuka);
            }
            b
        }
        None => galat(400, "permintaan tidak terbaca"),
    };
    let kepala = format!(
        "HTTP/1.1 {} -\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\
         X-Content-Type-Options: nosniff\r\n\
         Content-Security-Policy: default-src 'self'; img-src 'self' blob:; style-src 'self' 'unsafe-inline'\r\n\
         Connection: close\r\n\r\n",
        b.status,
        b.jenis,
        b.isi.len()
    );
    let _ = aliran
        .write_all(kepala.as_bytes())
        .and_then(|_| aliran.write_all(&b.isi));
}

impl Studio {
    /// port 0 = pilih port kosong
    pub fn baru(root: &Path, port: u16) -> Result<Self, String> {
        Studio::dengan_tujuan(root, port, None)
    }

    /// `ekspor_ke`: folder ekspor di luar proyek, pilihan pengguna di baris perintah
    pub fn dengan_tujuan(root: &Path, port: u16, ekspor_ke: Option<&str>) -> Result<Self, String> {
        let soket = TcpListener::bind(("127.0.0.1", port))
            .map_err(|e| format!("port {port} tidak bisa dipakai: {e}. Coba --port lain"))?;
        Ok(Studio {
            soket,
            proyek: Arc::new(Mutex::new(Proyek::buka(root)?.ekspor_ke(ekspor_ke)?)),
            terbuka: Arc::default(),
        })
    }

    pub fn alamat(&self) -> SocketAddr {
        self.soket.local_addr().expect("soket sudah terikat")
    }

    pub fn terbuka(&self) -> Arc<AtomicUsize> {
        self.terbuka.clone()
    }

    pub fn jalan(&self) {
        let port = self.alamat().port();
        for aliran in self.soket.incoming().flatten() {
            let (proyek, terbuka) = (self.proyek.clone(), self.terbuka.clone());
            std::thread::spawn(move || sambungan(aliran, &proyek, port, &terbuka));
        }
    }
}
