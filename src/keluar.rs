//! Penulis GLB (hierarki, bahan, UV, animasi) dan lembar sprite dari model yang sama.
use crate::{
    geo::*,
    resep::{Adegan, Sprite},
};
use glam::{DMat4, DQuat, DVec3, dvec3};
use serde_json::{Value, json};
use std::collections::HashMap;

/// normal per pojok: halus kalau sudut antar sisi di bawah batas, tajam kalau di atasnya
fn pojok(m: &Mesh, batas: f64) -> Vec<([usize; 3], [DVec3; 3])> {
    let mut milik: Vec<Vec<usize>> = vec![vec![]; m.v.len()];
    let fn_: Vec<DVec3> =
        m.f.iter()
            .map(|f| {
                let mut n = DVec3::ZERO;
                for i in 0..f.len() {
                    n += m.v[f[i] as usize].cross(m.v[f[(i + 1) % f.len()] as usize])
                }
                n
            })
            .collect();
    for (i, f) in m.f.iter().enumerate() {
        for v in f {
            milik[*v as usize].push(i)
        }
    }
    let c = batas.to_radians().cos();
    let mut o = vec![];
    for (i, f) in m.f.iter().enumerate() {
        let n = fn_[i].normalize_or_zero();
        let satu = Mesh {
            v: f.iter().map(|v| m.v[*v as usize]).collect(),
            f: vec![(0..f.len() as u32).collect()],
        };
        for t in satu.tris() {
            let q = t.map(|j| f[j as usize] as usize);
            o.push((
                q,
                q.map(|v| {
                    milik[v]
                        .iter()
                        .filter(|g| fn_[**g].normalize_or_zero().dot(n) > c)
                        .map(|g| fn_[*g])
                        .sum::<DVec3>()
                        .normalize_or(n)
                }),
            ))
        }
    }
    o
}
pub fn glb(d: &Adegan, ke: &str, rasio: f32) -> usize {
    let (mut bin, mut bv, mut ac): (Vec<u8>, Vec<Value>, Vec<Value>) = (vec![], vec![], vec![]);
    let mut taruh = |data: Vec<u8>, target: Option<u32>, mut a: Value| -> usize {
        while bin.len() % 4 != 0 {
            bin.push(0)
        }
        let mut v = json!({"buffer":0,"byteOffset":bin.len(),"byteLength":data.len()});
        if let Some(t) = target {
            v["target"] = json!(t)
        }
        bin.extend(data);
        a["bufferView"] = json!(bv.len());
        bv.push(v);
        ac.push(a);
        ac.len() - 1
    };
    let f32b = |v: &[f32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
    let (mut mesh, mut node) = (vec![], vec![json!({"name":"akar","children":[]})]);
    for g in std::iter::once(None).chain((0..d.engsel.len()).map(Some)) {
        let pusat = g.map_or(DVec3::ZERO, |i| d.engsel[i].di);
        let mut prim = vec![];
        for bi in 0..d.bahan.len() {
            let (mut p, mut n, mut uv, mut ix, mut peta): (
                Vec<f32>,
                Vec<f32>,
                Vec<f32>,
                Vec<u32>,
                HashMap<_, u32>,
            ) = (vec![], vec![], vec![], vec![], HashMap::new());
            for (nb, b) in d
                .bagian
                .iter()
                .enumerate()
                .filter(|(_, b)| b.bahan == bi && b.engsel == g)
            {
                for (q, ns) in pojok(&b.mesh, b.sudut) {
                    let gn = (b.mesh.v[q[1]] - b.mesh.v[q[0]])
                        .cross(b.mesh.v[q[2]] - b.mesh.v[q[0]])
                        .abs();
                    let ax = if gn.x > gn.y && gn.x > gn.z {
                        0
                    } else if gn.y > gn.z {
                        1
                    } else {
                        2
                    };
                    for j in 0..3 {
                        let kunci = (nb, q[j], ax, ns[j].to_array().map(|x| (x * 1000.) as i32));
                        ix.push(*peta.entry(kunci).or_insert_with(|| {
                            let v = b.mesh.v[q[j]];
                            let w = v - pusat;
                            p.extend(w.as_vec3().to_array());
                            n.extend(ns[j].as_vec3().normalize().to_array());
                            let t = [[v.z, v.y], [v.x, v.z], [v.x, v.y]][ax];
                            uv.extend([t[0] as f32, 1. - t[1] as f32]);
                            p.len() as u32 / 3 - 1
                        }))
                    }
                }
            }
            if ix.is_empty() {
                continue;
            }
            let vs: Vec<[f32; 3]> = p.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
            if rasio < 1.0 {
                ix = meshopt::simplify_decoder(
                    &ix,
                    &vs,
                    (ix.len() as f32 * rasio) as usize / 3 * 3,
                    0.03,
                    meshopt::SimplifyOptions::Permissive,
                    None,
                );
                if ix.is_empty() {
                    continue;
                }
            }
            let ix = meshopt::optimize_vertex_cache(&ix, vs.len());
            let (mut urut, mut lama) = (vec![u32::MAX; vs.len()], vec![]);
            let ix: Vec<u32> = ix
                .iter()
                .map(|i| {
                    let k = *i as usize;
                    if urut[k] == u32::MAX {
                        urut[k] = lama.len() as u32;
                        lama.push(k)
                    }
                    urut[k]
                })
                .collect();
            let pilih = |a: &[f32], w: usize| {
                lama.iter()
                    .flat_map(|k| a[k * w..k * w + w].to_vec())
                    .collect::<Vec<f32>>()
            };
            let (p, n, uv) = (pilih(&p, 3), pilih(&n, 3), pilih(&uv, 2));
            let vs: Vec<[f32; 3]> = p.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
            let c = vs.len();
            let mn: Vec<f32> = (0..3)
                .map(|i| vs.iter().map(|v| v[i]).fold(f32::MAX, f32::min))
                .collect();
            let mx: Vec<f32> = (0..3)
                .map(|i| vs.iter().map(|v| v[i]).fold(f32::MIN, f32::max))
                .collect();
            let ap = taruh(
                f32b(&p),
                Some(34962),
                json!({"componentType":5126,"count":c,"type":"VEC3","min":mn,"max":mx}),
            );
            let an = taruh(
                f32b(&n),
                Some(34962),
                json!({"componentType":5126,"count":c,"type":"VEC3"}),
            );
            let au = taruh(
                f32b(&uv),
                Some(34962),
                json!({"componentType":5126,"count":c,"type":"VEC2"}),
            );
            let ai = taruh(
                ix.iter().flat_map(|i| i.to_le_bytes()).collect(),
                Some(34963),
                json!({"componentType":5125,"count":ix.len(),"type":"SCALAR"}),
            );
            prim.push(json!({"attributes":{"POSITION":ap,"NORMAL":an,"TEXCOORD_0":au},"indices":ai,"material":bi}));
        }
        if prim.is_empty() {
            continue;
        }
        let nm = g.map_or("badan", |i| &d.engsel[i].nama[..]);
        mesh.push(json!({"name":nm,"primitives":prim}));
        let id = node.len();
        node.push(json!({"name":nm,"mesh":mesh.len()-1,"translation":pusat.to_array()}));
        node[0]["children"].as_array_mut().unwrap().push(json!(id));
    }
    // baris anim bernama sama digabung jadi satu klip
    let mut nama_klip: Vec<&str> = vec![];
    for a in &d.anim {
        if !nama_klip.contains(&a.nama.as_str()) {
            nama_klip.push(&a.nama)
        }
    }
    let anim: Vec<Value> = nama_klip
        .iter()
        .map(|klip| {
            let (mut samplers, mut channels) = (vec![], vec![]);
            for a in d.anim.iter().filter(|a| a.nama == *klip) {
                let e = &d.engsel[a.engsel];
                let Some(nd) = node.iter().position(|n| n["name"] == json!(e.nama)) else { continue };
                let t: Vec<f32> = a.kunci.iter().map(|k| k.0 as f32).collect();
                let r: Vec<f32> = a
                    .kunci
                    .iter()
                    .flat_map(|k| {
                        if a.geser {
                            (e.di + e.sumbu * k.1).as_vec3().to_array().to_vec()
                        } else {
                            DQuat::from_axis_angle(e.sumbu, k.1.to_radians()).as_quat().to_array().to_vec()
                        }
                    })
                    .collect();
                let i = taruh(f32b(&t), None, json!({"componentType":5126,"count":t.len(),"type":"SCALAR","min":[t[0]],"max":[t[t.len()-1]]}));
                let o = taruh(f32b(&r), None, json!({"componentType":5126,"count":t.len(),"type":if a.geser {"VEC3"} else {"VEC4"}}));
                channels.push(json!({"sampler":samplers.len(),"target":{"node":nd,"path":if a.geser {"translation"} else {"rotation"}}}));
                samplers.push(json!({"input":i,"output":o,"interpolation":"LINEAR"}));
            }
            json!({"name":klip,"samplers":samplers,"channels":channels})
        })
        .collect();
    let mut g = json!({"asset":{"version":"2.0","generator":"resep (uji coba)"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":node,"meshes":mesh,"materials":d.bahan.iter().map(|b| json!({"name":b.nama,"pbrMetallicRoughness":{"baseColorFactor":[b.warna[0],b.warna[1],b.warna[2],1.0],"roughnessFactor":b.kasar,"metallicFactor":b.logam}})).collect::<Vec<_>>(),"accessors":ac,"bufferViews":bv,"buffers":[{"byteLength":bin.len().next_multiple_of(4)}]});
    if !anim.is_empty() {
        g["animations"] = json!(anim)
    }
    let mut j = serde_json::to_vec(&g).unwrap();
    while !j.len().is_multiple_of(4) {
        j.push(b' ')
    }
    while bin.len() % 4 != 0 {
        bin.push(0)
    }
    let mut o = vec![];
    for x in [
        0x46546C67u32,
        2,
        (28 + j.len() + bin.len()) as u32,
        j.len() as u32,
        0x4E4F534A,
    ] {
        o.extend(x.to_le_bytes())
    }
    o.extend(&j);
    o.extend((bin.len() as u32).to_le_bytes());
    o.extend(0x004E4942u32.to_le_bytes());
    o.extend(&bin);
    std::fs::write(ke, &o).unwrap();
    o.len()
}
/// sprite: model 3D digambar langsung di ukuran piksel akhir, warnanya dikunci ke tangga warna tiap bahan
pub fn sprite(d: &Adegan, s: &Sprite, ke: &str) -> String {
    let klip: Vec<_> = d.anim.iter().filter(|a| a.nama == s.anim).collect();
    let akhir = klip
        .iter()
        .map(|a| a.kunci.last().unwrap().0)
        .fold(0., f64::max);
    let pose = |f: usize, e: Option<usize>| -> DMat4 {
        let t = akhir * f as f64 / (s.frame.max(2) - 1) as f64;
        let (mut putar, mut geser) = (DMat4::IDENTITY, DMat4::IDENTITY);
        for a in klip.iter().filter(|a| Some(a.engsel) == e) {
            let i = a
                .kunci
                .windows(2)
                .position(|w| t <= w[1].0 + 1e-9)
                .unwrap_or(a.kunci.len() - 2);
            let (p, q) = (a.kunci[i], a.kunci[i + 1]);
            let v = p.1 + (q.1 - p.1) * ((t - p.0) / (q.0 - p.0)).clamp(0., 1.);
            let engsel = &d.engsel[a.engsel];
            if a.geser {
                geser = DMat4::from_translation(engsel.sumbu * v)
            } else {
                putar = DMat4::from_translation(engsel.di)
                    * DMat4::from_quat(DQuat::from_axis_angle(engsel.sumbu, v.to_radians()))
                    * DMat4::from_translation(-engsel.di)
            }
        }
        geser * putar
    };
    let fr: Vec<Vec<(Mesh, usize, f64)>> = (0..s.frame)
        .map(|f| {
            d.bagian
                .iter()
                .map(|b| (b.mesh.ubah(pose(f, b.engsel)), b.bahan, b.sudut))
                .collect()
        })
        .collect();
    gambar(
        &d.bahan.iter().map(|b| b.warna).collect::<Vec<_>>(),
        &fr,
        s,
        ke,
    )
}
pub fn gambar(bahan: &[[f64; 3]], fr: &[Vec<(Mesh, usize, f64)>], s: &Sprite, ke: &str) -> String {
    let n = s.ukuran;
    let (y, x) = (s.kamera.0.to_radians(), s.kamera.1.to_radians());
    let kam = DMat4::from_rotation_x(x) * DMat4::from_rotation_y(-y);
    let (mut lo, mut hi) = (DVec3::MAX, DVec3::MIN);
    for b in fr.iter().flatten() {
        for p in &b.0.v {
            let q = kam.transform_point3(*p);
            lo = lo.min(q);
            hi = hi.max(q)
        }
    }
    let sk = (n as f64 - 4.) / (hi - lo).x.max((hi - lo).y);
    let c = (lo + hi) / 2.;
    let cahaya = dvec3(-0.45, 0.75, 0.5).normalize();
    let tangga: Vec<Vec<[u8; 3]>> = bahan
        .iter()
        .map(|b| {
            (0..=s.warna)
                .map(|i| {
                    let k = if i == 0 {
                        0.22
                    } else {
                        0.5 + 0.75 * (i - 1) as f64 / (s.warna - 1) as f64
                    };
                    let g = (i as f64 / s.warna as f64 - 0.5) * 0.12;
                    std::array::from_fn(|j| {
                        ((b[j].powf(1. / 2.2) * k + [g, 0., -g][j] * 0.6).clamp(0., 1.) * 255.)
                            as u8
                    })
                })
                .collect()
        })
        .collect();
    let (w, mut px) = (n * s.frame, vec![0u8; n * n * s.frame * 4]);
    for f in 0..s.frame {
        let mut z = vec![f64::MIN; n * n];
        let mut id = vec![(usize::MAX, 0usize); n * n];
        let mut nn = vec![DVec3::ZERO; n * n];
        for (bi, b) in fr[f].iter().enumerate() {
            let t = kam;
            let m = b.0.ubah(t);
            for (q, ns) in pojok(&b.0, b.2) {
                let p = q.map(|i| {
                    let v = m.v[i];
                    dvec3(
                        (v.x - c.x) * sk + n as f64 / 2.,
                        n as f64 / 2. - (v.y - c.y) * sk,
                        v.z,
                    )
                });
                let ar =
                    (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
                if ar >= -1e-9 {
                    continue;
                }
                let r = |g: fn(&DVec3) -> f64| {
                    let v = [g(&p[0]), g(&p[1]), g(&p[2])];
                    (
                        v.iter().cloned().fold(f64::MAX, f64::min).floor().max(0.) as usize,
                        (v.iter().cloned().fold(f64::MIN, f64::max).ceil() as usize).min(n),
                    )
                };
                let (x0, x1) = r(|v| v.x);
                let (y0, y1) = r(|v| v.y);
                for yy in y0..y1 {
                    for xx in x0..x1 {
                        let (u, v) = (xx as f64 + 0.5, yy as f64 + 0.5);
                        let e = |i: usize, j: usize| {
                            ((p[j].x - p[i].x) * (v - p[i].y) - (u - p[i].x) * (p[j].y - p[i].y))
                                / ar
                        };
                        let (a, bb, cc) = (e(1, 2), e(2, 0), e(0, 1));
                        if a < 0. || bb < 0. || cc < 0. {
                            continue;
                        }
                        let zz = p[0].z * a + p[1].z * bb + p[2].z * cc;
                        let i = yy * n + xx;
                        if zz > z[i] {
                            z[i] = zz;
                            id[i] = (bi, b.1);
                            nn[i] = t
                                .transform_vector3(ns[0] * a + ns[1] * bb + ns[2] * cc)
                                .normalize_or_zero()
                        }
                    }
                }
            }
        }
        let ambil = |x: i64, y: i64| {
            if x < 0 || y < 0 || x >= n as i64 || y >= n as i64 {
                usize::MAX
            } else {
                id[y as usize * n + x as usize].0
            }
        };
        for yy in 0..n {
            for xx in 0..n {
                let i = yy * n + xx;
                let o = (yy * w + f * n + xx) * 4;
                let (x, y) = (xx as i64, yy as i64);
                if id[i].0 == usize::MAX {
                    if let Some((dx, dy)) = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .into_iter()
                        .find(|(a, b)| ambil(x + a, y + b) != usize::MAX)
                    {
                        let j = ((y + dy) * n as i64 + x + dx) as usize;
                        px[o..o + 3].copy_from_slice(&tangga[id[j].1][0]);
                        px[o + 3] = 255
                    }
                    continue;
                }
                let l = nn[i].dot(cahaya).max(0.) * 0.85 + 0.15;
                let mut t = 1 + (l * s.warna as f64).min(s.warna as f64 - 1.) as usize;
                let j = (y + 1) as usize * n + xx;
                if yy + 1 < n && id[j].0 != id[i].0 && id[j].0 != usize::MAX && z[j] > z[i] + 0.01 {
                    t = t.saturating_sub(1).max(1)
                }
                px[o..o + 3].copy_from_slice(&tangga[id[i].1][t]);
                px[o + 3] = 255
            }
        }
    }
    let mut warna: Vec<&[u8]> = px.chunks(4).filter(|c| c[3] > 0).collect();
    warna.sort();
    warna.dedup();
    let setengah = px.chunks(4).filter(|c| c[3] != 0 && c[3] != 255).count();
    let mut e = png::Encoder::new(std::fs::File::create(ke).unwrap(), w as u32, n as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(&px).unwrap();
    format!(
        "sprite {}: {} frame {n}x{n}, {} warna, {setengah} piksel setengah transparan",
        s.anim,
        s.frame,
        warna.len()
    )
}
