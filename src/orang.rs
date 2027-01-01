//! Karakter dari resep: kisi kasar bikinan sendiri (tabel cincin) -> Catmull-Clark -> baju, rambut, rangka, ekspresi, gerak.
//! Semua angka bentuk di sini ditulis tangan untuk uji coba ini, tidak diambil dari model orang lain.
// angka 3.14 dan 6.2832 sengaja dibiarkan: menggantinya mengubah isi file hasil
#![allow(clippy::approx_constant)]
use crate::geo::Acak;
use crate::rangka::{self, Jalur};
use glam::{DMat4, DQuat, DVec3, dvec3};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
pub const TL: [&str; 19] = [
    "Hips",
    "Spine",
    "Chest",
    "Neck",
    "Head",
    "LeftShoulder",
    "LeftUpperArm",
    "LeftLowerArm",
    "LeftHand",
    "RightShoulder",
    "RightUpperArm",
    "RightLowerArm",
    "RightHand",
    "LeftUpperLeg",
    "LeftLowerLeg",
    "LeftFoot",
    "RightUpperLeg",
    "RightLowerLeg",
    "RightFoot",
];
const IND: [i32; 19] = [
    -1, 0, 1, 2, 3, 2, 5, 6, 7, 2, 9, 10, 11, 0, 13, 14, 0, 16, 17,
];
type W = [f32; 19];
fn w(l: &[(usize, f32)]) -> W {
    let mut a = [0.; 19];
    for (i, x) in l {
        a[*i] += x
    }
    a
}
/// bahan: 0 kulit 1 bibir 2 rambut 3 baju 4 celana 5 sepatu 6 putih mata 7 iris 8 hitam 9 dalam mulut 10 lis
#[derive(Clone, Default)]
pub struct Kisi {
    pub v: Vec<DVec3>,
    pub w: Vec<W>,
    pub f: Vec<(Vec<u32>, u8)>,
}
impl Kisi {
    fn cincin(&mut self, p: Vec<DVec3>, b: W) -> Vec<u32> {
        p.into_iter()
            .map(|q| {
                self.v.push(q);
                self.w.push(b);
                self.v.len() as u32 - 1
            })
            .collect()
    }
    fn jahit(&mut self, a: &[u32], b: &[u32], t: u8) {
        let n = a.len();
        for i in 0..n {
            let j = (i + 1) % n;
            self.f.push((vec![a[i], a[j], b[j], b[i]], t))
        }
    }
    fn tutup(&mut self, a: &[u32], t: u8) {
        self.f.push((a.to_vec(), t))
    }
    /// Catmull-Clark; bobot tulang ikut dihaluskan dengan rumus yang sama
    pub fn halus(&self) -> Kisi {
        let nv = self.v.len();
        let mut o = Kisi::default();
        let rata = |l: &[(DVec3, W)]| {
            let n = l.len() as f64;
            let mut p = DVec3::ZERO;
            let mut b = [0f32; 19];
            for (q, c) in l {
                p += *q;
                for i in 0..19 {
                    b[i] += c[i]
                }
            }
            (p / n, b.map(|x| x / n as f32))
        };
        let fp: Vec<(DVec3, W)> = self
            .f
            .iter()
            .map(|(f, _)| {
                rata(
                    &f.iter()
                        .map(|i| (self.v[*i as usize], self.w[*i as usize]))
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        let mut e: BTreeMap<(u32, u32), Vec<usize>> = BTreeMap::new();
        for (i, (f, _)) in self.f.iter().enumerate() {
            for j in 0..f.len() {
                let (a, b) = (f[j], f[(j + 1) % f.len()]);
                e.entry((a.min(b), a.max(b))).or_default().push(i)
            }
        }
        let mut vf = vec![vec![]; nv];
        for (i, (f, _)) in self.f.iter().enumerate() {
            for v in f {
                vf[*v as usize].push(i)
            }
        }
        let mut ve = vec![vec![]; nv];
        for (a, b) in e.keys() {
            ve[*a as usize].push(*b as usize);
            ve[*b as usize].push(*a as usize)
        }
        for i in 0..nv {
            let n = vf[i].len() as f64;
            let (q, qw) = rata(&vf[i].iter().map(|j| fp[*j]).collect::<Vec<_>>());
            let (r, rw) = rata(
                &ve[i]
                    .iter()
                    .map(|j| {
                        (
                            (self.v[i] + self.v[*j]) / 2.,
                            std::array::from_fn(|k| (self.w[i][k] + self.w[*j][k]) / 2.),
                        )
                    })
                    .collect::<Vec<_>>(),
            );
            o.v.push((q + r * 2. + self.v[i] * (n - 3.)) / n);
            o.w.push(std::array::from_fn(|k| {
                (qw[k] + 2. * rw[k] + self.w[i][k] * (n as f32 - 3.)) / n as f32
            }))
        }
        for (p, b) in &fp {
            o.v.push(*p);
            o.w.push(*b)
        }
        let mut id = HashMap::new();
        for ((a, b), l) in &e {
            let mut s = vec![
                (self.v[*a as usize], self.w[*a as usize]),
                (self.v[*b as usize], self.w[*b as usize]),
            ];
            for j in l {
                s.push(fp[*j])
            }
            let (p, c) = rata(&s);
            id.insert((*a, *b), o.v.len() as u32);
            o.v.push(p);
            o.w.push(c)
        }
        for (i, (f, t)) in self.f.iter().enumerate() {
            let n = f.len();
            for j in 0..n {
                let k = |a: u32, b: u32| id[&(a.min(b), a.max(b))];
                o.f.push((
                    vec![
                        f[j],
                        k(f[j], f[(j + 1) % n]),
                        (nv + i) as u32,
                        k(f[(j + n - 1) % n], f[j]),
                    ],
                    *t,
                ))
            }
        }
        o
    }
    /// samakan arah sisi lalu buang titik yang tidak dipakai
    fn rapikan(&mut self) {
        let mut e: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
        for (i, (f, _)) in self.f.iter().enumerate() {
            for j in 0..f.len() {
                let (a, b) = (f[j], f[(j + 1) % f.len()]);
                e.entry((a.min(b), a.max(b))).or_default().push(i)
            }
        }
        let mut sudah = vec![false; self.f.len()];
        for s in 0..self.f.len() {
            if sudah[s] {
                continue;
            }
            sudah[s] = true;
            let mut antre = vec![s];
            let mut klp = vec![s];
            while let Some(i) = antre.pop() {
                let f = self.f[i].0.clone();
                for j in 0..f.len() {
                    let (a, b) = (f[j], f[(j + 1) % f.len()]);
                    for k in e[&(a.min(b), a.max(b))].clone() {
                        if sudah[k] {
                            continue;
                        }
                        let g = &mut self.f[k].0;
                        let n = g.len();
                        if (0..n).any(|q| g[q] == a && g[(q + 1) % n] == b) {
                            g.reverse()
                        }
                        sudah[k] = true;
                        antre.push(k);
                        klp.push(k)
                    }
                }
            }
            let vol: f64 = klp
                .iter()
                .map(|i| {
                    let f = &self.f[*i].0;
                    (1..f.len() - 1)
                        .map(|j| {
                            self.v[f[0] as usize]
                                .dot(self.v[f[j] as usize].cross(self.v[f[j + 1] as usize]))
                        })
                        .sum::<f64>()
                })
                .sum();
            if vol < 0. {
                for i in klp {
                    self.f[i].0.reverse()
                }
            }
        }
        let mut peta = vec![u32::MAX; self.v.len()];
        let (mut v, mut b) = (vec![], vec![]);
        for (f, _) in &mut self.f {
            for i in f {
                let k = *i as usize;
                if peta[k] == u32::MAX {
                    peta[k] = v.len() as u32;
                    v.push(self.v[k]);
                    b.push(self.w[k])
                }
                *i = peta[k]
            }
        }
        self.v = v;
        self.w = b
    }
    pub fn normal(&self) -> Vec<DVec3> {
        let mut n = vec![DVec3::ZERO; self.v.len()];
        for (f, _) in &self.f {
            let k = self.sisi(f);
            for i in f {
                n[*i as usize] += k
            }
        }
        n.iter().map(|x| x.normalize_or_zero()).collect()
    }
    fn sisi(&self, f: &[u32]) -> DVec3 {
        let mut n = DVec3::ZERO;
        for i in 0..f.len() {
            n += self.v[f[i] as usize].cross(self.v[f[(i + 1) % f.len()] as usize])
        }
        n
    }
    pub fn tambah(&mut self, k: &Kisi) {
        let b = self.v.len() as u32;
        self.v.extend(&k.v);
        self.w.extend(&k.w);
        self.f.extend(
            k.f.iter()
                .map(|(f, t)| (f.iter().map(|i| i + b).collect(), *t)),
        )
    }
}
#[derive(Clone)]
pub struct Sifat {
    pub a: BTreeMap<String, f64>,
    pub rambut: String,
    pub warna: BTreeMap<String, String>,
    pub gerak: Vec<String>,
    /// animasi buatan sendiri: nama dan jalur tulangnya
    pub klip: Vec<(String, Vec<Jalur>)>,
    pub detail: usize,
    pub sprite: Vec<crate::resep::Sprite>,
}
impl Sifat {
    fn g(&self, k: &str) -> f64 {
        *self.a.get(k).unwrap_or(&baku(k).unwrap())
    }
}
pub fn baku(k: &str) -> Option<f64> {
    Some(match k {
        "kepala" | "kaki" | "bahu" | "gemuk" | "mata" | "hidung" | "mulut" | "rahang" | "pipi"
        | "dagu" | "telinga" | "alis" | "pinggang" | "lengan" => 1.,
        "jarakmata" | "miringmata" => 0.,
        "senyum" => 0.45,
        "kedip" | "buka" | "marah" => 0.,
        "seed" => 1.,
        _ => return None,
    })
}
const SUDUT: [f64; 9] = [0., 15., 30., 46., 66., 90., 120., 150., 180.];
fn kol(k: usize) -> (f64, f64) {
    let a = if k <= 8 { SUDUT[k] } else { -SUDUT[16 - k] }.to_radians();
    (a.sin(), a.cos())
}
// tabel cincin: y, setengah lebar, depan, belakang
fn tabel_kepala(s: &Sifat) -> Vec<[f64; 4]> {
    let (r, p, d) = (s.g("rahang"), s.g("pipi"), s.g("dagu"));
    vec![
        [1.128, 0.052, 0.050, 0.055],
        [1.138, 0.070 * r, 0.108 * d, 0.075],
        [1.165, 0.106 * r, 0.139 * d.sqrt(), 0.108],
        [1.196, 0.131 * r.sqrt() * p.sqrt(), 0.149, 0.132],
        [1.228, 0.149 * p, 0.154, 0.150],
        [1.258, 0.158 * p, 0.155, 0.162],
        [1.288, 0.161, 0.154, 0.170],
        [1.338, 0.163, 0.156, 0.174],
        [1.388, 0.161, 0.157, 0.174],
        [1.447, 0.145, 0.144, 0.160],
        [1.495, 0.100, 0.102, 0.114],
    ]
}
fn muka(t: &[[f64; 4]], x: f64, y: f64) -> DVec3 {
    let i = t
        .windows(2)
        .position(|a| y <= a[1][0])
        .unwrap_or(t.len() - 2);
    let u = ((y - t[i][0]) / (t[i + 1][0] - t[i][0])).clamp(0., 1.);
    let l = |k: usize| t[i][k] + (t[i + 1][k] - t[i][k]) * u;
    dvec3(
        x,
        y,
        l(2) * 0.955 * (1. - (x / l(1)).powi(2)).max(0.).sqrt(),
    )
}
const Q8: [(f64, f64); 8] = [
    (-0.72, -0.72),
    (0., -1.),
    (0.72, -0.72),
    (1., 0.),
    (0.72, 0.72),
    (0., 1.),
    (-0.72, 0.72),
    (-1., 0.),
];
pub struct Mata {
    pub o: DVec3,
    pub r: DVec3,
    pub u: DVec3,
    pub n: DVec3,
    pub j: f64,
}
fn mata(s: &Sifat, sx: f64) -> Mata {
    let t = tabel_kepala(s);
    let e = muka(&t, sx * (0.066 + s.g("jarakmata") * 0.01), 1.334);
    let n = dvec3(sx * 0.30, 0.02, 1.).normalize();
    let r0 = dvec3(sx * n.z.abs(), 0., -n.x.abs()).normalize();
    let m = s.g("miringmata") * 0.12;
    let u0 = dvec3(0., 1., 0.);
    let r = (r0 + u0 * m).normalize();
    let u = n.cross(r).normalize() * n.cross(r).y.signum();
    let j = 0.050 * s.g("mata");
    Mata {
        o: e - n * j * 0.70,
        r,
        u,
        n,
        j,
    }
}

/// tubuh satu kulit: badan, kepala, tangan berjari, kaki; dari tabel cincin
pub fn kisi(s: &Sifat) -> (Kisi, [DVec3; 19]) {
    let mut k = Kisi::default();
    let (gm, bh, pg) = (s.g("gemuk"), s.g("bahu"), s.g("pinggang"));
    let g1 = gm.sqrt();
    let badan: [([f64; 4], W); 9] = [
        ([0.585, 0.118 * g1, 0.080 * gm, 0.098 * g1], w(&[(0, 1.)])),
        ([0.640, 0.134 * g1, 0.088 * gm, 0.106 * g1], w(&[(0, 1.)])),
        (
            [0.715, 0.122 * g1 * pg, 0.088 * gm, 0.088 * g1],
            w(&[(0, 0.5), (1, 0.5)]),
        ),
        (
            [0.790, 0.112 * gm * pg, 0.084 * gm * gm, 0.076 * g1],
            w(&[(1, 1.)]),
        ),
        (
            [0.865, 0.122 * g1 * bh.sqrt(), 0.092 * gm, 0.084],
            w(&[(1, 0.5), (2, 0.5)]),
        ),
        ([0.930, 0.134 * bh, 0.094 * g1, 0.090], w(&[(2, 1.)])),
        ([0.985, 0.136 * bh, 0.084, 0.088], w(&[(2, 1.)])),
        ([1.035, 0.112 * bh, 0.064, 0.076], w(&[(2, 1.)])),
        ([1.066, 0.058, 0.046, 0.054], w(&[(2, 0.6), (3, 0.4)])),
    ];
    let leher = ([1.098, 0.045, 0.040, 0.046], w(&[(3, 0.8), (4, 0.2)]));
    let tk = tabel_kepala(s);
    let mut baris: Vec<([f64; 4], W, f64)> = badan.iter().map(|(a, b)| (*a, *b, 0.86)).collect();
    baris.push((leher.0, leher.1, 1.));
    let kp = baris.len();
    for (i, t) in tk.iter().enumerate() {
        baris.push((
            *t,
            if i == 0 {
                w(&[(3, 0.4), (4, 0.6)])
            } else {
                w(&[(4, 1.)])
            },
            0.94,
        ))
    }
    let mut id: Vec<Vec<u32>> = vec![];
    let hd = s.g("hidung");
    for (r, (t, b, e)) in baris.iter().enumerate() {
        let p = (0..16)
            .map(|c| {
                let (sn, cs) = kol(c);
                let f = |x: f64| x.signum() * x.abs().powf(*e);
                let mut q = dvec3(
                    t[1] * f(sn),
                    t[0],
                    if cs > 0. { t[2] } else { t[3] } * f(cs),
                );
                let h = r as i32 - kp as i32;
                let d = c.min(16 - c);
                if h == 5 && d == 0 {
                    q += dvec3(0., -0.012, 0.052 * hd)
                }
                if h == 5 && d == 1 {
                    q += dvec3(-q.x * 0.25, -0.006, 0.012 * hd)
                }
                if h == 6 && d == 0 {
                    q.z += 0.016 * hd
                }
                if h == 4 && d == 0 {
                    q.z += 0.006 * hd
                }
                if h == 1 && d == 0 {
                    q.z += 0.012
                }
                if h == 5 && d == 3 {
                    q *= dvec3(1.02, 1., 1.03)
                }
                if h == 7 && d <= 3 {
                    q.z -= 0.006
                }
                q
            })
            .collect();
        id.push(k.cincin(p, *b))
    }
    // lubang: [baris bawah, jumlah baris, daftar kolom]
    let lub: Vec<(usize, usize, Vec<usize>)> = vec![
        (5, 2, vec![4, 5, 6]),
        (5, 2, vec![12, 11, 10]),
        (kp + 6, 2, vec![1, 2, 3]),
        (kp + 6, 2, vec![15, 14, 13]),
        (kp + 2, 2, vec![15, 0, 1]),
        (kp + 5, 2, vec![5, 6]),
        (kp + 5, 2, vec![11, 10]),
    ];
    let tag = |r: usize| {
        if r < 2 {
            4
        } else if r < 8 {
            3
        } else {
            0u8
        }
    };
    for r in 0..id.len() - 1 {
        for c in 0..16 {
            let c2 = (c + 1) % 16;
            if lub
                .iter()
                .any(|(a, n, l)| r >= *a && r < a + n && l.contains(&c) && l.contains(&c2))
            {
                continue;
            }
            k.f.push((
                vec![id[r][c], id[r][c2], id[r + 1][c2], id[r + 1][c]],
                tag(r),
            ))
        }
    }
    let at = id.last().unwrap().clone();
    let c = k.cincin(
        (0..16)
            .map(|c| {
                let (sn, cs) = kol(c);
                dvec3(0.045 * sn, 1.518, 0.05 * cs - 0.004)
            })
            .collect(),
        w(&[(4, 1.)]),
    );
    k.jahit(&at, &c, 0);
    k.tutup(&c, 0);
    let keliling = |(a, n, l): &(usize, usize, Vec<usize>)| -> Vec<u32> {
        let m = l.len() - 1;
        let mut o = vec![];
        for i in 0..m {
            o.push(id[*a][l[i]])
        }
        for i in 0..*n {
            o.push(id[a + i][l[m]])
        }
        for i in (1..=m).rev() {
            o.push(id[a + n][l[i]])
        }
        for i in (1..=*n).rev() {
            o.push(id[a + i][l[0]])
        }
        o
    };
    let mut sendi = [DVec3::ZERO; 19];
    for (i, y) in [(0, 0.62), (1, 0.74), (2, 0.87), (3, 1.075), (4, 1.125)] {
        sendi[i] = dvec3(0., y, 0.)
    }
    let ln = s.g("lengan");
    let miring = 0.62f64;
    for (sisi, sx) in [(0usize, 1.), (1, -1.)] {
        // lengan
        let b0 = 5 + sisi * 4;
        let d = dvec3(sx * miring.cos(), -miring.sin(), 0.);
        let up = dvec3(sx * miring.sin(), miring.cos(), 0.);
        let ft = DVec3::Z;
        let bahu = dvec3(sx * (0.112 * bh + 0.004), 0.985, -0.004);
        sendi[b0] = dvec3(sx * 0.03, 1.02, 0.);
        sendi[b0 + 1] = bahu;
        sendi[b0 + 2] = bahu + d * 0.185 * ln;
        sendi[b0 + 3] = bahu + d * 0.345 * ln;
        let mut lalu = keliling(&lub[sisi]);
        let bl = |i: usize| b0 + i;
        for (t, a, b, bb, tg) in [
            (0.045, 0.043, 0.043, w(&[(bl(0), 0.35), (bl(1), 0.65)]), 3u8),
            (0.085, 0.038, 0.039, w(&[(bl(1), 1.)]), 3),
            (0.120, 0.036, 0.037, w(&[(bl(1), 1.)]), 3),
            (0.160, 0.033, 0.034, w(&[(bl(1), 0.85), (bl(2), 0.15)]), 0),
            (0.186, 0.032, 0.033, w(&[(bl(1), 0.5), (bl(2), 0.5)]), 0),
            (0.212, 0.032, 0.033, w(&[(bl(1), 0.15), (bl(2), 0.85)]), 0),
            (0.270, 0.030, 0.031, w(&[(bl(2), 1.)]), 0),
            (0.330, 0.022, 0.025, w(&[(bl(2), 0.6), (bl(3), 0.4)]), 0),
        ] {
            let c = bahu + d * t * ln;
            let r = k.cincin(
                Q8.iter()
                    .map(|(x, y)| {
                        let l = (x * x + y * y).sqrt();
                        c + ft * (-x / l * b * g1) + up * (y / l * a * g1)
                    })
                    .collect(),
                bb,
            );
            k.jahit(&lalu, &r, tg);
            lalu = r
        }
        // telapak: 8 titik jadi petak 3x1 supaya tiga jari keluar rapi
        let hb = w(&[(bl(3), 1.)]);
        let u = [1., 0.36, -0.36, -1.];
        let mut pr = vec![];
        for (t, a, b) in [
            (0.352, 0.017, 0.030),
            (0.382, 0.017, 0.042),
            (0.412, 0.0155, 0.043),
        ] {
            let c = bahu + d * t * ln;
            let r = k.cincin(
                (0..8)
                    .map(|i| {
                        if i < 4 {
                            c + ft * u[i] * b - up * a
                        } else {
                            c + ft * u[7 - i] * b + up * a
                        }
                    })
                    .collect(),
                hb,
            );
            let n = lalu.len();
            for i in 0..n {
                let j = (i + 1) % n;
                if pr.len() == 1 && i == 7 {
                    continue;
                }
                k.f.push((vec![lalu[i], lalu[j], r[j], r[i]], 0))
            }
            pr.push(r.clone());
            lalu = r
        }
        let mut jari =
            |mut q: Vec<u32>, arah: DVec3, sebar: DVec3, pj: f64, n: usize, kecil: f64| {
                let dasar: Vec<DVec3> = q.iter().map(|i| k.v[*i as usize]).collect();
                let c0 = dasar.iter().sum::<DVec3>() / 4.;
                for i in 1..=n {
                    let t = i as f64 / n as f64;
                    let e = kecil * (1. - 0.22 * t) * if i == n { 0.72 } else { 1. };
                    let c = c0 + arah * pj * t + sebar * t - up * 0.010 * t * t;
                    let r = k.cincin(dasar.iter().map(|p| c + (*p - c0) * e).collect(), hb);
                    k.jahit(&q, &r, 0);
                    q = r
                }
                k.tutup(&q, 0)
            };
        for (i, pj) in [0.058, 0.064, 0.054].into_iter().enumerate() {
            let e = &pr[2];
            jari(
                vec![e[i], e[i + 1], e[6 - i], e[7 - i]],
                d,
                ft * (1. - i as f64) * 0.012,
                pj,
                3,
                0.90,
            )
        }
        jari(
            vec![pr[0][7], pr[0][0], pr[1][0], pr[1][7]],
            (ft * 0.75 + d * 0.65 - up * 0.1).normalize(),
            DVec3::ZERO,
            0.050,
            3,
            0.95,
        );
        // kaki
        let l0 = 13 + sisi * 3;
        let cx = sx * 0.064 * g1;
        sendi[l0] = dvec3(cx, 0.565, 0.);
        sendi[l0 + 1] = dvec3(cx, 0.300, 0.);
        sendi[l0 + 2] = dvec3(cx, 0.075, -0.005);
        let tengah = if sisi == 0 {
            k.v.push(dvec3(0., 0.572, -0.004));
            k.w.push(w(&[(0, 1.)]));
            k.v.len() as u32 - 1
        } else {
            k.v.iter()
                .position(|p| *p == dvec3(0., 0.572, -0.004))
                .unwrap() as u32
        };
        let mut lalu: Vec<u32> = (0..=8)
            .map(|c| id[0][if sisi == 0 { c } else { (16 - c) % 16 }])
            .collect();
        lalu.push(tengah);
        for (y, z, th, rx, rz, bb, tg) in [
            (
                0.530,
                0.,
                0f64,
                0.064,
                0.078,
                w(&[(0, 0.35), (l0, 0.65)]),
                4u8,
            ),
            (0.450, 0., 0., 0.057, 0.066, w(&[(l0, 1.)]), 4),
            (
                0.345,
                0.004,
                0.,
                0.048,
                0.053,
                w(&[(l0, 0.85), (l0 + 1, 0.15)]),
                4,
            ),
            (
                0.300,
                0.005,
                0.,
                0.045,
                0.050,
                w(&[(l0, 0.5), (l0 + 1, 0.5)]),
                4,
            ),
            (
                0.255,
                0.002,
                0.,
                0.045,
                0.050,
                w(&[(l0, 0.15), (l0 + 1, 0.85)]),
                4,
            ),
            (0.180, -0.006, 0., 0.045, 0.050, w(&[(l0 + 1, 1.)]), 4),
            (
                0.110,
                -0.006,
                0.,
                0.041,
                0.045,
                w(&[(l0 + 1, 0.8), (l0 + 2, 0.2)]),
                4,
            ),
            (
                0.090,
                -0.006,
                5.,
                0.040,
                0.046,
                w(&[(l0 + 1, 0.4), (l0 + 2, 0.6)]),
                5,
            ),
            (0.056, 0.000, 24., 0.046, 0.058, w(&[(l0 + 2, 1.)]), 5),
            (0.040, 0.040, 58., 0.052, 0.056, w(&[(l0 + 2, 1.)]), 5),
            (0.036, 0.092, 86., 0.056, 0.042, w(&[(l0 + 2, 1.)]), 5),
            (0.032, 0.138, 92., 0.054, 0.036, w(&[(l0 + 2, 1.)]), 5),
            (0.026, 0.166, 95., 0.034, 0.022, w(&[(l0 + 2, 1.)]), 5),
        ] {
            let g = if tg == 5 { 1. } else { g1 };
            let t = th.to_radians();
            let fw = dvec3(0., t.sin(), t.cos());
            let c = dvec3(cx, y, z);
            let r = k.cincin(
                (0..10)
                    .map(|i| {
                        let a = (-36. + 36. * i as f64).to_radians();
                        c + DVec3::X * sx * rx * g * a.sin() + fw * rz * g * a.cos()
                    })
                    .collect(),
                bb,
            );
            k.jahit(&lalu, &r, tg);
            lalu = r
        }
        k.tutup(&lalu, 5);
        // mata: kelopak dari tiga cincin yang melingkari bola mata
        let m = mata(s, sx);
        let kd = s.g("kedip").max(s.g("senyum") * 0.10);
        let mr = s.g("marah");
        let mut lalu = keliling(&lub[2 + sisi]);
        let kb = w(&[(4, 1.)]);
        // lipatan -> tepi kelopak dalam 4 cincin yang menempel di bola mata, supaya saat berkedip kulitnya tidak menembus mata
        let tepi = |x: f64, y: f64| {
            let mut yy = y * if y > 0. { 0.84 } else { 0.86 };
            if y > 0. {
                yy = yy * (1. - kd) + (-0.70 + 0.1 * (1. - x * x)) * kd;
                yy -= mr * 0.35 * (0.5 - 0.5 * x)
            } else if y < 0. {
                yy += s.g("senyum") * 0.16 * (1. - kd)
            }
            (x * 0.79, yy * 0.80)
        };
        for (lp, (jr, u)) in [
            (1.15, 0.),
            (1.20, 0.22),
            (1.21, 0.44),
            (1.20, 0.66),
            (1.18, 0.86),
            (1.15, 1.),
            (1.00, 1.03),
        ]
        .into_iter()
        .enumerate()
        {
            let r = k.cincin(
                Q8.iter()
                    .map(|(x, y)| {
                        let (a2, b2) = tepi(*x, *y);
                        let (a, b) = (x * 0.96 * (1. - u) + a2 * u, y * 0.96 * (1. - u) + b2 * u);
                        let c = (1. - (a * a + b * b).min(0.96)).sqrt();
                        m.o + (m.r * a + m.u * b + m.n * c).normalize()
                            * m.j
                            * if *y < 0. && lp < 6 {
                                jr - 0.09 * (1. - kd)
                            } else {
                                jr
                            }
                    })
                    .collect(),
                kb,
            );
            for i in 0..8 {
                let j = (i + 1) % 8;
                k.f.push((
                    vec![lalu[i], lalu[j], r[j], r[i]],
                    if lp == 6 && Q8[i].1 >= 0. && Q8[j].1 >= 0. {
                        8
                    } else {
                        0
                    },
                ))
            }
            lalu = r
        }
        let r = k.cincin(
            Q8.iter()
                .map(|(x, y)| m.o + (m.r * *x + m.u * *y) * m.j * 0.5 - m.n * m.j * 0.2)
                .collect(),
            kb,
        );
        k.jahit(&lalu, &r, 0);
        k.tutup(&r, 0);
        // telinga
        let tl = s.g("telinga");
        let mut lalu = keliling(&lub[5 + sisi]);
        let q: Vec<DVec3> = lalu.iter().map(|i| k.v[*i as usize]).collect();
        let c0 = q.iter().sum::<DVec3>() / 6.;
        for (o, e, t) in [
            (0.006, 0.62, 0u8),
            (0.026 * tl, 0.95 * tl, 0),
            (0.030 * tl, 0.70 * tl, 0),
            (0.016 * tl, 0.42 * tl, 0),
        ] {
            let r = k.cincin(
                q.iter()
                    .map(|p| c0 + (*p - c0) * dvec3(0.4, e, e * 0.8) + dvec3(sx * o, 0.0, -o * 0.5))
                    .collect(),
                kb,
            );
            k.jahit(&lalu, &r, t);
            lalu = r
        }
        k.tutup(&lalu, 0);
    }
    // mulut: bibir dari cincin, senyum menarik ujungnya
    let (sm, bk, ml) = (s.g("senyum"), s.g("buka"), s.g("mulut"));
    let mut lalu = keliling(&lub[4]);
    let kb = w(&[(4, 1.)]);
    for (lx, ly, dz, t) in [
        (0.046, 0.022, -0.001, 0u8),
        (0.040, 0.0125, 0.0045, 0),
        (0.036, 0.0022, 0.001, 1),
        (0.033, 0.0030, -0.014, 9),
    ] {
        let bk2 = if ly < 0.004 { 1. } else { 0.75 };
        let r = k.cincin(
            Q8.iter()
                .map(|(x, y)| {
                    let px = x * lx * ml * (1. + 0.16 * sm);
                    let mut py = 1.192 + y * ly * ml.sqrt() + sm * 0.017 * (x * x) - sm * 0.004;
                    if *y < 0. || y.abs() < 0.01 && false {
                        py -= bk * 0.030 * bk2 * (1. - 0.55 * x * x)
                    }
                    if *y > 0. {
                        py += bk * 0.004
                    }
                    let mut p = muka(&tk, px, py);
                    p.z += dz + if t == 1 && *y < 0. { 0.001 } else { 0. } + 0.004;
                    p
                })
                .collect(),
            kb,
        );
        k.jahit(&lalu, &r, t);
        lalu = r
    }
    k.tutup(&lalu, 9);
    k.rapikan();
    (k, sendi)
}
fn bola(o: DVec3, m: &Mata, jr: f64) -> Kisi {
    // bola mata: iris dan pupil adalah cincin di kutub depan
    let mut k = Kisi::default();
    let n = 20;
    let mut lalu: Vec<u32> = vec![];
    let kb = w(&[(4, 1.)]);
    for (i, a) in [15f64, 16.5, 32., 35.5, 62., 95., 135., 165.]
        .into_iter()
        .enumerate()
    {
        let a = a.to_radians();
        let r = k.cincin(
            (0..n)
                .map(|j| {
                    let b = j as f64 * std::f64::consts::TAU / n as f64;
                    o + (m.r * a.sin() * b.cos() + m.u * a.sin() * b.sin() * 1.08 + m.n * a.cos())
                        * jr
                })
                .collect(),
            kb,
        );
        if i > 0 {
            k.jahit(
                &lalu,
                &r,
                match i {
                    1 | 2 => 7,
                    3 => 8,
                    _ => 6,
                },
            )
        } else {
            k.tutup(&r, 8)
        }
        lalu = r
    }
    k.tutup(&lalu, 6);
    k.rapikan();
    k
}
fn untai(p: &[DVec3], n: &[DVec3], lebar: &[f64], tebal: &[f64], t: u8, b: W) -> Kisi {
    // pita gemuk mengikuti garis, dipakai rambut dan alis
    let mut k = Kisi::default();
    let m = p.len();
    let mut lalu: Vec<u32> = vec![];
    for i in 0..m {
        let d = (p[(i + 1).min(m - 1)] - p[i.saturating_sub(1)]).normalize_or(DVec3::Y);
        let s = d.cross(n[i]).normalize_or(DVec3::X);
        let u = s.cross(d);
        let r = k.cincin(
            (0..8)
                .map(|j| {
                    let a = j as f64 * std::f64::consts::TAU / 8.;
                    let (c, q) = (a.cos(), a.sin());
                    p[i] + s * lebar[i] * c + u * tebal[i] * if q > 0. { q } else { q * 0.5 }
                })
                .collect(),
            b,
        );
        if i > 0 {
            k.jahit(&lalu, &r, t)
        } else {
            k.tutup(&r, t)
        }
        lalu = r
    }
    k.tutup(&lalu, t);
    k.rapikan();
    k
}
fn rambut(s: &Sifat) -> Kisi {
    let mut o = Kisi::default();
    let gaya = s.rambut.as_str();
    if gaya == "botak" || gaya == "bald" {
        return o;
    }
    let mut g = Acak((s.g("seed") as u64).wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..9 {
        g.f();
    }
    let kb = w(&[(4, 1.)]);
    let c = dvec3(0., 1.355, -0.010);
    let jr = dvec3(0.167, 0.168, 0.174);
    let ke = |lt: f64, ln: f64, up: f64| {
        let (a, b) = (lt.to_radians(), ln.to_radians());
        let d = dvec3(a.sin() * b.sin(), a.cos(), a.sin() * b.cos());
        let mut q = c + d * (jr + DVec3::splat(up));
        if q.y < c.y {
            let t = (c.y - q.y) / 0.2;
            q.x *= 1. - 0.10 * t;
            q.z *= 1. - if d.z < 0. { 0.10 } else { 0. } * t
        }
        (q, d)
    };
    // tiap lapis: jumlah helai, awal lintang, panjang, tebal
    let lapis: &[(usize, f64, f64, f64)] = if gaya == "cepak" || gaya == "buzz" {
        &[(22, 6., 0.80, 0.010), (16, 2., 0.62, 0.014)]
    } else {
        &[
            (24, 10., 1.0, 0.016),
            (17, 4., 0.86, 0.022),
            (9, 0., 0.62, 0.024),
        ]
    };
    for (li, (n, a0, pj, tb)) in lapis.iter().enumerate() {
        for i in 0..*n {
            let ln = 360. * (i as f64 + 0.5 * (li % 2) as f64) / *n as f64 + (g.f() - 0.5) * 7.;
            let dp = { ((ln + 180.).rem_euclid(360.) - 180.).abs() };
            let batas = match gaya {
                "bob" => {
                    if dp < 48. {
                        62.
                    } else if dp < 70. {
                        118.
                    } else {
                        128.
                    }
                }
                "cepak" | "buzz" => {
                    if dp < 60. {
                        58.
                    } else if dp < 115. {
                        84.
                    } else {
                        112.
                    }
                }
                _ => {
                    if dp < 46. {
                        55. + 7. * g.f()
                    } else if dp < 112. {
                        88. + 8. * g.f()
                    } else {
                        122. + 6. * g.f()
                    }
                }
            };
            let akhir = a0 + (batas - a0) * pj;
            let geser = if dp < 60. {
                16. + 10. * g.f()
            } else {
                (g.f() - 0.5) * 10.
            };
            let m = 9;
            let (mut p, mut nn, mut lb, mut tt) = (vec![], vec![], vec![], vec![]);
            for j in 0..m {
                let t = j as f64 / (m - 1) as f64;
                let lt = a0 + (akhir - a0) * t;
                let (q, d) = ke(
                    lt,
                    ln + geser * t * t,
                    0.004
                        + 0.007 * li as f64
                        + 0.010 * (t * 3.14).sin()
                        + if t > 0.8 && (gaya == "ikal" || gaya == "curly") {
                            0.012
                        } else {
                            0.
                        },
                );
                p.push(q);
                nn.push(d);
                let kel =
                    0.17 * lt.to_radians().sin().max(0.12) * std::f64::consts::TAU / *n as f64;
                let ujung = if gaya == "bob" {
                    (1. - (t - 0.90).max(0.) * 5.).max(0.35)
                } else {
                    (1. - ((t - 0.45).max(0.) / 0.55).powf(1.6)).max(0.04)
                };
                lb.push(kel * 0.72 * ujung);
                tt.push(tb * (0.55 + 0.45 * (t * 3.14).sin()) * ujung.powf(0.6))
            }
            o.tambah(&untai(&p, &nn, &lb, &tt, 2, kb))
        }
    }
    o
}
/// baju: kulit di wilayah baju digeser keluar dengan undakan di batasnya, jadi tetap satu mesh tertutup
fn pakaian(k: &Kisi) -> Kisi {
    let n = k.normal();
    let mut o = Kisi {
        v: k.v.clone(),
        w: k.w.clone(),
        f: vec![],
    };
    let tebal = |t: u8, p: DVec3| match t {
        3 => 0.011 + 0.012 * ((0.74 - p.y) / 0.10).clamp(0., 1.),
        4 => 0.006 + 0.007 * ((0.20 - p.y) / 0.10).clamp(0., 1.),
        5 => 0.010,
        _ => 0.,
    };
    let mut baru: HashMap<(u32, u8), u32> = HashMap::new();
    let mut e: HashMap<(u32, u32), u8> = HashMap::new();
    let mut titik = |o: &mut Kisi, i: u32, t: u8| {
        if !(3..=5).contains(&t) {
            i
        } else {
            *baru.entry((i, t)).or_insert_with(|| {
                let p = k.v[i as usize];
                o.v.push(p + n[i as usize] * tebal(t, p));
                o.w.push(k.w[i as usize]);
                o.v.len() as u32 - 1
            })
        }
    };
    for (f, t) in &k.f {
        for j in 0..f.len() {
            e.insert((f[j], f[(j + 1) % f.len()]), *t);
        }
        let q = f.iter().map(|i| titik(&mut o, *i, *t)).collect();
        o.f.push((q, *t))
    }
    let mut l: Vec<_> = e.iter().map(|(a, b)| (*a, *b)).collect();
    l.sort();
    for ((a, b), t) in l {
        if let Some(t2) = e.get(&(b, a)) {
            let (x, y) = (
                if (3..=5).contains(&t) { t } else { 0 },
                if (3..=5).contains(t2) { *t2 } else { 0 },
            );
            if x != y && x > y || x != y && false {
                let q = vec![
                    titik(&mut o, b, x),
                    titik(&mut o, a, x),
                    titik(&mut o, a, y),
                    titik(&mut o, b, y),
                ];
                o.f.push((
                    q,
                    if x.max(y) == 5 {
                        5
                    } else if x == 3 || y == 3 {
                        10
                    } else {
                        x.max(y)
                    },
                ))
            }
        }
    }
    o.rapikan();
    o
}
pub fn rakit(s: &Sifat) -> (Kisi, Kisi, [DVec3; 19]) {
    let (dasar, mut sendi) = kisi(s);
    let mut k = dasar.clone();
    for _ in 0..s.detail {
        k = k.halus()
    }
    let mut o = pakaian(&k);
    for p in &mut o.v {
        if p.y < 0.004 {
            p.y = 0.004 - (0.004 - p.y) * 0.08
        }
    }
    let kb = w(&[(4, 1.)]);
    let tk = tabel_kepala(s);
    for sx in [1., -1.] {
        let m = mata(s, sx);
        o.tambah(&bola(m.o, &m, m.j));
        let kilau = m.o + (m.n * 0.90 - m.r * 0.26 * sx + m.u * 0.34).normalize() * m.j * 0.965;
        let mut b = bola(kilau, &m, m.j * 0.15);
        for f in &mut b.f {
            f.1 = 11
        }
        o.tambah(&b);
        let mr = s.g("marah");
        let l: Vec<DVec3> = (0..7)
            .map(|i| {
                let t = i as f64 / 6.;
                let x = sx * (0.026 + 0.076 * t);
                let mut p = muka(
                    &tk,
                    x,
                    1.405 + 0.012 * (t * 3.14).sin() - 0.006 * t - mr * 0.020 * (1. - t)
                        + mr * 0.006 * t,
                );
                p.z += 0.004;
                p
            })
            .collect();
        let nn: Vec<DVec3> = l
            .iter()
            .map(|p| dvec3(p.x * 1.6, 0.05, p.z).normalize())
            .collect();
        let al = s.g("alis");
        let lb: Vec<f64> = (0..7)
            .map(|i| al * [0.0055, 0.0085, 0.009, 0.0085, 0.007, 0.005, 0.0015][i])
            .collect();
        let tb = [0.006; 7];
        o.tambah(&untai(&l, &nn, &lb, &tb, 2, kb))
    }
    let mut r = rambut(s);
    if s.detail > 1 {
        r = r.halus()
    }
    o.tambah(&r);
    // proporsi: kepala membesar dari leher, kaki memanjang dari pinggul
    let (kp, kk) = (s.g("kepala"), s.g("kaki"));
    let ly = |y: f64| {
        if y < 0.565 {
            y * kk
        } else {
            y + 0.565 * (kk - 1.)
        }
    };
    let pv = dvec3(0., 1.10, 0.);
    for i in 0..o.v.len() {
        let h = o.w[i][4] as f64;
        let p = o.v[i];
        let mut q = p + (p - pv) * (kp - 1.) * h;
        q.y = ly(q.y);
        o.v[i] = q
    }
    for q in &mut sendi {
        q.y = ly(q.y)
    }
    (o, dasar, sendi)
}
/// gerakan dari rumus: sudut tiap sendi sebagai fungsi waktu
fn pose(g: &str, t: f64) -> Option<(Vec<(usize, DQuat)>, f64)> {
    let x = |a: f64| DQuat::from_rotation_x(a.to_radians());
    let z = |a: f64| DQuat::from_rotation_z(a.to_radians());
    let y = |a: f64| DQuat::from_rotation_y(a.to_radians());
    let s = (t * std::f64::consts::TAU).sin();
    let c = (t * std::f64::consts::TAU).cos();
    Some(match g {
        "diam" | "idle" => (
            vec![
                (6, z(-38.)),
                (10, z(38.)),
                (7, x(-10.)),
                (11, x(-10.)),
                (1, x(1.5 * s)),
                (4, x(-1.5 * s)),
            ],
            0.002 * s,
        ),
        "jalan" | "walk" => {
            let l = |s: f64, c: f64| (x(-30. * s), x(8. + 46. * c.max(0.)), x(10. * s));
            let (a, b) = (l(s, c), l(-s, -c));
            (
                vec![
                    (13, a.0),
                    (14, a.1),
                    (15, a.2),
                    (16, b.0),
                    (17, b.1),
                    (18, b.2),
                    (6, x(30. * s) * z(-40.)),
                    (10, x(-30. * s) * z(40.)),
                    (7, x(-22. + 10. * s)),
                    (11, x(-22. - 10. * s)),
                    (1, y(-6. * s)),
                    (4, y(5. * s)),
                    (0, y(5. * s)),
                ],
                0.012 * (2. * t * std::f64::consts::TAU).cos(),
            )
        }
        "lambai" | "wave" => (
            vec![
                (6, z(-38.)),
                (10, z(-62.) * x(-10.)),
                (11, z(-48. + 26. * (2. * t * std::f64::consts::TAU).sin())),
                (4, z(5. * s)),
                (1, z(-2. * s)),
            ],
            0.,
        ),
        "lari" | "run" => {
            let l = |s: f64, c: f64| (x(-52. * s), x(20. + 80. * c.max(0.)), x(12. * s));
            let (a, b) = (l(s, c), l(-s, -c));
            (
                vec![
                    (13, a.0),
                    (14, a.1),
                    (15, a.2),
                    (16, b.0),
                    (17, b.1),
                    (18, b.2),
                    (6, x(48. * s) * z(-36.)),
                    (10, x(-48. * s) * z(36.)),
                    (7, x(-78.)),
                    (11, x(-78.)),
                    (1, x(10.) * y(-8. * s)),
                    (4, x(-6.) * y(6. * s)),
                    (0, y(8. * s)),
                ],
                0.03 * (2. * t * std::f64::consts::TAU).cos(),
            )
        }
        "lompat" | "jump" => {
            // jongkok, melayang, mendarat
            let udara = ((t - 0.25) / 0.5 * std::f64::consts::PI).sin().max(0.)
                * ((0.25..0.75).contains(&t) as u8 as f64);
            let jongkok = if (0.25..0.75).contains(&t) {
                0.
            } else {
                (((t + 0.25) % 1.) / 0.5 * std::f64::consts::PI)
                    .sin()
                    .max(0.)
            };
            let kaki = (
                x(-45. * jongkok - 20. * udara),
                x(80. * jongkok + 35. * udara),
                x(-30. * jongkok),
            );
            (
                vec![
                    (13, kaki.0),
                    (14, kaki.1),
                    (15, kaki.2),
                    (16, kaki.0),
                    (17, kaki.1),
                    (18, kaki.2),
                    (6, x(30. * jongkok) * z(-38. + 100. * udara)),
                    (10, x(30. * jongkok) * z(38. - 100. * udara)),
                    (7, x(-15.)),
                    (11, x(-15.)),
                    (1, x(14. * jongkok)),
                    (4, x(-10. * jongkok)),
                ],
                0.22 * udara - 0.07 * jongkok,
            )
        }
        "pukul" | "punch" => {
            // tarik, hantam, kembali
            let k = if t < 0.3 {
                0.
            } else {
                ((t - 0.3) / 0.7 * std::f64::consts::PI)
                    .sin()
                    .max(0.)
                    .powf(0.6)
            };
            let tarik = if t < 0.3 {
                (t / 0.3 * std::f64::consts::PI).sin()
            } else {
                0.
            };
            (
                vec![
                    (6, x(-25.) * z(-38.)),
                    (7, x(-95.)),
                    (10, x(35. * tarik - 88. * k) * z(38. - 30. * k)),
                    (11, x(-95. * (1. - k))),
                    (1, y(-18. * tarik + 24. * k)),
                    (4, y(10. * tarik - 14. * k)),
                    (13, x(-14.)),
                    (14, x(20.)),
                    (16, x(8.)),
                    (17, x(12.)),
                ],
                -0.012,
            )
        }
        _ => return None,
    })
}
/// nama gerakan jadi
pub const GERAK: [&str; 6] = ["idle", "walk", "run", "jump", "punch", "wave"];
/// nama Indonesia dan Inggris dari gerakan yang sama
pub fn sama_gerak(a: &str, b: &str) -> bool {
    let i = |n: &str| {
        let id = ["diam", "jalan", "lari", "lompat", "pukul", "lambai"];
        GERAK
            .iter()
            .position(|x| *x == n)
            .or_else(|| id.iter().position(|x| *x == n))
    };
    a == b || i(a).is_some() && i(a) == i(b)
}
/// banyak kunci dan lama satu putaran gerakan jadi
fn ukuran_gerak(g: &str) -> (usize, f32) {
    match g {
        "diam" | "idle" => (9, 2.4),
        "jalan" | "walk" => (17, 1.0),
        "lari" | "run" => (17, 0.6),
        "lompat" | "jump" => (25, 1.0),
        "pukul" | "punch" => (21, 0.8),
        _ => (17, 1.6),
    }
}
/// gerakan jadi sebagai keyframe yang bisa diubah: satu jalur per sumbu yang benar-benar dipakai
pub fn jadi_jalur(g: &str) -> Vec<Jalur> {
    let (nk, lama) = ukuran_gerak(g);
    // gerakan pelan cukup 8 ruas; yang cepat atau tajam butuh kunci lebih rapat
    let n = match g {
        "idle" | "diam" | "walk" | "jalan" | "run" | "lari" => 8,
        _ => nk.max(17) - 1,
    };
    let waktu = |i: usize| (i as f64 / n as f64 * lama as f64 * 1000.).round() / 1000.;
    let ps: Vec<_> = (0..=n)
        .filter_map(|i| pose(g, i as f64 / n as f64))
        .collect();
    let mut o = vec![];
    let mut tambah = |sasaran, sumbu, geser, v: Vec<f64>| {
        let teliti = if geser { 1000. } else { 10. };
        let v: Vec<f64> = v.iter().map(|x| (x * teliti).round() / teliti).collect();
        if v.iter().all(|x| *x == 0.) {
            return;
        }
        // kunci di tengah garis lurus tidak membawa apa-apa
        let batas = if geser { 0.0015 } else { 0.25 };
        let kunci = (0..=n)
            .filter(|i| {
                *i == 0
                    || *i == n
                    || (v[*i] - (v[i - 1] + v[i + 1]) / 2.).abs() > batas
                    || (v[*i] - v[0]).abs() > batas && v[i - 1] != v[i + 1]
            })
            .map(|i| (waktu(i), v[i]))
            .collect();
        o.push(Jalur {
            sasaran,
            sumbu,
            geser,
            kunci,
            kurva: "linear".into(),
        })
    };
    for j in 0..ps.first().map_or(0, |p| p.0.len()) {
        let sudut: Vec<[f64; 3]> = ps
            .iter()
            .map(|p| {
                let (z, y, x) = p.0[j].1.to_euler(glam::EulerRot::ZYX);
                [x, y, z].map(f64::to_degrees)
            })
            .collect();
        for s in 0..3 {
            tambah(ps[0].0[j].0, s, false, sudut.iter().map(|a| a[s]).collect())
        }
    }
    tambah(0, 1, true, ps.iter().map(|p| p.1).collect());
    o
}
pub fn sendi(s: &Sifat) -> [DVec3; 19] {
    let mut r = s.clone();
    r.detail = 0;
    rakit(&r).2
}
pub fn induk(i: usize) -> Option<usize> {
    usize::try_from(IND[i]).ok()
}
/// satu baris `anim` karakter yang sudah seragam
pub fn baca_anim(b: &str) -> Result<(String, Jalur), String> {
    let w: Vec<&str> = b.split_whitespace().collect();
    let k: BTreeMap<&str, &str> = w.iter().filter_map(|t| t.split_once('=')).collect();
    let pos: Vec<&str> = w.iter().copied().filter(|t| !t.contains('=')).collect();
    let nama = pos.get(1).ok_or("nama animasi belum ada")?;
    let t = k.get("tulang").ok_or("'bone=' belum ada")?;
    let i = rangka::tulang(t).ok_or(format!("tulang '{t}' tidak ada"))?;
    Ok((nama.to_string(), Jalur::baca(i, 0, &k, &pos[2..])?))
}
/// pose satu klip pada `u` (0 sampai 1), dari gerakan jadi atau buatan sendiri
fn pose_klip(s: &Sifat, g: &str, u: f64) -> Option<(Vec<(usize, DQuat)>, DVec3)> {
    let Some((_, l)) = s.klip.iter().find(|k| k.0 == g) else {
        return pose(g, u).map(|p| (p.0, dvec3(0., p.1, 0.)));
    };
    let t = u * l.iter().map(Jalur::akhir).fold(0., f64::max);
    let putar = (0..19)
        .filter(|i| l.iter().any(|j| j.sasaran == *i && !j.geser))
        .map(|i| (i, rangka::putaran(l.iter().filter(|j| j.sasaran == i), t)))
        .collect();
    Some((putar, rangka::geseran(l.iter(), t)))
}
pub fn posekan(s: &Sifat, o: &Kisi, sd: &[DVec3; 19], g: &str, t: f64) -> Vec<DVec3> {
    let (r, geser) = pose_klip(s, g, t).unwrap();
    let mut m = [DMat4::IDENTITY; 19];
    for i in 0..19 {
        let q = r.iter().find(|a| a.0 == i).map_or(DQuat::IDENTITY, |a| a.1);
        let l = DMat4::from_translation(sd[i] + if i == 0 { geser } else { DVec3::ZERO })
            * DMat4::from_quat(q)
            * DMat4::from_translation(-sd[i]);
        m[i] = if IND[i] < 0 {
            l
        } else {
            m[IND[i] as usize] * l
        }
    }
    o.v.iter()
        .zip(&o.w)
        .map(|(p, w)| {
            (0..19)
                .filter(|i| w[*i] > 0.)
                .map(|i| m[i].transform_point3(*p) * w[i] as f64)
                .sum()
        })
        .collect()
}
pub fn warna(s: &Sifat) -> Vec<(&'static str, [f64; 3], f64)> {
    let h = |k: &str, b: &str| {
        let c = s
            .warna
            .get(k)
            .map_or(b, |x| x)
            .trim_start_matches('#')
            .to_string();
        std::array::from_fn(|i| {
            (u8::from_str_radix(c.get(i * 2..i * 2 + 2).unwrap_or("80"), 16).unwrap_or(128) as f64
                / 255.)
                .powf(2.2)
        })
    };
    let kl: [f64; 3] = h("kulit", "e0a27a");
    let bj: [f64; 3] = h("baju", "d9573f");
    vec![
        ("kulit", kl, 0.6),
        ("bibir", [kl[0] * 0.80, kl[1] * 0.50, kl[2] * 0.50], 0.5),
        ("rambut", h("rambut", "2b1d18"), 0.55),
        ("baju", bj, 0.85),
        ("celana", h("celana", "34507a"), 0.85),
        ("sepatu", h("sepatu", "f0ece4"), 0.6),
        ("putih", h("", "f6f4f0"), 0.25),
        ("iris", h("mata", "5a3a22"), 0.45),
        ("pupil", h("", "120c0a"), 0.5),
        ("mulut", h("", "5a1f22"), 0.6),
        ("lis", bj.map(|x| x * 0.72), 0.85),
        ("kilau", [1.; 3], 0.1),
    ]
}
pub fn glb(s: &Sifat, ke: &str) -> (String, usize) {
    let (o, dasar, sd) = rakit(s);
    let n = halusnormal(&o);
    let ek = [
        ("senyum", vec![("senyum", 1.)]),
        ("kedip", vec![("kedip", 1.)]),
        ("buka", vec![("buka", 1.)]),
        ("marah", vec![("marah", 1.), ("senyum", -0.7)]),
    ];
    let morf: Vec<(&str, Vec<DVec3>)> = ek
        .iter()
        .map(|(a, l)| {
            let mut q = s.clone();
            for (k, v) in l {
                q.a.insert(k.to_string(), *v);
            }
            let m = rakit(&q).0;
            assert_eq!(m.v.len(), o.v.len());
            (*a, m.v.iter().zip(&o.v).map(|(a, b)| *a - *b).collect())
        })
        .collect();
    let (mut bin, mut bv, mut ac): (Vec<u8>, Vec<Value>, Vec<Value>) = (vec![], vec![], vec![]);
    let mut taruh = |d: Vec<u8>, t: Option<u32>, mut a: Value| -> usize {
        while bin.len() % 4 != 0 {
            bin.push(0)
        }
        let mut v = json!({"buffer":0,"byteOffset":bin.len(),"byteLength":d.len()});
        if let Some(t) = t {
            v["target"] = json!(t)
        }
        bin.extend(d);
        a["bufferView"] = json!(bv.len());
        bv.push(v);
        ac.push(a);
        ac.len() - 1
    };
    let fb = |v: &[f32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
    let bt = |v: &[f32]| -> (Vec<f32>, Vec<f32>) {
        (
            (0..3)
                .map(|i| {
                    v.iter()
                        .skip(i)
                        .step_by(3)
                        .cloned()
                        .fold(f32::MAX, f32::min)
                })
                .collect(),
            (0..3)
                .map(|i| {
                    v.iter()
                        .skip(i)
                        .step_by(3)
                        .cloned()
                        .fold(f32::MIN, f32::max)
                })
                .collect(),
        )
    };
    let wr = warna(s);
    let mut prim = vec![];
    let mut tri = 0;
    for b in 0..wr.len() {
        let (mut p, mut nn, mut uv, mut jo, mut we, mut ix, mut asal): (
            Vec<f32>,
            Vec<f32>,
            Vec<f32>,
            Vec<u8>,
            Vec<f32>,
            Vec<u32>,
            Vec<usize>,
        ) = (vec![], vec![], vec![], vec![], vec![], vec![], vec![]);
        let mut peta = HashMap::new();
        for (fi, (f, t)) in o.f.iter().enumerate() {
            if *t as usize != b {
                continue;
            }
            let q: Vec<u32> = (0..f.len())
                .map(|j| {
                    *peta
                        .entry((f[j], n[fi][j].to_array().map(|x| (x * 500.) as i32)))
                        .or_insert_with(|| {
                            let i = f[j] as usize;
                            let v = o.v[i];
                            p.extend(v.as_vec3().to_array());
                            nn.extend(n[fi][j].as_vec3().normalize().to_array());
                            uv.extend([
                                (v.x.atan2(v.z) / 6.2832 + 0.5) as f32,
                                1. - v.y as f32 / 1.6,
                            ]);
                            let mut l: Vec<(usize, f32)> = o.w[i]
                                .iter()
                                .cloned()
                                .enumerate()
                                .filter(|a| a.1 > 0.001)
                                .collect();
                            l.sort_by(|a, b| b.1.total_cmp(&a.1));
                            l.truncate(4);
                            let js: f32 = l.iter().map(|a| a.1).sum();
                            l.resize(4, (0, 0.));
                            for (a, c) in l {
                                jo.push(a as u8);
                                we.push(c / js)
                            }
                            asal.push(i);
                            asal.len() as u32 - 1
                        })
                })
                .collect();
            for j in 1..q.len() - 1 {
                ix.extend([q[0], q[j], q[j + 1]])
            }
        }
        if ix.is_empty() {
            continue;
        }
        tri += ix.len() / 3;
        let c = asal.len();
        let (mn, mx) = bt(&p);
        let ap = taruh(
            fb(&p),
            Some(34962),
            json!({"componentType":5126,"count":c,"type":"VEC3","min":mn,"max":mx}),
        );
        let an = taruh(
            fb(&nn),
            Some(34962),
            json!({"componentType":5126,"count":c,"type":"VEC3"}),
        );
        let au = taruh(
            fb(&uv),
            Some(34962),
            json!({"componentType":5126,"count":c,"type":"VEC2"}),
        );
        let aj = taruh(
            jo,
            Some(34962),
            json!({"componentType":5121,"count":c,"type":"VEC4"}),
        );
        let aw = taruh(
            fb(&we),
            Some(34962),
            json!({"componentType":5126,"count":c,"type":"VEC4"}),
        );
        let ai = taruh(
            ix.iter().flat_map(|i| i.to_le_bytes()).collect(),
            Some(34963),
            json!({"componentType":5125,"count":ix.len(),"type":"SCALAR"}),
        );
        let tg: Vec<Value> = morf.iter().map(|(_, d)| { let q: Vec<f32> = asal.iter().flat_map(|i| d[*i].as_vec3().to_array()).collect(); let (mn, mx) = bt(&q); json!({"POSITION": taruh(fb(&q), Some(34962), json!({"componentType":5126,"count":c,"type":"VEC3","min":mn,"max":mx}))}) }).collect();
        prim.push(json!({"attributes":{"POSITION":ap,"NORMAL":an,"TEXCOORD_0":au,"JOINTS_0":aj,"WEIGHTS_0":aw},"indices":ai,"material":b,"targets":tg}))
    }
    let ib: Vec<f32> = sd
        .iter()
        .flat_map(|p| DMat4::from_translation(-*p).as_mat4().to_cols_array())
        .collect();
    let aib = taruh(
        fb(&ib),
        None,
        json!({"componentType":5126,"count":19,"type":"MAT4"}),
    );
    let mut node: Vec<Value> = (0..19)
        .map(|i| {
            let p = if IND[i] < 0 {
                sd[i]
            } else {
                sd[i] - sd[IND[i] as usize]
            };
            let mut n = json!({"name":TL[i],"translation":p.to_array()});
            let a: Vec<usize> = (0..19).filter(|j| IND[*j] == i as i32).collect();
            if !a.is_empty() {
                n["children"] = json!(a)
            }
            n
        })
        .collect();
    node.push(json!({"name":"tubuh","mesh":0,"skin":0}));
    let mut an: Vec<Value> = s
        .gerak
        .iter()
        .map(|g| {
            let (nk, lama) = ukuran_gerak(g);
            let ts: Vec<f32> = (0..nk).map(|i| i as f32 / (nk - 1) as f32 * lama).collect();
            let ai = taruh(
                fb(&ts),
                None,
                json!({"componentType":5126,"count":nk,"type":"SCALAR","min":[0.0],"max":[lama]}),
            );
            let ps: Vec<_> = (0..nk)
                .map(|i| pose(g, i as f64 / (nk - 1) as f64).unwrap())
                .collect();
            let (mut sm, mut ch) = (vec![], vec![]);
            for j in 0..ps[0].0.len() {
                let r: Vec<f32> = ps
                    .iter()
                    .flat_map(|p| p.0[j].1.as_quat().to_array())
                    .collect();
                let ao = taruh(
                    fb(&r),
                    None,
                    json!({"componentType":5126,"count":nk,"type":"VEC4"}),
                );
                ch.push(
                    json!({"sampler":sm.len(),"target":{"node":ps[0].0[j].0,"path":"rotation"}}),
                );
                sm.push(json!({"input":ai,"output":ao}))
            }
            let r: Vec<f32> = ps
                .iter()
                .flat_map(|p| (sd[0] + dvec3(0., p.1, 0.)).as_vec3().to_array())
                .collect();
            let ao = taruh(
                fb(&r),
                None,
                json!({"componentType":5126,"count":nk,"type":"VEC3"}),
            );
            ch.push(json!({"sampler":sm.len(),"target":{"node":0,"path":"translation"}}));
            sm.push(json!({"input":ai,"output":ao}));
            json!({"name":g,"samplers":sm,"channels":ch})
        })
        .collect();
    for (nama, l) in &s.klip {
        let (mut sm, mut ch) = (vec![], vec![]);
        for (i, geser) in (0..19).flat_map(|i| [(i, false), (i, true)]) {
            let j: Vec<&Jalur> = l
                .iter()
                .filter(|j| j.sasaran == i && j.geser == geser)
                .collect();
            if j.is_empty() {
                continue;
            }
            let ts = rangka::cacah(&j);
            let r: Vec<f32> = ts
                .iter()
                .flat_map(|t| {
                    let j = j.iter().copied();
                    if geser {
                        (sd[0] + rangka::geseran(j, *t))
                            .as_vec3()
                            .to_array()
                            .to_vec()
                    } else {
                        rangka::putaran(j, *t).as_quat().to_array().to_vec()
                    }
                })
                .collect();
            let tf: Vec<f32> = ts.iter().map(|t| *t as f32).collect();
            let ai = taruh(
                fb(&tf),
                None,
                json!({"componentType":5126,"count":tf.len(),"type":"SCALAR","min":[tf[0]],"max":[tf[tf.len()-1]]}),
            );
            let (tipe, jalan) = if geser {
                ("VEC3", "translation")
            } else {
                ("VEC4", "rotation")
            };
            let ao = taruh(
                fb(&r),
                None,
                json!({"componentType":5126,"count":tf.len(),"type":tipe}),
            );
            ch.push(json!({"sampler":sm.len(),"target":{"node":i,"path":jalan}}));
            sm.push(json!({"input":ai,"output":ao}))
        }
        an.push(json!({"name":nama,"samplers":sm,"channels":ch}))
    }
    let mut g = json!({"asset":{"version":"2.0","generator":"resep (uji coba)"},"scene":0,"scenes":[{"nodes":[0,19]}],"nodes":node,"skins":[{"inverseBindMatrices":aib,"skeleton":0,"joints":(0..19).collect::<Vec<_>>()}],"meshes":[{"name":"tubuh","primitives":prim,"weights":vec![0.0; morf.len()],"extras":{"targetNames":morf.iter().map(|m| m.0).collect::<Vec<_>>()}}],"materials":wr.iter().map(|(n, c, k)| json!({"name":n,"pbrMetallicRoughness":{"baseColorFactor":[c[0],c[1],c[2],1.0],"roughnessFactor":k,"metallicFactor":0.0}})).collect::<Vec<_>>(),"accessors":ac,"bufferViews":bv,"buffers":[{"byteLength":bin.len().next_multiple_of(4)}]});
    if !an.is_empty() {
        g["animations"] = json!(an)
    }
    let mut j = serde_json::to_vec(&g).unwrap();
    while !j.len().is_multiple_of(4) {
        j.push(b' ')
    }
    while bin.len() % 4 != 0 {
        bin.push(0)
    }
    let mut z = vec![];
    for x in [
        0x46546C67u32,
        2,
        (28 + j.len() + bin.len()) as u32,
        j.len() as u32,
        0x4E4F534A,
    ] {
        z.extend(x.to_le_bytes())
    }
    z.extend(&j);
    z.extend((bin.len() as u32).to_le_bytes());
    z.extend(0x004E4942u32.to_le_bytes());
    z.extend(&bin);
    std::fs::write(ke, &z).unwrap();
    let c = crate::geo::Mesh {
        v: o.v.clone(),
        f: o.f.iter().map(|f| f.0.clone()).collect(),
    }
    .cek();
    let q = dasar.f.iter().filter(|f| f.0.len() == 4).count();
    let bad = c.terbuka + c.nonmanifold + c.arah_salah;
    (
        format!(
            "{} kisi dasar {} sisi ({q} segi empat); jadi {tri} segitiga, {}/{} sisi segi empat, terbuka {}, nonmanifold {}, arah {}, gepeng {}, tulang 19, ekspresi {}, gerak {}, {} KB",
            if bad == 0 { "OK" } else { "CACAT" },
            dasar.f.len(),
            c.quad,
            c.poligon,
            c.terbuka,
            c.nonmanifold,
            c.arah_salah,
            c.gepeng,
            morf.len(),
            s.gerak
                .iter()
                .chain(s.klip.iter().map(|k| &k.0))
                .cloned()
                .collect::<Vec<_>>()
                .join(","),
            z.len() / 1024
        ),
        bad,
    )
}
fn halusnormal(o: &Kisi) -> Vec<Vec<DVec3>> {
    let fs: Vec<DVec3> = o.f.iter().map(|(f, _)| o.sisi(f)).collect();
    let mut vf = vec![vec![]; o.v.len()];
    for (i, (f, _)) in o.f.iter().enumerate() {
        for v in f {
            vf[*v as usize].push(i)
        }
    }
    o.f.iter()
        .enumerate()
        .map(|(i, (f, _))| {
            let n = fs[i].normalize_or_zero();
            f.iter()
                .map(|v| {
                    vf[*v as usize]
                        .iter()
                        .filter(|j| fs[**j].normalize_or_zero().dot(n) > 0.45)
                        .map(|j| fs[*j])
                        .sum::<DVec3>()
                        .normalize_or(n)
                })
                .collect()
        })
        .collect()
}
pub fn baca(t: &str) -> Result<(String, Sifat), String> {
    let mut s = Sifat {
        a: BTreeMap::new(),
        rambut: "acak".into(),
        warna: BTreeMap::new(),
        gerak: vec![],
        klip: vec![],
        detail: 2,
        sprite: vec![],
    };
    let mut nama = String::new();
    for (no, b) in t.lines().enumerate() {
        let l: Vec<&str> = b.split_whitespace().collect();
        if l.is_empty() {
            continue;
        }
        let e = |x: String| format!("baris {}: {x}", no + 1);
        if l[0] == "orang" {
            nama = l.get(1).ok_or(e("nama belum ada".into()))?.to_string()
        }
        if l[0] == "sprite" {
            let g = l.get(1).ok_or(e("gerak belum ada".into()))?.to_string();
            let a = |n: &str, b: f64| {
                l.iter().find_map(|x| x.strip_prefix(n)).map_or(Ok(b), |v| {
                    v.parse().map_err(|_| e(format!("'{v}' bukan angka")))
                })
            };
            s.sprite.push(crate::resep::Sprite {
                anim: g,
                frame: a("frame=", 8.)? as usize,
                ukuran: a("ukuran=", 64.)? as usize,
                kamera: (a("putar=", 60.)?, a("tunduk=", 8.)?),
                warna: 4,
            });
            continue;
        }
        if l[0] == "anim" {
            let (n, j) = baca_anim(b).map_err(e)?;
            if j.geser && j.sasaran != 0 {
                return Err(e("type=move hanya untuk bone=hips".into()));
            }
            let k = match s.klip.iter().position(|k| k.0 == n) {
                Some(i) => &mut s.klip[i].1,
                None => {
                    s.klip.push((n.clone(), vec![]));
                    &mut s.klip.last_mut().unwrap().1
                }
            };
            if k.iter()
                .any(|x| (x.sasaran, x.sumbu, x.geser) == (j.sasaran, j.sumbu, j.geser))
            {
                return Err(e(format!(
                    "klip '{n}' sudah menggerakkan tulang itu di sumbu itu"
                )));
            }
            k.push(j);
            continue;
        }
        let mulai = if l[0] == "orang" { 2 } else { 1 };
        for x in &l[mulai..] {
            if l[0] == "gerak" {
                if pose(x, 0.).is_none() {
                    return Err(e(format!(
                        "gerak '{x}' tidak ada, yang ada: idle, walk, run, jump, punch, wave"
                    )));
                }
                s.gerak.push(x.to_string());
                continue;
            }
            let (k, v) = x
                .split_once('=')
                .ok_or(e(format!("'{x}' harus kunci=nilai")))?;
            match (l[0], k) {
                ("warna", k) => {
                    if !["kulit", "rambut", "baju", "celana", "sepatu", "mata"].contains(&k) {
                        return Err(e(format!(
                            "warna '{k}' tidak ada, yang ada: kulit, rambut, baju, celana, sepatu, mata"
                        )));
                    }
                    s.warna.insert(k.into(), v.into());
                }
                (_, "rambut") => {
                    if ![
                        "acak", "cepak", "bob", "ikal", "botak", "messy", "buzz", "curly", "bald",
                    ]
                    .contains(&v)
                    {
                        return Err(e(format!(
                            "rambut '{v}' tidak ada, yang ada: acak, cepak, bob, ikal, botak"
                        )));
                    }
                    s.rambut = v.into()
                }
                (_, "detail") => s.detail = v.parse().map_err(|_| e("detail 0 sampai 2".into()))?,
                _ => {
                    baku(k).ok_or(e(format!("slider '{k}' tidak ada")))?;
                    s.a.insert(
                        k.into(),
                        v.parse().map_err(|_| e(format!("'{v}' bukan angka")))?,
                    );
                }
            }
        }
    }
    if let Some((n, _)) = s.klip.iter().find(|k| s.gerak.contains(&k.0)) {
        return Err(format!(
            "'{n}' ada di motion dan di anim. Hapus salah satu, atau ganti nama anim-nya"
        ));
    }
    if let Some(q) = s
        .sprite
        .iter()
        .find(|q| pose_klip(&s, &q.anim, 0.).is_none())
    {
        return Err(format!("sprite memakai gerak '{}' yang tidak ada", q.anim));
    }
    Ok((nama, s))
}
/// sprite gerakan: badan diputar rangka, lalu digambar langsung di ukuran piksel akhir
pub fn sprite(s: &Sifat, q: &crate::resep::Sprite, ke: &str) -> String {
    let mut r = s.clone();
    r.detail = 1;
    let (o, _, sd) = rakit(&r);
    let wr = warna(s);
    let fr: Vec<Vec<(crate::geo::Mesh, usize, f64)>> = (0..q.frame)
        .map(|f| {
            let v = posekan(s, &o, &sd, &q.anim, f as f64 / q.frame as f64);
            (0..wr.len())
                .filter(|b| *b != 10)
                .map(|b| {
                    (
                        crate::geo::Mesh {
                            v: v.clone(),
                            f: o.f
                                .iter()
                                .filter(|f| f.1 as usize == b || b == 3 && f.1 == 10)
                                .map(|f| f.0.clone())
                                .collect(),
                        },
                        b,
                        60.,
                    )
                })
                .collect()
        })
        .collect();
    crate::keluar::gambar(&wr.iter().map(|w| w.1).collect::<Vec<_>>(), &fr, q, ke)
}
