//! Pembaca resep benda. Masukannya sudah diperiksa dan diseragamkan oleh `tabel`.
use crate::geo::*;
use glam::{DVec2, DVec3, dvec2, dvec3};
use std::collections::BTreeMap;

pub struct Bahan {
    pub nama: String,
    pub warna: [f64; 3],
    pub kasar: f64,
    pub logam: f64,
}
pub struct Bagian {
    pub nama: String,
    pub bahan: usize,
    pub mesh: Mesh,
    pub engsel: Option<usize>,
    pub salinan: usize,
    pub sudut: f64,
}
pub struct Engsel {
    pub nama: String,
    pub di: DVec3,
    pub sumbu: DVec3,
}
pub struct Anim {
    pub nama: String,
    pub engsel: usize,
    pub kunci: Vec<(f64, f64)>,
    /// true: nilai kunci adalah meter di sepanjang sumbu, bukan derajat
    pub geser: bool,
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
fn putaran(k: &K) -> Result<glam::DMat4, String> {
    let r = k.get("putar").map_or(Ok(DVec3::ZERO), |s| v3(s))?;
    Ok(glam::DMat4::from_rotation_z(r.z.to_radians())
        * glam::DMat4::from_rotation_y(r.y.to_radians())
        * glam::DMat4::from_rotation_x(r.x.to_radians()))
}
/// urutannya: putar= di tempat, di= pindah, x= y= salinan geser, n= salinan melingkar
fn tempatkan(mut dasar: Vec<Mesh>, k: &K, gelang: bool) -> Result<Vec<Mesh>, String> {
    let geser = glam::DMat4::from_translation;
    if k.contains_key("putar") {
        let r = putaran(k)?;
        dasar = dasar.iter().map(|m| m.ubah(r)).collect()
    }
    if let Some(s) = k.get("di") {
        let g = v3(s)?;
        dasar = dasar.iter().map(|m| m.ubah(geser(g))).collect()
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
pub fn baca(teks: &str) -> Result<Adegan, String> {
    let mut d = Adegan::default();
    let mut prof: BTreeMap<String, Vec<DVec2>> = BTreeMap::new();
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
                    let c = pos.get(2).ok_or("warna belum ada")?.trim_start_matches('#');
                    let h = |i: usize| {
                        u8::from_str_radix(c.get(i..i + 2).unwrap_or("x"), 16)
                            .map(|v| (v as f64 / 255.).powf(2.2))
                            .map_err(|_| format!("warna '{c}' salah"))
                    };
                    d.bahan.push(Bahan {
                        nama,
                        warna: [h(0)?, h(2)?, h(4)?],
                        kasar: a(&k, "kasar", 0.8)?,
                        logam: a(&k, "logam", 0.)?,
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
                    let i = d
                        .bagian
                        .iter()
                        .position(|b| b.nama == nama)
                        .ok_or(format!("bagian '{nama}' tidak ada"))?;
                    let alat = if k.contains_key("s") {
                        kotak(v3(perlu("s")?)?, 0.)
                    } else {
                        busur(a(&k, "r", 1.)?, 0., 0., 180., seg, a(&k, "l", 1.)?)
                    };
                    let g = k.get("di").map_or(Ok(DVec3::ZERO), |s| v3(s))?;
                    let alat = alat.ubah(glam::DMat4::from_translation(g) * putaran(&k)?);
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
                    });
                    for n in perlu("bagian")?.split(',') {
                        d.bagian
                            .iter_mut()
                            .find(|b| b.nama == n)
                            .ok_or(format!("bagian '{n}' tidak ada"))?
                            .engsel = Some(i)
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
            } * (a(&k, "n", 1.)? as usize).max(1);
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
            dasar = tempatkan(dasar, &k, pos[0] == "band")?;
            // daun pohon ikut diputar, dipindah, dan disalin bersama batangnya
            if let Some((bahan, m)) = rimbun {
                let salin = tempatkan(vec![m], &k, false)?;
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
                });
            }
            let bahan = bh(&d)?;
            let salinan = dasar.len();
            let mut mesh = Mesh::default();
            for m in &dasar {
                mesh.tambah(m)
            }
            d.bagian.push(Bagian {
                nama,
                bahan,
                mesh,
                engsel: None,
                salinan,
                sudut: a(&k, "sudut", if pos[0] == "lebur" { 60. } else { 35. })?,
            });
            Ok(())
        })()
        .map_err(salah)?
    }
    Ok(d)
}
