//! Bahan untuk layer gambar: rumput, bulu, batu, kayu, dan lain-lain, sebagai sapuan kuas atau
//! isian daerah. Yang dihitung di sini hanya nada (-2 sampai 2) tiap piksel; warnanya dari tangga
//! warna yang sama dengan `shade=`, jadi keduanya bisa ditumpuk.
//!
//! Pola mengikuti arah sapuan dan arah cahaya. Letaknya diacak dari nomor petak di sepanjang
//! sapuan, jadi sapuan yang sama selalu memberi hasil yang sama dan bagian yang sudah dilukis
//! tidak berubah saat sapuan diteruskan.
use crate::cahaya::{Palet, Rgb, Tangga, sekitar, tangga};
use crate::peta::tetangga;
use crate::ubin::bahan::acak;
use std::collections::BTreeMap;

pub const BAHAN: &[&str] = &[
    "grass", "fur", "stone", "wood", "metal", "cloth", "leaves", "water", "sand", "scales", "brick",
];
type Titik = (f64, f64);

/// di mana pola ditaruh
pub enum Tempat<'a> {
    /// daerah tertentu, tidak pernah keluar darinya
    Daerah(&'a [bool]),
    /// sapuan kuas; ujung rumput dan bulu boleh keluar sedikit
    Sapuan(&'a [Titik], f64),
}

pub struct Pola<'a> {
    pub bahan: &'a str,
    /// arah pola di `Daerah`, derajat searah jarum jam dari kanan
    pub sudut: Option<f64>,
    pub skala: f64,
    pub benih: u64,
    pub cahaya: (f64, f64),
}

struct Bidang {
    w: usize,
    h: usize,
    nada: Vec<Option<i8>>,
    /// piksel yang boleh diisi
    boleh: Vec<bool>,
    /// koordinat (sepanjang, melintang) dan arah tiap piksel
    st: Vec<Option<(Titik, Titik)>>,
    k: f64,
    /// setengah lebar sapuan; None untuk daerah
    tepi: Option<f64>,
    /// rentang sepanjang dan melintang
    rentang: [f64; 4],
    jalur: Vec<Titik>,
    /// sumbu untuk daerah
    asal: Titik,
    sumbu: Titik,
    benih: u64,
    cahaya: (f64, f64),
}

fn titik(a: Titik, b: Titik) -> f64 {
    a.0 * b.0 + a.1 * b.1
}
fn satuan(a: Titik) -> Titik {
    let p = a.0.hypot(a.1);
    if p < 1e-9 {
        (1., 0.)
    } else {
        (a.0 / p, a.1 / p)
    }
}
fn lembut(x: f64, a: i32, benih: u64) -> f64 {
    let (i, t) = (x.floor(), x - x.floor());
    let t = t * t * (3. - 2. * t);
    acak(i as i32, a, 71, benih) * (1. - t) + acak(i as i32 + 1, a, 71, benih) * t
}

/// derau halus dua arah, 0 sampai 1
fn derau(x: f64, y: f64, a: i32, benih: u64) -> f64 {
    let (j, t) = (y.floor(), y - y.floor());
    let t = t * t * (3. - 2. * t);
    let baris = |j: f64| lembut(x, a + 1000 * j as i32, benih);
    baris(j) * (1. - t) + baris(j + 1.) * t
}

/// Sapuan dirapikan dulu: titik yang terlalu rapat dibuang dan belokannya dihaluskan.
fn rapat(p: &[Titik]) -> Vec<Titik> {
    let mut o: Vec<Titik> = vec![];
    for q in p {
        if o.last().is_none_or(|l| (l.0 - q.0).hypot(l.1 - q.1) >= 1.5) {
            o.push(*q)
        }
    }
    if let (Some(q), true) = (p.last(), o.len() == 1) {
        // sapuan sangat pendek tetap punya arah
        let a = o[0];
        let d = if (q.0 - a.0).hypot(q.1 - a.1) > 0.1 {
            satuan((q.0 - a.0, q.1 - a.1))
        } else {
            (1., 0.)
        };
        o.push((a.0 + d.0, a.1 + d.1))
    }
    let lama = o.clone();
    for i in 2..lama.len().saturating_sub(2) {
        let n = |f: fn(&Titik) -> f64| lama[i - 2..=i + 2].iter().map(f).sum::<f64>() / 5.;
        o[i] = (n(|q| q.0), n(|q| q.1))
    }
    o
}

impl Bidang {
    fn baru(t: &Tempat, p: &Pola, w: usize, h: usize) -> Bidang {
        let mut b = Bidang {
            w,
            h,
            nada: vec![None; w * h],
            boleh: vec![true; w * h],
            st: vec![None; w * h],
            k: p.skala,
            tepi: None,
            rentang: [f64::MAX, f64::MIN, f64::MAX, f64::MIN],
            jalur: vec![],
            asal: (0., 0.),
            sumbu: (1., 0.),
            benih: p.benih,
            cahaya: p.cahaya,
        };
        match t {
            Tempat::Daerah(d) => {
                let bawaan = match p.bahan {
                    "wood" | "cloth" | "fur" | "scales" => 90.,
                    "metal" => 60.,
                    _ => 0.,
                };
                let r = p.sudut.unwrap_or(bawaan).to_radians();
                // dibulatkan supaya sudut tegak tidak meninggalkan sisa kecil
                let bulat = |x: f64| (x * 1e6).round() / 1e6;
                b.sumbu = (bulat(r.cos()), bulat(r.sin()));
                b.boleh = d.to_vec();
                let isi = || (0..w * h).filter(|i| d[*i]);
                b.asal = (
                    isi().map(|i| i % w).min().unwrap_or(0) as f64,
                    isi().map(|i| i / w).min().unwrap_or(0) as f64,
                );
                for i in isi() {
                    let q = (
                        (i % w) as f64 + 0.5 - b.asal.0,
                        (i / w) as f64 + 0.5 - b.asal.1,
                    );
                    let n = (-b.sumbu.1, b.sumbu.0);
                    b.st[i] = Some(((titik(q, b.sumbu), titik(q, n)), b.sumbu));
                    b.nada[i] = Some(0)
                }
            }
            Tempat::Sapuan(j, lebar) => {
                b.jalur = rapat(j);
                let r = lebar / 2.;
                b.tepi = Some(r);
                let mut awal = 0.;
                let mut dekat = vec![f64::MAX; w * h];
                for s in b.jalur.windows(2) {
                    let (a, c) = (s[0], s[1]);
                    let (p, d) = ((c.0 - a.0).hypot(c.1 - a.1), satuan((c.0 - a.0, c.1 - a.1)));
                    let jepit = |v: f64, m: usize| v.clamp(0., m as f64) as usize;
                    for y in jepit(a.1.min(c.1) - r - 1., h)..jepit(a.1.max(c.1) + r + 2., h) {
                        for x in jepit(a.0.min(c.0) - r - 1., w)..jepit(a.0.max(c.0) + r + 2., w) {
                            let q = (x as f64 + 0.5 - a.0, y as f64 + 0.5 - a.1);
                            let u = titik(q, d);
                            let v = u.clamp(0., p);
                            let jarak = (q.0 - d.0 * v).hypot(q.1 - d.1 * v);
                            let i = y * w + x;
                            if jarak <= r && jarak < dekat[i] - 1e-9 {
                                dekat[i] = jarak;
                                let t = titik(q, (-d.1, d.0));
                                b.st[i] = Some(((awal + u, t), d));
                                b.nada[i] = Some(0)
                            }
                        }
                    }
                    awal += p
                }
            }
        }
        // hanya rumput, bulu, dan daun yang ujungnya boleh lewat dari kuas
        if b.tepi.is_some() && !matches!(p.bahan, "grass" | "fur" | "leaves") {
            b.boleh = b.st.iter().map(Option::is_some).collect()
        }
        for ((s, t), _) in b.st.iter().flatten() {
            let r = &mut b.rentang;
            *r = [r[0].min(*s), r[1].max(*s), r[2].min(*t), r[3].max(*t)]
        }
        b
    }

    /// titik gambar dan arah di koordinat (sepanjang, melintang)
    fn di(&self, s: f64, t: f64) -> (Titik, Titik) {
        if self.tepi.is_none() {
            let d = self.sumbu;
            return (
                (
                    self.asal.0 + d.0 * s - d.1 * t,
                    self.asal.1 + d.1 * s + d.0 * t,
                ),
                d,
            );
        }
        let mut sisa = s;
        let n = self.jalur.len();
        for (i, q) in self.jalur.windows(2).enumerate() {
            let p = (q[1].0 - q[0].0).hypot(q[1].1 - q[0].1);
            if sisa <= p || i + 2 == n {
                let d = satuan((q[1].0 - q[0].0, q[1].1 - q[0].1));
                return (
                    (q[0].0 + d.0 * sisa - d.1 * t, q[0].1 + d.1 * sisa + d.0 * t),
                    d,
                );
            }
            sisa -= p
        }
        ((0., 0.), (1., 0.))
    }

    /// Cap kecil di sekitar titik: `f(sepanjang, melintang)` memberi nadanya. Cap yang titiknya
    /// jatuh di luar daerah tetap boleh masuk, tapi tidak pernah keluar dari `boleh`.
    fn cap(&mut self, di: Titik, d: Titik, jari: f64, f: impl Fn(f64, f64) -> Option<i8>) {
        let (x0, y0) = ((di.0 - jari).floor().max(0.), (di.1 - jari).floor().max(0.));
        let (x1, y1) = (
            (di.0 + jari).ceil().clamp(0., self.w as f64) as usize,
            (di.1 + jari).ceil().clamp(0., self.h as f64) as usize,
        );
        for y in y0 as usize..y1 {
            for x in x0 as usize..x1 {
                let i = y * self.w + x;
                let q = (x as f64 + 0.5 - di.0, y as f64 + 0.5 - di.1);
                if self.boleh[i]
                    && let Some(n) = f(titik(q, d), titik(q, (-d.1, d.0)))
                {
                    self.nada[i] = Some(n)
                }
            }
        }
    }

    /// petak acak sepanjang `a` dan selebar `b`: (nomor petak, titik, arah)
    fn petak(&self, a: f64, b: f64, goyang: f64) -> Vec<(i32, i32, Titik, Titik)> {
        let r = self.rentang;
        let mut o = vec![];
        if r[0] > r[1] {
            return o;
        }
        for i in (r[0] / a).floor() as i32 - 1..=(r[1] / a).ceil() as i32 {
            for j in (r[2] / b).floor() as i32 - 1..=(r[3] / b).ceil() as i32 {
                let g = |k| (acak(i, j, k, self.benih) - 0.5) * goyang;
                // baris ganjil bergeser setengah petak supaya tidak berjajar
                let s = (i as f64 + 0.5 + 0.5 * (j.rem_euclid(2)) as f64 + g(1)) * a;
                let t = (j as f64 + 0.5 + g(2)) * b;
                if self.tepi.is_some_and(|r| t.abs() > r) || (self.tepi.is_some() && s < r[0]) {
                    continue;
                }
                if self.tepi.is_some() && s > r[1] {
                    continue;
                }
                let (p, d) = self.di(s, t);
                o.push((i, j, p, d))
            }
        }
        o
    }

    /// cahaya datang dari sisi melintang positif?
    fn sisi_terang(&self, d: Titik) -> f64 {
        let v = titik((-d.1, d.0), self.cahaya);
        if v >= 0. { 1. } else { -1. }
    }

    /// Kepingan (bata, batu, sisik): celah gelap, tepi terang di arah cahaya, tepi gelap di
    /// seberangnya. `id` None = celah.
    fn keping(&mut self, id: impl Fn(f64, f64) -> Option<(i32, i32)>, gelap: bool, celah: i8) {
        let n: Vec<Option<Option<(i32, i32)>>> = self
            .st
            .iter()
            .map(|q| q.map(|q| id(q.0.0, q.0.1)))
            .collect();
        let (w, h) = (self.w as i64, self.h as i64);
        let (lx, ly) = self.cahaya;
        let m = lx.abs().max(ly.abs()).max(0.01);
        let arah = [((lx / m).round() as i64, 0), (0, (ly / m).round() as i64)];
        for i in 0..n.len() {
            let Some(k) = n[i] else { continue };
            let Some(k) = k else {
                self.nada[i] = Some(celah);
                continue;
            };
            let (x, y) = (i as i64 % w, i as i64 / w);
            // None: di luar daerah, bukan tepi keping
            let beda = |dx: i64, dy: i64| {
                let (x, y) = (x + dx, y + dy);
                (dx, dy) != (0, 0)
                    && x >= 0
                    && y >= 0
                    && x < w
                    && y < h
                    && n[(y * w + x) as usize].is_some_and(|m| m != Some(k))
            };
            let tua = match (acak(k.0, k.1, 5, self.benih) * 100.) as i32 {
                0..18 if celah < -1 => -1,
                _ => 0,
            };
            let terang = arah.iter().any(|a| beda(a.0, a.1));
            let teduh = gelap && arah.iter().any(|a| beda(-a.0, -a.1));
            self.nada[i] = Some(match (terang, teduh) {
                (true, false) => tua + 1,
                (false, true) => -1,
                _ => tua,
            })
        }
    }

    fn bata(&mut self) {
        let (p, l) = ((8. * self.k).round().max(5.), (4. * self.k).round().max(3.));
        let tengah = self.tepi.unwrap_or(0.);
        self.keping(
            move |s, t| {
                let t = t + tengah;
                let b = (t / l).floor();
                let s = s + if b.rem_euclid(2.) == 1. {
                    (p / 2.).floor()
                } else {
                    0.
                };
                let k = (s / p).floor();
                let celah = t.rem_euclid(l) >= l - 1. || s.rem_euclid(p) >= p - 1.;
                (!celah).then_some((k as i32, b as i32))
            },
            l >= 6.,
            if l >= 4. { -2 } else { -1 },
        );
    }

    fn batu(&mut self) {
        let (p, benih) = (6.5 * self.k, self.benih);
        self.keping(
            move |s, t| {
                // batu di tembok lebih lebar daripada tinggi
                let (x, y) = (s / p / 1.25, t / p);
                let (ci, cj) = (x.floor() as i32, y.floor() as i32);
                let mut dekat = [(f64::MAX, (0, 0)); 2];
                for j in cj - 2..=cj + 2 {
                    for i in ci - 2..=ci + 2 {
                        let a = i as f64 + 0.5 + 0.75 * (acak(i, j, 1, benih) - 0.5);
                        let b = j as f64 + 0.5 + 0.75 * (acak(i, j, 2, benih) - 0.5);
                        let d = ((a - x) * 1.25).hypot(b - y);
                        if d < dekat[0].0 {
                            dekat = [(d, (i, j)), dekat[0]]
                        } else if d < dekat[1].0 {
                            dekat[1] = (d, (i, j))
                        }
                    }
                }
                ((dekat[1].0 - dekat[0].0) * p >= 1.15).then_some(dekat[0].1)
            },
            p >= 6.,
            if p >= 5. { -2 } else { -1 },
        );
    }

    fn sisik(&mut self) {
        // tiap sisik berujung setengah lingkaran yang menutupi pangkal baris sesudahnya
        let (p, r) = (
            (3.6 * self.k).round().max(3.),
            (3. * self.k).round().max(2.),
        );
        for i in 0..self.st.len() {
            let Some(((s, t), d)) = self.st[i] else {
                continue;
            };
            let baris = (s / p).floor();
            let sisik = (0..=2).rev().find_map(|n| {
                let b = baris - n as f64;
                let t = t + if b.rem_euclid(2.) == 1. { r } else { 0. };
                let c = t - (t / (2. * r)).floor() * 2. * r - r;
                let ujung = p + (1. - (c / r).powi(2)).max(0.).sqrt() * r;
                let a = s - b * p;
                (a <= ujung).then_some((a, c, ujung))
            });
            let Some((a, c, ujung)) = sisik else { continue };
            // arah permukaan: menunduk di ujung, miring di kedua sisinya
            let (a, c, sisa) = ((a - p) / r, c / r, ujung - a);
            let v = titik((d.0 * a - d.1 * c, d.1 * a + d.0 * c), self.cahaya);
            self.nada[i] = Some(match sisa {
                q if q < 1. => {
                    if v > 0.1 {
                        -1
                    } else {
                        -2
                    }
                }
                _ if v > 0.3 => 1,
                _ => 0,
            })
        }
    }

    fn kayu(&mut self) {
        let (k, benih) = (self.k, self.benih);
        let (p, l) = (11. * k, 2.6 * k.max(0.9));
        for (i, j, di, d) in self.petak(p, l, 0.5) {
            let r = acak(i, j, 3, benih);
            if r < 0.22 {
                continue;
            }
            let panjang = p * (0.35 + 0.4 * acak(i, j, 4, benih));
            let (terang, tebal) = (self.sisi_terang(d), 0.5 * (d.0.abs() + d.1.abs()).min(1.3));
            let goyang = acak(i, j, 6, benih) * 6.;
            self.cap(di, d, panjang + 2., |a, b| {
                let b = b - (0.55 * (a * 0.35 + goyang).sin()).round();
                if a.abs() > panjang {
                    None
                } else if b.abs() <= tebal {
                    Some(if r > 0.86 { -2 } else { -1 })
                } else if r > 0.6 && (b + terang).abs() <= tebal && a.abs() < panjang * 0.7 {
                    // sisi alur yang menghadap cahaya ada di seberang alurnya
                    Some(1)
                } else {
                    None
                }
            });
        }
        // mata kayu, jarang dan hanya di papan yang cukup lebar
        if self.rentang[3] - self.rentang[2] >= 9. {
            for (i, j, di, d) in self.petak(26. * k, 13. * k, 0.5) {
                if acak(i, j, 9, benih) < 0.55 {
                    continue;
                }
                let r = 1.9 * k.max(0.9);
                self.cap(di, d, r * 2.2 + 1., |a, b| {
                    let q = (a / 1.5).hypot(b) / r;
                    match q {
                        q if q < 0.45 => Some(-2),
                        q if q < 0.8 => Some(0),
                        q if q < 1.15 => Some(-1),
                        q if q < 1.6 => Some(0),
                        _ => None,
                    }
                });
            }
        }
    }

    fn logam(&mut self) {
        let (k, benih, tepi) = (self.k, self.benih, self.tepi);
        for i in 0..self.st.len() {
            let Some(((s, t), d)) = self.st[i] else {
                continue;
            };
            let terang = self.sisi_terang(d);
            let nada = if let Some(r) = tepi {
                // batang: kilau tajam di sisi terang, pantulan tipis di sisi gelap
                match t * terang / r.max(0.5) {
                    v if v > 0.72 => 0,
                    v if v > 0.3 => 2,
                    v if v > -0.15 => 0,
                    v if v > -0.72 => -1,
                    _ => -2,
                }
            } else {
                // pelat: pita pantulan miring yang lebarnya tidak seragam
                let v = (t / (15. * k)) + 0.25 * (lembut(s / (40. * k), 3, benih) - 0.5);
                let (n, f) = (v.floor() as i32, v.rem_euclid(1.));
                let a = 0.12 + 0.25 * acak(n, 0, 1, benih);
                let b = a + 0.2 + 0.16 * acak(n, 0, 2, benih);
                match f {
                    f if f >= a && f < b => 1,
                    f if f >= b + 0.09 && f < b + 0.19 => 1,
                    f if f >= b + 0.34 && f < b + 0.5 => -1,
                    _ => 0,
                }
            };
            self.nada[i] = Some(nada)
        }
    }

    fn kain(&mut self) {
        let (k, benih) = (self.k, self.benih);
        for i in 0..self.st.len() {
            let Some(((s, t), d)) = self.st[i] else {
                continue;
            };
            // lipatan bergeser dan menipis perlahan di sepanjang kain
            let geser = 1.1 * (lembut(s / (11. * k), 1, benih) - 0.5)
                + 0.9 * (lembut(t / (9. * k) + 7., 2, benih) - 0.5);
            let v = t / (7.5 * k) + geser;
            let n = v.floor() as i32;
            let kuat = 0.45 + 0.75 * lembut(s / (9. * k) + n as f64 * 3.7, n, benih);
            let a = (v * std::f64::consts::TAU).sin() * kuat;
            let b = (v * std::f64::consts::TAU).cos() * kuat * self.sisi_terang(d);
            let v = 0.8 * b + 0.6 * a;
            self.nada[i] = Some(match v {
                v if v > 0.58 => 1,
                v if v > -0.42 => 0,
                v if v > -0.95 => -1,
                _ => -2,
            })
        }
    }

    fn air(&mut self) {
        let (k, benih) = (self.k, self.benih);
        for (i, j, di, d) in self.petak(10. * k, 3.2 * k.max(0.95), 0.55) {
            let r = acak(i, j, 3, benih);
            if r < 0.28 {
                continue;
            }
            let panjang = (2. + 2.6 * acak(i, j, 4, benih)) * k;
            let kilau = r > 0.86;
            self.cap(di, d, panjang + 2., |a, b| {
                // riak sedikit melengkung, ujungnya turun satu piksel
                let b = (b - (a / panjang).powi(2) * 1.1).round();
                match b as i32 {
                    0 if a.abs() <= panjang => Some(if kilau && a.abs() < panjang * 0.55 {
                        2
                    } else {
                        1
                    }),
                    1 if a.abs() <= panjang * 0.7 => Some(-1),
                    _ => None,
                }
            });
        }
    }

    fn pasir(&mut self) {
        let (k, benih) = (self.k, self.benih);
        for (i, j, di, d) in self.petak(6.5 * k, 3.4 * k, 0.8) {
            let r = acak(i, j, 3, benih);
            if r < 0.35 {
                continue;
            }
            // gundukan kecil: punggung terang, kaki gelap
            let panjang = (1. + 2.2 * acak(i, j, 4, benih)) * k;
            self.cap(di, d, panjang + 2., |a, b| {
                let c = (b + (a / panjang).powi(2) * 0.9).round() as i32;
                match c {
                    0 if a.abs() <= panjang && r > 0.55 => Some(1),
                    1 if a.abs() <= panjang && (r > 0.8 || r <= 0.55) => Some(-1),
                    _ => None,
                }
            });
        }
    }

    fn rumput(&mut self) {
        let (k, benih) = (self.k, self.benih);
        for i in 0..self.st.len() {
            let Some(((s, t), _)) = self.st[i] else {
                continue;
            };
            // bercak teduh yang lebar di antara rumpun
            let v = derau(s / (7. * k), t / (3.6 * k), 1, benih);
            self.nada[i] = Some(if v < 0.3 { -1 } else { 0 })
        }
        let mut rumpun = self.petak(6.2 * k, 3.8 * k, 0.75);
        // rumpun di depan (lebih bawah) menutupi yang di belakang
        rumpun.sort_by(|a, b| a.2.1.total_cmp(&b.2.1).then(a.0.cmp(&b.0)));
        for (i, j, di, d) in rumpun {
            if acak(i, j, 3, benih) < 0.3 {
                continue;
            }
            // rumput selalu tumbuh ke atas, condong ke arah sapuan
            let condong = if self.tepi.is_some() { 0.35 * d.0 } else { 0. };
            let tinggi = (3. + 2. * acak(i, j, 4, benih)) * k;
            let helai = if k < 0.9 { 2 } else { 3 };
            for n in 0..helai {
                let g = n as f64 - (helai - 1) as f64 / 2.;
                let akar = ((di.0 + g * 1.05 * k.max(1.)).floor() + 0.5, di.1);
                let miring = condong + g * 0.3 + 0.25 * (acak(i, j, 10 + n, benih) - 0.5);
                let t = tinggi * (1. - 0.28 * g.abs());
                // helai di sisi cahaya terang, di seberangnya gelap
                let sisi = g * self.cahaya.0.signum();
                let nada = if sisi > 0. || g == 0. { 1 } else { -1 };
                self.cap(akar, (0., -1.), t + 2.5, |a, b| {
                    if !(-0.5..t).contains(&a) {
                        return None;
                    }
                    let x = (miring * a * (a / t).max(0.3)).round();
                    if (b - x).abs() >= 0.5 {
                        return None;
                    }
                    Some({
                        if a < t * 0.3 {
                            -1
                        } else if nada > 0 && a > t - 1.6 && g == 0. {
                            2
                        } else {
                            nada
                        }
                    })
                });
            }
        }
    }

    fn bulu(&mut self) {
        let (k, benih) = (self.k, self.benih);
        let mut j = self.petak(4.2 * k, 3.1 * k.max(0.9), 0.5);
        // rumpun di hulu menutupi pangkal rumpun di hilir
        j.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        for (i, j, di, d) in j {
            let p = (6.5 + 2.5 * acak(i, j, 3, benih)) * k;
            let l = 1.9 * k.max(0.9);
            let lengkung = 2.2 * (acak(i, j, 5, benih) - 0.5);
            let (terang, warna) = (self.sisi_terang(d), acak(i, j, 6, benih));
            self.cap(di, d, p + 2., |a, b| {
                if a < 0. || a > p {
                    return None;
                }
                let b = (b - lengkung * (a / p).powi(2)) * terang;
                // meruncing ke ujung
                let r = l * (1. - a / p).powf(0.7);
                if b.abs() > r.max(0.5) {
                    None
                } else if b < -r + 0.9 && a > p * 0.3 {
                    Some(if warna < 0.15 { -2 } else { -1 })
                } else if b > r - 1. && a > p * 0.3 && warna > 0.45 {
                    Some(1)
                } else {
                    Some(0)
                }
            });
        }
    }

    fn daun(&mut self) {
        let (k, benih) = (self.k, self.benih);
        if let Some(r) = self.tepi {
            // pinggir sapuan dibentuk oleh rumpunnya, bukan oleh kuas bulat
            for i in 0..self.nada.len() {
                if self.st[i].is_some_and(|q| q.0.1.abs() > (r - 2. * k).max(0.)) {
                    self.nada[i] = None
                }
            }
        }
        self.nada.iter_mut().flatten().for_each(|n| *n = -1);
        let c = satuan(self.cahaya);
        let mut j = self.petak(7. * k, 5.4 * k, 0.6);
        // urutan tumpukannya acak, supaya sebagian rumpun tampak utuh di depan yang lain
        j.sort_by(|a, b| {
            let v = |q: &(i32, i32, Titik, Titik)| acak(q.0, q.1, 8, benih);
            v(a).total_cmp(&v(b)).then((a.0, a.1).cmp(&(b.0, b.1)))
        });
        for (i, j, di, _) in j {
            let r = (3.9 + 1.2 * acak(i, j, 3, benih)) * k;
            let (putar, n) = (
                acak(i, j, 4, benih) * std::f64::consts::TAU,
                5. + (acak(i, j, 5, benih) * 3.).floor(),
            );
            self.cap(di, (1., 0.), r * 1.4 + 1., |a, b| {
                let (jarak, sudut) = (a.hypot(b), b.atan2(a));
                let tepi = r * (1. + 0.16 * (sudut * n + putar).cos());
                if jarak > tepi {
                    return None;
                }
                // batas nadanya bergerigi seperti ujung daun
                let v = (a * c.0 + b * c.1) / r + 0.17 * (sudut * (n + 2.) + putar).sin();
                Some(match v {
                    v if v > 0.86 => 2,
                    v if v > 0.36 => 1,
                    v if v > -0.3 => 0,
                    v if v > -0.95 => -1,
                    _ => -2,
                })
            });
        }
    }

    /// nada yang hanya satu piksel mengikuti tetangganya; titik lepas dibuang
    fn tanpa_yatim(&mut self) {
        let (w, h) = (self.w, self.h);
        for _ in 0..3 {
            let lama = self.nada.clone();
            let mut berubah = false;
            for i in 0..w * h {
                let Some(n) = lama[i] else { continue };
                // helai miring tersambung lewat sudut, jadi delapan arah
                if sekitar(i, w, h).any(|j| lama[j] == Some(n)) {
                    continue;
                }
                let mut s: BTreeMap<i8, usize> = BTreeMap::new();
                for j in tetangga(i, w, h).chain(sekitar(i, w, h)) {
                    if let Some(m) = lama[j] {
                        *s.entry(m).or_default() += 1
                    }
                }
                self.nada[i] = s
                    .into_iter()
                    .max_by_key(|(m, b)| (*b, -(m - n).abs()))
                    .map(|q| q.0);
                berubah = true
            }
            if !berubah {
                break;
            }
        }
    }
}

/// nada tiap piksel; None = tidak disentuh
pub fn nada(t: &Tempat, p: &Pola, w: usize, h: usize) -> Vec<Option<i8>> {
    let mut b = Bidang::baru(t, p, w, h);
    match p.bahan {
        "grass" => b.rumput(),
        "fur" => b.bulu(),
        "stone" => b.batu(),
        "wood" => b.kayu(),
        "metal" => b.logam(),
        "cloth" => b.kain(),
        "leaves" => b.daun(),
        "water" => b.air(),
        "sand" => b.pasir(),
        "scales" => b.sisik(),
        _ => b.bata(),
    }
    b.tanpa_yatim();
    b.nada
}

/// Skala pola yang pas untuk daerah atau kuas sebesar ini.
pub fn skala_wajar(t: &Tempat) -> f64 {
    let v = match t {
        Tempat::Daerah(d) => (d.iter().filter(|x| **x).count() as f64).sqrt() / 28.,
        Tempat::Sapuan(_, l) => l / 11.,
    };
    (v.clamp(0.8, 1.6) * 10.).round() / 10.
}

/// daerah sewarna yang tersambung dengan titik ini
pub fn daerah<T: PartialEq>(px: &[T], mulai: usize, w: usize, h: usize) -> Vec<bool> {
    let mut o = vec![false; w * h];
    if mulai >= w * h {
        return o;
    }
    let mut antre = vec![mulai];
    o[mulai] = true;
    while let Some(i) = antre.pop() {
        for j in tetangga(i, w, h) {
            if !o[j] && px[j] == px[mulai] {
                o[j] = true;
                antre.push(j)
            }
        }
    }
    o
}

/// satu baris `texture` di resep
pub struct Tekstur {
    pub bahan: String,
    /// None: warna yang sudah ada di tempat itu
    pub warna: Option<Rgb>,
    pub jalur: Option<Vec<Titik>>,
    pub lebar: f64,
    pub di: Option<(f64, f64)>,
    pub ukuran: Option<(f64, f64)>,
    pub sudut: Option<f64>,
    pub skala: Option<f64>,
    pub benih: u64,
}
impl Tekstur {
    pub fn terapkan(
        &self,
        k: &mut [Option<Rgb>],
        (w, h): (usize, usize),
        cahaya: (f64, f64),
        palet: Palet,
    ) {
        let (x, y) = self.di.unwrap_or((0., 0.));
        let daerah: Vec<bool> = match (self.ukuran, self.di) {
            (Some((a, b)), _) => (0..w * h)
                .map(|i| {
                    let (px, py) = ((i % w) as f64 + 0.5, (i / w) as f64 + 0.5);
                    px >= x && py >= y && px < x + a && py < y + b
                })
                .collect(),
            (None, Some(_)) if x >= 0. && y >= 0. && (x as usize) < w && (y as usize) < h => {
                daerah(k, y as usize * w + x as usize, w, h)
            }
            (None, Some(_)) => return,
            (None, None) => k.iter().map(Option::is_some).collect(),
        };
        // tanpa color=, hanya piksel yang sudah berwarna yang diberi pola
        let daerah: Vec<bool> = daerah
            .iter()
            .zip(k.iter())
            .map(|(d, c)| *d && (self.warna.is_some() || c.is_some()))
            .collect();
        let tempat = match &self.jalur {
            Some(j) => Tempat::Sapuan(j, self.lebar),
            None => Tempat::Daerah(&daerah),
        };
        let pola = Pola {
            bahan: &self.bahan,
            sudut: self.sudut,
            skala: self.skala.unwrap_or_else(|| skala_wajar(&tempat)),
            benih: self.benih,
            cahaya,
        };
        let mut tg: BTreeMap<Rgb, Tangga> = BTreeMap::new();
        for (c, n) in k.iter_mut().zip(nada(&tempat, &pola, w, h)) {
            let (Some(n), Some(a)) = (n, self.warna.or(*c)) else {
                continue;
            };
            let t = tg.entry(a).or_insert_with(|| tangga(a, 1., palet));
            *c = Some(t.di(n))
        }
    }
}
