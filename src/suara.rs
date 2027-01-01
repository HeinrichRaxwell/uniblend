//! Jembatan antara resep `song`/`sfx` dan editor suara. Resep dibuka jadi langkah dan angka,
//! lalu perubahannya ditulis balik: baris, token, komentar, dan `$nama` yang tidak berubah
//! tetap persis seperti semula. Dipakai studio dan `gubah`.
use crate::dna::{self, Dna};
use crate::lukis::{self, pasang};
use crate::tabel::{self, Macam, Perintah};
use serde_json::{Value, json};
use std::path::Path;

pub const NADA: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
/// (nama di resep seragam, nama di JSON)
const JALUR: [(&str, &str); 4] = [
    ("melodi", "melody"),
    ("petik", "pluck"),
    ("bass", "bass"),
    ("pad", "pad"),
];
pub const DRUM: [char; 3] = ['k', 's', 'h'];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Langkah {
    Diam,
    /// not sebelumnya masih ditahan
    Tahan,
    Nada(i32),
}
use Langkah::*;
impl Langkah {
    fn teks(self) -> String {
        match self {
            Diam => ".".into(),
            Tahan => "-".into(),
            Nada(n) => n.to_string(),
        }
    }
    pub fn json(self) -> Value {
        match self {
            Diam => Value::Null,
            Tahan => json!("-"),
            Nada(n) => json!(n),
        }
    }
    fn baca(v: &Value) -> Result<Self, String> {
        match v {
            Value::Null => Ok(Diam),
            Value::String(s) if s == "-" => Ok(Tahan),
            _ => v
                .as_i64()
                .filter(|n| (-14..=21).contains(n))
                .map(|n| Nada(n as i32))
                .ok_or_else(|| format!("langkah {v} salah")),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Jalur {
    /// nomor baris di resep asal; None = jalur baru
    pub baris: Option<usize>,
    /// melodi, petik, bass, atau pad
    pub jenis: &'static str,
    /// melodi: 8 langkah per bar untuk seluruh lagu. Lainnya: 16 langkah untuk satu bar
    pub isi: Vec<Langkah>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Lagu {
    pub bpm: f64,
    pub nada: usize,
    pub minor: bool,
    pub manusiawi: f64,
    pub lapis: bool,
    pub akor: Vec<i32>,
    pub jalur: Vec<Jalur>,
    /// kick, snare, hi-hat; gabungan semua baris drum
    pub drum: [[bool; 16]; 3],
}

#[derive(Clone, PartialEq, Debug)]
pub struct Jadi {
    pub jenis: String,
    pub nada: f64,
    pub durasi: f64,
    pub benih: f64,
}
#[derive(Clone, PartialEq, Debug)]
pub struct Bunyi {
    pub baris: Option<usize>,
    pub gelombang: String,
    pub frek: Vec<f64>,
    pub lama: f64,
    pub keras: f64,
    pub mulai: f64,
    pub luruh: f64,
}
#[derive(Clone, PartialEq, Debug)]
pub enum Efek {
    /// `sfx kind=`
    Jadi(Jadi),
    /// baris `tone`
    Susun(Vec<Bunyi>),
}

/// resep dengan variabel terisi dan kata kunci Indonesia; nomor barisnya sama dengan aslinya
pub fn seragam(resep: &str, sumber: &Path) -> Result<String, String> {
    tabel::seragamkan(&dna::terapkan(resep, sumber)?)
}

fn kunci<'a>(baris: &'a str, n: &str) -> Option<&'a str> {
    baris
        .split_whitespace()
        .filter_map(|t| t.split_once('='))
        .find(|t| t.0 == n)
        .map(|t| t.1)
}
fn angka(baris: &str, n: &str, bawaan: f64) -> f64 {
    kunci(baris, n)
        .and_then(|v| v.parse().ok())
        .unwrap_or(bawaan)
}
fn baris_milik<'a>(s: &'a str, id: &'a str) -> impl Iterator<Item = (usize, &'a str)> {
    s.lines()
        .enumerate()
        .filter(move |(_, b)| b.split(' ').next() == Some(id))
}
fn isi_baris(b: &str) -> impl Iterator<Item = &str> + Clone {
    b.split_whitespace().skip(1)
}

/// pola pendek diulang sampai 16 langkah, sama seperti di `lagu`
fn pola16(b: &str) -> [char; 16] {
    let mut o = ['.'; 16];
    for (o, c) in o
        .iter_mut()
        .zip(isi_baris(b).flat_map(|t| t.chars()).cycle())
    {
        *o = c
    }
    o
}

impl Lagu {
    pub fn baca(seragam: &str) -> Result<Lagu, String> {
        let mut l = Lagu {
            bpm: 120.,
            nada: 0,
            minor: false,
            manusiawi: 0.,
            lapis: false,
            akor: vec![],
            jalur: vec![],
            drum: [[false; 16]; 3],
        };
        for (no, b) in seragam.lines().enumerate() {
            let id = b.split(' ').next().unwrap_or("");
            match id {
                "lagu" => {
                    l.bpm = angka(b, "bpm", l.bpm);
                    l.manusiawi = angka(b, "manusiawi", l.manusiawi);
                    if let Some(n) = kunci(b, "nada") {
                        l.nada = NADA.iter().position(|x| *x == n).unwrap_or(0)
                    }
                    if let Some(s) = kunci(b, "skala") {
                        l.minor = s == "minor"
                    }
                    if let Some(s) = kunci(b, "lapis") {
                        l.lapis = matches!(s, "ya" | "yes")
                    }
                }
                "akor" => l.akor = isi_baris(b).filter_map(|a| a.parse().ok()).collect(),
                "drum" => {
                    for (i, c) in pola16(b).into_iter().enumerate() {
                        match DRUM.iter().position(|d| *d == c) {
                            Some(d) => l.drum[d][i] = true,
                            None if c == '.' => {}
                            None => return Err(format!("drum '{c}' tidak dikenal")),
                        }
                    }
                }
                "melodi" => {
                    let isi = isi_baris(b)
                        .filter(|t| *t != "|")
                        .map(|t| match t {
                            "." => Ok(Diam),
                            "-" => Ok(Tahan),
                            t => t
                                .parse()
                                .map(Nada)
                                .map_err(|_| format!("melodi '{t}' harus angka")),
                        })
                        .collect::<Result<_, _>>()?;
                    l.jalur.push(Jalur {
                        baris: Some(no),
                        jenis: "melodi",
                        isi,
                    })
                }
                _ => {
                    let Some((jenis, _)) = JALUR.iter().find(|j| j.0 == id) else {
                        continue;
                    };
                    let isi = pola16(b)
                        .into_iter()
                        .map(|c| match c.to_digit(10) {
                            Some(n) => Ok(Nada(n as i32)),
                            None if c == '.' => Ok(Diam),
                            None => Err(format!("{jenis} '{c}' harus angka atau titik")),
                        })
                        .collect::<Result<_, _>>()?;
                    l.jalur.push(Jalur {
                        baris: Some(no),
                        jenis,
                        isi,
                    })
                }
            }
        }
        if l.akor.is_empty() {
            return Err("akor belum ada".into());
        }
        let n = l.akor.len() * 8;
        match l
            .jalur
            .iter()
            .find(|j| j.jenis == "melodi" && j.isi.len() != n)
        {
            Some(j) => Err(format!("melodi {} langkah, harusnya {n}", j.isi.len())),
            None => Ok(l),
        }
    }

    pub fn json(&self) -> Value {
        json!({
            "kind": "song", "bpm": self.bpm, "key": NADA[self.nada],
            "scale": if self.minor { "minor" } else { "major" },
            "humanize": self.manusiawi, "stems": self.lapis, "chords": self.akor,
            "tracks": self.jalur.iter().map(|j| json!({
                "line": j.baris,
                "part": JALUR.iter().find(|x| x.0 == j.jenis).map(|x| x.1),
                "steps": j.isi.iter().map(|l| l.json()).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "drum": self.drum,
        })
    }

    fn dari_json(d: &Value) -> Result<Lagu, String> {
        let akor: Vec<i32> = larik(d, "chords")?
            .iter()
            .map(|a| {
                a.as_i64()
                    .filter(|a| (1..=7).contains(a))
                    .map(|a| a as i32)
                    .ok_or_else(|| format!("akor {a} harus 1-7"))
            })
            .collect::<Result<_, _>>()?;
        if akor.is_empty() {
            return Err("lagu butuh paling sedikit satu bar".into());
        }
        let jalur = larik(d, "tracks")?
            .iter()
            .map(|t| {
                let (jenis, en) = *JALUR
                    .iter()
                    .find(|j| t["part"] == j.1)
                    .ok_or("'part' tidak dikenal")?;
                let isi: Vec<Langkah> = larik(t, "steps")?
                    .iter()
                    .map(Langkah::baca)
                    .collect::<Result<_, _>>()?;
                let harus = if jenis == "melodi" {
                    akor.len() * 8
                } else {
                    16
                };
                if isi.len() != harus {
                    return Err(format!("'{en}' {} langkah, harusnya {harus}", isi.len()));
                }
                if jenis != "melodi" && isi.iter().any(|l| !matches!(l, Diam | Nada(0..=9))) {
                    return Err(format!("nada di '{en}' harus 0 sampai 9"));
                }
                Ok(Jalur {
                    baris: nomor(&t["line"])?,
                    jenis,
                    isi,
                })
            })
            .collect::<Result<_, String>>()?;
        let mut drum = [[false; 16]; 3];
        let baris = larik(d, "drum")?;
        for (i, o) in drum.iter_mut().enumerate() {
            let b = baris.get(i).and_then(Value::as_array);
            let b = b.filter(|b| b.len() == 16).ok_or("'drum' harus 3 x 16")?;
            for (o, v) in o.iter_mut().zip(b) {
                *o = v.as_bool().ok_or("isi 'drum' harus true atau false")?
            }
        }
        Ok(Lagu {
            bpm: bilangan(d, "bpm")?,
            nada: NADA
                .iter()
                .position(|n| d["key"] == *n)
                .ok_or("'key' tidak ada")?,
            minor: match d["scale"].as_str() {
                Some("minor") => true,
                Some("major") => false,
                _ => return Err("'scale' harus major atau minor".into()),
            },
            manusiawi: bilangan(d, "humanize")?,
            lapis: d["stems"] == json!(true),
            akor,
            jalur,
            drum,
        })
    }
}

impl Efek {
    pub fn baca(seragam: &str) -> Result<Efek, String> {
        if let Some((_, b)) = baris_milik(seragam, "efek").find(|b| b.1.contains(" jenis=")) {
            return Ok(Efek::Jadi(Jadi {
                jenis: kunci(b, "jenis").unwrap_or("hit").into(),
                nada: angka(b, "nada", 1.),
                durasi: angka(b, "durasi", 0.35),
                benih: angka(b, "benih", 1337.),
            }));
        }
        let l: Vec<Bunyi> = baris_milik(seragam, "bunyi")
            .map(|(no, b)| Bunyi {
                baris: Some(no),
                gelombang: kunci(b, "gelombang").unwrap_or("square").into(),
                frek: kunci(b, "frek").map_or(vec![440.], |s| {
                    s.split(',').filter_map(|x| x.parse().ok()).collect()
                }),
                lama: angka(b, "lama", 0.2),
                keras: angka(b, "keras", 0.6),
                mulai: angka(b, "mulai", 0.),
                luruh: angka(b, "luruh", 6.),
            })
            .collect();
        if l.is_empty() {
            return Err("efek belum punya bunyi".into());
        }
        Ok(Efek::Susun(l))
    }

    pub fn json(&self) -> Value {
        match self {
            Efek::Jadi(j) => json!({
                "kind": "sfx", "mode": "kind", "type": j.jenis,
                "pitch": j.nada, "duration": j.durasi, "seed": j.benih,
            }),
            Efek::Susun(l) => json!({
                "kind": "sfx", "mode": "tones",
                "tones": l.iter().map(|b| json!({
                    "line": b.baris, "wave": b.gelombang, "freq": b.frek, "time": b.lama,
                    "vol": b.keras, "start": b.mulai, "decay": b.luruh,
                })).collect::<Vec<_>>(),
            }),
        }
    }

    fn dari_json(d: &Value) -> Result<Efek, String> {
        // satu kata tanpa spasi; pilihannya diperiksa tabel saat resepnya dibuat
        let kata = |v: &Value, n: &str| {
            v[n].as_str()
                .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase()))
                .map(String::from)
                .ok_or_else(|| format!("'{n}' salah"))
        };
        match d["mode"].as_str() {
            Some("kind") => Ok(Efek::Jadi(Jadi {
                jenis: kata(d, "type")?,
                nada: bilangan(d, "pitch")?,
                durasi: bilangan(d, "duration")?,
                benih: bilangan(d, "seed")?.round(),
            })),
            Some("tones") => Ok(Efek::Susun(
                larik(d, "tones")?
                    .iter()
                    .map(|t| {
                        Ok(Bunyi {
                            baris: nomor(&t["line"])?,
                            gelombang: kata(t, "wave")?,
                            frek: larik(t, "freq")?
                                .iter()
                                .map(|f| f.as_f64().ok_or("'freq' harus daftar angka".to_string()))
                                .collect::<Result<_, _>>()?,
                            lama: bilangan(t, "time")?,
                            keras: bilangan(t, "vol")?,
                            mulai: bilangan(t, "start")?,
                            luruh: bilangan(t, "decay")?,
                        })
                    })
                    .collect::<Result<_, String>>()?,
            )),
            _ => Err("'mode' harus kind atau tones".into()),
        }
    }
}

fn larik<'a>(v: &'a Value, n: &str) -> Result<&'a Vec<Value>, String> {
    v[n].as_array().ok_or_else(|| format!("'{n}' harus daftar"))
}
fn bilangan(v: &Value, n: &str) -> Result<f64, String> {
    v[n].as_f64().ok_or_else(|| format!("'{n}' harus angka"))
}
fn nomor(v: &Value) -> Result<Option<usize>, String> {
    match v {
        Value::Null => Ok(None),
        v => v
            .as_u64()
            .map(|n| Some(n as usize))
            .ok_or_else(|| "'line' harus nomor baris".into()),
    }
}

/// dokumen untuk editor
pub fn buka(resep: &str, sumber: &Path) -> Result<Value, String> {
    let s = || seragam(resep, sumber);
    let mut d = match tabel::macam(resep) {
        Macam::Lagu => Lagu::baca(&s()?)?.json(),
        Macam::Efek => Efek::baca(&s()?)?.json(),
        _ => return Err("aset ini bukan musik atau efek suara".into()),
    };
    d["recipe"] = json!(resep);
    d["version"] = json!(lukis::versi(resep, sumber));
    Ok(d)
}

/// Dokumen editor menjadi resep. `source` adalah resep asal dokumen itu, jadi undo di editor
/// tetap berlaku sesudah resepnya berubah.
pub fn susun(d: &Value, sumber: &Path) -> Result<String, String> {
    let asal = d["source"].as_str().ok_or("'source' belum ada")?;
    match (tabel::macam(asal), d["kind"].as_str()) {
        (Macam::Lagu, Some("song")) => {
            let l = Lagu::dari_json(d)?;
            let peta = match &d["barMap"] {
                Value::Null => (0..l.akor.len()).map(Some).collect(),
                _ => larik(d, "barMap")?
                    .iter()
                    .map(|v| v.as_u64().map(|x| x as usize))
                    .collect::<Vec<_>>(),
            };
            tulis_lagu(asal, sumber, &l, &peta)
        }
        (Macam::Efek, Some("sfx")) => tulis_efek(asal, sumber, &Efek::dari_json(d)?),
        _ => Err("jenis suara di 'source' dan 'kind' tidak sama".into()),
    }
}

/// resep mentah per baris, dengan akhir baris dan BOM aslinya
struct Lembar<'a> {
    asal: &'a str,
    dna: Dna,
    seragam: Vec<String>,
    /// None = baris dihapus
    baris: Vec<Option<String>>,
    tambah: Vec<(&'static str, String)>,
    macam: Macam,
    inggris: bool,
}
impl<'a> Lembar<'a> {
    fn buka(asal: &'a str, sumber: &Path) -> Result<Self, String> {
        let s = seragam(asal, sumber)?;
        let macam = tabel::macam(asal);
        let mut l = Lembar {
            dna: Dna::buka(asal, sumber)?,
            seragam: s.lines().map(String::from).collect(),
            baris: asal
                .trim_start_matches('\u{feff}')
                .lines()
                .map(|b| Some(b.into()))
                .collect(),
            tambah: vec![],
            asal,
            macam,
            inggris: false,
        };
        l.seragam.resize(l.baris.len(), String::new());
        let kepala = tabel::daftar_perintah(macam)[0].en;
        l.inggris = l
            .baris
            .iter()
            .flatten()
            .any(|b| b.split_whitespace().next() == Some(kepala));
        Ok(l)
    }
    fn perintah(&self, id: &str) -> Result<&'static Perintah, String> {
        tabel::daftar_perintah(self.macam)
            .iter()
            .find(|p| p.id == id)
            .ok_or_else(|| format!("perintah '{id}' tidak ada"))
    }
    fn milik(&self, id: &str) -> Vec<usize> {
        (0..self.seragam.len())
            .filter(|i| self.seragam[*i].split(' ').next() == Some(id))
            .collect()
    }
    /// pasang `kunci=nilai` di baris `no`
    fn atur(
        &mut self,
        no: usize,
        id: &str,
        kunci: &str,
        nilai: Option<String>,
    ) -> Result<(), String> {
        let p = self.perintah(id)?;
        if let Some(b) = &mut self.baris[no] {
            *b = pasang(b, p, kunci, nilai, &self.dna)
        }
        Ok(())
    }
    fn baru(&mut self, id: &'static str, isi: String) -> Result<(), String> {
        let p = self.perintah(id)?;
        let nama = if self.inggris { p.en } else { p.id };
        self.tambah.push((id, format!("{nama} {isi}")));
        Ok(())
    }
    fn jadi(self) -> String {
        let akhir = if self.asal.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let mut o: Vec<String> = vec![];
        let mut sisa = self.tambah;
        for (no, b) in self.baris.iter().enumerate() {
            o.extend(b.clone());
            let id = self.seragam[no].split(' ').next().unwrap_or("");
            // baris baru ditaruh di bawah baris sejenis yang terakhir
            if !self.seragam[no + 1..]
                .iter()
                .any(|s| s.split(' ').next() == Some(id))
            {
                let (ini, lain) = sisa.into_iter().partition(|t| t.0 == id);
                sisa = lain;
                o.extend(Vec::into_iter(ini).map(|t: (&str, String)| t.1));
            }
        }
        let ada_baru = !sisa.is_empty();
        o.extend(sisa.into_iter().map(|t| t.1));
        let mut t = o.join(akhir);
        if self.asal.ends_with('\n') || ada_baru {
            t += akhir
        }
        if self.asal.starts_with('\u{feff}') {
            t.insert(0, '\u{feff}')
        }
        t
    }
}

/// letak token di bagian baris yang bukan komentar
fn letak(baris: &str) -> Vec<(usize, usize)> {
    let isi = tabel::tanpa_komentar(baris);
    isi.split_whitespace()
        .map(|t| {
            let a = t.as_ptr() as usize - isi.as_ptr() as usize;
            (a, a + t.len())
        })
        .collect()
}
/// ganti token isi (sesudah nama perintah) di tempatnya; spasi dan komentar tetap
fn ganti_token(baris: &str, mut baru: impl FnMut(&str) -> String) -> String {
    let (mut o, mut i) = (String::new(), 0);
    for (a, b) in letak(baris).into_iter().skip(1) {
        o += &baris[i..a];
        o += &baru(&baris[a..b]);
        i = b
    }
    o + &baris[i..]
}
/// ganti seluruh isi; nama perintah dan komentarnya tetap
fn ganti_isi(baris: &str, isi: &str) -> String {
    let l = letak(baris);
    let (a, b) = (l[0].1, l[l.len() - 1].1);
    format!("{} {isi}{}", &baris[..a], &baris[b..])
}

/// tulis ulang satu pola 16 langkah seperlunya
fn tulis_pola(baris: &str, lama: &str, baru: &[char; 16], dna: &Dna) -> String {
    if pola16(lama) == *baru {
        return baris.into();
    }
    let n = isi_baris(lama).map(str::len).sum::<usize>();
    // pola pendek yang diulang tetap pendek kalau isinya masih berulang
    let pendek = n < 16 && n > 0 && 16 % n == 0 && (0..16).all(|i| baru[i] == baru[i % n]);
    if n < 16 && !pendek {
        return ganti_isi(baris, &String::from_iter(baru));
    }
    let mut i = 0;
    ganti_token(baris, |t| {
        let isi = dna.baris(t);
        let jadi: String = isi
            .chars()
            .map(|c| {
                i += 1;
                *baru.get(i - 1).unwrap_or(&c)
            })
            .collect();
        if jadi == isi { t.into() } else { jadi }
    })
}

/// Daftar token yang dipilih lewat `peta[baru] = lama`, `per` token tiap bar.
/// Token yang nilainya sama ditulis seperti aslinya.
fn tulis_bar(
    baris: &str,
    baru: &[String],
    peta: &[Option<usize>],
    per: usize,
    dna: &Dna,
) -> String {
    let asal: Vec<(&str, String)> = letak(baris)
        .into_iter()
        .skip(1)
        .map(|(a, b)| (&baris[a..b], dna.baris(&baris[a..b])))
        .filter(|t| t.1 != "|")
        .collect();
    let jadi: Vec<&str> = baru
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let l = peta[i / per].and_then(|b| asal.get(b * per + i % per));
            l.filter(|l| l.1 == *n).map_or(n.as_str(), |l| l.0)
        })
        .collect();
    let tetap = asal.len() == baru.len() && peta.iter().enumerate().all(|(i, l)| *l == Some(i));
    if tetap {
        let mut j = jadi.iter();
        return ganti_token(baris, |t| match t {
            _ if dna.baris(t) == "|" => t.into(),
            _ => j.next().map_or(String::new(), |s| s.to_string()),
        });
    }
    ganti_isi(baris, &bar_teks(&jadi, per))
}
fn bar_teks<S: AsRef<str>>(l: &[S], per: usize) -> String {
    let gabung = |b: &[S]| b.iter().map(AsRef::as_ref).collect::<Vec<_>>().join(" ");
    if per == 1 {
        return gabung(l);
    }
    l.chunks(per).map(gabung).collect::<Vec<_>>().join(" | ")
}

/// angka tanpa nol berlebih
pub fn rapi(x: f64) -> String {
    let s = format!("{x:.4}");
    s.trim_end_matches('0').trim_end_matches('.').into()
}
fn sama(a: f64, b: f64) -> bool {
    rapi(a) == rapi(b)
}

/// `peta[bar baru] = bar lama`, supaya token bar yang hanya digeser tidak ditulis ulang
pub fn tulis_lagu(
    asal: &str,
    sumber: &Path,
    baru: &Lagu,
    peta: &[Option<usize>],
) -> Result<String, String> {
    if peta.len() != baru.akor.len() {
        return Err("'barMap' harus sepanjang 'chords'".into());
    }
    let mut r = Lembar::buka(asal, sumber)?;
    let lama = Lagu::baca(&r.seragam.join("\n"))?;
    let kepala = r.milik("lagu");
    let pilih = |ya: bool, id: [&str; 2], en: [&str; 2]| {
        Some(if r.inggris { en } else { id }[ya as usize].to_string())
    };
    let ubahan = [
        ("bpm", !sama(baru.bpm, lama.bpm), Some(rapi(baru.bpm))),
        ("nada", baru.nada != lama.nada, Some(NADA[baru.nada].into())),
        (
            "skala",
            baru.minor != lama.minor,
            pilih(baru.minor, ["mayor", "minor"], ["major", "minor"]),
        ),
        (
            "manusiawi",
            !sama(baru.manusiawi, lama.manusiawi),
            Some(rapi(baru.manusiawi)),
        ),
        (
            "lapis",
            baru.lapis != lama.lapis,
            pilih(baru.lapis, ["tidak", "ya"], ["no", "yes"]),
        ),
    ];
    for (k, beda, nilai) in ubahan {
        if beda {
            let no = *kepala
                .iter()
                .rev()
                .find(|no| kunci(&r.seragam[**no], k).is_some())
                .unwrap_or(&kepala[0]);
            r.atur(no, "lagu", k, nilai)?
        }
    }

    let akor: Vec<String> = baru.akor.iter().map(i32::to_string).collect();
    if let Some(no) = r.milik("akor").pop()
        && let Some(b) = &mut r.baris[no]
    {
        *b = tulis_bar(b, &akor, peta, 1, &r.dna)
    }

    for (jenis, _) in JALUR {
        for no in r.milik(jenis) {
            let Some(j) = baru.jalur.iter().find(|j| j.baris == Some(no)) else {
                r.baris[no] = None;
                continue;
            };
            let b = r.baris[no].take().unwrap_or_default();
            r.baris[no] = Some(if jenis == "melodi" {
                let isi: Vec<String> = j.isi.iter().map(|l| l.teks()).collect();
                tulis_bar(&b, &isi, peta, 8, &r.dna)
            } else {
                tulis_pola(&b, &r.seragam[no], &pola(&j.isi), &r.dna)
            })
        }
    }
    for j in &baru.jalur {
        match j.baris {
            Some(no)
                if lama
                    .jalur
                    .iter()
                    .any(|l| l.baris == Some(no) && l.jenis == j.jenis) => {}
            Some(no) => return Err(format!("baris {} bukan jalur {}", no + 1, j.jenis)),
            None if j.jenis == "melodi" => {
                let isi: Vec<String> = j.isi.iter().map(|l| l.teks()).collect();
                r.baru(j.jenis, bar_teks(&isi, 8))?
            }
            None => r.baru(j.jenis, String::from_iter(pola(&j.isi)))?,
        }
    }

    if baru.drum != lama.drum {
        // satu baris drum hanya memuat satu pukulan per langkah. Pukulan lama tetap di
        // barisnya, yang baru mengisi tempat kosong pertama, sisanya jadi baris baru
        let mut perlu = baru.drum;
        let milik = r.milik("drum");
        let mut isi: Vec<[char; 16]> = milik.iter().map(|no| pola16(&r.seragam[*no])).collect();
        for p in &mut isi {
            for (i, c) in p.iter_mut().enumerate() {
                match DRUM.iter().position(|d| d == c) {
                    Some(d) if perlu[d][i] => perlu[d][i] = false,
                    _ => *c = '.',
                }
            }
        }
        for (d, baris) in perlu.iter().enumerate() {
            for i in (0..16).filter(|i| baris[*i]) {
                let k = isi.iter().position(|p| p[i] == '.').unwrap_or_else(|| {
                    isi.push(['.'; 16]);
                    isi.len() - 1
                });
                isi[k][i] = DRUM[d]
            }
        }
        for (k, p) in isi.iter().enumerate() {
            match milik.get(k) {
                Some(no) => {
                    let b = r.baris[*no].take().unwrap_or_default();
                    r.baris[*no] = Some(tulis_pola(&b, &r.seragam[*no], p, &r.dna))
                }
                None => r.baru("drum", String::from_iter(p))?,
            }
        }
    }
    Ok(r.jadi())
}
fn pola(isi: &[Langkah]) -> [char; 16] {
    let mut o = ['.'; 16];
    for (o, l) in o.iter_mut().zip(isi) {
        if let Nada(n) = l {
            *o = char::from_digit(*n as u32, 10).unwrap_or('.')
        }
    }
    o
}

pub fn tulis_efek(asal: &str, sumber: &Path, baru: &Efek) -> Result<String, String> {
    let mut r = Lembar::buka(asal, sumber)?;
    let lama = Efek::baca(&r.seragam.join("\n"))?;
    let kepala = r.milik("efek");
    let no = *kepala
        .iter()
        .find(|no| kunci(&r.seragam[**no], "jenis").is_some())
        .or(kepala.first())
        .ok_or("baris sfx tidak ada")?;
    match baru {
        Efek::Jadi(b) => {
            let l = match lama {
                Efek::Jadi(l) => l,
                // dari susunan nada ke suara jadi: satu baris sfx saja yang tinggal
                Efek::Susun(_) => {
                    for i in r.milik("bunyi").into_iter().chain(kepala) {
                        if i != no {
                            r.baris[i] = None
                        }
                    }
                    Jadi {
                        jenis: String::new(),
                        nada: 1.,
                        durasi: 0.35,
                        benih: 1337.,
                    }
                }
            };
            if b.jenis != l.jenis {
                r.atur(no, "efek", "jenis", Some(b.jenis.clone()))?
            }
            for (k, a, b) in [
                ("nada", l.nada, b.nada),
                ("durasi", l.durasi, b.durasi),
                ("benih", l.benih, b.benih),
            ] {
                if !sama(a, b) {
                    r.atur(no, "efek", k, Some(rapi(b)))?
                }
            }
        }
        Efek::Susun(b) => {
            if b.is_empty() {
                return Err("efek butuh paling sedikit satu nada".into());
            }
            let l = match lama {
                Efek::Susun(l) => l,
                Efek::Jadi(_) => {
                    for k in ["jenis", "nada", "durasi", "benih"] {
                        r.atur(no, "efek", k, None)?
                    }
                    vec![]
                }
            };
            for l in &l {
                if let Some(no) = l.baris
                    && !b.iter().any(|b| b.baris == l.baris)
                {
                    r.baris[no] = None
                }
            }
            for b in b {
                let frek = |f: &[f64]| f.iter().map(|x| rapi(*x)).collect::<Vec<_>>().join(",");
                let isi = [
                    ("gelombang", b.gelombang.clone()),
                    ("frek", frek(&b.frek)),
                    ("lama", rapi(b.lama)),
                    ("keras", rapi(b.keras)),
                    ("mulai", rapi(b.mulai)),
                    ("luruh", rapi(b.luruh)),
                ];
                let Some(no) = b.baris else {
                    let p = r.perintah("bunyi")?;
                    let t: Vec<String> = isi
                        .iter()
                        .filter(|(k, v)| *k != "mulai" || v != "0")
                        .map(|(k, v)| {
                            let k = p.kunci.iter().find(|x| x.id == *k);
                            let k = k.map_or("", |k| if r.inggris { k.en } else { k.id });
                            format!("{k}={v}")
                        })
                        .collect();
                    r.baru("bunyi", t.join(" "))?;
                    continue;
                };
                let l = l
                    .iter()
                    .find(|l| l.baris == Some(no))
                    .ok_or_else(|| format!("baris {} bukan tone", no + 1))?;
                let dulu = [
                    l.gelombang.clone(),
                    frek(&l.frek),
                    rapi(l.lama),
                    rapi(l.keras),
                    rapi(l.mulai),
                    rapi(l.luruh),
                ];
                for ((k, v), d) in isi.into_iter().zip(dulu) {
                    if v != d {
                        r.atur(no, "bunyi", k, Some(v))?
                    }
                }
            }
        }
    }
    Ok(r.jadi())
}

#[cfg(test)]
mod uji {
    use super::*;

    struct Folder(std::path::PathBuf);
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn folder(n: &str) -> Folder {
        let p = std::env::temp_dir().join(format!("uniblend-suara-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        Folder(p)
    }
    const LAGU: &str = "# tema utama\r\nsong  bpm=$tempo key=D scale=major # pelan\r\nchords 1 5 $gelap 4 # naik\r\nmelody 5 - 3 5   6 5 3 2 | 2 - 5 - 7 5 2 . | 3 - 1 3 5 3 6 - | 5 4 3 2 1 - . . # kait\r\npluck 1.3.5.3.1.3.5.3.\r\nbass $alur # dua ketuk\r\ndrum k.h. # pendek\r\n\r\n# akhir";

    #[test]
    fn lagu_bolak_balik_tanpa_menyentuh_baris_lain() {
        let f = folder("lagu");
        std::fs::write(
            f.0.join("game.dna"),
            "x tempo=100 gelap=6 alur=1...5...1...5...\n",
        )
        .unwrap();
        let buka = |r: &str| {
            let mut d = buka(r, &f.0).unwrap();
            d["source"] = d["recipe"].clone();
            d
        };
        let d = buka(LAGU);
        assert_eq!(
            susun(&d, &f.0).unwrap(),
            LAGU,
            "tanpa perubahan: persis sama"
        );
        assert_eq!((&d["bpm"], &d["chords"][2]), (&json!(100.), &json!(6)));

        let mut e = d.clone();
        e["tracks"][0]["steps"][4] = json!(8);
        e["humanize"] = json!(0.25);
        assert_eq!(
            susun(&e, &f.0).unwrap(),
            LAGU.replace("5   6 5 3", "5   8 5 3").replace(
                "song  bpm=$tempo key=D scale=major #",
                "song bpm=$tempo key=D scale=major humanize=0.25 #"
            )
        );

        // hi-hat yang berulang tetap ditulis pendek; kick di atas hi-hat butuh baris baru
        let mut e = d.clone();
        for i in 0..4 {
            e["drum"][1][i * 4 + 1] = json!(true)
        }
        assert!(susun(&e, &f.0).unwrap().contains("drum ksh. # pendek"));
        e["drum"][0][2] = json!(true);
        let t = susun(&e, &f.0).unwrap();
        assert!(
            t.contains("drum ksh. # pendek\r\ndrum ..k.............\r\n\r\n# akhir"),
            "{t}"
        );
        assert_eq!(buka(&t)["drum"], e["drum"]);

        // bar kedua digandakan: $gelap dan komentar ikut, barisnya disusun ulang
        let mut e = d.clone();
        e["chords"] = json!([1, 5, 5, 6, 4]);
        e["barMap"] = json!([0, 1, null, 2, 3]);
        let m = e["tracks"][0]["steps"].as_array_mut().unwrap();
        for i in 0..8 {
            m.insert(16 + i, Value::Null)
        }
        let t = susun(&e, &f.0).unwrap();
        assert!(t.contains("chords 1 5 5 $gelap 4 # naik"), "{t}");
        assert!(
            t.contains("| 2 - 5 - 7 5 2 . | . . . . . . . . | 3 - 1"),
            "{t}"
        );
        assert!(t.contains("bass $alur # dua ketuk"));

        // satu langkah berubah: hanya variabel itu yang diuraikan
        let mut e = d.clone();
        e["tracks"][2]["steps"][4] = json!(3);
        assert!(
            susun(&e, &f.0)
                .unwrap()
                .contains("bass 1...3...1...5... # dua ketuk")
        );

        // jalur dihapus, jalur baru ditambah
        let mut e = d;
        e["tracks"].as_array_mut().unwrap().remove(1);
        let pad = json!({"line":null,"part":"pad","steps":vec![json!(1); 16]});
        e["tracks"].as_array_mut().unwrap().push(pad);
        let t = susun(&e, &f.0).unwrap();
        assert!(
            !t.contains("pluck") && t.ends_with("# akhir\r\npad 1111111111111111\r\n"),
            "{t}"
        );
    }

    #[test]
    fn dokumen_lagu_yang_salah_ditolak() {
        let f = folder("tolak");
        let d = {
            let mut d = buka("song\nchords 1 4\nbass 1...\n", &f.0).unwrap();
            d["source"] = d["recipe"].clone();
            d
        };
        for (k, v) in [
            ("key", json!("C\nchords 1")),
            ("chords", json!([])),
            ("chords", json!([8, 1])),
            ("chords", json!([1])),
            ("barMap", json!([0])),
            ("drum", json!([])),
            ("bpm", json!("cepat")),
            ("kind", json!("sfx")),
            (
                "tracks",
                json!([{"line":1,"part":"bass","steps":vec![json!(1); 16]}]),
            ),
            (
                "tracks",
                json!([{"line":null,"part":"bass","steps":vec![json!(12); 16]}]),
            ),
            ("tracks", json!([{"line":null,"part":"melody","steps":[1]}])),
        ] {
            let mut e = d.clone();
            e[k] = v.clone();
            if k == "chords" && v == json!([1]) {
                e["barMap"] = json!([0, 1]);
            }
            assert!(susun(&e, &f.0).is_err(), "{k} {v}");
        }
    }

    #[test]
    fn efek_bolak_balik() {
        let f = folder("efek");
        let buka = |r: &str| {
            let mut d = buka(r, &f.0).unwrap();
            d["source"] = d["recipe"].clone();
            d
        };
        let r = "sfx koin # kecil\ntone freq=988 time=.08 vol=.50 # satu\ntone wave=saw freq=1319,1400 start=.08\n";
        let mut d = buka(r);
        assert_eq!(susun(&d, &f.0).unwrap(), r);
        d["tones"][0]["decay"] = json!(2);
        d["tones"][0]["time"] = json!(0.1);
        let mut dua = d["tones"][1].clone();
        dua["line"] = Value::Null;
        d["tones"].as_array_mut().unwrap().push(dua);
        assert_eq!(
            susun(&d, &f.0).unwrap(),
            "sfx koin # kecil\ntone freq=988 time=0.1 vol=.50 decay=2 # satu\ntone wave=saw freq=1319,1400 start=.08\ntone wave=saw freq=1319,1400 time=0.2 vol=0.6 start=0.08 decay=6\n"
        );
        d["tones"] = json!([]);
        assert!(susun(&d, &f.0).is_err());

        // pindah cara dan kembali
        let jadi = json!({"kind":"sfx","mode":"kind","type":"hit","pitch":1.2,"duration":0.35,"seed":1337,"source":r});
        let t = susun(&jadi, &f.0).unwrap();
        assert_eq!(t, "sfx koin kind=hit pitch=1.2 # kecil\n");
        let mut d = buka(&t);
        d["seed"] = json!(7);
        assert_eq!(
            susun(&d, &f.0).unwrap(),
            "sfx koin kind=hit pitch=1.2 seed=7 # kecil\n"
        );
        d["mode"] = json!("tones");
        d["tones"] = json!([{"line":null,"wave":"sine","freq":[200,400],"time":0.2,"vol":0.5,"start":0,"decay":3}]);
        assert_eq!(
            susun(&d, &f.0).unwrap(),
            "sfx koin # kecil\ntone wave=sine freq=200,400 time=0.2 vol=0.5 decay=3\n"
        );
        d["tones"][0]["wave"] = json!("sine\nx");
        assert!(susun(&d, &f.0).is_err());
    }

    #[test]
    fn kata_kunci_indonesia_tetap_indonesia() {
        let f = folder("indo");
        let mut d = buka("lagu nada=A\nakor 1\n", &f.0).unwrap();
        d["source"] = d["recipe"].clone();
        d["scale"] = json!("minor");
        d["stems"] = json!(true);
        d["tracks"] =
            json!([{"line":null,"part":"melody","steps":[1,"-",3,null,5,null,null,null]}]);
        d["drum"][0][0] = json!(true);
        assert_eq!(
            susun(&d, &f.0).unwrap(),
            "lagu nada=A skala=minor lapis=ya\nakor 1\nmelodi 1 - 3 . 5 . . .\ndrum k...............\n"
        );
    }
}
