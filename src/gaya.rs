//! Gaya proyek: ciri terukur dari aset yang sudah disetujui, disimpan di `gaya.json`.
//! Aset baru dibandingkan dengan gamenya sendiri, bukan dengan selera umum.
use crate::kritik::{self, Bahasan, Berat, Temuan};
use crate::oklab::{self, Lab};
use crate::peta::KOSONG;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

pub const BERKAS: &str = "gaya.json";
/// penanda isi, supaya .json milik aset tidak pernah dikira gaya
const TANDA: &str = "uniblend_gaya";
const MAKS_ASET: usize = 64;
const MAKS_PALET: usize = 48;
const MAKS_BYTE: u64 = 64 * 1024;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Garis {
    Tanpa,
    Hitam,
    /// satu warna, versi gelap dari isinya
    Gelap,
    /// satu warna yang tidak sekeluarga dengan isinya
    Warna,
    /// warna garis berganti mengikuti isi di sebelahnya
    Ikut,
    /// aset yang disetujui tidak sepakat, jadi tidak dipakai menilai
    Campur,
}
const GARIS: [(Garis, &str, &str); 6] = [
    (Garis::Tanpa, "tanpa", "tanpa garis tepi"),
    (Garis::Hitam, "hitam", "hitam"),
    (Garis::Gelap, "gelap", "versi gelap dari warna isi"),
    (Garis::Warna, "warna", "satu warna tersendiri"),
    (Garis::Ikut, "ikut", "beberapa warna mengikuti isi"),
    (Garis::Campur, "campur", "bermacam-macam"),
];
impl Garis {
    fn kode(self) -> &'static str {
        GARIS.iter().find(|g| g.0 == self).map_or("", |g| g.1)
    }
    fn arti(self) -> &'static str {
        GARIS.iter().find(|g| g.0 == self).map_or("", |g| g.2)
    }
}

/// ciri satu aset
struct Ciri {
    halus: bool,
    /// menempel di tepi kanvas seperti tile, jadi wajar tanpa garis tepi
    ubin: bool,
    ukuran: [f64; 2],
    /// warna isi dan bagiannya
    palet: Vec<([u8; 3], f64)>,
    garis: Garis,
    warna_garis: Option<[u8; 3]>,
    /// banyak nada per bahan, rata-rata menurut luas
    nada: f64,
    rona: Option<f64>,
    kontras: f64,
    cahaya: Option<[f64; 2]>,
    isi: f64,
}

/// terkecil, tengah, terbesar
type Rentang = [f64; 3];

pub struct Gaya {
    pub aset: Vec<String>,
    halus: Option<bool>,
    palet: Vec<([u8; 3], f64)>,
    garis: Garis,
    /// semua aturan yang dipakai aset yang disetujui; yang minoritas pun tidak dikritik
    boleh: Vec<Garis>,
    warna_garis: Option<[u8; 3]>,
    nada: Rentang,
    rona: Option<Rentang>,
    kontras: Rentang,
    /// arah datangnya cahaya, derajat searah jarum jam dari kanan
    cahaya: Option<f64>,
    /// sisi kanvas terpendek dan terpanjang
    sisi: [f64; 2],
    isi: Rentang,
}

fn bulat(v: f64) -> f64 {
    (v * 1000.).round() / 1000.
}
fn rentang(mut v: Vec<f64>) -> Option<Rentang> {
    v.sort_by(f64::total_cmp);
    Some([*v.first()?, v[v.len() / 2], *v.last()?].map(bulat))
}
fn arah(d: f64) -> &'static str {
    const N: [&str; 8] = [
        "kanan",
        "kanan bawah",
        "bawah",
        "kiri bawah",
        "kiri",
        "kiri atas",
        "atas",
        "kanan atas",
    ];
    N[((d + 22.5).rem_euclid(360.) / 45.) as usize % 8]
}

fn sudut(a: [f64; 2]) -> f64 {
    a[1].atan2(a[0]).to_degrees().rem_euclid(360.)
}

fn ciri(b: &Bahasan) -> Ciri {
    let (p, w) = (&b.peta, b.peta.w);
    let mut isi = vec![0usize; p.warna.len()];
    let mut garis = vec![0usize; p.warna.len()];
    for (f, px) in p.frame.iter().enumerate() {
        for i in (0..px.len()).filter(|i| px[*i] != KOSONG) {
            let tujuan = if p.garis[f][i] { &mut garis } else { &mut isi };
            tujuan[px[i] as usize] += 1;
        }
    }
    let total = isi.iter().sum::<usize>().max(1) as f64;
    // warna di bawah setengah persen: sisa perataan atau satu titik kilau
    let palet = (0..isi.len())
        .filter(|c| isi[*c] as f64 >= total * 0.005)
        // nada buatan shade= dan texture bukan pilihan pembuatnya
        .filter(|c| !b.niat.dihitung || b.niat.warna.contains(&oklab::hex(p.warna[*c].rgb)))
        .map(|c| (p.warna[c].rgb, isi[c] as f64 / total))
        .collect();

    let n_garis: usize = garis.iter().sum();
    let utama = (0..garis.len())
        .filter(|c| garis[*c] > 0)
        .max_by_key(|c| (garis[*c], std::cmp::Reverse(*c)));
    let aturan = utama.map_or(Garis::Tanpa, |c| {
        let l = p.warna[c].lab;
        let senada = |x: Lab| {
            oklab::jenuh(l) >= 0.02
                && oklab::jenuh(x) >= 0.02
                && oklab::beda_sudut(oklab::rona(l), oklab::rona(x)) <= 40.
        };
        let banyak = garis.iter().filter(|n| **n * 7 >= n_garis).count();
        if banyak >= 2 {
            Garis::Ikut
        } else if l[0] < 0.25 && oklab::jenuh(l) < 0.03 {
            Garis::Hitam
        } else if b
            .bahan
            .iter()
            .filter(|b| b.luas as f64 >= total * 0.15)
            .any(|b| b.warna.iter().any(|c| senada(p.lab(*c))))
        {
            Garis::Gelap
        } else {
            Garis::Warna
        }
    });

    let besar: Vec<_> = b
        .bahan
        .iter()
        .filter(|b| b.luas as f64 >= total * 0.08)
        .collect();
    let luas: f64 = besar.iter().map(|b| b.luas as f64).sum::<f64>().max(1.);
    let nada = besar
        .iter()
        .map(|b| b.nada.len() as f64 * b.luas as f64)
        .sum::<f64>()
        / luas;
    let (mut r, mut r_luas) = (0., 0.);
    for b in besar.iter().filter(|b| b.nada.len() >= 2) {
        let (g, t) = (p.lab(b.nada[0]), p.lab(b.nada[b.nada.len() - 1]));
        if oklab::jenuh(g).min(oklab::jenuh(t)) >= 0.04 && t[0] - g[0] >= 0.06 {
            r += oklab::geser_rona(g, t) * b.luas as f64;
            r_luas += b.luas as f64;
        }
    }

    // terang isi tanpa 5% paling gelap dan paling terang
    let mut urut: Vec<usize> = (0..isi.len()).filter(|c| isi[*c] > 0).collect();
    urut.sort_by(|a, b| p.warna[*a].lab[0].total_cmp(&p.warna[*b].lab[0]));
    let pada = |q: f64| {
        let mut n = 0.;
        urut.iter()
            .find(|c| {
                n += isi[**c] as f64;
                n >= q * total
            })
            .map_or(0., |c| p.warna[*c].lab[0])
    };

    // Cahaya: di tiap bahan, letak piksel yang lebih terang dari rata-ratanya dibanding titik
    // tengah bahan itu, dalam satuan lebar bahan.
    let (mut arah, mut bobot) = ([0., 0.], 0.);
    for b in besar.iter().filter(|b| b.warna.len() >= 2) {
        let px = &p.frame[0];
        let titik: Vec<(f64, f64, f64)> = (0..px.len())
            .filter(|i| p.isi(0, *i) && b.warna.contains(&px[*i]))
            .map(|i| ((i % w) as f64, (i / w) as f64, p.lab(px[i])[0]))
            .collect();
        let n = titik.len().max(1) as f64;
        let rata = |f: &dyn Fn(&(f64, f64, f64)) -> f64| titik.iter().map(f).sum::<f64>() / n;
        let (mx, my, ml) = (rata(&|t| t.0), rata(&|t| t.1), rata(&|t| t.2));
        let cerah: Vec<_> = titik.iter().filter(|t| t.2 > ml + 0.02).collect();
        if cerah.len() < 3 {
            continue;
        }
        let m = cerah.len() as f64;
        arah[0] += (cerah.iter().map(|t| t.0).sum::<f64>() / m - mx) * n.sqrt();
        arah[1] += (cerah.iter().map(|t| t.1).sum::<f64>() / m - my) * n.sqrt();
        bobot += n;
    }
    let arah = arah.map(|v| v / f64::max(bobot, 1.));
    let penuh = (p.w * p.h * p.n) as f64;
    let di_tepi = |i: &usize| {
        let (x, y) = (i % w, i / w);
        x == 0 || y == 0 || x + 1 == w || y + 1 == p.h
    };
    let tepi: Vec<usize> = (0..w * p.h).filter(di_tepi).collect();
    let menempel = tepi.iter().filter(|i| p.isi(0, **i)).count();
    Ciri {
        halus: b.niat.halus,
        ubin: menempel * 2 >= tepi.len(),
        ukuran: [p.w as f64, p.h as f64],
        palet,
        garis: aturan,
        warna_garis: utama.map(|c| p.warna[c].rgb),
        nada,
        rona: (r_luas > 0.).then_some(r / r_luas),
        kontras: pada(0.95) - pada(0.05),
        // 0.12 lebar bahan: di bawah ini terangnya di tengah atau tersebar
        cahaya: (arah[0].hypot(arah[1]) >= 0.12).then_some(arah),
        isi: (total + n_garis as f64) / penuh,
    }
}

/// Pelajari gaya dari (nama, resep, folder resep). Urutan masukan tidak berpengaruh.
pub fn belajar(aset: &[(String, String, &Path)]) -> Result<Gaya, String> {
    if aset.is_empty() {
        return Err("sebutkan paling sedikit satu aset yang sudah disetujui".into());
    }
    if aset.len() > MAKS_ASET {
        return Err(format!("paling banyak {MAKS_ASET} aset"));
    }
    let mut urut: Vec<_> = aset.iter().collect();
    urut.sort_by(|a, b| a.0.cmp(&b.0));
    urut.dedup_by(|a, b| a.0 == b.0);
    let ciri = urut
        .iter()
        .map(|(n, t, s)| {
            let b = kritik::siapkan(t, s).map_err(|e| format!("{n}: {e}"))?;
            if b.peta.warna.is_empty() {
                return Err(format!("{n}: gambarnya kosong"));
            }
            Ok(ciri(&b))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let n = ciri.len() as f64;
    let semua =
        |f: &dyn Fn(&Ciri) -> f64| rentang(ciri.iter().map(f).collect()).unwrap_or_default();

    let mut warna: BTreeMap<[u8; 3], f64> = BTreeMap::new();
    for (c, b) in ciri.iter().flat_map(|c| &c.palet) {
        *warna.entry(*c).or_default() += b / n;
    }
    let mut warna: Vec<([u8; 3], f64)> = warna.into_iter().collect();
    warna.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut palet: Vec<([u8; 3], f64)> = vec![];
    for (c, b) in warna {
        let l = oklab::dari_rgb(c);
        let sama = |p: &([u8; 3], f64)| oklab::jarak(oklab::dari_rgb(p.0), l) < kritik::KEMBAR;
        match palet.iter().position(sama) {
            Some(i) => palet[i].1 += b,
            None if palet.len() < MAKS_PALET => palet.push((c, b)),
            None => {}
        }
    }
    palet.iter_mut().for_each(|p| p.1 = bulat(p.1));

    // dua pertiga aset harus sepakat sebelum sesuatu disebut aturan
    let bergaris: Vec<&Ciri> = ciri.iter().filter(|c| !c.ubin).collect();
    let sepakat = |k: usize| k > 0 && k * 3 >= bergaris.len() * 2;
    let garis = GARIS
        .iter()
        .map(|g| g.0)
        .find(|g| sepakat(bergaris.iter().filter(|c| c.garis == *g).count()))
        .unwrap_or(Garis::Campur);
    let mut wg: Vec<[u8; 3]> = ciri
        .iter()
        .filter(|c| c.garis == garis)
        .filter_map(|c| c.warna_garis)
        .collect();
    wg.sort_by(|a, b| {
        let l = |c: &[u8; 3]| oklab::dari_rgb(*c)[0];
        l(a).total_cmp(&l(b)).then(a.cmp(b))
    });
    let warna_garis = wg.get(wg.len() / 2).copied();
    let boleh: Vec<Garis> = GARIS
        .iter()
        .map(|g| g.0)
        .filter(|g| bergaris.iter().any(|c| c.garis == *g))
        .collect();
    let arah_semua: Vec<[f64; 2]> = ciri.iter().filter_map(|c| c.cahaya).collect();
    let jumlah = arah_semua.iter().fold([0., 0.], |s, a| {
        let p = a[0].hypot(a[1]);
        [s[0] + a[0] / p, s[1] + a[1] / p]
    });
    // semua aset harus searah (60 derajat dari tengah), kalau tidak cahaya bukan aturan proyek
    let tengah = sudut(jumlah).round();
    let searah = arah_semua
        .iter()
        .all(|a| oklab::beda_sudut(sudut(*a), tengah) <= 60.);
    let halus = ciri.iter().filter(|c| c.halus).count();
    let sisi = |f: fn(f64, f64) -> f64, awal: f64| ciri.iter().flat_map(|c| c.ukuran).fold(awal, f);
    Ok(Gaya {
        aset: urut.iter().map(|a| a.0.clone()).collect(),
        halus: if halus == 0 {
            Some(false)
        } else {
            (halus == ciri.len()).then_some(true)
        },
        palet,
        garis,
        boleh,
        warna_garis,
        nada: semua(&|c| c.nada),
        rona: rentang(ciri.iter().filter_map(|c| c.rona).collect()),
        kontras: semua(&|c| c.kontras),
        cahaya: (!arah_semua.is_empty() && searah).then_some(tengah),
        sisi: [sisi(f64::min, f64::MAX), sisi(f64::max, 0.)],
        isi: semua(&|c| c.isi),
    })
}

impl Gaya {
    pub fn json(&self) -> Value {
        let lab = |c: [u8; 3]| oklab::dari_rgb(c).map(bulat);
        json!({
            TANDA: 1,
            "aset": self.aset,
            "halus": self.halus,
            "palet": self.palet.iter().map(|(c, b)| json!({"warna": oklab::hex(*c), "oklab": lab(*c), "bagian": b})).collect::<Vec<_>>(),
            "garis": {"aturan": self.garis.kode(), "boleh": self.boleh.iter().map(|g| g.kode()).collect::<Vec<_>>(), "warna": self.warna_garis.map(oklab::hex)},
            "nada": self.nada,
            "rona": self.rona,
            "kontras": self.kontras,
            "cahaya": self.cahaya.map(|d| json!({"derajat": d, "dari": arah(d)})),
            "sisi": self.sisi,
            "isi": self.isi,
        })
    }

    fn dari_json(v: &Value) -> Option<Gaya> {
        let angka = |v: &Value| v.as_f64().filter(|x| x.is_finite());
        let tiga = |v: &Value| Some([angka(&v[0])?, angka(&v[1])?, angka(&v[2])?]);
        let warna = |v: &Value| {
            let s = v.as_str()?.strip_prefix('#')?;
            let b = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
            Some([b(0)?, b(2)?, b(4)?])
        };
        let garis = |v: &Value| GARIS.iter().find(|g| *v == g.1).map(|g| g.0);
        Some(Gaya {
            aset: v["aset"]
                .as_array()?
                .iter()
                .filter_map(|a| a.as_str().map(String::from))
                .collect(),
            halus: v["halus"].as_bool(),
            palet: v["palet"]
                .as_array()?
                .iter()
                .take(MAKS_PALET)
                .map(|p| Some((warna(&p["warna"])?, angka(&p["bagian"])?)))
                .collect::<Option<_>>()?,
            garis: garis(&v["garis"]["aturan"])?,
            boleh: v["garis"]["boleh"]
                .as_array()?
                .iter()
                .map(garis)
                .collect::<Option<_>>()?,
            warna_garis: warna(&v["garis"]["warna"]),
            nada: tiga(&v["nada"])?,
            rona: tiga(&v["rona"]),
            kontras: tiga(&v["kontras"])?,
            cahaya: angka(&v["cahaya"]["derajat"]),
            sisi: [angka(&v["sisi"][0])?, angka(&v["sisi"][1])?],
            isi: tiga(&v["isi"])?,
        })
    }

    /// `gaya.json` di folder ini; tidak ada, atau milik aset bernama 'gaya', berarti belum ada gaya
    pub fn muat(folder: &Path) -> Result<Option<Gaya>, String> {
        let Some(v) = isi_berkas(folder)? else {
            return Ok(None);
        };
        if v[TANDA].is_null() {
            return Ok(None);
        }
        Gaya::dari_json(&v)
            .map(Some)
            .ok_or_else(|| format!("{BERKAS} rusak. Buat lagi dengan 'gaya'"))
    }

    pub fn simpan(&self, folder: &Path) -> Result<(), String> {
        if isi_berkas(folder).is_ok_and(|v| v.is_some_and(|v| v[TANDA].is_null())) {
            return Err(format!(
                "{BERKAS} sudah dipakai aset bernama 'gaya'. Ganti nama aset itu"
            ));
        }
        let t = crate::bangun::Sementara::baru(folder)?;
        let (dari, ke) = (t.0.join(BERKAS), folder.join(BERKAS));
        let isi = serde_json::to_string_pretty(&self.json()).map_err(|e| e.to_string())?;
        // rename mengganti symlink, bukan menulis ke tujuannya
        std::fs::write(&dari, isi + "\n")
            .and_then(|_| std::fs::rename(&dari, &ke))
            .map_err(|e| format!("tidak bisa menyimpan {BERKAS}: {e}"))
    }

    pub fn ringkas(&self) -> String {
        let mut o = format!(
            "OK gaya dari {} aset: {} warna, garis {}",
            self.aset.len(),
            self.palet.len(),
            self.garis.arti()
        );
        o.push_str(&format!(", {:.1} nada per bahan", self.nada[1]));
        if let Some(d) = self.cahaya {
            o.push_str(&format!(", cahaya dari {}", arah(d)))
        }
        if self.aset.len() < 3 {
            o.push_str(". Tiga aset atau lebih memberi ukuran yang lebih bisa dipercaya")
        }
        o
    }

    /// Penyimpangan dari gaya proyek. Batasnya diukur dari aset terendah dan tertinggi yang
    /// disetujui, jadi proyek yang beragam otomatis lebih longgar.
    pub fn bandingkan(&self, b: &Bahasan) -> Vec<Temuan> {
        let (c, p) = (ciri(b), &b.peta);
        let mut o = vec![];
        let mut catat = |kode, berat, nilai, pesan, saran| {
            o.push(Temuan::baru(kode, berat, nilai, pesan, saran))
        };
        if c.palet.is_empty() {
            return o;
        }
        let isi = oklab::dari_rgb(
            c.palet
                .iter()
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map_or([0; 3], |p| p.0),
        );

        if let Some(h) = self.halus.filter(|h| *h != c.halus) {
            let (ini, proyek) = if h {
                ("tajam", "halus")
            } else {
                ("halus", "tajam")
            };
            catat(
                "gaya_halus",
                Berat::Sedang,
                c.halus as usize as f64,
                format!("tepi {ini}, proyek ini memakai tepi {proyek}"),
                format!("Pakai smooth={}", h as usize),
            );
        }

        if !c.ubin && self.garis != Garis::Campur && !self.boleh.contains(&c.garis) {
            let acuan = self.warna_garis.unwrap_or([0; 3]);
            let saran = match self.garis {
                Garis::Tanpa => "Hapus outline".to_string(),
                Garis::Ikut => "Gambar garis per bagian dengan versi gelap warna isinya".into(),
                Garis::Gelap => {
                    let l = oklab::dari_rgb(acuan)[0];
                    format!(
                        "Pakai outline={}",
                        oklab::hex(oklab::teduh(isi, (isi[0] - l).max(0.1), 10.))
                    )
                }
                _ => format!("Pakai outline={}", oklab::hex(acuan)),
            };
            let ini = match c.warna_garis {
                Some(w) if c.garis != Garis::Ikut => {
                    format!("{} {}", c.garis.arti(), oklab::hex(w))
                }
                _ => c.garis.arti().into(),
            };
            let ini = if c.garis == Garis::Tanpa {
                ini
            } else {
                format!("garis tepi {ini}")
            };
            catat(
                "gaya_garis",
                Berat::Sedang,
                0.,
                format!("{ini}, proyek ini memakai {}", self.garis.arti()),
                saran,
            );
        }

        // 0.022 sampai 0.04: terlihat kalau bersebelahan, tapi terlalu dekat untuk jadi warna baru.
        // Warna yang nyaris sama dengan warna proyek hampir pasti maksudnya warna itu. Warna yang
        // jauh mungkin memang bagian baru, jadi hanya disebut kalau separuh gambar memakainya.
        let mut dekat: Vec<(f64, [u8; 3], [u8; 3])> = vec![];
        let mut asing = 0.;
        for (w, bagian) in &c.palet {
            let l = oklab::dari_rgb(*w);
            let jarak = self
                .palet
                .iter()
                .map(|q| (oklab::jarak(oklab::dari_rgb(q.0), l), q.0))
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            match jarak {
                Some((j, q)) if (kritik::KEMBAR..0.04).contains(&j) => dekat.push((*bagian, *w, q)),
                Some((j, _)) if j >= 0.12 => asing += bagian,
                _ => {}
            }
        }
        dekat.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let bagian: f64 = dekat.iter().map(|d| d.0).sum();
        if bagian >= 0.1 {
            let ganti: Vec<String> = dekat
                .iter()
                .take(4)
                .map(|(_, a, b)| format!("{} jadi {}", oklab::hex(*a), oklab::hex(*b)))
                .collect();
            catat(
                "gaya_palet",
                Berat::Sedang,
                bagian,
                format!(
                    "{:.0}% isi memakai warna yang meleset sedikit dari palet proyek",
                    bagian * 100.
                ),
                format!("Ganti {}", ganti.join(", ")),
            );
        } else if asing >= 0.5 {
            let contoh: Vec<String> = self.palet.iter().take(4).map(|p| oklab::hex(p.0)).collect();
            catat(
                "gaya_palet",
                Berat::Rendah,
                asing,
                format!("{:.0}% isi berwarna di luar palet proyek", asing * 100.),
                format!("Kalau bukan bagian baru, mulai dari {}", contoh.join(", ")),
            );
        }

        // titik kecil yang mencolok di aset ini tidak dihitung, tapi di palet proyek dihitung
        let jenuh = |p: &[([u8; 3], f64)], batas: f64| {
            p.iter()
                .filter(|p| p.1 >= batas)
                .map(|p| oklab::jenuh(oklab::dari_rgb(p.0)))
                .fold(0., f64::max)
        };
        let (j, jp) = (jenuh(&c.palet, 0.05), jenuh(&self.palet, 0.));
        if !self.palet.is_empty() && j > jp + 0.05 {
            catat(
                "gaya_jenuh",
                Berat::Rendah,
                j,
                format!("warna paling jenuh {j:.2}, di proyek paling tinggi {jp:.2}"),
                "Redupkan warna yang mencolok".into(),
            );
        }

        if c.nada + 0.9 < self.nada[0] || c.nada > self.nada[2] + 1.4 {
            let kurang = c.nada < self.nada[0];
            catat(
                "gaya_nada",
                Berat::Sedang,
                c.nada,
                format!(
                    "{:.1} nada per bahan, proyek ini {:.1} sampai {:.1}",
                    c.nada, self.nada[0], self.nada[2]
                ),
                if kurang {
                    format!(
                        "Tambah nada: bayangan {}, cahaya {}",
                        oklab::hex(oklab::teduh(isi, 0.13, 12.)),
                        oklab::hex(oklab::terang(isi, 0.1, 12.))
                    )
                } else {
                    format!("Kurangi jadi {:.0} nada per bahan", self.nada[1])
                },
            );
        }

        if let (Some(r), Some(q)) = (c.rona, self.rona)
            && q[0] >= 6.
            && r < q[0] - 5.
        {
            catat(
                "gaya_rona",
                Berat::Rendah,
                r,
                format!(
                    "rona gradasi bergeser {r:.0} derajat ke kuning, di proyek {:.0} sampai {:.0}",
                    q[0], q[2]
                ),
                "Geser bayangan ke biru dan cahaya ke kuning".into(),
            );
        }

        if c.kontras < self.kontras[0] * 0.5 && self.kontras[0] >= 0.1 {
            catat(
                "gaya_kontras",
                Berat::Rendah,
                c.kontras,
                format!(
                    "rentang terang {:.2}, proyek ini {:.2} sampai {:.2}",
                    c.kontras, self.kontras[0], self.kontras[2]
                ),
                "Gelapkan bayangan atau terangkan cahaya".into(),
            );
        }

        if let (Some(a), Some(q)) = (c.cahaya, self.cahaya) {
            let d = sudut(a);
            // 75 derajat: hampir dua dari delapan arah, jauh di atas goyangan pengukuran
            if oklab::beda_sudut(d, q) > 75. {
                catat(
                    "gaya_cahaya",
                    Berat::Sedang,
                    oklab::beda_sudut(d, q),
                    format!("cahaya datang dari {}, di proyek dari {}", arah(d), arah(q)),
                    format!("Pindahkan bagian terang ke {}", arah(q)),
                );
            }
        }

        let (kecil, besar) = (c.ukuran[0].min(c.ukuran[1]), c.ukuran[0].max(c.ukuran[1]));
        if besar * 2. < self.sisi[0] || kecil > self.sisi[1] * 2. {
            catat(
                "gaya_ukuran",
                Berat::Rendah,
                besar,
                format!(
                    "kanvas {}x{}, di proyek {} sampai {} piksel",
                    p.w, p.h, self.sisi[0], self.sisi[1]
                ),
                "Samakan kepadatan piksel dengan aset lain, jangan hanya diperbesar".into(),
            );
        }
        if c.isi < self.isi[0] * 0.4 {
            catat(
                "gaya_isi",
                Berat::Rendah,
                c.isi,
                format!(
                    "gambar mengisi {:.0}% kanvas, di proyek paling sedikit {:.0}%",
                    c.isi * 100.,
                    self.isi[0] * 100.
                ),
                "Perbesar bentuknya di kanvas yang sama".into(),
            );
        }
        o
    }
}

fn isi_berkas(folder: &Path) -> Result<Option<Value>, String> {
    let p = folder.join(BERKAS);
    let Ok(m) = p.symlink_metadata() else {
        return Ok(None);
    };
    if !m.is_file() || m.len() > MAKS_BYTE {
        return Err(format!("{BERKAS} bukan file biasa atau terlalu besar"));
    }
    let t = std::fs::read_to_string(&p).map_err(|e| format!("{BERKAS}: {e}"))?;
    serde_json::from_str(&t)
        .map(Some)
        .map_err(|_| format!("{BERKAS} bukan JSON yang sah"))
}

/// folder ini punya gaya proyek, jadi aset bernama 'gaya' akan menimpanya
pub fn milik_proyek(folder: &Path) -> bool {
    isi_berkas(folder).is_ok_and(|v| v.is_some_and(|v| !v[TANDA].is_null()))
}

#[cfg(test)]
mod uji {
    use super::*;

    fn bola(nama: &str, garis: &str, dx: i32, w: [&str; 3]) -> (String, String, &'static Path) {
        let r = format!(
            "art {nama} size=32 {garis}\ncircle color={} at=16,16 radius=12\ncircle color={} at={},14 radius=9\ncircle color={} at={},12 radius=5\n",
            w[0],
            w[1],
            16 + dx,
            w[2],
            16 + 2 * dx
        );
        (nama.into(), r, Path::new("."))
    }
    const MERAH: [&str; 3] = ["#9c2f5a", "#d4495a", "#f08a62"];
    const HIJAU: [&str; 3] = ["#1f6b5a", "#3f9a50", "#9cc850"];

    fn proyek() -> Gaya {
        belajar(&[
            bola("a", "outline=#3a1030", -2, MERAH),
            bola("b", "outline=#0c3028", -2, HIJAU),
        ])
        .unwrap()
    }
    fn beda(g: &Gaya, r: &str) -> Vec<&'static str> {
        let b = kritik::siapkan(r, Path::new("contoh")).unwrap();
        g.bandingkan(&b).iter().map(|t| t.kode).collect()
    }

    #[test]
    fn aset_yang_disetujui_cocok_dengan_gayanya_sendiri() {
        let g = proyek();
        assert_eq!(g.garis, Garis::Gelap);
        assert_eq!(g.cahaya.map(arah), Some("kiri atas"));
        for (_, r, _) in [
            bola("a", "outline=#3a1030", -2, MERAH),
            bola("b", "outline=#0c3028", -2, HIJAU),
        ] {
            assert_eq!(beda(&g, &r), Vec::<&str>::new(), "{r}");
        }
    }

    #[test]
    fn penyimpangan_disebut() {
        let g = proyek();
        assert_eq!(
            beda(&g, &bola("c", "outline=#000000", -2, MERAH).1),
            ["gaya_garis"]
        );
        assert_eq!(beda(&g, &bola("c", "", -2, MERAH).1), ["gaya_garis"]);
        assert_eq!(
            beda(&g, &bola("c", "outline=#3a1030", 2, MERAH).1),
            ["gaya_cahaya"]
        );
        let geser = ["#a53762", "#de5566", "#f8956c"];
        assert_eq!(
            beda(&g, &bola("c", "outline=#3a1030", -2, geser).1),
            ["gaya_palet"]
        );
        let polos = "art c size=32 outline=#3a1030\ncircle color=#d4495a at=16,16 radius=12\n";
        assert!(
            beda(&g, polos).contains(&"gaya_nada"),
            "{:?}",
            beda(&g, polos)
        );
    }

    #[test]
    fn tile_tidak_disuruh_bergaris() {
        let tile = "art t size=16\nrect color=#d4495a at=0,4 size=16,12\nrect color=#9c2f5a at=0,12 size=16,4\n";
        assert!(!beda(&proyek(), tile).contains(&"gaya_garis"));
    }

    /// yang disetujui tidak boleh dikritik gayanya sendiri, sekalipun asetnya bermacam-macam
    #[test]
    fn proyek_beragam_tidak_mengkritik_isinya() {
        let mut aset: Vec<(String, String, &Path)> = crate::bangun::CONTOH
            .iter()
            .filter(|c| crate::tabel::macam(c.2) == crate::tabel::Macam::Gambar)
            .map(|c| (c.0.into(), c.2.into(), Path::new("contoh")))
            .collect();
        aset.push(bola("hitam", "outline=#000000", -2, MERAH));
        aset.push(bola("polos", "", 2, HIJAU));
        for n in 1..=aset.len() {
            let g = belajar(&aset[aset.len() - n..]).unwrap();
            for a in &aset[aset.len() - n..] {
                assert_eq!(beda(&g, &a.1), Vec::<&str>::new(), "{} dari {n}", a.0);
            }
        }
    }

    #[test]
    fn urutan_tidak_berpengaruh_dan_bisa_dibaca_lagi() {
        let (a, b) = (
            bola("a", "outline=#3a1030", -2, MERAH),
            bola("b", "outline=#0c3028", -2, HIJAU),
        );
        let satu = belajar(&[a.clone(), b.clone()]).unwrap().json();
        assert_eq!(satu, belajar(&[b, a.clone(), a]).unwrap().json());
        assert_eq!(Gaya::dari_json(&satu).unwrap().json(), satu);
        assert!(Gaya::dari_json(&json!({TANDA: 1})).is_none());
    }
}
