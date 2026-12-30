//! Pintu ke mesin benda keras. Resep diterjemahkan ke `Padat`, lalu mesin mana pun yang memenuhi
//! `MesinKeras` boleh menghitungnya. Koordinat di sini: meter, y ke atas (sama dengan resep dan glTF).
use glam::{DMat4, DVec2, DVec3, dvec2, dvec3};
use std::fmt::Write;
use uniblend::geo::{Mesh, busur, kotak, lathe, potong, putar_y};

/// Bentuk padat yang tidak tahu apa-apa tentang mesin yang menghitungnya.
#[derive(Clone, Debug)]
pub enum Padat {
    Kotak {
        s: DVec3,
        bevel: f64,
    },
    /// profil (r, y) diputar mengelilingi y; `tebal` > 0 = kulit; `arc` derajat
    Putar {
        profil: Vec<DVec2>,
        tebal: f64,
        arc: f64,
        seg: usize,
    },
    /// setengah silinder sepanjang x; `tebal` 0 = padat
    Busur {
        r: f64,
        tebal: f64,
        l: f64,
        seg: usize,
    },
    Geser(Box<Padat>, DVec3),
    /// n salinan melingkar mengelilingi y
    Keliling(Box<Padat>, usize),
    Gabung(Vec<Padat>),
    Potong(Box<Padat>, Box<Padat>),
}
pub trait MesinKeras {
    fn nama(&self) -> &'static str;
    /// Hasilnya wajib mesh tertutup. Kalau tidak bisa, kembalikan alasan, jangan mesh cacat.
    fn buat(&mut self, p: &Padat) -> Result<Mesh, String>;
}

/// Mesin cadangan: bentuk dari `geo.rs`, potong lewat manifold-rust.
pub struct Lokal;
impl MesinKeras for Lokal {
    fn nama(&self) -> &'static str {
        "lokal"
    }
    fn buat(&mut self, p: &Padat) -> Result<Mesh, String> {
        Ok(match p {
            Padat::Kotak { s, bevel } => kotak(*s, *bevel),
            Padat::Putar {
                profil,
                tebal,
                arc,
                seg,
            } => lathe(profil, *tebal, *arc, *seg),
            Padat::Busur { r, tebal, l, seg } => busur(*r, *tebal, 0., 180., *seg, *l),
            Padat::Geser(a, g) => self.buat(a)?.ubah(DMat4::from_translation(*g)),
            Padat::Keliling(a, n) => {
                let m = self.buat(a)?;
                let mut o = Mesh::default();
                for i in 0..*n {
                    o.tambah(&m.ubah(putar_y(360. * i as f64 / *n as f64)))
                }
                o
            }
            Padat::Gabung(l) => {
                let mut o = Mesh::default();
                for a in l {
                    o.tambah(&self.buat(a)?)
                }
                o
            }
            Padat::Potong(a, b) => {
                let (a, b) = (self.buat(a)?, self.buat(b)?);
                potong(&a, &b)
            }
        })
    }
}

/// Sculta 0.6.0 (MIT) sebagai library Rust. Sculta memakai z ke atas, jadi (x, y, z) kita = (x, -z, y) di sana.
#[derive(Default)]
pub struct Sculta {
    pub skrip: String,
}
impl Sculta {
    fn pasang(p: DVec3) -> String {
        format!("({:.6},{:.6},{:.6})", p.x, -p.z, p.y)
    }
    fn ekspresi(p: &Padat) -> String {
        match p {
            Padat::Kotak { s, bevel } => {
                let mut t = format!("box({:.6},{:.6},{:.6},at=(0,0,0))", s.x, s.z, s.y);
                if *bevel > 0. {
                    write!(t, " | bevel(all,{bevel:.6})").unwrap()
                }
                t
            }
            Padat::Putar {
                profil,
                tebal,
                arc,
                seg,
            } => {
                let mut c = profil.clone();
                let n = c.len();
                if *tebal > 0. {
                    for i in (0..n).rev() {
                        let t =
                            (profil[(i + 1).min(n - 1)] - profil[i.saturating_sub(1)]).normalize();
                        c.push(profil[i] + dvec2(-t.y, t.x) * *tebal)
                    }
                    c.push(profil[0])
                } // titik awal diulang: tanpa ini Sculta menganggap profilnya terbuka
                let seg = if *arc < 359.99 {
                    (*seg as f64 * 360. / arc).round().clamp(3., 128.) as usize
                } else {
                    *seg
                };
                let mut t = format!(
                    "revolve([{}],segs={seg})",
                    c.iter()
                        .map(|q| format!("({:.6},{:.6})", q.x.max(0.), q.y))
                        .collect::<Vec<_>>()
                        .join(",")
                );
                if *arc < 359.99 {
                    let (a, r) = (arc.to_radians() / 2., 100.);
                    let (lo, hi) = profil
                        .iter()
                        .fold((f64::MAX, f64::MIN), |a, q| (a.0.min(q.y), a.1.max(q.y)));
                    let r = r * hi.max(1.) / 10.;
                    write!(
                        t,
                        " | intersect(extrude2d([(0,0),({:.6},{:.6}),({:.6},{:.6})],{:.6},{:.6}))",
                        r * a.cos(),
                        -r * a.sin(),
                        r * a.cos(),
                        r * a.sin(),
                        lo - 1.,
                        hi + 1.
                    )
                    .unwrap()
                }
                t
            }
            Padat::Busur { r, tebal, l, seg } => {
                let mut c: Vec<DVec2> = (0..=*seg)
                    .map(|i| {
                        let a = std::f64::consts::PI * i as f64 / *seg as f64;
                        dvec2(r * a.cos(), r * a.sin())
                    })
                    .collect();
                if *tebal > 0. {
                    for i in (0..=*seg).rev() {
                        let q = c[i];
                        c.push(q * ((r - tebal) / r))
                    }
                }
                format!(
                    "extrude2d([{}],{:.6},{:.6},plane=\"yz\")",
                    c.iter()
                        .map(|q| format!("({:.6},{:.6})", q.x, q.y))
                        .collect::<Vec<_>>()
                        .join(","),
                    -l / 2.,
                    l / 2.
                )
            }
            Padat::Geser(a, g) => {
                let p = Self::pasang(*g);
                format!("({}) | move{p}", Self::ekspresi(a))
            }
            Padat::Keliling(a, n) => format!(
                "union([({}) | rot(0,0,{:.6}*i) for i in range({n})])",
                Self::ekspresi(a),
                360. / *n as f64
            ),
            Padat::Gabung(l) => format!(
                "union([{}])",
                l.iter()
                    .map(|a| format!("({})", Self::ekspresi(a)))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            Padat::Potong(a, b) => format!("({}) | cut({})", Self::ekspresi(a), Self::ekspresi(b)),
        }
    }
}
impl MesinKeras for Sculta {
    fn nama(&self) -> &'static str {
        "sculta"
    }
    fn buat(&mut self, p: &Padat) -> Result<Mesh, String> {
        let baris = format!("benda = {}\n", Self::ekspresi(p));
        self.skrip.push_str(&baris);
        let mut adegan = sculta_core::Scene::new();
        adegan.allow_fs_import = false; // resep tidak boleh membaca berkas
        sculta_lang::eval_script(&mut adegan, sculta_lang::Dialect::Pipe, &baris)?;
        let m = adegan.get_part("benda").map_err(|e| e.to_string())?;
        Ok(Mesh {
            v: m.verts.iter().map(|q| dvec3(q.x, q.z, -q.y)).collect(),
            f: m.faces
                .iter()
                .map(|f| f.verts.iter().map(|i| *i as u32).collect())
                .collect(),
        })
    }
}
