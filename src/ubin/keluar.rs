//! Dari ubin ke file: atlas PNG, tabel JSON, TileSet Godot 4, dan peta contoh.
use super::{ARAH, Ubin, ringkas};
use serde_json::json;
use std::collections::BTreeSet;
use std::fmt::Write;

pub struct Hasil {
    pub png: Vec<u8>,
    pub json: String,
    pub tres: String,
    pub peta: Vec<u8>,
    pub warna: usize,
    /// ubin medan per variasi, tanpa ubin dasar
    pub banyak: usize,
}

/// Susunan satu blok variasi: (kolom, baris, tetangga) tiap ubin medan, dan tempat ubin dasar.
///
/// Kolom 0-3: semua kombinasi sisi dengan sudut terisi, jadi tampak sebagai satu petak 3x3 plus
/// baris dan kolom tipis. Kolom 4-7: bagian dalam dengan sudut yang hilang. Kolom 8-11: tepi dan
/// sudut luar dengan sudut dalam yang hilang.
pub fn susunan(enam_belas: bool) -> (usize, usize, Vec<(usize, usize, u8)>, (usize, usize)) {
    let mut o = vec![];
    const MENDATAR: [u8; 4] = [4, 4 | 64, 64, 0];
    const TEGAK: [u8; 4] = [16, 16 | 1, 1, 0];
    for (b, t) in TEGAK.iter().enumerate() {
        for (k, d) in MENDATAR.iter().enumerate() {
            o.push((k, b, ringkas(t | d | 0b1010_1010, enam_belas)))
        }
    }
    if enam_belas {
        return (4, 5, o, (0, 4));
    }
    const SUDUT: [u8; 4] = [2, 8, 32, 128];
    const SISI: u8 = 0b0101_0101;
    for i in 0..15usize {
        let sudut = (0..4).filter(|b| i >> b & 1 == 1).map(|b| SUDUT[b]);
        o.push((4 + i % 4, i / 4, SISI | sudut.sum::<u8>()))
    }
    // sisi yang kosong: atas, kanan, bawah, kiri
    for k in 0..4usize {
        let sisi = SISI & !(1 << (2 * k));
        let (a, b) = (SUDUT[(k + 1) % 4], SUDUT[(k + 2) % 4]);
        for (baris, sudut) in [a, b, 0].into_iter().enumerate() {
            o.push((8 + k, baris, sisi | sudut))
        }
        // dua sisi bersebelahan, sudut di antaranya kosong
        o.push((8 + k, 3, 1 << (2 * k) | 1 << ((2 * k + 2) % 8)))
    }
    (12, 4, o, (7, 3))
}

const PETA_ATAS: &[&str] = &[
    "....................",
    "..#####.......###...",
    ".########...#######.",
    ".###..####.########.",
    ".##....#########.##.",
    ".###..##########....",
    "..########.#####.#..",
    "...#####....###.....",
    ".#...####..#####.##.",
    ".##...###..###.#.##.",
    ".#.......#..........",
    "....................",
];
const PETA_SAMPING: &[&str] = &[
    "....................",
    "....................",
    "...............####.",
    "..####..........##..",
    "..####..............",
    "..........####......",
    ".........#######....",
    "####....#########...",
    "#####..##########..#",
    "##########...#######",
    "#########....#######",
    "####################",
];
const PETA_JALAN: &[&str] = &[
    "....................",
    ".#######....#####...",
    ".#..#..#....#...#...",
    ".#..#..######...###.",
    ".####..#..#.......#.",
    ".#.....#..#..#....#.",
    ".#..####..#######.#.",
    ".#..#.....#..#....#.",
    ".####..#..#..######.",
    "....#..#.....#......",
    "....####..#..#..#...",
    "....................",
];

/// petak peta: terisi atau tidak. Di luar peta dianggap mengikuti petak pinggirnya
pub fn terisi(peta: &[&str], x: i32, y: i32) -> bool {
    let y = y.clamp(0, peta.len() as i32 - 1) as usize;
    let b = peta[y].as_bytes();
    b[x.clamp(0, b.len() as i32 - 1) as usize] == b'#'
}
pub fn tetangga(isi: &dyn Fn(i32, i32) -> bool, x: i32, y: i32) -> u8 {
    ARAH.iter()
        .enumerate()
        .map(|(i, (dx, dy))| (isi(x + dx, y + dy) as u8) << i)
        .sum()
}

struct Kanvas {
    w: usize,
    h: usize,
    p: Vec<u8>,
}
impl Kanvas {
    fn baru(w: usize, h: usize) -> Self {
        Kanvas {
            w,
            h,
            p: vec![0; w * h * 4],
        }
    }
    fn tempel(&mut self, x0: usize, y0: usize, s: usize, ubin: &[[u8; 4]], kali: usize) {
        for y in 0..s * kali {
            for x in 0..s * kali {
                let c = ubin[y / kali * s + x / kali];
                if c[3] > 0 {
                    let o = ((y0 + y) * self.w + x0 + x) * 4;
                    self.p[o..o + 4].copy_from_slice(&c)
                }
            }
        }
    }
}

/// peta contoh yang sudah terpasang, juga dipakai `lihat`
pub fn peta_contoh(u: &Ubin) -> Result<Vec<u8>, String> {
    let peta = match (u.enam_belas, u.punya_tudung()) {
        (true, _) => PETA_JALAN,
        (_, true) => PETA_SAMPING,
        _ => PETA_ATAS,
    };
    let (kolom, baris) = (peta[0].len(), peta.len());
    let s = u.s as usize;
    // cukup besar untuk dilihat, tetap kecil untuk dikirim ke AI agent
    let kali = (640 / (kolom * s)).max(1);
    let mut k = Kanvas::baru(kolom * s * kali, baris * s * kali);
    let latar = if u.punya_tudung() {
        [158, 205, 226, 255]
    } else {
        [44, 46, 58, 255]
    };
    k.p.as_chunks_mut::<4>().0.fill(latar);
    let isi = |x: i32, y: i32| terisi(peta, x, y);
    for y in 0..baris as i32 {
        for x in 0..kolom as i32 {
            let v = (super::acak(x, y, 5, 1) * u.variasi as f64) as usize;
            let p = if isi(x, y) {
                u.ubin(tetangga(&isi, x, y), v)
            } else {
                u.ubin_dasar(v)
            };
            k.tempel(x as usize * s * kali, y as usize * s * kali, s, &p, kali)
        }
    }
    crate::seni::png(k.w, k.h, &k.p)
}

/// Bentuk tabrakan satu ubin, piksel dari tengah ubin. Garisnya lurus setebal rata-rata tepi dan sama
/// di semua ubin, jadi lantai dan dinding menyambung rata walaupun gambar tepinya bergerigi.
pub fn poligon(m: u8, s: i32, tepi: [i32; 4]) -> Vec<(f64, f64)> {
    let kosong = |bit: usize| m >> bit & 1 == 0;
    let t = |sisi: usize| {
        if kosong(sisi * 2) { tepi[sisi] } else { 0 }
    };
    let (x0, y0, x1, y1) = (t(3), t(0), s - t(1), s - t(2));
    let [n, e, b, w] = tepi;
    let mut o = vec![];
    // sudut dalam: dua sisinya terisi tapi sudutnya kosong, jadi ada takik selebar tepi
    let mut sudut = |bit: usize, luar: (i32, i32), takik: [(i32, i32); 3]| {
        let sisi = !kosong(bit - 1) && !kosong((bit + 1) % 8);
        if sisi && kosong(bit) && takik[0] != takik[1] && takik[1] != takik[2] {
            o.extend(takik)
        } else {
            o.push(luar)
        }
    };
    sudut(7, (x0, y0), [(0, n), (w, n), (w, 0)]);
    sudut(1, (x1, y0), [(s - e, 0), (s - e, n), (s, n)]);
    sudut(3, (x1, y1), [(s, s - b), (s - e, s - b), (s - e, s)]);
    sudut(5, (x0, y1), [(w, s), (w, s - b), (0, s - b)]);
    let h = s as f64 / 2.;
    o.iter().map(|p| (p.0 as f64 - h, p.1 as f64 - h)).collect()
}

/// TileSet Godot 4. Gambarnya dirujuk relatif, jadi .tres dan .png cukup berada di satu folder.
/// `tabrakan`: beri medan padat bentuk tabrakan
pub fn tres(u: &Ubin, tabrakan: bool) -> String {
    let padat = u.padat().filter(|_| tabrakan);
    let (_, baris, daftar, dasar) = susunan(u.enam_belas);
    const SISI: [&str; 8] = [
        "top_side",
        "top_right_corner",
        "right_side",
        "bottom_right_corner",
        "bottom_side",
        "bottom_left_corner",
        "left_side",
        "top_left_corner",
    ];
    let (s, t) = (u.s, u.medan.tangga[2].map(|c| c as f64 / 255.));
    let mut o = format!(
        "[gd_resource type=\"TileSet\" format=3]\n\n[ext_resource type=\"Texture2D\" path=\"{}.png\" id=\"1\"]\n\n[sub_resource type=\"TileSetAtlasSource\" id=\"1\"]\ntexture = ExtResource(\"1\")\ntexture_region_size = Vector2i({s}, {s})\n",
        u.nama
    );
    for v in 0..u.variasi {
        for &(k, b, m) in &daftar {
            let d = format!("{k}:{}/0", b + v * baris);
            let _ = write!(o, "{d} = 0\n{d}/terrain_set = 0\n{d}/terrain = 0\n");
            for (i, n) in SISI.iter().enumerate() {
                if m >> i & 1 == 1 {
                    let _ = writeln!(o, "{d}/terrains_peering_bit/{n} = 0");
                }
            }
            if let Some(tepi) = padat {
                let p: Vec<String> = poligon(m, s, tepi)
                    .iter()
                    .map(|p| format!("{}, {}", p.0, p.1))
                    .collect();
                let _ = writeln!(
                    o,
                    "{d}/physics_layer_0/polygon_0/points = PackedVector2Array({})",
                    p.join(", ")
                );
            }
        }
        // ubin dasar sengaja tanpa terrain: ditaruh biasa, lalu medan dilukis di atasnya
        if u.punya_dasar() {
            let _ = writeln!(o, "{}:{}/0 = 0", dasar.0, dasar.1 + v * baris);
        }
    }
    let _ = write!(
        o,
        "\n[resource]\ntile_size = Vector2i({s}, {s})\n{}terrain_set_0/mode = {}\nterrain_set_0/terrain_0/name = \"{}\"\nterrain_set_0/terrain_0/color = Color({:.3}, {:.3}, {:.3}, 1)\nsources/0 = SubResource(\"1\")\n",
        if padat.is_some() {
            "physics_layer_0/collision_layer = 1\n"
        } else {
            ""
        },
        if u.enam_belas { 2 } else { 0 },
        u.nama_medan,
        t[0],
        t[1],
        t[2]
    );
    o
}

fn tabel(u: &Ubin) -> String {
    let (kolom, baris, daftar, dasar) = susunan(u.enam_belas);
    let nomor = |m: u8| {
        let m = ringkas(m, u.enam_belas);
        daftar
            .iter()
            .find(|d| d.2 == m)
            .map_or(0, |d| d.1 * kolom + d.0)
    };
    json!({
        "image": format!("{}.png", u.nama),
        "tileset": format!("{}.tres", u.nama),
        "tile": u.s,
        "columns": kolom,
        "rows": baris * u.variasi,
        "variations": u.variasi,
        "variation_step": kolom * baris,
        "bits": {"n": 1, "ne": 2, "e": 4, "se": 8, "s": 16, "sw": 32, "w": 64, "nw": 128},
        "index": (0..=255).map(nomor).collect::<Vec<_>>(),
        "base": u.punya_dasar().then(|| dasar.1 * kolom + dasar.0),
    })
    .to_string()
}

pub fn hasilkan(u: &Ubin) -> Result<Hasil, String> {
    let (kolom, baris, daftar, dasar) = susunan(u.enam_belas);
    let s = u.s as usize;
    let mut k = Kanvas::baru(kolom * s, baris * u.variasi * s);
    for v in 0..u.variasi {
        for &(x, y, m) in &daftar {
            k.tempel(x * s, (y + v * baris) * s, s, &u.ubin(m, v), 1)
        }
        k.tempel(
            dasar.0 * s,
            (dasar.1 + v * baris) * s,
            s,
            &u.ubin_dasar(v),
            1,
        );
    }
    let warna: BTreeSet<[u8; 4]> =
        k.p.as_chunks::<4>()
            .0
            .iter()
            .filter(|c| c[3] > 0)
            .copied()
            .collect();
    Ok(Hasil {
        png: crate::seni::png(k.w, k.h, &k.p)?,
        json: tabel(u),
        tres: tres(u, false),
        peta: peta_contoh(u)?,
        warna: warna.len(),
        banyak: daftar.len(),
    })
}
