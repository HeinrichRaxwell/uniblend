use super::keluar::{poligon, susunan, tetangga};
use super::*;
use std::collections::{BTreeMap, BTreeSet};

const TEPI: [&str; 4] = ["grass", "stone", "soft", "straight"];

fn buat(teks: &str) -> Ubin {
    let t = crate::tabel::seragamkan(teks).unwrap();
    baca(&t, &|a| Err(format!("tidak ada {a}"))).unwrap_or_else(|e| panic!("{teks}\n{e}"))
}
fn resep(s: i32, tepi: &str, seed: u64, tambahan: &str) -> Ubin {
    buat(&format!(
        "tileset a size={s} variations=5 seed={seed} {tambahan}\nbase b color=#a9764a texture=dirt\nterrain c color=#5fa844 texture=grass edge={tepi}\n"
    ))
}

/// peta acak yang menggumpal, jadi semua 47 bentuk muncul
struct Dunia {
    n: i32,
    isi: Vec<bool>,
}
impl Dunia {
    fn baru(n: i32, seed: u64) -> Self {
        let isi = (0..n * n)
            .map(|i| acak(i % n / 2, i / n / 2, 0, seed) * 0.6 + acak(i, 0, 1, seed) * 0.4 < 0.55)
            .collect();
        Dunia { n, isi }
    }
    fn ada(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.n && y < self.n && self.isi[(y * self.n + x) as usize]
    }
    fn m(&self, x: i32, y: i32) -> u8 {
        tetangga(&|a, b| self.ada(a, b), x, y)
    }
    fn v(&self, x: i32, y: i32, u: &Ubin) -> usize {
        (acak(x, y, 77, 9) * u.variasi as f64) as usize
    }
}

#[test]
fn empat_puluh_tujuh_ubin_tanpa_ganda() {
    for (enam_belas, banyak) in [(false, 47), (true, 16)] {
        let (kolom, baris, daftar, dasar) = susunan(enam_belas);
        let mask: BTreeSet<u8> = daftar.iter().map(|d| d.2).collect();
        let tempat: BTreeSet<_> = daftar.iter().map(|d| (d.0, d.1)).collect();
        assert_eq!(
            (daftar.len(), mask.len(), tempat.len()),
            (banyak, banyak, banyak)
        );
        assert!(!tempat.contains(&dasar));
        assert!(daftar.iter().all(|d| d.0 < kolom && d.1 < baris));
        // setiap dari 256 kemungkinan punya ubinnya sendiri di atlas
        assert!((0..=255).all(|m| mask.contains(&ringkas(m, enam_belas))));
    }
}

/// topeng semua ubin yang mungkin, dihitung sekali
fn semua_topeng(u: &Ubin) -> BTreeMap<(u8, usize), Topeng> {
    let (_, _, daftar, _) = susunan(u.enam_belas);
    daftar
        .iter()
        .flat_map(|d| (0..u.variasi).map(|v| ((d.2, v), u.topeng(d.2, v))))
        .collect()
}

/// banyak piksel di luar garis batas yang ditebak berbeda oleh ubin di sebelahnya
fn beda_tebakan(s: i32, ta: &Topeng, tb: &Topeng, mendatar: bool) -> i32 {
    let di = |p: i32, q: i32| if mendatar { (p, q) } else { (q, p) };
    (0..s)
        .map(|i| {
            let (ax, ay) = di(s, i);
            let (bx, by) = di(0, i);
            let (cx, cy) = di(s - 1, i);
            let (dx, dy) = di(-1, i);
            (ta.di(ax, ay) != tb.di(bx, by)) as i32 + (ta.di(cx, cy) != tb.di(dx, dy)) as i32
        })
        .sum()
}

#[test]
fn garis_batas_disepakati_kedua_ubin() {
    for s in [8, 16, 24, 32] {
        for tepi in TEPI {
            for seed in 0..4 {
                let u = resep(s, tepi, seed, "");
                let d = Dunia::baru(28, seed + 50);
                let t = semua_topeng(&u);
                let ubin = |x, y| (ringkas(d.m(x, y), false), d.v(x, y, &u));
                let (mut pasangan, mut terburuk, mut acuan) = (0, 0, 0);
                for y in 0..d.n {
                    for x in 0..d.n {
                        for (dx, dy) in [(1, 0), (0, 1)] {
                            if !d.ada(x, y) || !d.ada(x + dx, y + dy) {
                                continue;
                            }
                            let (a, b) = (ubin(x, y), ubin(x + dx, y + dy));
                            pasangan += 1;
                            terburuk = terburuk.max(beda_tebakan(s, &t[&a], &t[&b], dx == 1));
                            // pembanding: tetangga yang salah harus ketahuan
                            acuan = acuan.max(beda_tebakan(s, &t[&a], &t[&(0, 0)], dx == 1));
                        }
                    }
                }
                assert!(pasangan > 300);
                // dua ujung tepi, dilihat dari dua arah: paling banyak satu piksel masing-masing
                assert!(
                    terburuk <= 4,
                    "{tepi} size={s} seed={seed}: beda {terburuk}"
                );
                assert!(acuan > 4, "uji tidak peka: {tepi} size={s}: {acuan}");
            }
        }
    }
}

#[test]
fn enam_belas_bersambung_untuk_semua_pasangan() {
    for tepi in TEPI {
        let u = resep(16, tepi, 3, "tiles=16");
        let t = semua_topeng(&u);
        for a in 0..=255u8 {
            for b in 0..=255u8 {
                for (mendatar, ka, kb) in [(true, 4, 64), (false, 16, 1)] {
                    let (a, b) = (ringkas(a, true), ringkas(b, true));
                    if a & ka > 0 && b & kb > 0 {
                        let v = ((a % 5) as usize, (b % 5) as usize);
                        let n = beda_tebakan(16, &t[&(a, v.0)], &t[&(b, v.1)], mendatar);
                        assert!(n <= 4, "{tepi} {a} {b}: {n}");
                    }
                }
            }
        }
    }
}

#[test]
fn peta_terpasang_bersih() {
    for s in [16, 32] {
        for tepi in TEPI {
            let u = resep(s, tepi, 7, "");
            let d = Dunia::baru(20, 5);
            let n = d.n * s;
            let mut isi = vec![false; (n * n) as usize];
            for (cx, cy) in (0..d.n * d.n).map(|i| (i % d.n, i / d.n)) {
                if d.ada(cx, cy) {
                    let t = u.topeng(ringkas(d.m(cx, cy), false), d.v(cx, cy, &u));
                    for (x, y) in (0..s * s).map(|i| (i % s, i / s)) {
                        isi[((cy * s + y) * n + cx * s + x) as usize] = t.di(x, y)
                    }
                }
            }
            let di =
                |x: i32, y: i32| x >= 0 && y >= 0 && x < n && y < n && isi[(y * n + x) as usize];
            for y in 0..n {
                for x in 0..n {
                    let sama = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .filter(|(a, b)| di(x + a, y + b) == di(x, y))
                        .count();
                    assert!(sama > 0, "{tepi} size={s}: piksel yatim di {x},{y}");
                    // medan tidak pernah menempel di petak kosong: pinggirnya selalu dasar
                    if di(x, y) {
                        for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            let (p, q) = (x + a, y + b);
                            let luar = !d.ada(p.div_euclid(s), q.div_euclid(s));
                            assert!(!luar, "{tepi} size={s}: terpotong di {x},{y}");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn ubin_hanya_bergantung_pada_47_bentuk() {
    let u = resep(16, "stone", 2, "");
    for m in 0..=255u8 {
        assert!(u.ubin(m, 1) == u.ubin(ringkas(m, false), 1))
    }
    assert!(u.ubin(255, 0) != u.ubin(255, 1), "variasi harus berbeda");
}

#[test]
fn tres_dan_json_cocok_dengan_atlas() {
    let u = resep(16, "grass", 1, "");
    let h = hasilkan(&u).unwrap();
    let j: serde_json::Value = serde_json::from_str(&h.json).unwrap();
    assert_eq!(j["index"].as_array().unwrap().len(), 256);
    assert_eq!(j["variation_step"], 48);
    let (kolom, _, daftar, _) = susunan(false);
    for (k, b, m) in daftar {
        assert_eq!(j["index"][m as usize], b * kolom + k);
        for v in 0..5 {
            let kunci = format!("\n{k}:{}/0/terrains_peering_bit/", b + v * 4);
            assert_eq!(h.tres.matches(&kunci).count(), m.count_ones() as usize);
        }
    }
    assert!(h.tres.contains("path=\"a.png\""));
}

/// aturan genap-ganjil
fn di_dalam(p: &[(f64, f64)], x: f64, y: f64) -> bool {
    let mut o = false;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        if (a.1 > y) != (b.1 > y) && x < a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0) {
            o = !o
        }
    }
    o
}

#[test]
fn tabrakan_mengikuti_medan_dan_menyambung() {
    let u = buat(
        "tileset a size=16 variations=4 seed=5\nterrain b color=#8a6a55 edge=stone depth=2 round=3\ncap c color=#63b04a depth=6\n",
    );
    let tepi = u.padat().expect("bertudung tanpa dasar = padat");
    let d = Dunia::baru(28, 8);
    let isi = |m: u8| -> Vec<bool> {
        let p = poligon(ringkas(m, false), 16, tepi);
        (0..256)
            .map(|i| di_dalam(&p, (i % 16) as f64 - 7.5, (i / 16) as f64 - 7.5))
            .collect()
    };
    let (mut beda, mut luas) = (0, 0);
    for (y, x) in (0..d.n - 1).flat_map(|y| (0..d.n - 1).map(move |x| (y, x))) {
        if !d.ada(x, y) {
            continue;
        }
        let a = isi(d.m(x, y));
        let t = u.topeng(ringkas(d.m(x, y), false), d.v(x, y, &u));
        beda += (0..256)
            .filter(|i| a[*i as usize] != t.di(i % 16, i / 16))
            .count();
        luas += 256;
        if d.ada(x + 1, y) {
            let b = isi(d.m(x + 1, y));
            assert!((0..16).all(|i| a[i * 16 + 15] == b[i * 16]), "{x},{y}")
        }
        if d.ada(x, y + 1) {
            let b = isi(d.m(x, y + 1));
            assert!((0..16).all(|i| a[240 + i] == b[i]), "{x},{y}")
        }
    }
    assert!(beda * 100 < luas * 6, "beda {beda} dari {luas} piksel");
    let (dengan, tanpa) = (tres(&u, true), tres(&u, false));
    assert_eq!(
        dengan.matches("/physics_layer_0/polygon_0/points").count(),
        47 * 4
    );
    assert!(!tanpa.contains("physics_layer"));
    // tampak atas bisa diinjak
    assert!(resep(16, "grass", 1, "").padat().is_none());
}

#[test]
fn tudung_menyambung_di_garis_batas() {
    let u = buat(
        "tileset a size=16 variations=5 seed=4\nterrain b color=#8a6a55 edge=stone depth=2\ncap c color=#63b04a depth=6\n",
    );
    let d = Dunia::baru(28, 8);
    let mut tampak = 0;
    for y in 0..d.n {
        for x in 0..d.n - 1 {
            if !d.ada(x, y) || !d.ada(x + 1, y) {
                continue;
            }
            let kolom = |x: i32, px: i32| -> i32 {
                let m = ringkas(d.m(x, y), false);
                let v = d.v(x, y, &u);
                (0..16)
                    .filter(|py| {
                        let t = u.tepi(px, *py, m, v);
                        t.jarak >= 0. && t.tudung >= 0.
                    })
                    .count() as i32
            };
            let (a, b) = (kolom(x, 15), kolom(x + 1, 0));
            tampak += (a > 0) as i32;
            // helai boleh berbeda panjang, tapi tudung tidak boleh tiba-tiba hilang
            assert!((a > 0) == (b > 0) && (a - b).abs() <= 3, "{x},{y}: {a} {b}");
        }
    }
    assert!(tampak > 50);
}
