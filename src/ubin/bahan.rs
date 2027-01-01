//! Isi ubin: tangga warna, tekstur yang bersambung, dan bahan dari aset 2D lain.
//!
//! Aturan sambungan: apa pun yang menentukan warna di garis batas ubin dipakai bersama oleh semua
//! variasi. Hanya bagian dalam yang boleh berbeda.
use crate::seni::Gambar;

pub type Rgb = [u8; 3];

/// acak tetap dari empat angka, 0 sampai 1
pub fn acak(a: i32, b: i32, c: i32, seed: u64) -> f64 {
    let mut h = seed.wrapping_mul(0x9E3779B97F4A7C15);
    for x in [a, b, c] {
        h = (h ^ x as u32 as u64).wrapping_mul(0xBF58476D1CE4E5B9);
        h = (h ^ (h >> 29)).wrapping_mul(0x94D049BB133111EB);
        h ^= h >> 32;
    }
    (h >> 11) as f64 / (1u64 << 53) as f64
}

fn ke_oklab(c: Rgb) -> [f64; 3] {
    let [r, g, b] = c.map(|v| {
        let v = v as f64 / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    [
        0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
    ]
}
fn dari_oklab([l, a, b]: [f64; 3]) -> Rgb {
    let x = (l + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let y = (l - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let z = (l - 0.0894841775 * a - 1.2914855480 * b).powi(3);
    [
        4.0767416621 * x - 3.3077115913 * y + 0.2309699292 * z,
        -1.2684380046 * x + 2.6097574011 * y - 0.3413193965 * z,
        -0.0041960863 * x - 0.7034186147 * y + 1.7076147010 * z,
    ]
    .map(|v| {
        let v = v.clamp(0., 1.);
        let v = if v <= 0.0031308 {
            v * 12.92
        } else {
            1.055 * v.powf(1. / 2.4) - 0.055
        };
        (v * 255.).round() as u8
    })
}

/// terang digeser `dl`; rona ikut bergeser: gelap ke ungu-biru, terang ke kuning
fn geser(c: Rgb, dl: f64) -> Rgb {
    let [l, a, b] = ke_oklab(c);
    let (kroma, rona) = (a.hypot(b), b.atan2(a).to_degrees());
    let tujuan = if dl < 0. { 285. } else { 100. };
    let beda = (tujuan - rona + 540.).rem_euclid(360.) - 180.;
    // warna yang hampir abu-abu ikut mendapat sedikit rona bayangan
    let rona = (rona + beda.clamp(-1., 1.) * (dl.abs() * 130.).min(beda.abs())).to_radians();
    let kroma = kroma * (1. - 0.9 * dl.abs()) + 0.06 * dl.abs();
    dari_oklab([
        (l + dl).clamp(0.04, 0.985),
        kroma * rona.cos(),
        kroma * rona.sin(),
    ])
}
fn campur(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let (a, b) = (ke_oklab(a), ke_oklab(b));
    dari_oklab([0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t))
}

/// enam warna: 0 paling gelap sampai 4 paling terang, lalu 5 = bercak halus antara 2 dan 3
pub fn tangga(warna: &[Rgb]) -> Vec<Rgb> {
    let mut o: Vec<Rgb> = if let [satu] = warna {
        [-0.2, -0.09, 0., 0.065, 0.14]
            .map(|d| if d == 0. { *satu } else { geser(*satu, d) })
            .to_vec()
    } else {
        (0..5)
            .map(|i| {
                let p = i as f64 * (warna.len() - 1) as f64 / 4.;
                let (a, t) = (p.floor() as usize, p.fract());
                if t == 0. {
                    warna[a]
                } else {
                    campur(warna[a], warna[a + 1], t)
                }
            })
            .collect()
    };
    o.push(campur(o[2], o[3], 0.4));
    o
}

/// gambar kecil yang selalu utuh di dalam satu ubin: rumpun, kerikil, riak
pub struct Motif {
    pub titik: Vec<(i32, i32, u8)>,
}

pub struct Bahan {
    pub warna: Vec<Rgb>,
    /// warna yang sama di bawah bayangan
    pub gelap: Vec<Rgb>,
    /// tangga untuk kilau dan tepi
    pub tangga: Vec<Rgb>,
    /// nomor warna per piksel, per variasi
    isi: Vec<Vec<u8>>,
    pub motif: Vec<Vec<Motif>>,
    /// motif mana yang menutup piksel ini, dan nomor warnanya
    petak: Vec<Vec<Option<(u16, u8)>>>,
    s: i32,
}

pub const TEKSTUR: &[&str] = &["flat", "grass", "dirt", "sand", "stone", "brick", "water"];

fn motif_untuk(tekstur: &str) -> &'static [&'static [&'static str]] {
    match tekstur {
        "grass" => &[
            &["4..4", "3143", ".11."],
            &["4.3", "314", ".1."],
            &["3.4", "41.", "11."],
            &["4.4", "313"],
            &[".4", "31"],
        ],
        "dirt" => &[
            &["33.", "231", ".11"],
            &["33", "11"],
            &["3.", "31"],
            &["11.", ".11"],
            &["111"],
        ],
        "sand" => &[
            &["33..", "..33"],
            &["..333", "33..."],
            &["11..", "..11"],
            &["333"],
        ],
        "water" => &[
            &["33....33", "..3333.."],
            &[".3333.", "3...33"],
            &["333..", "..333"],
            &[".444.", "33.33"],
            &["3333"],
        ],
        _ => &[],
    }
}

/// Derau halus dengan `n` simpul per ubin. Simpul di garis batas sama untuk semua variasi: rendah,
/// kecuali satu per sisi. Kalau acak biasa, baris yang kebetulan tinggi tampak sebagai pita panjang
fn derau(x: f64, y: f64, n: (i32, i32), v: i32, seed: u64) -> f64 {
    let simpul = |i: i32, j: i32| {
        let (i, j) = (i.rem_euclid(n.0), j.rem_euclid(n.1));
        let tonjol =
            |k: i32, n: i32, a: i32| k == 1 + (acak(a, 8, 0, seed) * (n - 1) as f64) as i32;
        match (i, j) {
            (0, 0) => 0.3,
            (0, j) => 0.3 + 0.6 * tonjol(j, n.1, 1) as i32 as f64,
            (i, 0) => 0.3 + 0.6 * tonjol(i, n.0, 2) as i32 as f64,
            _ => acak(i, j, v, seed),
        }
    };
    let (i, j) = (x.floor(), y.floor());
    let lembut = |t: f64| t * t * (3. - 2. * t);
    let (u, w) = (lembut(x - i), lembut(y - j));
    let (i, j) = (i as i32, j as i32);
    let baris = |j: i32| simpul(i, j) * (1. - u) + simpul(i + 1, j) * u;
    baris(j) * (1. - w) + baris(j + 1) * w
}

/// (batu mana, selisih jarak ke batu lain yang terdekat). Batu di pinggir dipakai semua variasi
fn batu(x: f64, y: f64, n: i32, v: i32, seed: u64) -> ((i32, i32), f64) {
    let (ci, cj) = (x.floor() as i32, y.floor() as i32);
    let mut dekat: Vec<(f64, (i32, i32))> = Vec::with_capacity(25);
    for j in cj - 2..=cj + 2 {
        for i in ci - 2..=ci + 2 {
            let (a, b) = (i.rem_euclid(n), j.rem_euclid(n));
            let pinggir = a == 0 || b == 0 || a == n - 1 || b == n - 1;
            let w = if pinggir { 0 } else { v };
            let px = i as f64 + 0.5 + 0.7 * (acak(a, b, w * 3, seed) - 0.5);
            let py = j as f64 + 0.5 + 0.7 * (acak(a, b, w * 3 + 1, seed) - 0.5);
            // sebagian batu menyatu dengan tetangga kanannya supaya besarnya tidak seragam
            let satu = acak(a, b, w * 3 + 2, seed) < 0.4;
            let id = if satu { ((a + 1) % n, b) } else { (a, b) };
            dekat.push(((px - x).hypot(py - y), id))
        }
    }
    let jarak = |beda: Option<(i32, i32)>| {
        dekat
            .iter()
            .filter(|d| beda.is_none_or(|b| d.1 != b))
            .fold((f64::MAX, (0, 0)), |a, b| if b.0 < a.0 { *b } else { a })
    };
    let (satu, id) = jarak(None);
    (id, jarak(Some(id)).0 - satu)
}

impl Bahan {
    pub fn prosedural(
        warna: &[Rgb],
        tekstur: &str,
        rinci: f64,
        s: i32,
        variasi: usize,
        seed: u64,
    ) -> Self {
        let t = tangga(warna);
        // bayangan turun satu langkah di tangga yang sama, jadi tidak ada warna baru
        let gelap = [0, 0, 1, 1, 2, 1].map(|i: usize| t[i]).to_vec();
        let (mut isi, mut motif) = (vec![], vec![]);
        for v in 0..variasi as i32 {
            let mut p = Vec::with_capacity((s * s) as usize);
            for y in 0..s {
                for x in 0..s {
                    p.push(tingkat(tekstur, x, y, s, v, seed, rinci))
                }
            }
            isi.push(p);
            motif.push(sebar(motif_untuk(tekstur), rinci, s, v, seed));
        }
        Self::susun(t.clone(), gelap, t, isi, motif, s)
    }

    /// frame pertama jadi isi, frame berikutnya jadi variasi. Garis pinggirnya selalu dari frame
    /// pertama supaya semua variasi bersambung
    pub fn dari_gambar(
        g: &Gambar,
        nama: &str,
        s: i32,
        jahit: bool,
        warna: &[Rgb],
        peringatan: &mut Vec<String>,
    ) -> Result<Self, String> {
        if (g.isi.w as i32, g.isi.h as i32) != (s, s) {
            return Err(format!(
                "aset '{nama}' berukuran {}x{}, harus sama dengan size={s} di tileset",
                g.isi.w, g.isi.h
            ));
        }
        let n = s as usize;
        let mut frame: Vec<Vec<Rgb>> = vec![];
        for f in 0..g.n {
            let mut p = Vec::with_capacity(n * n);
            for i in 0..n * n {
                let o = (i / n * n * g.n + f * n + i % n) * 4;
                if g.piksel[o + 3] < 255 {
                    return Err(format!(
                        "aset '{nama}' frame {} masih punya piksel kosong di {},{}. Bahan tileset harus penuh",
                        f + 1,
                        i % n,
                        i / n
                    ));
                }
                p.push([g.piksel[o], g.piksel[o + 1], g.piksel[o + 2]]);
            }
            frame.push(p);
        }
        if jahit {
            frame[0] = jahitan(&frame[0], n);
        } else if putus(&frame[0], n) {
            peringatan.push(format!(
                "pinggir aset '{nama}' tidak bersambung. Tambahkan mend=1 supaya dijahit otomatis"
            ));
        }
        let (dasar, lain) = frame.split_at_mut(1);
        let pinggir = |i: usize| i < n || i >= n * n - n || i.is_multiple_of(n) || i % n == n - 1;
        for (f, p) in lain.iter_mut().enumerate() {
            let mut beda = 0;
            for i in (0..n * n).filter(|i| pinggir(*i)) {
                beda += (p[i] != dasar[0][i]) as usize;
                p[i] = dasar[0][i];
            }
            if beda > 0 {
                peringatan.push(format!(
                    "aset '{nama}' frame {}: {beda} piksel pinggir disamakan dengan frame 1 supaya bersambung",
                    f + 2
                ));
            }
        }
        let mut palet: Vec<Rgb> = frame.iter().flatten().copied().collect();
        palet.sort();
        palet.dedup();
        if palet.len() > 256 {
            return Err(format!(
                "aset '{nama}' punya {} warna, paling banyak 256",
                palet.len()
            ));
        }
        let tangga = if warna.is_empty() {
            // rata-rata warna frame pertama
            let mut j = [0.; 3];
            for c in &frame[0] {
                let l = ke_oklab(*c);
                (0..3).for_each(|i| j[i] += l[i] / (n * n) as f64);
            }
            self::tangga(&[dari_oklab(j)])
        } else {
            self::tangga(warna)
        };
        let gelap = palet.iter().map(|c| geser(*c, -0.1)).collect();
        let isi: Vec<Vec<u8>> = frame
            .iter()
            .map(|p| {
                p.iter()
                    .map(|c| palet.binary_search(c).unwrap_or(0) as u8)
                    .collect()
            })
            .collect();
        let motif = isi.iter().map(|_| vec![]).collect();
        Ok(Self::susun(palet, gelap, tangga, isi, motif, s))
    }

    fn susun(
        warna: Vec<Rgb>,
        gelap: Vec<Rgb>,
        tangga: Vec<Rgb>,
        isi: Vec<Vec<u8>>,
        motif: Vec<Vec<Motif>>,
        s: i32,
    ) -> Self {
        let petak = motif
            .iter()
            .map(|l| {
                let mut p = vec![None; (s * s) as usize];
                for (i, m) in l.iter().enumerate() {
                    for &(x, y, c) in &m.titik {
                        p[(y * s + x) as usize] = Some((i as u16, c))
                    }
                }
                p
            })
            .collect();
        Bahan {
            warna,
            gelap,
            tangga,
            isi,
            motif,
            petak,
            s,
        }
    }

    /// nomor warna di piksel ubin; `boleh` memutuskan apakah sebuah motif utuh terlihat
    pub fn nomor(&self, x: i32, y: i32, v: usize, boleh: impl Fn(&Motif) -> bool) -> usize {
        let (i, v) = ((y * self.s + x) as usize, v % self.isi.len());
        if let Some((m, c)) = self.petak[v][i]
            && boleh(&self.motif[v][m as usize])
        {
            return c as usize;
        }
        self.isi[v][i] as usize
    }
}

fn tingkat(tekstur: &str, x: i32, y: i32, s: i32, v: i32, seed: u64, rinci: f64) -> u8 {
    let sf = s as f64;
    let (fx, fy) = ((x as f64 + 0.5) / sf, (y as f64 + 0.5) / sf);
    let bercak = |nx: i32, ny: i32| {
        let d = derau(fx * nx as f64, fy * ny as f64, (nx, ny), v, seed);
        if d > 0.62 { 5 } else { 2 }
    };
    match tekstur {
        "grass" | "dirt" | "sand" if rinci > 0. => bercak((s / 5).max(3), (s / 5).max(3)),
        // bercak air melebar mendatar
        "water" if rinci > 0. => bercak((s / 8).max(2), (s / 4).max(3)),
        "stone" => {
            let n = ((sf / 6.).round() as i32).max(3);
            let di = |x: i32, y: i32| {
                batu(
                    (x as f64 + 0.5) / sf * n as f64,
                    (y as f64 + 0.5) / sf * n as f64,
                    n,
                    v,
                    seed,
                )
            };
            let celah = 0.95 * n as f64 / sf;
            let (id, d) = di(x, y);
            if d < celah {
                return if s < 24 { 1 } else { 0 };
            }
            let beda = |dx: i32, dy: i32| {
                let (i, d) = di(x + dx, y + dy);
                i != id || d < celah
            };
            if beda(0, -1) {
                3
            } else if s >= 24 && beda(0, 1) {
                1
            } else if acak(id.0, id.1, 99, seed) < 0.4 {
                5
            } else {
                2
            }
        }
        "brick" => {
            let (baris, kolom) = if s < 48 { (4, 2) } else { (8, 4) };
            let b = y * baris / s;
            let (y0, y1) = (
                (b * s + baris - 1) / baris,
                ((b + 1) * s + baris - 1) / baris,
            );
            // baris ganjil bergeser setengah bata
            let g = x * kolom * 2 + (b % 2) * s;
            let k = g.div_euclid(2 * s);
            let awal = |x: i32| (x * kolom * 2 + (b % 2) * s).div_euclid(2 * s);
            if y == y1 - 1 || awal(x + 1) != k {
                return 0;
            }
            let kiri = awal(x - 1) != k;
            // bata yang melewati garis batas tidak ikut berubah
            let lewat = b % 2 == 1 && (k == 0 || k == kolom);
            let warna = acak(b, k % kolom, if lewat { 0 } else { v }, seed);
            if y == y0 {
                3
            } else if y == y1 - 2 && y1 - y0 > 4 || kiri && s >= 32 && y1 - y0 < 4 {
                1
            } else if warna < 0.3 * rinci.max(0.3) * 2. {
                5
            } else {
                2
            }
        }
        _ => 2,
    }
}

/// taruh motif tanpa bertumpuk. Semuanya utuh di dalam ubin, jadi tidak pernah terpotong di batas
fn sebar(pilihan: &[&[&str]], rinci: f64, s: i32, v: i32, seed: u64) -> Vec<Motif> {
    let mau = (rinci * (s * s) as f64 / 44.).round() as usize;
    let mut o: Vec<Motif> = vec![];
    let mut penuh = vec![false; (s * s) as usize];
    if pilihan.is_empty() {
        return o;
    }
    for k in 0..mau as i32 * 12 {
        if o.len() == mau {
            break;
        }
        let r = |i: i32| acak(k, i, v, seed ^ 0x5eba);
        let m = pilihan[(r(0) * pilihan.len() as f64) as usize];
        let (w, h) = (m[0].len() as i32, m.len() as i32);
        if w > s || h > s {
            continue;
        }
        let (x0, y0) = (
            (r(1) * (s - w + 1) as f64) as i32,
            (r(2) * (s - h + 1) as f64) as i32,
        );
        let titik: Vec<(i32, i32, u8)> = m
            .iter()
            .enumerate()
            .flat_map(|(j, b)| {
                b.bytes()
                    .enumerate()
                    .filter(|(_, c)| *c != b'.')
                    .map(move |(i, c)| (x0 + i as i32, y0 + j as i32, c - b'0'))
            })
            .collect();
        let jarak = 2;
        let daerah = || {
            (y0 - jarak..y0 + h + jarak)
                .flat_map(move |y| (x0 - jarak..x0 + w + jarak).map(move |x| (x, y)))
                .filter(move |&(x, y)| x >= 0 && y >= 0 && x < s && y < s)
        };
        if daerah().any(|(x, y)| penuh[(y * s + x) as usize]) {
            continue;
        }
        for &(x, y, _) in &titik {
            penuh[(y * s + x) as usize] = true
        }
        o.push(Motif { titik })
    }
    o
}

fn beda(a: Rgb, b: Rgb) -> f64 {
    (0..3)
        .map(|i| (a[i] as f64 - b[i] as f64).powi(2))
        .sum::<f64>()
}

/// apakah lompatan warna di garis batas jauh lebih besar daripada di dalam gambar
fn putus(p: &[Rgb], n: usize) -> bool {
    let arah = |f: &dyn Fn(usize, usize) -> Rgb| {
        let kolom = |a: usize, b: usize| {
            (0..n).map(|i| beda(f(a, i), f(b, i)).sqrt()).sum::<f64>() / n as f64
        };
        let dalam = (1..n).map(|x| kolom(x - 1, x)).sum::<f64>() / (n - 1) as f64;
        kolom(n - 1, 0) > 2. * dalam + 6.
    };
    arah(&|a, b| p[b * n + a]) || arah(&|a, b| p[a * n + b])
}

/// Buat gambar bersambung tanpa warna baru: geser setengah ukuran supaya garis batas lama pindah
/// ke tengah, lalu tutup bekasnya dengan gambar asli lewat potongan yang paling tidak terlihat.
fn jahitan(p: &[Rgb], n: usize) -> Vec<Rgb> {
    let sekali = |p: &[Rgb], tegak: bool| -> Vec<Rgb> {
        // (a, b): a searah geseran, b sejajar bekas sambungan
        let di = |a: usize, b: usize| if tegak { b * n + a } else { a * n + b };
        let geser = |a: usize, b: usize| p[di((a + n / 2) % n, b)];
        let rugi = |a: usize, b: usize| {
            beda(p[di(a, b)], geser(a, b)) + beda(p[di(a - 1, b)], geser(a - 1, b))
        };
        let (t, q) = (n / 2, (n / 4).max(1));
        let kiri = potong(t - q, t - 1, n, &rugi);
        let kanan = potong(t + 1, t + q, n, &rugi);
        let mut o = vec![[0; 3]; n * n];
        for b in 0..n {
            for a in 0..n {
                o[di(a, b)] = if a >= kiri[b] && a < kanan[b] {
                    p[di(a, b)]
                } else {
                    geser(a, b)
                }
            }
        }
        o
    };
    sekali(&sekali(p, true), false)
}

/// jalur termurah di antara `lo` dan `hi`, bergeser paling banyak satu per langkah dan bertemu lagi
/// dengan awalnya supaya potongannya sendiri bersambung
fn potong(lo: usize, hi: usize, n: usize, rugi: &dyn Fn(usize, usize) -> f64) -> Vec<usize> {
    let lo = lo.max(1);
    let hi = hi.max(lo);
    let l = hi - lo + 1;
    let mut terbaik = (f64::MAX, vec![lo; n]);
    for mulai in 0..l {
        let mut biaya = vec![f64::MAX; l];
        biaya[mulai] = rugi(lo + mulai, 0);
        let mut asal = vec![vec![0usize; l]; n];
        for b in 1..n {
            let mut baru = vec![f64::MAX; l];
            for i in 0..l {
                for j in i.saturating_sub(1)..(i + 2).min(l) {
                    if biaya[j] < f64::MAX && biaya[j] + rugi(lo + i, b) < baru[i] {
                        baru[i] = biaya[j] + rugi(lo + i, b);
                        asal[b][i] = j
                    }
                }
            }
            biaya = baru;
        }
        for akhir in mulai.saturating_sub(1)..(mulai + 2).min(l) {
            if biaya[akhir] < terbaik.0 {
                let (mut jalur, mut i) = (vec![0; n], akhir);
                for b in (0..n).rev() {
                    jalur[b] = lo + i;
                    i = asal[b][i]
                }
                terbaik = (biaya[akhir], jalur)
            }
        }
    }
    terbaik.1
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn semua_tekstur_bersambung_dengan_semua_variasi() {
        for t in TEKSTUR {
            for s in [8, 16, 24, 32] {
                let b = Bahan::prosedural(&[[93, 168, 69]], t, 1., s, 6, 4);
                // yang dipakai di garis batas: simpul, batu pinggir, dan bata yang lewat. Nilai tepat
                // di garis itu harus sama untuk semua variasi
                for v in 1..6 {
                    for i in 0..s * 4 {
                        let u = i as f64 / (s * 4) as f64;
                        for n in 2..6 {
                            let n_f = n as f64;
                            assert_eq!(
                                derau(0., u * n_f, (n, n), 0, 4),
                                derau(n_f, u * n_f, (n, n), v, 4)
                            );
                            assert_eq!(
                                derau(u * n_f, 0., (n, n), 0, 4),
                                derau(u * n_f, n_f, (n, n), v, 4)
                            );
                        }
                        for n in 3..6 {
                            let n_f = n as f64;
                            assert_eq!(batu(0., u * n_f, n, 0, 4).0, batu(n_f, u * n_f, n, v, 4).0);
                            assert_eq!(batu(u * n_f, 0., n, 0, 4).0, batu(u * n_f, n_f, n, v, 4).0);
                        }
                    }
                }
                if *t == "brick" {
                    // bata yang melewati garis batas berwarna sama di kedua ubin
                    for (i, j) in (0..36).map(|k| (k / 6, k % 6)) {
                        for y in (0..s).filter(|y| y * if s < 48 { 4 } else { 8 } / s % 2 == 1) {
                            let p = |v: usize, x: i32| b.isi[v][(y * s + x) as usize];
                            assert_eq!(p(i, s - 1), p(j, 0), "size={s} baris {y}");
                        }
                    }
                }
                // motif tidak menyentuh luar ubin dan tidak saling menimpa
                for m in &b.motif {
                    let mut ada = std::collections::BTreeSet::new();
                    for &(x, y, _) in m.iter().flat_map(|m| &m.titik) {
                        assert!((0..s).contains(&x) && (0..s).contains(&y));
                        assert!(ada.insert((x, y)));
                    }
                }
            }
        }
    }

    #[test]
    fn jahitan_menyambung_gambar_yang_putus() {
        let n = 16;
        // gradasi miring: putus di kedua arah
        let p: Vec<Rgb> = (0..n * n)
            .map(|i| [(i % n * 14) as u8, (i / n * 14) as u8, 80])
            .collect();
        assert!(putus(&p, n));
        let j = jahitan(&p, n);
        assert!(j.iter().all(|c| p.contains(c)), "tidak ada warna baru");
        let lompat = |p: &[Rgb]| {
            (0..n)
                .map(|i| beda(p[i * n], p[i * n + n - 1]) + beda(p[i], p[(n - 1) * n + i]))
                .sum::<f64>()
        };
        assert!(
            lompat(&j) * 20. < lompat(&p),
            "{} {}",
            lompat(&j),
            lompat(&p)
        );
    }

    #[test]
    fn tangga_menggeser_rona() {
        let t = tangga(&[[93, 168, 69]]);
        let terang: Vec<f64> = t[..5].iter().map(|c| ke_oklab(*c)[0]).collect();
        assert!(terang.windows(2).all(|w| w[0] + 0.03 < w[1]), "{terang:?}");
        assert_eq!(t[2], [93, 168, 69]);
        // hijau gelap condong ke biru, hijau terang ke kuning
        assert!(t[0][2] as f64 / t[0][1] as f64 > t[4][2] as f64 / t[4][1] as f64);
    }
}
