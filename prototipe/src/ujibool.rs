//! Uji potong-gabung: kubus dilubangi tiga silinder. Keluar OBJ.
#[allow(dead_code)] mod geo;
use geo::*; use glam::{DMat4, DVec3, dvec3, dvec2}; use std::io::Write;
use manifold_rust::{manifold::Manifold, types::{MeshGL64, OpType}};
fn ke(m: &Mesh, kasar: bool) -> Manifold { let mut g = MeshGL64 { num_prop: 3, ..Default::default() }; g.vert_properties = m.v.iter().flat_map(|p| p.to_array()).collect(); g.tri_verts = m.tris().iter().flat_map(|t| t.map(|i| i as u64)).collect(); if kasar { Manifold::from_mesh_gl64_robust(&g) } else { Manifold::from_mesh_gl64(&g) } }
fn tulis(n: &str, m: &Manifold, t: std::time::Instant) { let ms = t.elapsed().as_secs_f64() * 1000.; let h = m.get_mesh_gl64(-1); let mut f = std::io::BufWriter::new(std::fs::File::create(format!("../bool/{n}.obj")).unwrap()); for v in h.vert_properties.chunks(h.num_prop as usize) { writeln!(f, "v {} {} {}", v[0], v[1], v[2]).unwrap() } for t in h.tri_verts.chunks(3) { writeln!(f, "f {} {} {}", t[0] + 1, t[1] + 1, t[2] + 1).unwrap() } println!("{n} status {:?} {ms:.1} ms", m.status()) }
fn silinder(r: f64, h: f64, seg: usize) -> Mesh { lathe(&[dvec2(0., -h / 2.), dvec2(r, -h / 2.), dvec2(r, h / 2.), dvec2(0., h / 2.)], 0., 360., seg) }
fn bola(r: f64) -> Mesh { let p: Vec<_> = (0..=16).map(|i| { let a = (i as f64 / 16. - 0.5) * std::f64::consts::PI; dvec2(if i == 0 || i == 16 { 0. } else { r * a.cos() }, r * a.sin()) }).collect(); lathe(&p, 0., 360., 32) }
fn main() {
    let g = |m: Mesh, p: DVec3| m.ubah(DMat4::from_translation(p));
    let t = std::time::Instant::now(); let mut a = ke(&kotak(DVec3::ONE, 0.), false); let s = silinder(0.3, 2., 64); for q in [DMat4::IDENTITY, DMat4::from_rotation_x(std::f64::consts::FRAC_PI_2), DMat4::from_rotation_z(std::f64::consts::FRAC_PI_2)] { a = a.difference(&ke(&s.ubah(q), false)) } tulis("rust_A", &a, t);
    let t = std::time::Instant::now(); let mut w: Option<Manifold> = None; for y in 0..4 { for x in 0..5 { let k = ke(&g(kotak(dvec3(1., 0.5, 0.4), 0.), dvec3(x as f64 + 0.5 * (y % 2) as f64, y as f64 * 0.5, 0.)), false); w = Some(match w { None => k, Some(m) => m.boolean(&k, OpType::Add) }) } } let w = w.unwrap().difference(&ke(&g(kotak(dvec3(1., 1., 0.4), 0.), dvec3(2., 0.75, 0.)), false)); tulis("rust_B", &w, t);
    let mut r = Acak(12345); let mut bl = vec![]; for i in 0..60 { let p = r.bola() * 1.2; bl.push((p, 0.35 + 0.25 * r.f(), i < 40)) } let mut j = std::fs::File::create("../bool/bola.txt").unwrap(); for (p, q, u) in &bl { writeln!(j, "{} {} {} {} {}", p.x, p.y, p.z, q, *u as i32).unwrap() }
    let t = std::time::Instant::now(); let mut m = ke(&g(bola(bl[0].1), bl[0].0), false); for (p, q, u) in &bl[1..] { let k = ke(&g(bola(*q), *p), false); m = m.boolean(&k, if *u { OpType::Add } else { OpType::Subtract }) } tulis("rust_C", &m, t);
    // D: alat potong yang badannya saling tembus (dua kotak jadi satu mesh)
    let mut x = g(kotak(dvec3(0.4, 0.4, 2.), 0.), dvec3(-0.1, 0., 0.)); x.tambah(&g(kotak(dvec3(0.4, 0.4, 2.), 0.), dvec3(0.1, 0.05, 0.01)));
    let t = std::time::Instant::now(); let a = ke(&kotak(DVec3::ONE, 0.), true).difference(&ke(&x, true)); tulis("rust_D", &a, t);
}
