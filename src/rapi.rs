//! Perapian otomatis untuk lukisan tangan: titik lepas, siku di garis tipis, tangga tepi yang tidak
//! rata, dan nada tengah setipis satu piksel. Yang dicari sama dengan yang dikeluhkan `kritik`.
use crate::cahaya::sekitar;
use crate::kritik::kontur;
use crate::oklab::{self, Lab};
use crate::peta::tetangga;
use std::collections::BTreeMap;

type Piksel = [u8; 4];
const KOSONG: Piksel = [0; 4];

/// banyak piksel yang diubah per jenis
#[derive(Default, Debug)]
pub struct Hitungan {
    pub yatim: usize,
    pub siku: usize,
    pub gerigi: usize,
    pub pita: usize,
}

struct Kerja {
    px: Vec<Piksel>,
    w: usize,
    h: usize,
    lab: BTreeMap<Piksel, Lab>,
}

pub fn rapikan(cel: &[u8], w: usize, h: usize) -> (Vec<u8>, Hitungan) {
    let px: Vec<Piksel> = cel
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| if p[3] == 0 { KOSONG } else { *p })
        .collect();
    let lab: BTreeMap<Piksel, Lab> = px
        .iter()
        .filter(|p| p[3] > 0)
        .map(|p| (*p, oklab::dari_rgb([p[0], p[1], p[2]])))
        .collect();
    let mut n = Hitungan::default();
    // foto atau gambar bertepi halus bukan urusan alat ini
    if lab.is_empty() || lab.len() > 128 {
        return (cel.to_vec(), n);
    }
    let mut k = Kerja { px, w, h, lab };
    n.yatim = k.yatim();
    n.siku = k.siku();
    n.gerigi = k.gerigi();
    n.pita = k.pita();
    n.yatim += k.yatim();
    (k.px.concat(), n)
}

impl Kerja {
    /// warna terbanyak di sekitar piksel, tanpa menghitung `bukan`
    fn terbanyak(&self, i: usize, bukan: Piksel, kosong: bool) -> Option<Piksel> {
        let mut s: BTreeMap<Piksel, usize> = BTreeMap::new();
        for j in tetangga(i, self.w, self.h).chain(sekitar(i, self.w, self.h)) {
            let p = self.px[j];
            if p != bukan && (kosong || p[3] > 0) {
                *s.entry(p).or_default() += 1
            }
        }
        s.into_iter().max_by_key(|(p, n)| (*n, *p)).map(|s| s.0)
    }

    fn yatim(&mut self) -> usize {
        let mut ganti = vec![];
        for (i, p) in self.px.iter().enumerate().filter(|(_, p)| p[3] > 0) {
            let a = self.lab[p];
            let mirip = |j: usize| {
                let q = self.px[j];
                q[3] > 0 && (q == *p || oklab::jarak(a, self.lab[&q]) < 0.08)
            };
            if sekitar(i, self.w, self.h).any(mirip) {
                continue;
            }
            let isi: Vec<Lab> = sekitar(i, self.w, self.h)
                .filter_map(|j| self.lab.get(&self.px[j]).copied())
                .collect();
            if isi.is_empty() {
                ganti.push((i, KOSONG));
                continue;
            }
            // ujung bentuk yang setipis satu piksel dibiarkan, begitu juga kilau mata
            let terkurung = tetangga(i, self.w, self.h).all(|j| self.px[j][3] > 0);
            let rata = isi.iter().map(|l| l[0]).sum::<f64>() / isi.len() as f64;
            if terkurung
                && a[0] - rata < 0.42
                && let Some(c) = self.terbanyak(i, *p, false)
            {
                ganti.push((i, c))
            }
        }
        ganti.iter().for_each(|(i, c)| self.px[*i] = *c);
        ganti.len()
    }

    /// Garis setebal satu piksel yang berbelok lewat siku: piksel sudutnya dibuang.
    fn siku(&mut self) -> usize {
        let (w, h) = (self.w as i64, self.h as i64);
        let mut n = 0;
        for i in 0..self.px.len() {
            let p = self.px[i];
            if p[3] == 0 {
                continue;
            }
            let (x, y) = (i as i64 % w, i as i64 / w);
            let sama = |dx: i64, dy: i64| {
                let (x, y) = (x + dx, y + dy);
                x >= 0 && y >= 0 && x < w && y < h && self.px[(y * w + x) as usize] == p
            };
            let Some((dx, dy)) = [(1, 1), (1, -1), (-1, 1), (-1, -1)]
                .into_iter()
                .find(|(dx, dy)| sama(*dx, 0) && sama(0, *dy))
            else {
                continue;
            };
            // seberangnya harus bukan garis, dan kedua lengannya benar-benar garis tipis
            if sama(-dx, 0) || sama(0, -dy) || sama(dx, dy) || sama(-dx, -dy) {
                continue;
            }
            let lengan = (-1..=1).any(|k| sama(2 * dx, k)) || sama(dx, -dy);
            let lengan2 = (-1..=1).any(|k| sama(k, 2 * dy)) || sama(-dx, dy);
            // sudut kotak yang disengaja: kedua lengannya lurus dan panjang
            let kotak = (1..=3).all(|k| sama(k * dx, 0)) && (1..=3).all(|k| sama(0, k * dy));
            if !(lengan && lengan2) || kotak {
                continue;
            }
            let luar = [(-dx, 0), (0, -dy)].iter().any(|(a, b)| {
                let (x, y) = (x + a, y + b);
                x < 0 || y < 0 || x >= w || y >= h || self.px[(y * w + x) as usize][3] == 0
            });
            let c = if luar {
                Some(KOSONG)
            } else {
                self.terbanyak(i, p, false)
            };
            if let Some(c) = c {
                self.px[i] = c;
                n += 1
            }
        }
        n
    }

    fn gerigi(&mut self) -> usize {
        let mut n = self.ratakan(None);
        let mut luas: BTreeMap<Piksel, usize> = BTreeMap::new();
        self.px
            .iter()
            .filter(|p| p[3] > 0)
            .for_each(|p| *luas.entry(*p).or_default() += 1);
        for (c, l) in luas {
            if l >= 16 {
                n += self.ratakan(Some(c))
            }
        }
        n
    }

    /// Ratakan anak tangga yang panjangnya berselang-seling (3,1,3,1). Jumlah piksel dan kedua
    /// ujungnya tetap. None = siluet, Some = daerah satu warna.
    fn ratakan(&mut self, warna: Option<Piksel>) -> usize {
        let isi: Vec<bool> = self
            .px
            .iter()
            .map(|p| warna.map_or(p[3] > 0, |c| *p == c))
            .collect();
        let langkah = [(1i64, 0i64), (0, 1), (-1, 0), (0, -1)];
        let mut ganti: BTreeMap<usize, bool> = BTreeMap::new();
        for l in kontur(self.w, self.h, &isi) {
            let n = l.len();
            if n < 7 {
                continue;
            }
            let mut i = 0;
            while i < n {
                let r = |k: usize| l[(i + k) % n];
                // sepanjang apa tangganya: arahnya berselang-seling dan naiknya selalu satu
                let mut m = 0;
                while m + 2 < n.min(40)
                    && r(m + 1).1 == 1
                    && r(m + 1).0 == r(1).0
                    && r(m + 2).0 == r(0).0
                {
                    m += 2
                }
                let t: Vec<i64> = (0..=m).step_by(2).map(|k| r(k).1 as i64).collect();
                // potongan terpanjang dari awal yang benar-benar berselang-seling
                let mut p = 1;
                while p < t.len()
                    && (t[p] - t[p - 1]).abs() >= if p < 2 { 1 } else { 2 }
                    && (p < 2 || (t[p] - t[p - 1]) * (t[p - 1] - t[p - 2]) < 0)
                {
                    p += 1
                }
                if p < 4 || (t[1] - t[0]).abs() < 2 {
                    i += 1;
                    continue;
                }
                let jumlah: i64 = t[..p].iter().sum();
                let (dx, dy) = langkah[r(0).0 as usize];
                let (nx, ny) = langkah[r(1).0 as usize];
                let (x0, y0) = (r(0).2 as i64, r(0).3 as i64);
                // ketinggian tangga di tiap kolom, lama dan baru
                let (mut lama, mut baru) = (vec![], vec![]);
                for k in 0..p as i64 {
                    lama.extend(std::iter::repeat_n(k, t[k as usize] as usize));
                    let q = p as i64;
                    let batas = |k: i64| (jumlah * k + q / 2) / q;
                    baru.extend(std::iter::repeat_n(k, (batas(k + 1) - batas(k)) as usize));
                }
                // isi ada di kanan arah jalan
                let kanan = (-dy, dx);
                let masuk = kanan.0 * nx + kanan.1 * ny > 0;
                for (s, (a, b)) in lama.iter().zip(&baru).enumerate() {
                    for k in *a.min(b)..*a.max(b) {
                        // sudut kiri atas kotak di antara dua ketinggian
                        let px = 2 * x0 + (2 * s as i64 + 1) * dx + (2 * k + 1) * nx;
                        let py = 2 * y0 + (2 * s as i64 + 1) * dy + (2 * k + 1) * ny;
                        let (x, y) = (px.div_euclid(2), py.div_euclid(2));
                        if x >= 0 && y >= 0 && x < self.w as i64 && y < self.h as i64 {
                            // belok ke arah isi berarti tangga yang lebih cepat turun membuang isi
                            let tambah = (b < a) == masuk;
                            ganti.insert(y as usize * self.w + x as usize, tambah);
                        }
                    }
                }
                i += 2 * p - 1;
            }
        }
        let mut n = 0;
        for (i, tambah) in ganti {
            if isi[i] == tambah {
                continue;
            }
            let asal = self.px[i];
            let baru = match (tambah, warna) {
                (true, Some(c)) if asal[3] > 0 => Some(c),
                // daerah warna tidak boleh mengubah siluet
                (true, Some(_)) => None,
                (true, None) => self.terbanyak(i, KOSONG, false),
                (false, None) => Some(KOSONG),
                (false, Some(c)) => self.terbanyak(i, c, false),
            };
            if let Some(b) = baru.filter(|b| *b != asal) {
                self.px[i] = b;
                n += 1
            }
        }
        n
    }

    /// Nada tengah yang hanya garis satu piksel di antara nada gelap dan terang dilebarkan ke
    /// sisi gelap.
    fn pita(&mut self) -> usize {
        let (w, h) = (self.w, self.h);
        let asal = self.px.clone();
        let mut apit: BTreeMap<(Piksel, Piksel, Piksel), (usize, usize)> = BTreeMap::new();
        let mut banyak: BTreeMap<Piksel, usize> = BTreeMap::new();
        for i in 0..asal.len() {
            let p = asal[i];
            if p[3] == 0 {
                continue;
            }
            *banyak.entry(p).or_default() += 1;
            let (x, y) = (i % w, i / w);
            if x == 0 || y == 0 || x + 1 == w || y + 1 == h {
                continue;
            }
            for (a, b) in [(i - 1, i + 1), (i - w, i + w)] {
                let (a, b) = (asal[a], asal[b]);
                let (Some(la), Some(lb)) = (self.lab.get(&a), self.lab.get(&b)) else {
                    continue;
                };
                let (g, t) = if la[0] < lb[0] { (a, b) } else { (b, a) };
                let (lg, lp, lt) = (self.lab[&g], self.lab[&p], self.lab[&t]);
                let serumpun = oklab::jarak(lg, lp) < 0.25 && oklab::jarak(lp, lt) < 0.25;
                if lg[0] < lp[0] - 0.02 && lp[0] < lt[0] - 0.02 && serumpun {
                    let e = apit.entry((p, g, t)).or_default();
                    e.0 += 1;
                    let serong = [i - w - 1, i - w + 1, i + w - 1, i + w + 1];
                    e.1 += serong.iter().any(|j| asal[*j] == p) as usize;
                    break;
                }
            }
        }
        let mut n = 0;
        for ((p, g, _), (tipis, miring)) in apit {
            let b = banyak[&p];
            if b < 12 || tipis * 10 < b * 6 || miring < 8 || miring * 4 < b {
                continue;
            }
            for i in 0..asal.len() {
                if asal[i] == g
                    && self.px[i] == g
                    && tetangga(i, w, h).any(|j| asal[j] == p)
                    // jangan menghabiskan nada gelapnya
                    && tetangga(i, w, h).any(|j| asal[j] == g)
                {
                    self.px[i] = p;
                    n += 1
                }
            }
        }
        n
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    fn gambar(baris: &[&str]) -> (Vec<u8>, usize, usize) {
        let px = baris.iter().flat_map(|b| {
            b.bytes().flat_map(|c| match c {
                b'#' => [40, 30, 60, 255],
                b'o' => [200, 80, 80, 255],
                b'+' => [90, 200, 90, 255],
                _ => [0; 4],
            })
        });
        (px.collect(), baris[0].len(), baris.len())
    }
    fn teks(px: &[u8], w: usize) -> Vec<String> {
        px.chunks(w * 4)
            .map(|b| {
                b.as_chunks::<4>()
                    .0
                    .iter()
                    .map(|p| match (p[3], p[0]) {
                        (0, _) => '.',
                        (_, 40) => '#',
                        (_, 200) => 'o',
                        _ => '+',
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn titik_lepas_dan_siku_dibuang() {
        let (a, w, h) = gambar(&[
            "..........",
            ".ooooo..+.",
            ".oo+oo....",
            ".ooooo....",
            "..........",
            "###.......",
            "..##......",
            "...###....",
            "..........",
        ]);
        let (b, n) = rapikan(&a, w, h);
        let t = teks(&b, w);
        assert_eq!(
            (n.yatim, t[2].as_str(), t[1].as_str()),
            (2, ".ooooo....", ".ooooo....")
        );
        // tiap langkah garis sekarang lewat sudut, tidak lewat siku
        assert!(n.siku >= 1, "{t:?}");
        let (c, n) = rapikan(&b, w, h);
        assert!(c == b, "sekali cukup: {n:?} {:?}", teks(&c, w));
    }

    #[test]
    fn tangga_tidak_rata_jadi_rata() {
        // tepi atas naik dengan anak tangga 4,1,4,1,4,1
        let (w, h) = (18, 10);
        let mut a = vec![0u8; w * h * 4];
        let tinggi: Vec<usize> = [4, 1, 4, 1, 4, 1]
            .iter()
            .enumerate()
            .flat_map(|(i, n)| vec![8 - i; *n])
            .collect();
        for (x, y0) in tinggi.iter().enumerate() {
            for y in *y0..h {
                a[(y * w + x + 1) * 4..][..4].copy_from_slice(&[200, 80, 80, 255])
            }
        }
        let (b, n) = rapikan(&a, w, h);
        assert!(n.gerigi > 0);
        let puncak: Vec<usize> = (1..16)
            .map(|x| (0..h).find(|y| b[(y * w + x) * 4 + 3] > 0).unwrap())
            .collect();
        let mut lari = vec![1];
        puncak.windows(2).for_each(|p| {
            if p[0] == p[1] {
                *lari.last_mut().unwrap() += 1
            } else {
                lari.push(1)
            }
        });
        let (lo, hi) = (lari.iter().min().unwrap(), lari.iter().max().unwrap());
        assert!(hi - lo <= 1, "{lari:?}");
    }
}
