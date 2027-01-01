//! Benda 3D menjadi sampel: di tiap titik kecil di layar, bagian mana yang terlihat, sejauh apa,
//! dan menghadap ke mana. Belum ada warna di sini; memutuskan pikselnya tugas `piksel`.
use crate::geo::Mesh;
use crate::rangka::{self, Jalur};
use crate::resep::Adegan;
use glam::{DMat4, DVec3, dvec3};

pub const KOSONG: u16 = u16::MAX;

/// satu segitiga di pose diam, normalnya per pojok
struct Segi {
    p: [DVec3; 3],
    n: [DVec3; 3],
    /// permukaan rata: kilaunya tidak boleh menutupi seluruh sisi
    rata: bool,
}
pub struct Bagian {
    segi: Vec<Segi>,
    titik: Vec<DVec3>,
    pub bahan: usize,
    pub engsel: Option<usize>,
    /// dinding melingkar: pusat xz dan jari-jarinya, supaya motif mengikuti lengkungnya
    pub lingkar: Option<(f64, f64, f64)>,
}
/// benda yang siap digambar berkali-kali; normalnya cukup dihitung sekali
pub struct Model {
    pub adegan: Adegan,
    pub bagian: Vec<Bagian>,
    /// titik terendah di pose diam, tempat bayangan jatuh
    pub lantai: f64,
}

/// Dinding disebut melingkar kalau normalnya mengarah ke banyak jurusan, bukan empat sisi.
fn lingkar(m: &Mesh) -> Option<(f64, f64, f64)> {
    let mut jurusan = [0f64; 16];
    for t in m.tris() {
        let [a, b, c] = t.map(|i| m.v[i as usize]);
        let n = (b - a).cross(c - a);
        let datar = n.x.hypot(n.z);
        if datar > n.y.abs() {
            let s = n.z.atan2(n.x) / std::f64::consts::TAU + 1.;
            jurusan[(s * 16.).round() as usize % 16] += datar
        }
    }
    let semua: f64 = jurusan.iter().sum();
    if semua <= 0. || jurusan.iter().filter(|j| **j > semua * 0.03).count() < 7 {
        return None;
    }
    let (lo, hi) =
        m.v.iter()
            .fold((DVec3::MAX, DVec3::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
    let (c, s) = ((lo + hi) / 2., hi - lo);
    Some((c.x, c.z, s.x.max(s.z) / 2.))
}

impl Model {
    pub fn baru(adegan: Adegan) -> Model {
        let bagian: Vec<Bagian> = adegan
            .bagian
            .iter()
            .map(|b| Bagian {
                segi: crate::keluar::pojok(&b.mesh, b.sudut)
                    .into_iter()
                    .map(|(q, n)| Segi {
                        p: q.map(|i| b.mesh.v[i]),
                        rata: n[0].dot(n[1]) > 0.9999 && n[0].dot(n[2]) > 0.9999,
                        n,
                    })
                    .collect(),
                titik: b.mesh.v.clone(),
                bahan: b.bahan,
                engsel: b.engsel,
                lingkar: lingkar(&b.mesh),
            })
            .collect();
        let y = bagian.iter().flat_map(|b| &b.titik).map(|p| p.y);
        let lantai = y.fold(f64::MAX, f64::min);
        Model {
            lantai,
            adegan,
            bagian,
        }
    }
    pub fn kosong(&self) -> bool {
        self.bagian.iter().all(|b| b.segi.is_empty())
    }
    pub fn klip(&self, nama: &str) -> Vec<&Jalur> {
        let l = self.adegan.anim.iter().filter(|a| a.nama == nama);
        l.map(|a| &a.jalur).collect()
    }
    /// letak tiap engsel di satu waktu; gerak induk ikut menggerakkan anaknya
    pub fn pose(&self, klip: &[&Jalur], t: f64) -> Vec<DMat4> {
        let mut o: Vec<DMat4> = vec![];
        for (i, e) in self.adegan.engsel.iter().enumerate() {
            let milik = || klip.iter().copied().filter(|j| j.sasaran == i);
            let sendiri = DMat4::from_translation(rangka::geseran(milik(), t) + e.di)
                * DMat4::from_quat(rangka::putaran(milik(), t))
                * DMat4::from_translation(-e.di);
            // induk selalu ditulis sebelum anaknya
            o.push(e.induk.map_or(sendiri, |p| o[p] * sendiri))
        }
        o
    }
}

/// arah pandang: putar mengelilingi benda, lalu menunduk
pub fn kamera(putar: f64, tunduk: f64) -> DMat4 {
    DMat4::from_rotation_x(tunduk.to_radians()) * DMat4::from_rotation_y(-putar.to_radians())
}

/// benda di satu frame: letak tiap bagian dilihat dari kamera, dalam meter
pub struct Sikap {
    pub letak: Vec<DMat4>,
}
impl Sikap {
    pub fn baru(m: &Model, kam: DMat4, pose: &[DMat4]) -> Sikap {
        let letak = m.bagian.iter();
        Sikap {
            letak: letak
                .map(|b| b.engsel.map_or(kam, |e| kam * pose[e]))
                .collect(),
        }
    }
    pub fn batas(&self, m: &Model) -> (DVec3, DVec3) {
        let mut o = (DVec3::MAX, DVec3::MIN);
        for (b, t) in m.bagian.iter().zip(&self.letak) {
            for p in &b.titik {
                let q = t.transform_point3(*p);
                o = (o.0.min(q), o.1.max(q))
            }
        }
        o
    }
}

/// letak bingkai: piksel per meter, dan letak titik asal benda di kanvas
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bingkai {
    pub skala: f64,
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy)]
pub struct Sampel {
    pub bagian: u16,
    pub rata: bool,
    /// makin besar makin dekat ke kamera, dalam meter
    pub z: f32,
    /// arah permukaan dilihat dari kamera
    pub n: [f32; 3],
    /// titik dan arah di pose diam, supaya motif menempel di bendanya
    pub p: [f32; 3],
    pub asal: [f32; 3],
}
const HAMPA: Sampel = Sampel {
    bagian: KOSONG,
    rata: false,
    z: f32::MIN,
    n: [0.; 3],
    p: [0.; 3],
    asal: [0.; 3],
};
pub struct Layar {
    /// sampel per sisi piksel
    pub rapat: usize,
    pub lebar: usize,
    pub s: Vec<Sampel>,
}

/// koordinat dibulatkan sedikit, supaya sisi kiri dan kanan benda simetris jatuh sama persis
fn bulat(v: f64) -> f64 {
    (v * 4096.).round() / 4096.
}

/// panggil `isi(indeks, a, b, c)` untuk tiap sampel di dalam segitiga
fn segitiga(
    p: [(f64, f64); 3],
    w: usize,
    h: usize,
    dua_sisi: bool,
    mut isi: impl FnMut(usize, f64, f64, f64),
) {
    let luas = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
    if luas.abs() < 1e-9 || (luas > 0. && !dua_sisi) {
        return;
    }
    let rentang = |a: [f64; 3], m: usize| {
        let lo = a.iter().copied().fold(f64::MAX, f64::min).floor();
        let hi = a.iter().copied().fold(f64::MIN, f64::max).ceil();
        (lo.clamp(0., m as f64) as usize)..(hi.clamp(0., m as f64) as usize)
    };
    let sisi = |i: usize, j: usize, u: f64, v: f64| {
        ((p[j].0 - p[i].0) * (v - p[i].1) - (u - p[i].0) * (p[j].1 - p[i].1)) / luas
    };
    for y in rentang(p.map(|q| q.1), h) {
        for x in rentang(p.map(|q| q.0), w) {
            let (u, v) = (x as f64 + 0.5, y as f64 + 0.5);
            let (a, b, c) = (sisi(1, 2, u, v), sisi(2, 0, u, v), sisi(0, 1, u, v));
            if a >= -1e-9 && b >= -1e-9 && c >= -1e-9 {
                isi(y * w + x, a, b, c)
            }
        }
    }
}

/// `pakai`: bagian yang ikut digambar
pub fn gambar(
    m: &Model,
    sikap: &Sikap,
    b: Bingkai,
    (w, h): (usize, usize),
    rapat: usize,
    pakai: &[bool],
) -> Layar {
    let (lw, lh) = (w * rapat, h * rapat);
    let mut s = vec![HAMPA; lw * lh];
    let r = rapat as f64;
    for (no, (bg, t)) in m.bagian.iter().zip(&sikap.letak).enumerate() {
        if !pakai[no] {
            continue;
        }
        for g in &bg.segi {
            let q = g.p.map(|p| t.transform_point3(p));
            let layar = q.map(|v| {
                (
                    bulat((b.x + v.x * b.skala) * r),
                    bulat((b.y - v.y * b.skala) * r),
                )
            });
            let n = g.n.map(|n| t.transform_vector3(n));
            segitiga(layar, lw, lh, false, |i, a, bb, c| {
                let z = (q[0].z * a + q[1].z * bb + q[2].z * c) as f32;
                // bagian yang persis berimpit tidak boleh berkedip antar frame
                if z > s[i].z + 1e-5 {
                    let campur = |v: &[DVec3; 3]| v[0] * a + v[1] * bb + v[2] * c;
                    s[i] = Sampel {
                        bagian: no as u16,
                        rata: g.rata,
                        z,
                        n: campur(&n).normalize_or_zero().as_vec3().to_array(),
                        p: campur(&g.p).as_vec3().to_array(),
                        asal: campur(&g.n).as_vec3().to_array(),
                    }
                }
            })
        }
    }
    Layar {
        rapat,
        lebar: lw,
        s,
    }
}

/// Bayangan jatuh ke kanan dan sedikit ke belakang, sama di layar dari arah mana pun bendanya
/// dilihat. Dari depan persis lantai hanya segaris, jadi kamera dianggap menunduk sedikit.
pub struct Bayangan {
    kam: DMat4,
    kanan: DVec3,
    belakang: DVec3,
    naik: f64,
}
const KE_KANAN: f64 = 0.34;
const KE_BELAKANG: f64 = 0.16;
const TUNDUK_BAYANGAN: f64 = 14.;
impl Bayangan {
    pub fn baru(m: &Model, putar: f64, tunduk: f64) -> Bayangan {
        let balik = DMat4::from_rotation_y(putar.to_radians());
        let kam = kamera(putar, tunduk.max(TUNDUK_BAYANGAN));
        let asal = dvec3(0., m.lantai, 0.);
        let y = |k: DMat4| k.transform_point3(asal).y;
        Bayangan {
            naik: y(kamera(putar, tunduk)) - y(kam),
            kam,
            kanan: balik.transform_vector3(DVec3::X),
            belakang: balik.transform_vector3(DVec3::NEG_Z),
        }
    }
    fn jatuh(&self, m: &Model, p: DVec3) -> DVec3 {
        let t = (p.y - m.lantai).max(0.);
        let g = dvec3(p.x, m.lantai, p.z)
            + self.kanan * (t * KE_KANAN)
            + self.belakang * (t * KE_BELAKANG);
        self.kam.transform_point3(g) + DVec3::Y * self.naik
    }
    pub fn batas(&self, m: &Model, pose: &[DMat4], pakai: &[bool]) -> (DVec3, DVec3) {
        let mut o = (DVec3::MAX, DVec3::MIN);
        for b in m.bagian.iter().zip(pakai).filter(|x| *x.1).map(|x| x.0) {
            let t = b.engsel.map_or(DMat4::IDENTITY, |e| pose[e]);
            for p in &b.titik {
                let q = self.jatuh(m, t.transform_point3(*p));
                o = (o.0.min(q), o.1.max(q))
            }
        }
        o
    }
    /// piksel yang lebih dari separuhnya kena bayangan
    pub fn gambar(
        &self,
        m: &Model,
        pose: &[DMat4],
        b: Bingkai,
        (w, h): (usize, usize),
        rapat: usize,
        pakai: &[bool],
    ) -> Vec<bool> {
        let (lw, lh, r) = (w * rapat, h * rapat, rapat as f64);
        let mut kena = vec![false; lw * lh];
        for bg in m.bagian.iter().zip(pakai).filter(|x| *x.1).map(|x| x.0) {
            let t = bg.engsel.map_or(DMat4::IDENTITY, |e| pose[e]);
            for g in &bg.segi {
                let layar = g.p.map(|p| {
                    let v = self.jatuh(m, t.transform_point3(p));
                    (
                        bulat((b.x + v.x * b.skala) * r),
                        bulat((b.y - v.y * b.skala) * r),
                    )
                });
                segitiga(layar, lw, lh, true, |i, _, _, _| kena[i] = true)
            }
        }
        (0..w * h)
            .map(|i| {
                let (x, y) = (i % w * rapat, i / w * rapat);
                let isi = (0..rapat * rapat)
                    .filter(|j| kena[(y + j / rapat) * lw + x + j % rapat])
                    .count();
                isi * 2 >= rapat * rapat
            })
            .collect()
    }
}
