//! Uji: bentuk keras yang sama dihitung dua mesin lewat pintu yang sama, lalu diperiksa.
mod mesin;
use glam::{DVec2, DVec3, dvec2, dvec3};
use mesin::*;
use std::collections::BTreeMap;
type Isi = BTreeMap<String, String>;
fn l(s: &str) -> Vec<f64> {
    s.split(',').map(|x| x.parse().unwrap()).collect()
}
fn v(s: &str) -> DVec3 {
    let a = l(s);
    dvec3(a[0], a[1], a[2])
}
fn halus(p: &[DVec2], n: usize) -> Vec<DVec2> {
    if n < 2 {
        return p.to_vec();
    }
    let g = |i: i64| p[i.clamp(0, p.len() as i64 - 1) as usize];
    let mut o = vec![];
    for i in 0..p.len() as i64 - 1 {
        for j in 0..n {
            let t = j as f64 / n as f64;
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
    o
}
/// bagian kecil dari pembaca resep: lathe, band, box, busur, lubang
fn padat(teks: &str) -> Vec<(String, Padat)> {
    let mut o: Vec<(String, Padat)> = vec![];
    let mut prof: BTreeMap<String, Vec<DVec2>> = BTreeMap::new();
    for b in teks.lines() {
        let w: Vec<&str> = b.split_whitespace().collect();
        if w.len() < 2 {
            continue;
        }
        let k: Isi = w
            .iter()
            .filter_map(|t| t.split_once('='))
            .map(|(a, b)| (a.into(), b.into()))
            .collect();
        let a = |n: &str, d: f64| k.get(n).map_or(d, |s| s.parse().unwrap());
        let nama = w[1].to_string();
        let seg = a("seg", 24.) as usize;
        let mut p = match w[0] {
            "lathe" => {
                let q = halus(
                    &k["p"]
                        .split(';')
                        .map(|t| {
                            let d = l(t);
                            dvec2(d[0], d[1])
                        })
                        .collect::<Vec<_>>(),
                    a("halus", 1.) as usize,
                );
                prof.insert(nama.clone(), q.clone());
                Padat::Putar {
                    profil: q,
                    tebal: a("tebal", 0.),
                    arc: a("arc", 360.),
                    seg,
                }
            }
            "band" => {
                let q = &prof[&k["ikut"]];
                let h = a("l", 0.08);
                let r = |y: f64| {
                    q.windows(2)
                        .find(|w| y >= w[0].y && y <= w[1].y)
                        .map(|w| w[0].x + (w[1].x - w[0].x) * (y - w[0].y) / (w[1].y - w[0].y))
                        .unwrap()
                };
                let t = a("tebal", 0.02);
                Padat::Gabung(
                    l(&k["y"])
                        .into_iter()
                        .map(|y| Padat::Putar {
                            profil: vec![
                                dvec2(r(y - h / 2.) + t, y - h / 2.),
                                dvec2(r(y) + t, y),
                                dvec2(r(y + h / 2.) + t, y + h / 2.),
                            ],
                            tebal: t * 2.,
                            arc: 360.,
                            seg,
                        })
                        .collect(),
                )
            }
            "box" => Padat::Kotak {
                s: v(&k["s"]),
                bevel: a("bevel", 0.),
            },
            "busur" => Padat::Busur {
                r: a("r", 1.),
                tebal: a("tebal", 0.),
                l: a("l", 1.),
                seg,
            },
            "lubang" => {
                let i = o.iter().position(|x| x.0 == nama).unwrap();
                let alat = Padat::Geser(
                    Box::new(Padat::Kotak {
                        s: v(&k["s"]),
                        bevel: 0.,
                    }),
                    k.get("di").map_or(DVec3::ZERO, |s| v(s)),
                );
                o[i].1 = Padat::Potong(Box::new(o[i].1.clone()), Box::new(alat));
                continue;
            }
            _ => continue,
        };
        if let Some(s) = k.get("di") {
            p = Padat::Geser(Box::new(p), v(s))
        }
        if w[0] != "band" {
            for (x, u) in [("x", DVec3::X), ("y", DVec3::Y)] {
                if let Some(s) = k.get(x) {
                    p = Padat::Gabung(
                        l(s).into_iter()
                            .map(|g| Padat::Geser(Box::new(p.clone()), u * g))
                            .collect(),
                    )
                }
            }
        }
        if a("n", 1.) > 1. {
            p = Padat::Keliling(Box::new(p), a("n", 1.) as usize)
        }
        o.push((nama, p));
    }
    o
}
#[test]
fn dua_mesin_sepakat() {
    let mut gagal = 0;
    for nama in ["tong", "peti"] {
        let f = format!("{}/tests/data/{nama}.resep", env!("CARGO_MANIFEST_DIR"));
        let t = std::fs::read_to_string(&f).unwrap();
        println!("# {f}");
        for (nama, p) in padat(&t) {
            let mut vol = vec![];
            for m in [&mut Lokal as &mut dyn MesinKeras, &mut Sculta::default()] {
                let w = std::time::Instant::now();
                match m.buat(&p) {
                    Ok(q) => {
                        let c = q.cek();
                        let ok = c.terbuka + c.nonmanifold + c.arah_salah == 0;
                        if !ok {
                            gagal += 1
                        }
                        vol.push(c.volume);
                        println!(
                            "{nama:8} {:7} {} {} segitiga, volume {:.5}, {:.1} ms",
                            m.nama(),
                            if ok { "OK" } else { "CACAT" },
                            c.segitiga,
                            c.volume,
                            w.elapsed().as_secs_f64() * 1e3
                        )
                    }
                    Err(e) => {
                        gagal += 1;
                        println!("{nama:8} {:7} GAGAL {e}", m.nama())
                    }
                }
            }
            if vol.len() == 2 {
                println!("{nama:8} beda volume {:.2}%", (vol[1] / vol[0] - 1.) * 100.)
            }
        }
    }
    assert_eq!(gagal, 0, "ada bagian yang cacat atau gagal");
}
