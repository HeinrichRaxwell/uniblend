//! Mesh dan pembuat bentuk. Tiap bentuk pakai rumus yang cocok, bukan satu cara untuk semua.
use glam::{DMat4, DQuat, DVec2, DVec3, dvec2, dvec3};
use std::collections::HashMap;
use std::f64::consts::PI;

#[derive(Clone, Default)]
pub struct Mesh {
    pub v: Vec<DVec3>,
    pub f: Vec<Vec<u32>>,
}

#[derive(Default, Debug, Clone)]
pub struct Cek {
    pub segitiga: usize,
    pub poligon: usize,
    pub quad: usize,
    pub terbuka: usize,
    pub nonmanifold: usize,
    pub arah_salah: usize,
    pub gepeng: usize,
    pub volume: f64,
}

impl Mesh {
    pub fn tris(&self) -> Vec<[u32; 3]> {
        let mut o = vec![];
        for f in &self.f {
            if f.len() == 4 {
                // pilih diagonal yang lebih pendek supaya segitiganya tidak lancip
                let p = |i: usize| self.v[f[i] as usize];
                if p(0).distance_squared(p(2)) <= p(1).distance_squared(p(3)) {
                    o.push([f[0], f[1], f[2]]);
                    o.push([f[0], f[2], f[3]])
                } else {
                    o.push([f[1], f[2], f[3]]);
                    o.push([f[1], f[3], f[0]])
                }
            } else {
                for i in 1..f.len() - 1 {
                    o.push([f[0], f[i], f[i + 1]])
                }
            }
        }
        o
    }
    pub fn tambah(&mut self, m: &Mesh) {
        let b = self.v.len() as u32;
        self.v.extend(&m.v);
        self.f
            .extend(m.f.iter().map(|f| f.iter().map(|i| i + b).collect()))
    }
    pub fn ubah(&self, t: DMat4) -> Mesh {
        Mesh {
            v: self.v.iter().map(|p| t.transform_point3(*p)).collect(),
            f: self.f.clone(),
        }
    }
    /// pemeriksaan pasti: tiap rusuk harus dipakai tepat dua sisi dengan arah berlawanan
    pub fn cek(&self) -> Cek {
        let mut e: HashMap<(u32, u32), (i32, i32)> = HashMap::new();
        for f in &self.f {
            for i in 0..f.len() {
                let (a, b) = (f[i], f[(i + 1) % f.len()]);
                let k = (a.min(b), a.max(b));
                let s = e.entry(k).or_default();
                if a < b { s.0 += 1 } else { s.1 += 1 }
            }
        }
        let t = self.tris();
        let mut c = Cek {
            segitiga: t.len(),
            poligon: self.f.len(),
            quad: self.f.iter().filter(|f| f.len() == 4).count(),
            ..Default::default()
        };
        for (_, (a, b)) in e {
            match a + b {
                1 => c.terbuka += 1,
                2 => {
                    if a != b {
                        c.arah_salah += 1
                    }
                }
                _ => c.nonmanifold += 1,
            }
        }
        for q in t {
            let [a, b, d] = q.map(|i| self.v[i as usize]);
            let n = (b - a).cross(d - a);
            let l = a.distance(b).max(b.distance(d)).max(d.distance(a));
            if n.length() / (l * l) < 0.0175 {
                c.gepeng += 1
            }
            c.volume += a.dot(b.cross(d)) / 6.0
        }
        c
    }
}

/// putar profil (r,y). `tebal` > 0 membuat kulit; `arc` derajat; hasilnya selalu kisi segi empat yang tertutup
pub fn lathe(p: &[DVec2], tebal: f64, arc: f64, seg: usize) -> Mesh {
    let mut c: Vec<DVec2> = p.to_vec();
    if tebal > 0.0 {
        let n = p.len();
        let mut dalam = vec![];
        for i in 0..n {
            let t = (p[(i + 1).min(n - 1)] - p[i.saturating_sub(1)]).normalize();
            dalam.push(p[i] + dvec2(-t.y, t.x) * tebal)
        }
        c.extend(dalam.into_iter().rev())
    }
    let k = c.len();
    let penuh = arc >= 359.99;
    let ns = if penuh { seg } else { seg + 1 };
    let tutup_profil = tebal > 0.0;
    let mut m = Mesh::default();
    let mut id = vec![vec![0u32; ns]; k];
    for i in 0..k {
        for j in 0..ns {
            if c[i].x.abs() < 1e-9 && j > 0 {
                id[i][j] = id[i][0];
                continue;
            }
            let a =
                (arc * j as f64 / seg as f64 - if penuh { 0.0 } else { arc / 2.0 }) * PI / 180.0;
            id[i][j] = m.v.len() as u32;
            m.v.push(dvec3(
                c[i].x.max(0.0) * a.sin(),
                c[i].y,
                c[i].x.max(0.0) * a.cos(),
            ))
        }
    }
    let baris = if tutup_profil { k } else { k - 1 };
    for i in 0..baris {
        let i2 = (i + 1) % k;
        for j in 0..seg {
            let j2 = if penuh { (j + 1) % seg } else { j + 1 };
            let mut q = vec![id[i][j], id[i][j2], id[i2][j2], id[i2][j]];
            q.dedup();
            if q.len() > 2 && q[0] == q[q.len() - 1] {
                q.pop();
            }
            if q.len() > 2 {
                m.f.push(q)
            }
        }
    }
    if !penuh {
        // dua sisi potongan, sebagai pita segi empat kalau kulit
        for (j, balik) in [(0, true), (seg, false)] {
            let n = p.len();
            if tebal > 0.0 {
                for i in 0..n - 1 {
                    let mut q = vec![id[i][j], id[i + 1][j], id[k - 2 - i][j], id[k - 1 - i][j]];
                    if balik {
                        q.reverse()
                    }
                    q.reverse();
                    m.f.push(q)
                }
            }
        }
    } else if !tutup_profil {
        // tutup atas bawah bila ujung profil tidak di sumbu
        for (i, balik) in [(0, true), (k - 1, false)] {
            if c[i].x > 1e-9 {
                let mut q: Vec<u32> = (0..seg).map(|j| id[i][j]).collect();
                if balik {
                    q.reverse()
                }
                m.f.push(q)
            }
        }
    }
    if m.cek().volume < 0.0 {
        m.f.iter_mut().for_each(|f| f.reverse())
    }
    m
}
/// kotak dengan sudut dipapas
pub fn kotak(s: DVec3, bevel: f64) -> Mesh {
    let h = s / 2.0;
    let b = bevel.min(h.min_element() * 0.9);
    if b <= 0.0 {
        let v = (0..8)
            .map(|i| {
                dvec3(
                    if i & 1 > 0 { h.x } else { -h.x },
                    if i & 2 > 0 { h.y } else { -h.y },
                    if i & 4 > 0 { h.z } else { -h.z },
                )
            })
            .collect();
        return Mesh {
            v,
            f: vec![
                vec![0, 4, 6, 2],
                vec![1, 3, 7, 5],
                vec![0, 1, 5, 4],
                vec![2, 6, 7, 3],
                vec![0, 2, 3, 1],
                vec![4, 5, 7, 6],
            ],
        };
    }
    // tiap pojok punya 3 titik, satu untuk tiap sumbu
    let mut m = Mesh::default();
    let id = |c: usize, ax: usize| (c * 3 + ax) as u32;
    for c in 0..8 {
        let g = dvec3(
            if c & 1 > 0 { 1. } else { -1. },
            if c & 2 > 0 { 1. } else { -1. },
            if c & 4 > 0 { 1. } else { -1. },
        );
        for ax in 0..3 {
            let mut p = h - DVec3::splat(b);
            p[ax] = h[ax];
            m.v.push(p * g)
        }
    }
    for ax in 0..3 {
        let (u, w) = (1 << ((ax + 1) % 3), 1 << ((ax + 2) % 3));
        for s in [0usize, 1] {
            let o = s << ax;
            let mut q = vec![id(o, ax), id(o | u, ax), id(o | u | w, ax), id(o | w, ax)];
            if s == 0 {
                q.reverse()
            }
            m.f.push(q)
        }
    }
    for ax in 0..3 {
        let (a1, a2) = ((ax + 1) % 3, (ax + 2) % 3);
        for s1 in [0usize, 1] {
            for s2 in [0usize, 1] {
                let o = s1 << a1 | s2 << a2;
                let p = o | 1 << ax;
                let mut q = vec![id(o, a1), id(p, a1), id(p, a2), id(o, a2)];
                if (s1 ^ s2) == 0 {
                    q.reverse()
                }
                m.f.push(q)
            }
        }
    }
    for c in 0..8usize {
        let mut q = vec![id(c, 0), id(c, 1), id(c, 2)];
        if c.count_ones() % 2 == 0 {
            q.reverse()
        }
        m.f.push(q)
    }
    m
}
/// busur setengah lingkaran yang ditarik sepanjang x, tertutup
pub fn busur(r: f64, tebal: f64, a0: f64, a1: f64, seg: usize, d: f64) -> Mesh {
    let mut c = vec![];
    let t = |i: usize| (a0 + (a1 - a0) * i as f64 / seg as f64).to_radians();
    for i in 0..=seg {
        c.push(dvec2(r * t(i).cos(), r * t(i).sin()))
    }
    if tebal > 0.0 {
        for i in (0..=seg).rev() {
            c.push(dvec2((r - tebal) * t(i).cos(), (r - tebal) * t(i).sin()))
        }
    }
    let n = c.len() as u32;
    let mut m = Mesh::default();
    for x in [-d / 2.0, d / 2.0] {
        for p in &c {
            m.v.push(dvec3(x, p.y, p.x))
        }
    }
    for i in 0..n {
        let j = (i + 1) % n;
        m.f.push(vec![i, j, j + n, i + n])
    }
    if tebal > 0.0 {
        for i in 0..seg as u32 {
            m.f.push(vec![i, n - 1 - i, n - 2 - i, i + 1]);
            m.f.push(vec![i + n, i + 1 + n, 2 * n - 2 - i, 2 * n - 1 - i])
        }
    } else {
        m.f.push((0..n).rev().collect());
        m.f.push((n..2 * n).collect())
    }
    if m.cek().volume < 0.0 {
        m.f.iter_mut().for_each(|f| f.reverse())
    }
    m
}
fn ke_padat(m: &Mesh) -> manifold_rust::manifold::Manifold {
    let g = manifold_rust::types::MeshGL64 {
        num_prop: 3,
        vert_properties: m.v.iter().flat_map(|p| p.to_array()).collect(),
        tri_verts: m.tris().iter().flat_map(|t| t.map(|i| i as u64)).collect(),
        ..Default::default()
    };
    manifold_rust::manifold::Manifold::from_mesh_gl64(&g)
}
fn dari_padat(m: &manifold_rust::manifold::Manifold) -> Mesh {
    let h = m.get_mesh_gl64(-1);
    Mesh {
        v: h.vert_properties
            .chunks(h.num_prop as usize)
            .map(|c| dvec3(c[0], c[1], c[2]))
            .collect(),
        f: h.tri_verts
            .chunks(3)
            .map(|t| t.iter().map(|i| *i as u32).collect())
            .collect(),
    }
}
pub fn potong(a: &Mesh, b: &Mesh) -> Mesh {
    dari_padat(&ke_padat(a).difference(&ke_padat(b)))
}

/// pecah mesh jadi paling banyak `jumlah` potongan tertutup memakai sel Voronoi
pub fn pecah_voronoi(m: &Mesh, jumlah: usize, seed: u64) -> Vec<Mesh> {
    let (lo, hi) = m.v.iter().fold((DVec3::MAX, DVec3::MIN), |(lo, hi), v| {
        (lo.min(*v), hi.max(*v))
    });
    let span = (hi - lo).max(DVec3::splat(0.05));
    let diag = span.length() * 2.5;
    // celah tipis supaya potongannya terlihat terpisah; mengecil untuk benda kecil
    let celah = (span.length() * 0.01).min(0.008);
    let mut rng = Acak(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..5 {
        rng.f();
    }
    let titik: Vec<DVec3> = (0..jumlah)
        .map(|_| lo + dvec3(rng.f(), rng.f(), rng.f()) * span)
        .collect();
    let utuh = ke_padat(m);
    let mut hasil = vec![];
    for (i, p) in titik.iter().enumerate() {
        let mut sel = utuh.clone();
        for (j, q) in titik.iter().enumerate() {
            let n = (*q - *p).normalize_or_zero();
            if i == j || n == DVec3::ZERO {
                continue;
            }
            // kotak besar yang menutupi sisi p dari bidang tengah p-q
            let atas = if n.y.abs() < 0.9 { DVec3::Y } else { DVec3::X };
            let tx = n.cross(atas).normalize();
            let arah = glam::DMat3::from_cols(tx, n.cross(tx).normalize(), n);
            let separuh = kotak(DVec3::splat(diag), 0.0)
                .ubah(DMat4::from_translation(dvec3(0.0, 0.0, -diag * 0.5)))
                .ubah(DMat4::from_mat3(arah))
                .ubah(DMat4::from_translation((*p + *q) * 0.5 - n * celah));
            sel = sel.intersection(&ke_padat(&separuh));
            if sel.is_empty() {
                break;
            }
        }
        if !sel.is_empty() {
            hasil.push(dari_padat(&sel))
        }
    }
    hasil.retain(|m| !m.f.is_empty());
    if hasil.is_empty() {
        hasil.push(m.clone())
    }
    hasil
}

pub struct Acak(pub u64);
impl Acak {
    pub fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn bola(&mut self) -> DVec3 {
        loop {
            let p = dvec3(self.f(), self.f(), self.f()) * 2.0 - 1.0;
            if p.length() < 1.0 {
                return p;
            }
        }
    }
}

/// penampang poligon bertingkat (loft): cocok untuk jubah, tudung berongga, rok, dan ujung kain bergerigi
/// tiap cincin: (rx, rz, y, z_offset)
pub fn loft(
    cincin: &[(f64, f64, f64, f64)],
    seg: usize,
    tebal: f64,
    gerigi: f64,
    gigi: usize,
) -> Mesh {
    let seg = seg.max(3);
    let mut m = Mesh::default();
    let n_ring = cincin.len();
    if n_ring < 2 {
        return m;
    }

    let push_ring = |m: &mut Mesh, rx: f64, rz: f64, y: f64, zc: f64, jagged_amp: f64| -> usize {
        let start = m.v.len();
        let rx = rx.max(1e-4);
        let rz = rz.max(1e-4);
        for i in 0..seg {
            let ang = std::f64::consts::TAU * i as f64 / seg as f64;
            let dy = if jagged_amp > 0.0 && gigi > 0 {
                // pola gigi gergaji/segitiga tajam di tepi bawah kain sobek
                let phase = (i as f64 / seg as f64) * gigi as f64;
                let frac = phase - phase.floor();
                let tri = if frac < 0.5 {
                    frac * 2.0
                } else {
                    (1.0 - frac) * 2.0
                };
                -jagged_amp * tri
            } else {
                0.0
            };
            m.v.push(dvec3(ang.sin() * rx, y + dy, zc + ang.cos() * rz));
        }
        start
    };

    let connect_rings = |m: &mut Mesh, r0: usize, r1: usize, flip: bool| {
        for i in 0..seg {
            let j = (i + 1) % seg;
            let (a, b, c, d) = (
                (r0 + i) as u32,
                (r0 + j) as u32,
                (r1 + j) as u32,
                (r1 + i) as u32,
            );
            if flip {
                m.f.push(vec![a, d, c, b]);
            } else {
                m.f.push(vec![a, b, c, d]);
            }
        }
    };

    let cap_ring = |m: &mut Mesh, r: usize, cy: f64, cz: f64, flip: bool| {
        let c_idx = m.v.len() as u32;
        m.v.push(dvec3(0.0, cy, cz));
        for i in 0..seg {
            let j = (i + 1) % seg;
            let (a, b) = ((r + i) as u32, (r + j) as u32);
            if flip {
                m.f.push(vec![c_idx, b, a]);
            } else {
                m.f.push(vec![c_idx, a, b]);
            }
        }
    };

    let mut outer = Vec::with_capacity(n_ring);
    for (idx, &(rx, rz, y, zc)) in cincin.iter().enumerate() {
        let jag = if idx == 0 { gerigi } else { 0.0 };
        outer.push(push_ring(&mut m, rx, rz, y, zc, jag));
    }

    for i in 0..n_ring - 1 {
        connect_rings(&mut m, outer[i], outer[i + 1], false);
    }

    if tebal > 0.0 {
        let top_closed = cincin[n_ring - 1].0 <= tebal * 1.1 || cincin[n_ring - 1].1 <= tebal * 1.1;
        let inner_count = if top_closed { n_ring - 1 } else { n_ring };
        let mut inner = Vec::with_capacity(inner_count);
        for (idx, &(rx, rz, y, zc)) in cincin.iter().take(inner_count).enumerate() {
            let jag = if idx == 0 { gerigi } else { 0.0 };
            let irx = (rx - tebal).max(0.01);
            let irz = (rz - tebal).max(0.01);
            let iy = if top_closed && idx == inner_count - 1 {
                y - tebal * 0.4
            } else {
                y
            };
            inner.push(push_ring(&mut m, irx, irz, iy, zc, jag));
        }
        // dinding dalam (arah normal dibalik ke dalam rongga)
        for i in 0..inner.len() - 1 {
            connect_rings(&mut m, inner[i], inner[i + 1], true);
        }
        // bibir bawah menyambung dinding luar & dalam
        connect_rings(&mut m, inner[0], outer[0], false);
        if top_closed {
            // tutup atap luar & atap dalam (untuk tudung/jubah tertutup atasnya)
            let (_, _, ty, tzc) = cincin[n_ring - 1];
            cap_ring(&mut m, outer[n_ring - 1], ty, tzc, false);
            let (_, _, ity, itzc) = cincin[inner_count - 1];
            cap_ring(
                &mut m,
                inner[inner.len() - 1],
                ity - tebal * 0.4,
                itzc,
                true,
            );
        } else {
            // bibir atas menyambung dinding luar & dalam (seperti silinder/rok berongga)
            connect_rings(&mut m, outer[n_ring - 1], inner[inner.len() - 1], false);
        }
    } else {
        let (_, _, by, bzc) = cincin[0];
        cap_ring(&mut m, outer[0], by, bzc, true);
        let (_, _, ty, tzc) = cincin[n_ring - 1];
        cap_ring(&mut m, outer[n_ring - 1], ty, tzc, false);
    }

    if m.cek().volume < 0.0 {
        m.f.iter_mut().for_each(|f| f.reverse());
    }
    m
}

/// rumus implisit (kerucut bulat yang saling melebur) -> mesh lewat Manifold Dual Contouring
pub fn lebur(
    kerucut: &[(DVec3, DVec3, f64, f64)],
    k: f64,
    benjol: f64,
    dalam: u8,
    target: usize,
) -> (Mesh, usize) {
    lebur_potong(kerucut, &[], k, 0.0, benjol, dalam, target)
}

/// SDF lanjutan: smooth_union + opsional shell (rongga) + opsional smooth_subtract (potong/pahat)
pub fn lebur_potong(
    kerucut: &[(DVec3, DVec3, f64, f64)],
    potong_kapsul: &[(DVec3, DVec3, f64, f64)],
    k: f64,
    shell: f64,
    benjol: f64,
    dalam: u8,
    target: usize,
) -> (Mesh, usize) {
    use fidget::{
        context::Tree,
        jit::JitShape,
        mesh::{Octree, Settings},
    };
    let (mut lo, mut hi) = (DVec3::MAX, DVec3::MIN);
    for (a, b, r, s) in kerucut {
        lo = lo.min(*a - *r - shell).min(*b - *s - shell);
        hi = hi.max(*a + *r + shell).max(*b + *s + shell)
    }
    let c = (lo + hi) / 2.0;
    let s = (hi - lo).max_element() / 2.0 * 1.15;
    let (x, y, z) = Tree::axes();
    let f = |v: f64| Tree::constant(v as f32);

    let gabung = |daftar: &[(DVec3, DVec3, f64, f64)]| -> Tree {
        let mut t: Vec<Tree> = daftar
            .iter()
            .map(|(a, b, r1, r2)| {
                let ba = *b - *a;
                let l2 = ba.length_squared().max(1e-9);
                let p = [
                    x.clone() - a.x as f32,
                    y.clone() - a.y as f32,
                    z.clone() - a.z as f32,
                ];
                if l2 < 1e-6 {
                    return (p[0].square() + p[1].square() + p[2].square()).sqrt() - *r1 as f32;
                }
                let h = ((p[0].clone() * ba.x as f32
                    + p[1].clone() * ba.y as f32
                    + p[2].clone() * ba.z as f32)
                    / l2 as f32)
                    .max(0.0)
                    .min(1.0);
                let q = |i: usize, w: f64| (p[i].clone() - h.clone() * w as f32).square();
                (q(0, ba.x) + q(1, ba.y) + q(2, ba.z)).sqrt() - (f(*r1) + h * (*r2 - *r1) as f32)
            })
            .collect();
        while t.len() > 1 {
            t = t
                .chunks(2)
                .map(|c| {
                    if c.len() == 2 {
                        let (a, b) = (c[0].clone(), c[1].clone());
                        a.min(b.clone())
                            - (f(k) - (c[0].clone() - b).abs()).max(0.0).square() / (4.0 * k as f32)
                    } else {
                        c[0].clone()
                    }
                })
                .collect()
        }
        t.pop().unwrap()
    };

    let mut bentuk = gabung(kerucut);
    if shell > 0.0 {
        bentuk = bentuk.abs() - f(shell);
    }
    if !potong_kapsul.is_empty() {
        let pemotong = gabung(potong_kapsul);
        let neg_p = -pemotong.clone();
        bentuk = bentuk.clone().max(neg_p)
            + (f(k) - (bentuk + pemotong).abs()).max(0.0).square() / (4.0 * k as f32);
    }
    if benjol > 0.0 {
        let w = 5.0f32;
        bentuk +=
            ((x.clone() * w).sin() * (y.clone() * w * 1.1).sin() * (z.clone() * w * 0.9).sin())
                * benjol as f32
    }
    let dunia = fidget::context::Tree::remap_xyz(
        &bentuk,
        x * s as f32 + c.x as f32,
        y * s as f32 + c.y as f32,
        z * s as f32 + c.z as f32,
    );
    let sh = JitShape::from_tree(&dunia)
        .try_into()
        .expect("tanpa variabel");
    let o = Octree::build(
        &sh,
        &Settings {
            depth: dalam,
            ..Default::default()
        },
    )
    .unwrap()
    .walk_dual();
    let vs: Vec<[f32; 3]> = o.vertices.iter().map(|p| [p.x, p.y, p.z]).collect();
    let idx: Vec<u32> = o
        .triangles
        .iter()
        .flat_map(|t| [t.x as u32, t.y as u32, t.z as u32])
        .collect();
    let asal = idx.len() / 3;
    let rakit = |idx: &[u32]| {
        let mut peta = HashMap::new();
        let mut m = Mesh::default();
        for t in idx.chunks(3) {
            m.f.push(
                t.iter()
                    .map(|i| {
                        *peta.entry(*i).or_insert_with(|| {
                            let p = vs[*i as usize];
                            m.v.push(dvec3(p[0] as f64, p[1] as f64, p[2] as f64) * s + c);
                            m.v.len() as u32 - 1
                        })
                    })
                    .collect(),
            )
        }
        if m.cek().volume < 0.0 {
            m.f.iter_mut().for_each(|f| f.reverse())
        }
        m
    };
    if target == 0 || asal <= target {
        return (rakit(&idx), asal);
    }
    // penyederhana bisa merusak mesh; hasilnya diperiksa, dan kalau cacat dicoba lagi dengan target sedikit lain
    for i in 0..12 {
        let m = rakit(&meshopt::simplify_decoder(
            &idx,
            &vs,
            (target - target * i / 50) * 3,
            0.05,
            meshopt::SimplifyOptions::Regularize,
            None,
        ));
        let q = m.cek();
        if q.terbuka + q.nonmanifold + q.arah_salah == 0 {
            if i > 0 {
                eprintln!("  penyederhanaan cacat {i}x, diulang")
            }
            return (m, asal);
        }
    }
    // fallback ke mesh asli tanpa simplifikasi jika semua percobaan simplifikasi cacat
    (rakit(&idx), asal)
}

/// kolonisasi ruang: ranting tumbuh ke titik cahaya di dalam tajuk
pub fn tumbuh(
    seed: u64,
    batang: f64,
    tajuk: DVec3,
    tengah: DVec3,
    titik: usize,
    langkah: f64,
) -> (Vec<(DVec3, DVec3, f64, f64)>, Vec<DVec3>) {
    let mut g = Acak(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..8 {
        g.f();
    }
    let mut cahaya: Vec<DVec3> = (0..titik).map(|_| tengah + g.bola() * tajuk).collect();
    let mut p = vec![DVec3::ZERO];
    let mut induk = vec![usize::MAX];
    let dasar = tengah.y - tajuk.y * 0.75;
    let mut x = DVec3::ZERO;
    while p.last().unwrap().y < dasar {
        let i = p.len() - 1;
        x += dvec3(g.f() - 0.5, 0.0, g.f() - 0.5) * langkah * 0.35;
        p.push(p[i] + (DVec3::Y + x * 0.5).normalize() * langkah);
        induk.push(i)
    }
    for _ in 0..90 {
        let mut arah: HashMap<usize, DVec3> = HashMap::new();
        for c in &cahaya {
            let (i, d) = p
                .iter()
                .enumerate()
                .map(|(i, q)| (i, q.distance(*c)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .unwrap();
            if d < tajuk.max_element() * 1.2 {
                *arah.entry(i).or_default() += (*c - p[i]).normalize()
            }
        }
        if arah.is_empty() {
            break;
        }
        let mut k: Vec<_> = arah.into_iter().collect();
        k.sort_by_key(|a| a.0);
        for (i, a) in k {
            let q = p[i] + (a.normalize_or_zero() + dvec3(0., 0.12, 0.)).normalize() * langkah;
            if !p.iter().any(|r| r.distance(q) < langkah * 0.4) {
                p.push(q);
                induk.push(i)
            }
        }
        cahaya.retain(|c| !p.iter().any(|q| q.distance(*c) < langkah * 1.8));
    }
    // tebal ranting: hukum pipa (r^2.3 anak dijumlahkan)
    let n = p.len();
    let mut w = vec![0.0f64; n];
    let mut anak = vec![0; n];
    for i in 1..n {
        anak[induk[i]] += 1
    }
    for i in (0..n).rev() {
        if anak[i] == 0 {
            w[i] = 1.0
        }
        if i > 0 {
            let b = w[i];
            w[induk[i]] += b
        }
    }
    let r = |i: usize| batang * (w[i] / w[0]).powf(1.0 / 2.3).max(0.07);
    let ujung = (1..n).filter(|i| anak[*i] == 0).map(|i| p[i]).collect();
    (
        (1..n)
            .map(|i| {
                (
                    p[induk[i]],
                    p[i],
                    if induk[i] == 0 {
                        batang * 1.35
                    } else {
                        r(induk[i])
                    },
                    r(i),
                )
            })
            .collect(),
        ujung,
    )
}
/// rangkum ujung ranting jadi beberapa gumpalan daun (k-means)
pub fn gumpal(u: &[DVec3], n: usize) -> Vec<DVec3> {
    let mut c: Vec<DVec3> = (0..n).map(|i| u[i * u.len() / n]).collect();
    for _ in 0..20 {
        let mut s = vec![(DVec3::ZERO, 0.0); n];
        for q in u {
            let i = (0..n)
                .min_by(|a, b| c[*a].distance(*q).total_cmp(&c[*b].distance(*q)))
                .unwrap();
            s[i].0 += *q;
            s[i].1 += 1.0
        }
        for i in 0..n {
            if s[i].1 > 0.0 {
                c[i] = s[i].0 / s[i].1
            }
        }
    }
    c
}
pub fn putar_y(d: f64) -> DMat4 {
    DMat4::from_quat(DQuat::from_rotation_y(d.to_radians()))
}

/// bentuk dari garis luar (x,y) yang ditebalkan sepanjang z. Garisnya boleh cekung, tidak boleh bersilangan.
pub fn tarik(p: &[DVec2], tebal: f64) -> Result<Mesh, String> {
    let mut p = p.to_vec();
    let luas: f64 = (0..p.len())
        .map(|i| p[i].perp_dot(p[(i + 1) % p.len()]))
        .sum();
    if luas.abs() < 1e-9 {
        return Err("garis luar tidak punya luas".into());
    }
    if luas < 0. {
        p.reverse();
    }
    let n = p.len() as u32;
    let mut m = Mesh::default();
    for z in [tebal / 2., -tebal / 2.] {
        m.v.extend(p.iter().map(|q| dvec3(q.x, q.y, z)));
    }
    // potong telinga: ambil sudut cembung yang tidak memuat titik lain, sampai habis
    let mut sisa: Vec<u32> = (0..n).collect();
    let mut tris = vec![];
    while sisa.len() > 3 {
        let l = sisa.len();
        let telinga = (0..l).find(|&i| {
            let t = [sisa[(i + l - 1) % l], sisa[i], sisa[(i + 1) % l]];
            let [a, b, c] = t.map(|j| p[j as usize]);
            (b - a).perp_dot(c - a) > 1e-12
                && !sisa.iter().filter(|j| !t.contains(j)).any(|&j| {
                    let q = p[j as usize];
                    (b - a).perp_dot(q - a) >= -1e-12
                        && (c - b).perp_dot(q - b) >= -1e-12
                        && (a - c).perp_dot(q - c) >= -1e-12
                })
        });
        let i = telinga.ok_or("garis luar tidak bisa diisi, periksa urutan titiknya")?;
        tris.push([sisa[(i + l - 1) % l], sisa[i], sisa[(i + 1) % l]]);
        sisa.remove(i);
    }
    tris.push([sisa[0], sisa[1], sisa[2]]);
    for [a, b, c] in tris {
        m.f.push(vec![a, b, c]);
        m.f.push(vec![c + n, b + n, a + n]);
    }
    for i in 0..n {
        let j = (i + 1) % n;
        m.f.push(vec![j, i, i + n, j + n]);
    }
    Ok(m)
}

/// lingkaran yang disapu mengikuti garis, jari-jarinya boleh mengecil ke ujung
pub fn pipa(titik: &[DVec3], r0: f64, r1: f64, seg: usize, halus: usize) -> Mesh {
    let n = titik.len() as i64;
    let g = |i: i64| titik[i.clamp(0, n - 1) as usize];
    let mut p = vec![];
    for i in 0..n - 1 {
        for j in 0..halus.max(1) {
            let t = j as f64 / halus.max(1) as f64;
            let (a, b, c, d) = (g(i - 1), g(i), g(i + 1), g(i + 2));
            p.push(if halus < 2 {
                b
            } else {
                0.5 * (2. * b
                    + (c - a) * t
                    + (2. * a - 5. * b + 4. * c - d) * t * t
                    + (3. * b - a - 3. * c + d) * t * t * t)
            });
        }
    }
    p.push(g(n - 1));
    let seg = seg.max(3);
    let mut m = Mesh::default();
    let mut arah = (p[1] - p[0]).normalize_or(DVec3::Y);
    let mut sisi = arah.any_orthonormal_vector();
    for i in 0..p.len() {
        let baru = (p[(i + 1).min(p.len() - 1)] - p[i.saturating_sub(1)]).normalize_or(arah);
        sisi = DQuat::from_rotation_arc(arah, baru) * sisi;
        arah = baru;
        let atas = arah.cross(sisi);
        let r = r0 + (r1 - r0) * i as f64 / (p.len() - 1) as f64;
        for j in 0..seg {
            let a = j as f64 / seg as f64 * 2. * PI;
            m.v.push(p[i] + (sisi * a.cos() + atas * a.sin()) * r);
        }
    }
    let s = seg as u32;
    for i in 0..p.len() as u32 - 1 {
        for j in 0..s {
            let k = (j + 1) % s;
            m.f.push(vec![i * s + j, i * s + k, (i + 1) * s + k, (i + 1) * s + j]);
        }
    }
    let akhir = (p.len() as u32 - 1) * s;
    m.f.push((0..s).rev().collect());
    m.f.push((akhir..akhir + s).collect());
    if m.cek().volume < 0. {
        m.f.iter_mut().for_each(|f| f.reverse())
    }
    m
}

/// Kerucut bulat yang saling melebur -> mesh lewat marching tetrahedra.
/// Tiap titik mesh milik tepat satu rusuk kisi, jadi permukaannya selalu tertutup.
pub fn gumpalan(
    kerucut: &[(DVec3, DVec3, f64, f64)],
    k: f64,
    benjol: f64,
    target: usize,
) -> Result<Mesh, String> {
    const N: f64 = 64.;
    let (mut lo, mut hi) = (DVec3::MAX, DVec3::MIN);
    for (a, b, r, s) in kerucut {
        lo = lo.min(*a - *r).min(*b - *s);
        hi = hi.max(*a + *r).max(*b + *s);
    }
    let sel = (hi - lo).max_element() / N;
    if let Some(p) = kerucut.iter().find(|p| p.2.min(p.3) < sel * 0.8) {
        return Err(format!(
            "jari-jari {} terlalu tipis untuk ukuran sebesar ini, paling kecil {:.3}",
            p.2.min(p.3),
            sel * 0.8
        ));
    }
    let tepi = DVec3::splat(k + benjol + sel * 3.);
    let (lo, hi) = (lo - tepi, hi + tepi);
    let n = [0, 1, 2].map(|i| ((hi[i] - lo[i]) / sel).ceil() as usize + 1);
    let jarak = |p: DVec3| {
        let mut d = f64::MAX;
        for (a, b, r1, r2) in kerucut {
            let ba = *b - *a;
            let l2 = ba.length_squared();
            let h = if l2 < 1e-9 {
                0.
            } else {
                ((p - *a).dot(ba) / l2).clamp(0., 1.)
            };
            let e = p.distance(*a + ba * h) - (r1 + (r2 - r1) * h);
            d = if d == f64::MAX {
                e
            } else {
                d.min(e) - (k - (d - e).abs()).max(0.).powi(2) / (4. * k)
            };
        }
        d + benjol * (p.x * 9.).sin() * (p.y * 10.).sin() * (p.z * 8.).sin()
    };
    let titik = |i: usize| {
        lo + dvec3(
            (i % n[0]) as f64,
            (i / n[0] % n[1]) as f64,
            (i / n[0] / n[1]) as f64,
        ) * sel
    };
    let nilai: Vec<f64> = (0..n[0] * n[1] * n[2]).map(|i| jarak(titik(i))).collect();
    let mut m = Mesh::default();
    let mut peta: HashMap<(usize, usize), u32> = HashMap::new();
    // satu kubus dibelah jadi enam tetrahedron di sekitar diagonal 0-7
    const TET: [[usize; 4]; 6] = [
        [0, 1, 3, 7],
        [0, 3, 2, 7],
        [0, 2, 6, 7],
        [0, 6, 4, 7],
        [0, 4, 5, 7],
        [0, 5, 1, 7],
    ];
    for z in 0..n[2] - 1 {
        for y in 0..n[1] - 1 {
            for x in 0..n[0] - 1 {
                let sudut: [usize; 8] = std::array::from_fn(|c| {
                    x + (c & 1) + n[0] * (y + (c >> 1 & 1) + n[1] * (z + (c >> 2)))
                });
                let dalam = sudut.iter().filter(|i| nilai[**i] < 0.).count();
                if dalam == 0 || dalam == 8 {
                    continue;
                }
                for t in TET {
                    let t = t.map(|c| sudut[c]);
                    let (d, l): (Vec<usize>, Vec<usize>) = t.iter().partition(|i| nilai[**i] < 0.);
                    let rusuk: Vec<(usize, usize)> = match (d.len(), l.len()) {
                        (1, 3) => l.iter().map(|b| (d[0], *b)).collect(),
                        (3, 1) => d.iter().map(|a| (*a, l[0])).collect(),
                        (2, 2) => vec![(d[0], l[0]), (d[0], l[1]), (d[1], l[1]), (d[1], l[0])],
                        _ => continue,
                    };
                    let mut muka: Vec<u32> = rusuk
                        .iter()
                        .map(|&(a, b)| {
                            *peta.entry((a.min(b), a.max(b))).or_insert_with(|| {
                                // dijauhkan sedikit dari ujung rusuk supaya segitiganya tidak nol
                                let u = (nilai[a] / (nilai[a] - nilai[b])).clamp(0.02, 0.98);
                                m.v.push(titik(a).lerp(titik(b), u));
                                m.v.len() as u32 - 1
                            })
                        })
                        .collect();
                    let tengah =
                        |l: &[usize]| l.iter().map(|i| titik(*i)).sum::<DVec3>() / l.len() as f64;
                    let p = |i: usize| m.v[muka[i] as usize];
                    let normal = (p(1) - p(0)).cross(p(2) - p(0));
                    if normal.dot(tengah(&l) - tengah(&d)) < 0. {
                        muka.reverse();
                    }
                    m.f.push(muka);
                }
                if m.f.len() > 150_000 {
                    return Err("blob terlalu rumit, kurangi bumps atau potongannya".into());
                }
            }
        }
    }
    Ok(sederhanakan(m, target))
}

/// pangkas sampai `target` segitiga; kalau hasilnya cacat dicoba lagi, kalau tetap cacat pakai aslinya
fn sederhanakan(m: Mesh, target: usize) -> Mesh {
    let tris = m.tris();
    if tris.len() <= target {
        return m;
    }
    let idx: Vec<u32> = tris.into_iter().flatten().collect();
    let vs: Vec<[f32; 3]> = m.v.iter().map(|p| p.as_vec3().to_array()).collect();
    for i in 0..12 {
        let hasil = meshopt::simplify_decoder(
            &idx,
            &vs,
            (target - target * i / 50) * 3,
            0.05,
            meshopt::SimplifyOptions::Regularize,
            None,
        );
        let mut peta = HashMap::new();
        let mut o = Mesh::default();
        for t in hasil.chunks(3) {
            o.f.push(
                t.iter()
                    .map(|j| {
                        *peta.entry(*j).or_insert_with(|| {
                            o.v.push(m.v[*j as usize]);
                            o.v.len() as u32 - 1
                        })
                    })
                    .collect(),
            )
        }
        let c = o.cek();
        if c.terbuka + c.nonmanifold + c.arah_salah == 0 {
            return o;
        }
    }
    m
}
