//! Pembaca resep benda. Masukannya sudah diperiksa dan diseragamkan oleh `tabel`.
use crate::geo::*;
use glam::{DMat4, DVec2, DVec3, dvec2, dvec3};
use std::collections::BTreeMap;

pub struct Bahan {
    pub nama: String,
    pub warna: [f64; 3],
    pub kasar: f64,
    pub logam: f64,
    pub nyala: Option<[f64; 3]>,
    pub tekstur: Option<crate::tekstur::JenisTekstur>,
    pub aus: f64,
}
pub struct Bagian {
    pub nama: String,
    pub bahan: usize,
    pub mesh: Mesh,
    pub engsel: Option<usize>,
    pub salinan: usize,
    pub sudut: f64,
    pub kolider: bool,
}
pub struct Engsel {
    pub nama: String,
    pub di: DVec3,
    pub sumbu: DVec3,
    pub induk: Option<usize>,
}
pub struct Anim {
    pub nama: String,
    pub engsel: usize,
    pub kunci: Vec<(f64, f64)>,
    /// true: nilai kunci adalah meter di sepanjang sumbu, bukan derajat
    pub geser: bool,
    pub kurva: String,
}
#[derive(Clone)]
pub struct Sprite {
    pub anim: String,
    pub frame: usize,
    pub ukuran: usize,
    pub kamera: (f64, f64),
    pub warna: usize,
}
#[derive(Default)]
pub struct Adegan {
    pub bahan: Vec<Bahan>,
    pub bagian: Vec<Bagian>,
    pub engsel: Vec<Engsel>,
    pub anim: Vec<Anim>,
    pub sprite: Vec<Sprite>,
}

type K<'a> = BTreeMap<&'a str, &'a str>;
fn ang(s: &str) -> Result<f64, String> {
    s.parse().map_err(|_| format!("'{s}' bukan angka"))
}
fn daftar(s: &str) -> Result<Vec<f64>, String> {
    s.split(',').map(ang).collect()
}
fn v3(s: &str) -> Result<DVec3, String> {
    let d = daftar(s)?;
    if d.len() == 3 {
        Ok(dvec3(d[0], d[1], d[2]))
    } else {
        Err(format!("'{s}' harus 3 angka"))
    }
}
fn a(k: &K, n: &str, b: f64) -> Result<f64, String> {
    k.get(n).map_or(Ok(b), |s| ang(s))
}
fn profil(s: &str, halus: usize) -> Result<Vec<DVec2>, String> {
    let p: Vec<DVec2> = s
        .split(';')
        .map(|t| {
            let d = daftar(t)?;
            if d.len() == 2 {
                Ok(dvec2(d[0], d[1]))
            } else {
                Err(format!("titik '{t}' harus r,y"))
            }
        })
        .collect::<Result<_, String>>()?;
    if halus < 2 {
        return Ok(p);
    }
    let g = |i: i64| p[i.clamp(0, p.len() as i64 - 1) as usize];
    let mut o = vec![];
    for i in 0..p.len() as i64 - 1 {
        for j in 0..halus {
            let t = j as f64 / halus as f64;
            let (a, b, c, d) = (g(i - 1), g(i), g(i + 1), g(i + 2));
            o.push(
                0.5 * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                    + (3.0 * b - a - 3.0 * c + d) * t * t * t),
            )
        }
    }
    o.push(p[p.len() - 1]);
    Ok(o)
}
/// rotate= memutar sumbu x dulu lalu y lalu z; rot= kebalikannya
fn putaran(k: &K) -> Result<Option<DMat4>, String> {
    let sumbu = |s: &str| -> Result<[DMat4; 3], String> {
        let r = v3(s)?;
        Ok([
            DMat4::from_rotation_x(r.x.to_radians()),
            DMat4::from_rotation_y(r.y.to_radians()),
            DMat4::from_rotation_z(r.z.to_radians()),
        ])
    };
    if let Some(s) = k.get("putar") {
        let [x, y, z] = sumbu(s)?;
        return Ok(Some(z * y * x));
    }
    if let Some(s) = k.get("rot") {
        let [x, y, z] = sumbu(s)?;
        return Ok(Some(x * y * z));
    }
    Ok(None)
}
fn batas<'a>(m: impl IntoIterator<Item = &'a Mesh>) -> (DVec3, DVec3) {
    m.into_iter()
        .flat_map(|m| &m.v)
        .fold((DVec3::MAX, DVec3::MIN), |(lo, hi), v| {
            (lo.min(*v), hi.max(*v))
        })
}
fn bagian_ke(d: &Adegan, nama: &str) -> Result<usize, String> {
    d.bagian.iter().position(|b| b.nama == nama).ok_or_else(|| {
        if d.bagian.iter().any(|b| b.nama == format!("{nama}_p0")) {
            format!("bagian '{nama}' sudah dipecah fracture= jadi {nama}_p0, {nama}_p1, ...")
        } else {
            format!("bagian '{nama}' tidak ada")
        }
    })
}
/// geseran supaya `dasar` menempel di satu sisi bagian lain, rata tengah di dua sumbu lainnya
fn tempelkan(dasar: &[Mesh], ke: &str, d: &Adegan) -> Result<DVec3, String> {
    let (nama, sisi) = ke.rsplit_once('.').ok_or("on= harus bagian.sisi")?;
    let (tlo, thi) = batas([&d.bagian[bagian_ke(d, nama)?].mesh]);
    let (lo, hi) = batas(dasar);
    let mut g = (tlo + thi - lo - hi) / 2.;
    match sisi {
        "top" | "atas" => g.y = thi.y - lo.y,
        "bottom" | "bawah" => g.y = tlo.y - hi.y,
        "right" | "kanan" => g.x = thi.x - lo.x,
        "left" | "kiri" => g.x = tlo.x - hi.x,
        "front" | "depan" => g.z = thi.z - lo.z,
        "back" | "belakang" => g.z = tlo.z - hi.z,
        _ => return Err(format!("sisi '{sisi}' tidak ada")),
    }
    Ok(g)
}
/// pantulan; arah sisinya dibalik supaya tetap menghadap keluar
fn cermin(m: &Mesh, skala: DVec3) -> Mesh {
    let mut o = m.ubah(DMat4::from_scale(skala));
    o.f.iter_mut().for_each(|f| f.reverse());
    o
}
/// urutannya: putar di tempat, on= menempel, at= pindah, symmetry= cermin, x= y= salinan geser, n= salinan melingkar
fn tempatkan(mut dasar: Vec<Mesh>, k: &K, gelang: bool, d: &Adegan) -> Result<Vec<Mesh>, String> {
    let geser = DMat4::from_translation;
    if let Some(r) = putaran(k)? {
        dasar = dasar.iter().map(|m| m.ubah(r)).collect()
    }
    if let Some(ke) = k.get("pada") {
        let g = tempelkan(&dasar, ke, d)?;
        dasar = dasar.iter().map(|m| m.ubah(geser(g))).collect()
    }
    if let Some(s) = k.get("di") {
        let g = v3(s)?;
        dasar = dasar.iter().map(|m| m.ubah(geser(g))).collect()
    }
    let simetri = k.get("simetri").copied().unwrap_or("");
    for (sumbu, skala) in [('x', dvec3(-1., 1., 1.)), ('z', dvec3(1., 1., -1.))] {
        if simetri.contains(sumbu) {
            let pantulan: Vec<Mesh> = dasar.iter().map(|m| cermin(m, skala)).collect();
            dasar.extend(pantulan)
        }
    }
    if !gelang {
        for (ax, u) in [("x", DVec3::X), ("y", DVec3::Y)] {
            if let Some(s) = k.get(ax) {
                let l = daftar(s)?;
                dasar = l
                    .iter()
                    .flat_map(|g| dasar.iter().map(move |m| m.ubah(geser(u * *g))))
                    .collect()
            }
        }
    }
    let n = a(k, "n", 1.)? as usize;
    if n > 1 {
        dasar = (0..n)
            .flat_map(|i| {
                dasar
                    .iter()
                    .map(move |m| m.ubah(putar_y(360. * i as f64 / n as f64)))
            })
            .collect()
    }
    Ok(dasar)
}
/// bola x,y,z,r atau kapsul ax,ay,az,bx,by,bz,r1,r2
fn kapsul(s: &str) -> Result<Vec<(DVec3, DVec3, f64, f64)>, String> {
    s.split(';')
        .map(|t| {
            let x = daftar(t)?;
            let awal = dvec3(x[0], x[1], x[2]);
            Ok(match x.len() {
                4 => (awal, awal, x[3], x[3]),
                _ => (awal, dvec3(x[3], x[4], x[5]), x[6], x[7]),
            })
        })
        .collect()
}
pub fn baca(teks: &str) -> Result<Adegan, String> {
    let mut d = Adegan::default();
    let mut prof: BTreeMap<String, Vec<DVec2>> = BTreeMap::new();
    let mut kerja_pecah = 0;
    for (no, baris) in teks.lines().enumerate() {
        let w: Vec<&str> = baris.split_whitespace().collect();
        if w.is_empty() {
            continue;
        }
        let k: K = w.iter().filter_map(|t| t.split_once('=')).collect();
        let pos: Vec<&str> = w.iter().filter(|t| !t.contains('=')).copied().collect();
        let salah = |e: String| format!("baris {}: {e}", no + 1);
        (|| -> Result<(), String> {
            let nama = pos.get(1).ok_or("nama belum ada")?.to_string();
            let bh = |d: &Adegan| -> Result<usize, String> {
                let n = pos.get(2).ok_or("bahan belum ada")?;
                d.bahan.iter().position(|b| b.nama == *n).ok_or(format!(
                    "bahan '{n}' tidak ada, yang ada: {}",
                    d.bahan
                        .iter()
                        .map(|b| &b.nama[..])
                        .collect::<Vec<_>>()
                        .join(", ")
                ))
            };
            let seg = a(&k, "seg", 24.)? as usize;
            let halus = a(&k, "halus", 1.)? as usize;
            let tebal = a(&k, "tebal", 0.)?;
            let perlu = |n: &str| k.get(n).copied().ok_or(format!("'{n}=' belum ada"));
            let mut rimbun: Option<(usize, Mesh)> = None;
            let mut dasar = match pos[0] {
                "mat" => {
                    let baca_warna = |raw: &str| -> Result<[f64; 3], String> {
                        let c = raw.trim_start_matches('#');
                        let h = |i: usize| {
                            u8::from_str_radix(c.get(i..i + 2).unwrap_or("x"), 16)
                                .map(|v| (v as f64 / 255.).powf(2.2))
                                .map_err(|_| format!("warna '{c}' salah"))
                        };
                        Ok([h(0)?, h(2)?, h(4)?])
                    };
                    let warna = baca_warna(pos.get(2).ok_or("warna belum ada")?)?;
                    let nyala = k.get("nyala").copied().map(baca_warna).transpose()?;
                    let tekstur = k
                        .get("tekstur")
                        .and_then(|s| crate::tekstur::JenisTekstur::dari_str(s));
                    d.bahan.push(Bahan {
                        nama,
                        warna,
                        kasar: a(&k, "kasar", 0.8)?,
                        logam: a(&k, "logam", 0.)?,
                        nyala,
                        tekstur,
                        aus: a(&k, "aus", 0.25)?,
                    });
                    return Ok(());
                }
                "lathe" => {
                    let p = profil(perlu("p")?, halus)?;
                    let m = lathe(&p, tebal, a(&k, "arc", 360.)?, seg);
                    prof.insert(nama.clone(), p);
                    vec![m]
                }
                "band" => {
                    let p = prof
                        .get(perlu("ikut")?)
                        .ok_or("bentuk yang diikuti tidak ada")?;
                    let l = a(&k, "l", 0.08)?;
                    let r = |y: f64| {
                        p.windows(2)
                            .find(|w| y >= w[0].y && y <= w[1].y)
                            .map(|w| w[0].x + (w[1].x - w[0].x) * (y - w[0].y) / (w[1].y - w[0].y))
                            .ok_or(format!("y={y} di luar bentuk"))
                    };
                    let t = if tebal > 0. { tebal } else { 0.02 };
                    daftar(perlu("y")?)?
                        .into_iter()
                        .map(|y| {
                            Ok(lathe(
                                &[
                                    dvec2(r(y - l / 2.)? + t, y - l / 2.),
                                    dvec2(r(y)? + t, y),
                                    dvec2(r(y + l / 2.)? + t, y + l / 2.),
                                ],
                                t * 2.,
                                360.,
                                seg,
                            ))
                        })
                        .collect::<Result<Vec<_>, String>>()?
                }
                "box" => vec![kotak(v3(perlu("s")?)?, a(&k, "bevel", 0.)?)],
                "busur" => vec![busur(
                    a(&k, "r", 1.)?,
                    tebal,
                    a(&k, "dari", 0.)?,
                    a(&k, "ke", 180.)?,
                    seg,
                    a(&k, "l", 1.)?,
                )],
                "lubang" => {
                    let i = bagian_ke(&d, &nama)?;
                    let alat = if k.contains_key("s") {
                        kotak(v3(perlu("s")?)?, 0.)
                    } else {
                        busur(a(&k, "r", 1.)?, 0., 0., 180., seg, a(&k, "l", 1.)?)
                    };
                    let g = k.get("di").map_or(Ok(DVec3::ZERO), |s| v3(s))?;
                    let alat =
                        alat.ubah(DMat4::from_translation(g) * putaran(&k)?.unwrap_or_default());
                    d.bagian[i].mesh = potong(&d.bagian[i].mesh, &alat);
                    return Ok(());
                }
                "pohon" => {
                    let bd = d
                        .bahan
                        .iter()
                        .position(|b| b.nama == perlu("daun").unwrap_or(""))
                        .ok_or("bahan daun tidak ada")?;
                    let (r, ujung) = tumbuh(
                        a(&k, "seed", 1.)? as u64,
                        a(&k, "batang", 0.2)?,
                        v3(perlu("tajuk")?)?,
                        v3(perlu("tengah")?)?,
                        a(&k, "titik", 200.)? as usize,
                        a(&k, "langkah", 0.25)?,
                    );
                    let g = gumpal(&ujung, a(&k, "gumpal", 8.)? as usize);
                    let jr = a(&k, "rdaun", 0.6)?;
                    let c: Vec<_> = g
                        .iter()
                        .enumerate()
                        .map(|(i, p)| {
                            let q = jr * (0.85 + 0.3 * ((i * 7 % 5) as f64 / 4.));
                            (*p, *p, q, q)
                        })
                        .collect();
                    let anggaran = a(&k, "segitiga", 2000.)? as usize;
                    let (m, asal) = lebur(&c, jr * 0.25, 0.07, 6, anggaran * 6 / 10);
                    eprintln!("  daun: {asal} segitiga dari rumus -> {}", m.tris().len());
                    rimbun = Some((bd, m));
                    let (m, asal) = lebur(&r, 0.05, 0., 7, anggaran * 4 / 10);
                    eprintln!("  batang: {asal} segitiga dari rumus -> {}", m.tris().len());
                    vec![m]
                }
                "tarik" => {
                    let p = profil(perlu("p")?, 1)?;
                    vec![tarik(&p, a(&k, "l", 0.1)?)?]
                }
                "pipa" => {
                    let p = perlu("p")?
                        .split(';')
                        .map(v3)
                        .collect::<Result<Vec<_>, _>>()?;
                    let r = daftar(k.get("r").unwrap_or(&"0.05"))?;
                    let seg = a(&k, "seg", 12.)? as usize;
                    vec![pipa(&p, r[0], *r.last().unwrap_or(&r[0]), seg, halus)]
                }
                "lebur" => {
                    let c = perlu("p")?
                        .split(';')
                        .map(|t| {
                            let x = daftar(t)?;
                            let awal = dvec3(x[0], x[1], x[2]);
                            Ok(match x.len() {
                                4 => (awal, awal, x[3], x[3]),
                                _ => (awal, dvec3(x[4], x[5], x[6]), x[3], x[7]),
                            })
                        })
                        .collect::<Result<Vec<_>, String>>()?;
                    let anggaran = a(&k, "segitiga", 1500.)? as usize;
                    let m = gumpalan(&c, a(&k, "k", 0.08)?, a(&k, "benjol", 0.)?, anggaran)?;
                    vec![m]
                }
                "pahat" => {
                    let potongan = k.get("potong").map_or(Ok(vec![]), |s| kapsul(s))?;
                    let (m, _) = lebur_potong(
                        &kapsul(perlu("p")?)?,
                        &potongan,
                        a(&k, "lebur", 0.08)?,
                        a(&k, "kulit", 0.)?,
                        a(&k, "benjol", 0.)?,
                        a(&k, "dalam", 6.)? as u8,
                        a(&k, "segitiga", 2500.)? as usize,
                    );
                    vec![m]
                }
                "loft" => {
                    let cincin = perlu("p")?
                        .split(';')
                        .map(|t| {
                            let x = daftar(t)?;
                            Ok((x[0], x[1], x[2], x.get(3).copied().unwrap_or(0.)))
                        })
                        .collect::<Result<Vec<_>, String>>()?;
                    vec![loft(
                        &cincin,
                        a(&k, "seg", 8.)? as usize,
                        a(&k, "tebal", 0.)?,
                        a(&k, "gerigi", 0.)?,
                        a(&k, "gigi", 6.)? as usize,
                    )]
                }
                "engsel" => {
                    let i = d.engsel.len();
                    d.engsel.push(Engsel {
                        nama,
                        di: v3(perlu("di")?)?,
                        sumbu: match perlu("sumbu")? {
                            "x" => DVec3::X,
                            "y" => DVec3::Y,
                            "z" => DVec3::Z,
                            s => return Err(format!("sumbu '{s}' harus x, y, atau z")),
                        },
                        induk: match k.get("induk") {
                            Some(p) => Some(d.engsel.iter().position(|x| x.nama == *p).ok_or(
                                format!("induk '{p}' belum didefinisikan sebelum engsel ini"),
                            )?),
                            None => None,
                        },
                    });
                    for n in perlu("bagian")?.split(',') {
                        let b = bagian_ke(&d, n)?;
                        d.bagian[b].engsel = Some(i)
                    }
                    return Ok(());
                }
                "anim" => {
                    let e = perlu("engsel")?;
                    let i = d
                        .engsel
                        .iter()
                        .position(|x| x.nama == e)
                        .ok_or(format!("engsel '{e}' tidak ada"))?;
                    let kunci = pos[2..]
                        .iter()
                        .map(|t| {
                            let (x, y) = t
                                .split_once(':')
                                .ok_or(format!("'{t}' harus detik:sudut"))?;
                            Ok((ang(x)?, ang(y)?))
                        })
                        .collect::<Result<Vec<_>, String>>()?;
                    if !kunci.windows(2).all(|w| w[0].0 < w[1].0) {
                        return Err("waktu harus naik".into());
                    }
                    let geser = matches!(k.get("jenis"), Some(&"geser" | &"move"));
                    if d.anim
                        .iter()
                        .any(|x| x.nama == nama && x.engsel == i && x.geser == geser)
                    {
                        return Err(format!("klip '{nama}' sudah menggerakkan engsel '{e}'"));
                    }
                    d.anim.push(Anim {
                        nama,
                        engsel: i,
                        kunci,
                        geser,
                        kurva: k.get("kurva").copied().unwrap_or("linear").to_string(),
                    });
                    return Ok(());
                }
                "sprite" => {
                    let c = daftar(k.get("kamera").unwrap_or(&"30,25"))?;
                    d.sprite.push(Sprite {
                        anim: nama,
                        frame: a(&k, "frame", 1.)? as usize,
                        ukuran: a(&k, "ukuran", 64.)? as usize,
                        kamera: (c[0], c[1]),
                        warna: a(&k, "warna", 4.)? as usize,
                    });
                    return Ok(());
                }
                o => return Err(format!("perintah '{o}' tidak dikenal")),
            };
            let kali = if pos[0] == "band" {
                1
            } else {
                ["x", "y"]
                    .iter()
                    .filter_map(|n| k.get(n))
                    .map(|s| s.split(',').count())
                    .product::<usize>()
            } * (a(&k, "n", 1.)? as usize).max(1)
                * k.get("simetri").map_or(1, |s| 1 << s.len());
            let sudah: usize = d.bagian.iter().map(|b| b.mesh.f.len()).sum();
            let baru: usize = dasar
                .iter()
                .map(|m| m.f.len())
                .sum::<usize>()
                .saturating_mul(kali);
            if kali > crate::tabel::MAKS_SALINAN {
                return Err(format!(
                    "{kali} salinan terlalu banyak, paling banyak {}",
                    crate::tabel::MAKS_SALINAN
                ));
            }
            if sudah + baru > crate::tabel::MAKS_SEGITIGA {
                return Err(format!(
                    "terlalu berat: lebih dari {} sisi. Kecilkan seg= atau jumlah salinan",
                    crate::tabel::MAKS_SEGITIGA
                ));
            }
            dasar = tempatkan(dasar, &k, pos[0] == "band", &d)?;
            // daun pohon ikut diputar, dipindah, dan disalin bersama batangnya
            if let Some((bahan, m)) = rimbun {
                let salin = tempatkan(vec![m], &k, false, &d)?;
                let salinan = salin.len();
                let mut mesh = Mesh::default();
                for m in &salin {
                    mesh.tambah(m)
                }
                d.bagian.push(Bagian {
                    nama: format!("{nama}_daun"),
                    bahan,
                    mesh,
                    engsel: None,
                    salinan,
                    sudut: 1.,
                    kolider: false,
                });
            }
            let bahan = bh(&d)?;
            let sudut = a(&k, "sudut", if pos[0] == "lebur" { 60. } else { 35. })?;
            let kolider = matches!(k.get("kolider").copied(), Some("mesh" | "box"));
            let salinan = dasar.len();
            let mut mesh = Mesh::default();
            for m in &dasar {
                mesh.tambah(m)
            }
            if let Some(pecah_s) = k.get("pecah") {
                let jml = ang(pecah_s)? as usize;
                // tiap potongan mengolah seluruh mesh asalnya
                kerja_pecah += mesh.f.len() * jml;
                if kerja_pecah > crate::tabel::MAKS_SEGITIGA {
                    return Err(
                        "fracture terlalu berat: kecilkan jumlah potongan, seg=, atau salinan"
                            .into(),
                    );
                }
                let seed = a(&k, "benih", 42.)? as u64;
                let potongan = pecah_voronoi(&mesh, jml, seed);
                for (pi, chunk) in potongan.into_iter().enumerate() {
                    let (lo, hi) = batas([&chunk]);
                    let ei = d.engsel.len();
                    let cnama = format!("{nama}_p{pi}");
                    d.engsel.push(Engsel {
                        nama: cnama.clone(),
                        di: (lo + hi) * 0.5,
                        sumbu: DVec3::Y,
                        induk: None,
                    });
                    d.bagian.push(Bagian {
                        nama: cnama,
                        bahan,
                        mesh: chunk,
                        engsel: Some(ei),
                        salinan: 1,
                        sudut,
                        kolider,
                    });
                }
            } else {
                d.bagian.push(Bagian {
                    nama,
                    bahan,
                    mesh,
                    engsel: None,
                    salinan,
                    sudut,
                    kolider,
                });
            }
            Ok(())
        })()
        .map_err(salah)?
    }
    Ok(d)
}
