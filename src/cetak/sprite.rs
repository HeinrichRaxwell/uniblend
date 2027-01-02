//! Dari benda 3D ke aset gambar 2D yang tertaut: resep siap pakai dengan layer lukisan kosong di
//! atasnya. Dipakai tombol di studio dan perintah `uniblend sprite`.
use super::*;
use crate::ase;
use crate::bangun::{Laporan, TANGAN};
use crate::lukis::{self, Susunan};
use crate::proyek::Proyek;

const MAKS_FRAME: usize = 32;
/// nama layer lukisan kosong di atas benda
const POLES: &str = "poles";

pub struct Opsi {
    pub aset: String,
    pub pandang: String,
    pub w: usize,
    pub h: usize,
    /// frame per arah
    pub frame: usize,
    pub arah: usize,
    pub klip: Option<String>,
    pub nada: Option<usize>,
    pub garis: Option<String>,
    pub bayangan: bool,
}
impl Default for Opsi {
    fn default() -> Self {
        Opsi {
            aset: String::new(),
            pandang: "three".into(),
            w: 48,
            h: 48,
            frame: 1,
            arah: 1,
            klip: None,
            nada: None,
            garis: None,
            bayangan: false,
        }
    }
}
impl Opsi {
    pub fn dari_json(v: &Value) -> Result<Opsi, String> {
        let b = Opsi::default();
        let angka = |n: &str, bawaan: usize| match &v[n] {
            Value::Null => Ok(bawaan),
            x => x
                .as_u64()
                .map(|x| x as usize)
                .ok_or_else(|| format!("'{n}' harus bilangan bulat")),
        };
        let teks = |n: &str| nilai_editor(v, n);
        Ok(Opsi {
            aset: teks("asset")?.ok_or("'asset' belum ada")?,
            pandang: teks("view")?.unwrap_or(b.pandang),
            w: angka("width", b.w)?,
            h: angka("height", b.h)?,
            frame: angka("frames", b.frame)?,
            arah: angka("turn", b.arah)?,
            klip: teks("clip")?,
            nada: Some(angka("tones", 0)?).filter(|n| *n > 0),
            garis: teks("line")?,
            bayangan: v["shadow"] == json!(true),
        })
    }

    /// Resep gambarnya, tanpa layer lukisan. Skala dan letaknya dipatok di sini, supaya lukisan
    /// di atasnya tetap pas walaupun nanti bentuk bendanya berubah.
    fn resep(&self, nama: &str, sumber: &Path) -> Result<String, String> {
        let n = self.frame.max(1) * self.arah.max(1);
        if n > MAKS_FRAME {
            return Err(format!(
                "{} arah x {} frame = {n}, paling banyak {MAKS_FRAME} frame di satu gambar",
                self.arah, self.frame
            ));
        }
        let m = model(&self.aset, &resep_benda(&self.aset, sumber)?)?;
        let lama = self.klip.as_ref().map_or(0., |k| {
            let k = k.split(['@', ',']).next().unwrap_or("");
            m.klip(k).iter().map(|j| j.akhir()).fold(0., f64::max)
        });
        let mut o = format!("art {nama} size={}", self.w);
        if self.w != self.h {
            o += &format!(",{}", self.h)
        }
        if n > 1 {
            o += &format!(" frames={n}");
            let ms = if lama > 0. && self.frame > 1 {
                (lama * 100. / self.frame as f64).round() * 10.
            } else {
                100.
            };
            o += &format!(" ms={}", ms.clamp(40., 400.))
        }
        let mut baris = format!("render={}", self.aset);
        if let Some(k) = &self.klip {
            baris += &format!(" clip={k}")
        }
        baris += &format!(" view={}", self.pandang);
        if self.arah > 1 {
            baris += &format!(" turn={}", self.arah)
        }
        let mut benda = String::new();
        if let Some(n) = self.nada {
            benda += &format!(" tones={n}")
        }
        if let Some(g) = &self.garis {
            benda += &format!(" line={g}")
        }
        // layer bayangan dan bendanya memakai nama yang tidak mungkin bertabrakan
        let badan = match self.aset.as_str() {
            "tepi" | "dasar" | "bayangan" | POLES => "badan",
            n => n,
        };
        let susun = |patok: &str| {
            let mut t = format!("{o}\n");
            if self.bayangan {
                t += &format!("layer bayangan {baris} shadow=1{patok} opacity=0.35\n")
            }
            t + &format!("layer {badan} {baris}{benda}{patok}\n")
        };
        let c = layer(badan, &tabel::seragamkan(&susun(""))?, sumber)?;
        Ok(susun(&patok(&c.bingkai)))
    }
}
fn bulat(v: f64) -> f64 {
    (v * 1000.).round() / 1000.
}
fn patok(b: &Bingkai) -> String {
    format!(" scale={} at={},{}", bulat(b.skala), bulat(b.x), bulat(b.y))
}

/// gambar yang akan jadi, dalam bentuk dokumen editor; tidak ada yang disimpan
pub fn pratinjau(o: &Opsi, sumber: &Path) -> Result<Value, String> {
    lukis::buka(&o.resep("sprite", sumber)?, sumber)
}

/// aset baru yang tertaut ke bendanya, dengan layer lukisan kosong di atasnya
pub fn buat(p: &Proyek, nama: &str, o: &Opsi) -> Result<Laporan, String> {
    if p.ada(nama)? {
        return Err(format!("aset '{nama}' sudah ada"));
    }
    let resep = o.resep(nama, &p.root)?;
    let n = o.frame.max(1) * o.arah.max(1);
    let tangan = ase::tulis(&Berkas {
        w: o.w,
        h: o.h,
        durasi: vec![100; n],
        palet: vec![],
        lapis: vec![Layer {
            nama: POLES.into(),
            pekat: 255,
            campur: Campur::Normal,
            tampak: true,
            tangan: true,
            cel: vec![vec![0; o.w * o.h * 4]; n],
        }],
        tag: vec![],
        peringatan: vec![],
    })?;
    p.simpan_lukisan(
        nama,
        &Susunan {
            resep: format!("{resep}layer {POLES} file={nama}{TANGAN}\n"),
            tangan: Some(tangan),
        },
    )
}

/// Cetak ulang layer tertaut untuk editor. `d`: width, height, frames, outline, palette (hanya
/// kalau terkunci), tags, dan layers berisi name dan render. Dengan `fit`, bingkainya dihitung
/// ulang dan dikirim balik di render.
/// skala dan letak tiap layer tercetak seperti yang tampil sekarang, termasuk yang dipaskan otomatis
pub fn letak(seragam: &str, sumber: &Path) -> Result<Vec<(String, f64, [f64; 2])>, String> {
    let l = Latar::baca(seragam)?.lapis;
    l.iter()
        .map(|l| {
            let b = layer(&l.nama, seragam, sumber)?.bingkai;
            Ok((l.nama.clone(), bulat(b.skala), [bulat(b.x), bulat(b.y)]))
        })
        .collect()
}

pub fn ulang(d: &Value, sumber: &Path) -> Result<Value, String> {
    let angka = |n: &str| d[n].as_u64().ok_or_else(|| format!("'{n}' belum ada"));
    let daftar = |n: &str| d[n].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let kata = |s: &str| !s.is_empty() && !s.contains(|c: char| c.is_whitespace() || c == '=');
    let mut t = format!(
        "art x size={},{} frames={}",
        angka("width")?,
        angka("height")?,
        angka("frames")?
    );
    if d["outline"].is_string() {
        t += " outline=#000000"
    }
    t.push('\n');
    let palet: Vec<&str> = daftar("palette")
        .iter()
        .filter_map(|c| c.as_str())
        .collect();
    if !palet.is_empty() {
        t += &format!("palette colors={} strict=1\n", palet.join(","))
    }
    for x in daftar("tags") {
        let nama = x["name"].as_str().filter(|n| kata(n)).ok_or("tag salah")?;
        let f = |n: &str| x[n].as_u64().map(|v| v + 1).ok_or("tag salah");
        t += &format!("tag {nama} frames={},{}\n", f("from")?, f("to")?)
    }
    let pas = d["fit"] == json!(true);
    let mut nama: Vec<&str> = vec![];
    for l in daftar("layers") {
        let n = l["name"]
            .as_str()
            .filter(|n| kata(n))
            .ok_or("nama layer salah")?;
        nama.push(n);
        t += &format!("layer {n}");
        for (_, en) in KUNCI {
            if pas && matches!(en, "scale" | "at") {
                continue;
            }
            if let Some(v) = nilai_editor(&l["render"], en)? {
                t += &format!(" {en}={v}")
            }
        }
        t.push('\n')
    }
    let seragam = tabel::seragamkan(&t)?;
    let hasil = nama.iter().map(|n| {
        let c = layer(n, &seragam, sumber)?;
        let cel = c.warna.iter().map(|c| lukis::kemas(c));
        Ok(json!({
            "name": n,
            "stamp": cap(&json!({"render": Latar::baca(&seragam)?.lapis.iter().find(|l| l.nama == **n).map(|l| &l.aset)}), sumber),
            "cels": cel.collect::<Result<Vec<_>, String>>()?,
            "scale": bulat(c.bingkai.skala).to_string(),
            "at": format!("{},{}", bulat(c.bingkai.x), bulat(c.bingkai.y)),
        }))
    });
    Ok(json!({"layers": hasil.collect::<Result<Vec<_>, String>>()?}))
}
