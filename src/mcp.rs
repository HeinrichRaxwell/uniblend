//! Server MCP lewat stdio: satu pesan JSON-RPC per baris. Stdout hanya untuk pesan MCP.
use crate::bangun::{self, CONTOH, Laporan, PANDUAN};
use crate::mesin::Target;
use crate::proyek::Proyek;
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::Path;

const VERSI: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const MAKS_PESAN: u64 = 1 << 20;

pub struct Server {
    proyek: Proyek,
}

impl Server {
    pub fn baru(root: &Path, ekspor_ke: Option<&str>) -> Result<Self, String> {
        Ok(Server {
            proyek: Proyek::buka(root)?.ekspor_ke(ekspor_ke)?,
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
                    "gubah" => self.gubah(a),
                    "rig" => self.rig(a),
                    "contoh" => contoh(a),
                    "ekspor" => self.ekspor(a),
                    "periksa" => wajib(a, "nama")
                        .and_then(|n| self.proyek.periksa(n))
                        .map(|t| vec![teks(crate::kritik::ringkas(&t))]),
                    "gaya" => daftar(a, "nama")
                        .and_then(|n| self.proyek.pelajari_gaya(&n))
                        .map(|g| vec![teks(g.ringkas())]),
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

    fn buat(&self, a: &Value) -> Result<Vec<Value>, String> {
        let (nama, resep) = (wajib(a, "nama")?, wajib(a, "resep")?);
        if self.proyek.ada(nama)? && a["timpa"] != json!(true) {
            return Err(format!(
                "aset '{nama}' sudah ada. Pakai 'ubah', atau kirim timpa=true"
            ));
        }
        Ok(vec![laporan(&self.proyek.simpan(nama, resep)?)])
    }

    fn ubah(&self, a: &Value) -> Result<Vec<Value>, String> {
        let nama = wajib(a, "nama")?;
        let lama = self.proyek.baca(nama)?;
        let (ganti, hapus) = (daftar(a, "ganti")?, daftar(a, "hapus")?);
        let tambah = a["tambah"].as_str().unwrap_or("");
        let (kanvas, warna) = (a["kanvas"].as_str(), daftar(a, "warna")?);
        let piksel = kanvas.is_some() || !warna.is_empty();
        if ganti.is_empty() && hapus.is_empty() && tambah.is_empty() && !piksel {
            return Err(
                "tidak ada yang diubah: isi ganti, tambah, hapus, kanvas, atau warna".into(),
            );
        }
        let baru = crate::ubah::ubah(&lama, &ganti, tambah, &hapus)?;
        if piksel {
            let s = crate::kanvas::ubah(nama, &baru, &self.proyek.root, kanvas, &warna)?;
            return Ok(vec![laporan(&self.proyek.simpan_lukisan(nama, &s)?)]);
        }
        Ok(vec![laporan(&self.proyek.simpan(nama, &baru)?)])
    }

    fn lihat(&self, a: &Value) -> Result<Vec<Value>, String> {
        if a["teks"] == json!(true) {
            let kecil = a["kecil"].as_u64().unwrap_or(1) as usize;
            let o = crate::mata::Opsi::baca(a["kotak"].as_str(), kecil)?;
            return Ok(vec![teks(self.proyek.teks(wajib(a, "nama")?, &o)?)]);
        }
        let resep = self.proyek.baca(wajib(a, "nama")?)?;
        if a["gambar"] != json!(true) {
            let l = bangun::cek_dari(wajib(a, "nama")?, &resep, &self.proyek.root)?;
            return Ok(vec![teks(resep), laporan(&l)]);
        }
        let png = bangun::gambar(
            &resep,
            a["dari"].as_str().unwrap_or("putar"),
            256,
            &self.proyek.root,
        )?;
        Ok(vec![
            json!({"type":"image","data":base64(&png),"mimeType":"image/png"}),
        ])
    }

    fn gubah(&self, a: &Value) -> Result<Vec<Value>, String> {
        let nama = wajib(a, "nama")?;
        let p = crate::gubah::Permintaan {
            apa: wajib(a, "apa")?,
            suasana: a["suasana"].as_str(),
            seed: a["seed"].as_u64().unwrap_or(1),
            pilih: a["pilih"].as_u64(),
        };
        let (resep, kabar) = self.proyek.gubah(nama, &p)?;
        Ok(match resep {
            Some(l) => vec![teks(kabar), laporan(&l)],
            None => vec![teks(kabar)],
        })
    }

    fn rig(&self, a: &Value) -> Result<Vec<Value>, String> {
        let nama = wajib(a, "nama")?;
        let (mut resep, mut kabar) = (self.proyek.baca(nama)?, vec![]);
        for aksi in daftar(a, "apa")? {
            let (r, k) = crate::tokoh::gubah_dari(&resep, &self.proyek.root, &aksi)?;
            resep = r;
            kabar.push(k)
        }
        if kabar.is_empty() {
            return Err(format!(
                "'apa' belum ada: {}",
                crate::tokoh::AKSI.join(", ")
            ));
        }
        Ok(vec![
            teks(kabar.join("\n")),
            laporan(&self.proyek.simpan(nama, &resep)?),
        ])
    }

    fn ekspor(&self, a: &Value) -> Result<Vec<Value>, String> {
        let target = Target::baca(a["target"].as_str().unwrap_or(""))?;
        let e = self
            .proyek
            .ekspor(&daftar(a, "nama")?, wajib(a, "ke")?, target)?;
        Ok(vec![teks(match target {
            Target::Mentah => format!("OK diekspor ke {}: {}", e.ke, e.file.join(", ")),
            Target::Godot => e.ringkas(),
        })])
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
            "Tulis resep dan buat asetnya: benda 3D, gambar 2D, flipbook vfx, sprite cel2d, tileset, musik, atau efek suara. Balasan: OK, atau GAGAL dan nomor baris.",
            json!({"nama":s("a-z, 0-9, _"),"resep":s("isi resep lengkap"),"timpa":b("timpa aset bernama sama")}),
            &["nama", "resep"]
        ),
        alat(
            "ubah",
            "Ganti nilai di aset yang ada tanpa mengirim ulang resep. Semua berlaku atau tidak sama sekali.",
            json!({"nama":s("aset"),"ganti":l("misalnya badan.bevel=.04 atau kayu.warna=#a0703c"),"tambah":s("baris baru di akhir"),"hapus":l("nama bagian yang dihapus"),"kanvas":s("art: lebar,tinggi,jangkar (bawaan tengah; kiri_atas, bawah, ...) atau pas,pinggir. Semua koordinat dan lukisan ikut"),"warna":l("art: #lama=#baru di semua frame, layer, dan palet")}),
            &["nama"]
        ),
        alat(
            "lihat",
            "Resep dan ukuran aset. gambar=true memberi PNG kecil (dari='grid' memberi 4 sudut sekaligus). teks=true memberi piksel art sebagai teks: baris kolom:isi, misalnya 14 5:2a8b.",
            json!({"nama":s("aset"),"teks":b("art sebagai teks"),"kotak":s("x,y,lebar,tinggi, untuk teks"),"kecil":{"type":"integer","description":"1 sel = sekian piksel, untuk teks"},"gambar":b("minta gambar (memakan token)"),"dari":{"type":"string","enum":["depan","samping","belakang","atas","putar","grid"]}}),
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
            "Buat ulang aset ke folder lain di dalam proyek. target=godot: siap pakai di Godot 4 (.tscn/.tres per aset); ekspor lagi setelah mengubah aset.",
            json!({"nama":l("aset"),"ke":s("folder relatif terhadap --root"),"target":{"type":"string","enum":["mentah","godot"]}}),
            &["nama", "ke"]
        ),
        alat(
            "periksa",
            "Kritik terukur untuk art, song, dan sfx: letak masalah dan perbaikannya. Pakai setelah buat atau ubah.",
            json!({"nama":s("aset")}),
            &["nama"]
        ),
        alat(
            "gubah",
            "Usul untuk song (akor, melodi: langsung ditulis) dan sfx (variasi: 6 pilihan, pakai dengan pilih=1..6). seed lain memberi usul lain.",
            json!({"nama":s("aset"),"apa":{"type":"string","enum":["akor","melodi","variasi"]},"suasana":{"type":"string","enum":crate::gubah::SUASANA,"description":"untuk akor"},"seed":{"type":"integer"},"pilih":{"type":"integer"}}),
            &["nama", "apa"]
        ),
        alat(
            "rig",
            "Pasang sendi ke tokoh art yang bagian tubuhnya di layer terpisah (badan, kepala, lengan_kiri, kaki_kanan, jubah, pedang), lalu tulis gerak jadi sebagai baris anim yang bisa diubah.",
            json!({"nama":s("aset"),"apa":{"type":"array","items":{"type":"string","enum":crate::tokoh::AKSI},"description":"tebak = sendi saja; sisanya nama gerak"}}),
            &["nama", "apa"]
        ),
        alat(
            "gaya",
            "Pelajari gaya proyek dari art yang disetujui user. Sesudahnya 'periksa' juga menilai kecocokan gaya.",
            json!({"nama":l("aset yang disetujui")}),
            &["nama"]
        ),
    ])
}

pub(crate) fn base64(d: &[u8]) -> String {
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
