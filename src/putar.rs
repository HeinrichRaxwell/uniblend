//! Putar dan skala pixel art tanpa kabur: warna selalu diambil dari gambar asli, tidak dicampur.
//! Tepinya dihaluskan dengan membesarkan gambar 8x (aturan EPX tiga kali) sebelum dicuplik.
//! `src/studio/putar.js` memakai hitungan bilangan bulat yang sama; ubah keduanya bersamaan.

/// pecahan 16 bit untuk sudut dan skala
const SATU: i64 = 1 << 16;
pub type Piksel = [u8; 4];
pub const KOSONG: Piksel = [0; 4];

/// gambar RGBA; di luar tepinya kosong
pub struct Sumber<'a> {
    pub px: &'a [u8],
    pub w: usize,
    pub h: usize,
}
impl Sumber<'_> {
    fn asli(&self, x: i64, y: i64) -> Piksel {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return KOSONG;
        }
        let i = (y as usize * self.w + x as usize) * 4;
        let p = &self.px[i..i + 4];
        // semua piksel bening dianggap sama
        if p[3] == 0 {
            KOSONG
        } else {
            [p[0], p[1], p[2], p[3]]
        }
    }
    /// piksel (x, y) dari gambar yang dibesarkan 2^tingkat kali
    fn besar(&self, x: i64, y: i64, tingkat: u32) -> Piksel {
        if tingkat == 0 {
            return self.asli(x, y);
        }
        let t = tingkat - 1;
        let (px, py) = (x >> 1, y >> 1);
        let p = self.besar(px, py, t);
        let (kiri, atas) = (x & 1 == 0, y & 1 == 0);
        // tetangga di sisi sudut ini, dan dua tetangga seberangnya
        let a = self.besar(px, py + if atas { -1 } else { 1 }, t);
        let b = self.besar(px + if kiri { -1 } else { 1 }, py, t);
        if a != b || a == p {
            return p;
        }
        let c = self.besar(px, py + if atas { 1 } else { -1 }, t);
        let d = self.besar(px + if kiri { 1 } else { -1 }, py, t);
        if a != d && b != c { a } else { p }
    }
}

/// Bentuk baru berukuran `w` x `h`. Titik `dari` di sumber (dalam setengah piksel) jatuh di `ke`
/// (setengah piksel juga), diputar `derajat` searah jarum jam dan diskala `skala_x`, `skala_y`.
pub struct Ubah {
    pub dari: (i64, i64),
    pub ke: (i64, i64),
    pub derajat: f64,
    pub skala: (f64, f64),
}

fn bulat(x: f64) -> i64 {
    (x * SATU as f64 + 0.5).floor() as i64
}

pub fn ubah(s: &Sumber, u: &Ubah, w: usize, h: usize) -> Vec<u8> {
    let mut o = vec![0u8; w * h * 4];
    let r = u.derajat.rem_euclid(360.);
    // kelipatan 90 derajat ditulis persis, tanpa sisa sin dan cos
    let (sin, cos) = match r {
        0. => (0., 1.),
        90. => (1., 0.),
        180. => (0., -1.),
        270. => (-1., 0.),
        _ => r.to_radians().sin_cos(),
    };
    if u.skala.0 == 0. || u.skala.1 == 0. {
        return o;
    }
    // kebalikannya: dari piksel hasil ke piksel sumber
    let (ax, ay) = (bulat(cos / u.skala.0), bulat(sin / u.skala.0));
    let (bx, by) = (bulat(-sin / u.skala.1), bulat(cos / u.skala.1));
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = (2 * x as i64 + 1 - u.ke.0, 2 * y as i64 + 1 - u.ke.1);
            // dalam per-8 piksel: setengah piksel x 4
            let sx = (dx * ax + dy * ay) * 4 + u.dari.0 * 4 * SATU;
            let sy = (dx * bx + dy * by) * 4 + u.dari.1 * 4 * SATU;
            let p = s.besar(sx >> 16, sy >> 16, 3);
            let i = (y * w + x) * 4;
            o[i..i + 4].copy_from_slice(&p)
        }
    }
    o
}

#[cfg(test)]
mod uji {
    use super::*;

    fn acak(w: usize, h: usize, benih: u32) -> Vec<u8> {
        let mut n = benih;
        (0..w * h)
            .flat_map(|_| {
                n = n.wrapping_mul(1664525).wrapping_add(1013904223);
                match n >> 30 {
                    0 => [200, 40, 40, 255],
                    1 => [40, 90, 200, 255],
                    2 => [240, 230, 120, 255],
                    _ => KOSONG,
                }
            })
            .collect()
    }
    fn putar(px: &[u8], w: usize, h: usize, derajat: f64) -> Vec<u8> {
        let t = (w as i64, h as i64);
        let u = Ubah {
            dari: t,
            ke: t,
            derajat,
            skala: (1., 1.),
        };
        ubah(&Sumber { px, w, h }, &u, w, h)
    }
    /// sidik yang sama dihitung `tests/putar.mjs` dari kode JavaScript
    pub fn sidik(d: &[u8]) -> u32 {
        d.iter()
            .fold(2166136261, |h, b| (h ^ *b as u32).wrapping_mul(16777619))
    }

    #[test]
    fn putaran_tegak_persis_dan_bolak_balik() {
        let a = acak(16, 16, 5);
        assert!(putar(&a, 16, 16, 0.) == a && putar(&a, 16, 16, 360.) == a);
        let b = putar(&a, 16, 16, 90.);
        // kiri atas pindah ke kanan atas
        assert_eq!(a[..4], b[15 * 4..16 * 4]);
        assert!(putar(&b, 16, 16, 270.) == a);
    }

    #[test]
    fn tidak_ada_warna_baru() {
        let a = acak(20, 14, 9);
        for d in [13., 45., 77.5, 201.] {
            let b = putar(&a, 20, 14, d);
            assert!(
                b.as_chunks::<4>()
                    .0
                    .iter()
                    .all(|p| *p == KOSONG || a.as_chunks::<4>().0.contains(p))
            );
        }
    }

    #[test]
    fn sama_dengan_javascript() {
        let mut h = vec![];
        for (i, d) in [0., 7., 33.3, 90., 151., 299.9].into_iter().enumerate() {
            let a = acak(18, 23, i as u32 + 1);
            let u = Ubah {
                dari: (11, 30),
                ke: (25, 21),
                derajat: d,
                skala: (1. + i as f64 * 0.25, 1.5 - i as f64 * 0.15),
            };
            let s = Sumber {
                px: &a,
                w: 18,
                h: 23,
            };
            h.push(sidik(&ubah(&s, &u, 26, 24)))
        }
        assert_eq!(h, EMAS);
    }
    const EMAS: [u32; 6] = [
        4246771100, 3456843296, 3971479504, 570513138, 1071985346, 1352305734,
    ];
}
