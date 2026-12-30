//! Server MCP lewat stdio: satu pesan JSON-RPC per baris. Stdout hanya untuk pesan MCP.
use crate::bangun::{self, CONTOH, Laporan, PANDUAN};
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::{Component, Path, PathBuf};

const VERSI: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const MAKS_PESAN: u64 = 1 << 20;

pub struct Server {
    root: PathBuf,
}

impl Server {
    pub fn baru(root: &Path) -> Result<Self, String> {
        std::fs::create_dir_all(root).map_err(|e| format!("--root {}: {e}", root.display()))?;
        Ok(Server {
            root: root
                .canonicalize()
                .map_err(|e| format!("--root {}: {e}", root.display()))?,
        })
    }

    pub fn jalan(&self, masuk: impl BufRead, mut keluar: impl Write) -> std::io::Result<()> {
        use std::io::Read;
        let mut masuk = masuk;
        loop {
            let mut b = vec![];
            if (&mut masuk).take(MAKS_PESAN).read_until(b'\n', &mut b)? == 0 {
                return Ok(());
            }
            if b.len() as u64 == MAKS_PESAN && b.last() != Some(&b'\n') {
                return Err(std::io::Error::other("pesan lebih dari 1 MB"));
            }
            if b.iter().all(u8::is_ascii_whitespace) {
                continue;
            }
            let balas = match serde_json::from_slice::<Value>(&b) {
                Ok(p) => self.pesan(&p),
                Err(_) => Some(
                    json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"JSON tidak terbaca"}}),
                ),
            };
            if let Some(r) = balas {
                writeln!(keluar, "{r}")?;
                keluar.flush()?;
            }
        }
    }

    fn pesan(&self, p: &Value) -> Option<Value> {
        let id = p.get("id")?.clone(); // tanpa id = pemberitahuan, tidak dibalas
        let hasil = match p["method"].as_str().unwrap_or("") {
            "initialize" => {
                let v = p["params"]["protocolVersion"]
                    .as_str()
                    .filter(|v| VERSI.contains(v))
                    .unwrap_or(VERSI[0]);
                json!({"protocolVersion":v,"capabilities":{"tools":{}},"serverInfo":{"name":"uniblend","version":env!("CARGO_PKG_VERSION")},"instructions":PANDUAN})
            }
            "ping" => json!({}),
            "tools/list" => json!({"tools":alat()}),
            "tools/call" => {
                let a = &p["params"]["arguments"];
                let r = match p["params"]["name"].as_str().unwrap_or("") {
                    "buat" => self.buat(a),
                    "ubah" => self.ubah(a),
                    "lihat" => self.lihat(a),
                    "contoh" => contoh(a),
                    "ekspor" => self.ekspor(a),
                    n => {
                        return Some(
                            json!({"jsonrpc":"2.0","id":id,"error":{"code":-32602,"message":format!("alat '{n}' tidak ada")}}),
                        );
                    }
                };
                match r {
                    Ok(isi) => json!({"content":isi}),
                    Err(e) => json!({"content":[teks(format!("GAGAL {e}"))],"isError":true}),
                }
            }
            m => {
                return Some(
                    json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":format!("metode '{m}' tidak ada")}}),
                );
            }
        };
        Some(json!({"jsonrpc":"2.0","id":id,"result":hasil}))
    }

    fn berkas(&self, nama: &str) -> Result<PathBuf, String> {
        if !bangun::nama_sah(nama) {
            return Err(format!(
                "nama '{nama}' hanya boleh a-z, 0-9, dan _, paling panjang 64"
            ));
        }
        let p = self.root.join(format!("{nama}.resep"));
        if p.symlink_metadata()
            .is_ok_and(|m| m.file_type().is_symlink())
        {
            return Err(format!("{nama}.resep adalah symlink, ditolak"));
        }
        Ok(p)
    }
    fn baca(&self, nama: &str) -> Result<String, String> {
        std::fs::read_to_string(self.berkas(nama)?).map_err(|_| format!("aset '{nama}' belum ada"))
    }
    fn simpan(&self, nama: &str, resep: &str) -> Result<Laporan, String> {
        let p = self.berkas(nama)?;
        let l = bangun::bangun(nama, resep, &self.root)?;
        let s = bangun::Sementara::baru(&self.root)?;
        let t = s.0.join("resep");
        std::fs::write(&t, resep)
            .and_then(|_| std::fs::rename(&t, &p))
            .map_err(|e| format!("tidak bisa menyimpan resep: {e}"))?;
        Ok(l)
    }

    fn buat(&self, a: &Value) -> Result<Vec<Value>, String> {
        let (nama, resep) = (wajib(a, "nama")?, wajib(a, "resep")?);
        if self.berkas(nama)?.exists() && a["timpa"] != json!(true) {
            return Err(format!(
                "aset '{nama}' sudah ada. Pakai 'ubah', atau kirim timpa=true"
            ));
        }
        Ok(vec![laporan(&self.simpan(nama, resep)?)])
    }

    fn ubah(&self, a: &Value) -> Result<Vec<Value>, String> {
        let nama = wajib(a, "nama")?;
        let lama = self.baca(nama)?;
        let (ganti, hapus) = (daftar(a, "ganti")?, daftar(a, "hapus")?);
        let tambah = a["tambah"].as_str().unwrap_or("");
        if ganti.is_empty() && hapus.is_empty() && tambah.is_empty() {
            return Err("tidak ada yang diubah: isi ganti, tambah, atau hapus".into());
        }
        let baru = crate::ubah::ubah(&lama, &ganti, tambah, &hapus)?;
        Ok(vec![laporan(&self.simpan(nama, &baru)?)])
    }

    fn lihat(&self, a: &Value) -> Result<Vec<Value>, String> {
        let resep = self.baca(wajib(a, "nama")?)?;
        if a["gambar"] != json!(true) {
            let l = bangun::cek(wajib(a, "nama")?, &resep)?;
            return Ok(vec![teks(resep), laporan(&l)]);
        }
        let png = bangun::gambar(&resep, a["dari"].as_str().unwrap_or("putar"), 256)?;
        Ok(vec![
            json!({"type":"image","data":base64(&png),"mimeType":"image/png"}),
        ])
    }

    fn ekspor(&self, a: &Value) -> Result<Vec<Value>, String> {
        let nama = daftar(a, "nama")?;
        if nama.is_empty() {
            return Err("'nama' belum ada".into());
        }
        let ke = self.di_dalam(wajib(a, "ke")?)?;
        // semua diperiksa dulu, supaya tidak ada yang tersalin setengah
        let resep: Vec<(&String, String)> = nama
            .iter()
            .map(|n| Ok((n, self.baca(n)?)))
            .collect::<Result<_, String>>()?;
        let mut file = vec![];
        for (n, r) in resep {
            file.extend(bangun::bangun(n, &r, &ke)?.file)
        }
        Ok(vec![teks(format!(
            "OK diekspor ke {}: {}",
            ke.strip_prefix(&self.root).unwrap_or(&ke).display(),
            file.join(", ")
        ))])
    }

    /// folder di dalam --root; `..`, jalur mutlak, dan symlink yang keluar ditolak
    fn di_dalam(&self, rel: &str) -> Result<PathBuf, String> {
        let p = Path::new(rel);
        let keluar = || format!("'{rel}' di luar folder proyek {}", self.root.display());
        if p.components()
            .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
        {
            return Err(keluar());
        }
        let penuh = self.root.join(p);
        let mut ada = penuh.as_path();
        while ada.symlink_metadata().is_err() {
            ada = ada.parent().ok_or_else(keluar)?
        }
        if !ada
            .canonicalize()
            .map_err(|_| keluar())?
            .starts_with(&self.root)
        {
            return Err(keluar());
        }
        Ok(penuh)
    }
}

fn teks(t: impl Into<String>) -> Value {
    json!({"type":"text","text":t.into()})
}
fn laporan(l: &Laporan) -> Value {
    let mut t = format!("{}\nfile: {}", l.ringkas, l.file.join(", "));
    for p in &l.peringatan {
        t.push_str(&format!("\nperingatan: {p}"))
    }
    teks(t)
}
fn wajib<'a>(a: &'a Value, n: &str) -> Result<&'a str, String> {
    a[n].as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("'{n}' belum ada"))
}
fn daftar(a: &Value, n: &str) -> Result<Vec<String>, String> {
    match &a[n] {
        Value::Null => Ok(vec![]),
        Value::String(s) => Ok(vec![s.clone()]),
        Value::Array(l) => l
            .iter()
            .map(|v| {
                v.as_str()
                    .map(String::from)
                    .ok_or_else(|| format!("'{n}' harus daftar teks"))
            })
            .collect(),
        _ => Err(format!("'{n}' harus daftar teks")),
    }
}
fn contoh(a: &Value) -> Result<Vec<Value>, String> {
    let cari = a["cari"].as_str().unwrap_or("").to_lowercase();
    if let Some((_, _, r)) = CONTOH.iter().find(|c| c.0 == cari) {
        return Ok(vec![teks(*r)]);
    }
    let l: Vec<String> = CONTOH
        .iter()
        .filter(|c| c.0.contains(&cari) || c.1.contains(&cari))
        .map(|c| format!("{}: {}", c.0, c.1))
        .collect();
    if l.is_empty() {
        return Err(format!(
            "tidak ada contoh '{cari}'. Kosongkan 'cari' untuk daftar semua"
        ));
    }
    Ok(vec![teks(l.join("\n"))])
}

fn alat() -> Value {
    let s = |d: &str| json!({"type":"string","description":d});
    let l = |d: &str| json!({"type":"array","items":{"type":"string"},"description":d});
    let b = |d: &str| json!({"type":"boolean","description":d});
    let alat = |nama: &str, d: &str, p: Value, wajib: &[&str]| json!({"name":nama,"description":d,"inputSchema":{"type":"object","properties":p,"required":wajib}});
    json!([
        alat(
            "buat",
            "Tulis resep dan buat asetnya (GLB, sprite PNG, atau WAV). Balasan: OK, atau GAGAL dan nomor baris.",
            json!({"nama":s("a-z, 0-9, _"),"resep":s("isi resep lengkap"),"timpa":b("timpa aset bernama sama")}),
            &["nama", "resep"]
        ),
        alat(
            "ubah",
            "Ganti nilai di aset yang ada tanpa mengirim ulang resep. Semua berlaku atau tidak sama sekali.",
            json!({"nama":s("aset"),"ganti":l("misalnya badan.bevel=.04 atau kayu.warna=#a0703c"),"tambah":s("baris baru di akhir"),"hapus":l("nama bagian yang dihapus")}),
            &["nama"]
        ),
        alat(
            "lihat",
            "Resep dan ukuran aset. gambar=true memberi PNG kecil (dari='grid' memberi 4 sudut sekaligus).",
            json!({"nama":s("aset"),"gambar":b("minta gambar (memakan token)"),"dari":{"type":"string","enum":["depan","samping","belakang","atas","putar","grid"]}}),
            &["nama"]
        ),
        alat(
            "contoh",
            "Daftar contoh, atau isi satu contoh kalau 'cari' adalah namanya.",
            json!({"cari":s("nama atau kata")}),
            &[]
        ),
        alat(
            "ekspor",
            "Buat ulang aset ke folder lain di dalam proyek, misalnya Assets/Aset di Unity.",
            json!({"nama":l("aset"),"ke":s("folder relatif terhadap --root")}),
            &["nama", "ke"]
        ),
    ])
}

fn base64(d: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(d.len().div_ceil(3) * 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            o.push(if i <= c.len() {
                A[(n >> (18 - 6 * i)) as usize & 63] as char
            } else {
                '='
            })
        }
    }
    o
}

#[cfg(test)]
mod uji {
    #[test]
    fn base64_sesuai_rfc4648() {
        for (a, b) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(super::base64(a.as_bytes()), b)
        }
    }
}
