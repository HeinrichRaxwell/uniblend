//! Sampel menjadi pixel art. Yang membuatnya terlihat digambar, bukan dikecilkan:
//! tiap piksel memilih satu bagian dan satu nada (tidak pernah mencampur), nadanya sedikit dan
//! ronanya bergeser, gugus kecil dilebur, dan garis hanya ada di tempat bentuknya memang putus.
use super::motif;
use super::raster::{KOSONG, Layar, Model, Sampel};
use crate::oklab::{self, Lab};
use crate::resep::Bahan;
use glam::{DVec3, Vec3, dvec3};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Garis {
    Tanpa,
    /// hanya di dalam siluet
    Dalam,
    Penuh,
}

/// nomor warna di tangga satu bahan
const GARIS: u8 = 0;
pub(super) const PEKAT: u8 = 1;
pub(super) const TEDUH: u8 = 2;
const DASAR: u8 = 3;
const TERANG: u8 = 4;
const KILAU: u8 = 5;
/// garis luar di sisi yang kena cahaya
const GARIS_TERANG: u8 = 6;
pub type Tangga = [[u8; 3]; 7];

/// Cahaya datang dari kiri atas, tetap terhadap layar: semua arah hadap dan semua benda di satu
/// game mendapat cahaya yang sama.
fn cahaya() -> DVec3 {
    dvec3(-0.45, 0.75, 0.5).normalize()
}

fn nada_warna(c: Lab, dl: f64, tuju: f64, derajat: f64, jenuh: f64) -> [u8; 3] {
    let h = oklab::rona(c);
    let beda = (tuju - h + 540.).rem_euclid(360.) - 180.;
    let s = oklab::jenuh(c);
    // Abu-abu tidak punya rona untuk digeser: bayangannya diberi sedikit biru, cahayanya tetap
    // dingin supaya besi tidak berubah jadi kayu pucat.
    let (h, s) = if s < 0.03 {
        let biru = if dl < 0. {
            0.012 * (-dl / 0.15).min(1.)
        } else {
            0.
        };
        (if s < 0.008 { 280. } else { h }, s + biru)
    } else {
        (h + beda.clamp(-derajat, derajat), s * jenuh)
    };
    // garis yang sangat gelap tapi sangat jenuh terlihat seperti lampu neon
    let s = if c[0] + dl < 0.27 { s.min(0.08) } else { s };
    let (sn, cs) = h.to_radians().sin_cos();
    oklab::ke_rgb([(c[0] + dl).clamp(0.08, 0.985), s * cs, s * sn])
}

/// garis, pekat, teduh, dasar, terang, kilau, garis terang
fn tangga_bahan(b: &Bahan) -> Tangga {
    const BIRU: f64 = 280.;
    const KUNING: f64 = 100.;
    let rgb = |w: [f64; 3]| w.map(|v| (v.powf(1. / 2.2) * 255.).round() as u8);
    if let Some(n) = b.nyala {
        // benda menyala tidak punya sisi gelap
        let campur: [f64; 3] = std::array::from_fn(|i| (b.warna[i] * 0.45 + n[i]).min(1.));
        let c = oklab::dari_rgb(rgb(campur));
        let c = [c[0].max(0.72), c[1], c[2]];
        let inti = oklab::ke_rgb(c);
        let garis = nada_warna(c, -0.34, BIRU, 14., 0.9);
        let mut o = [inti; 7];
        o[GARIS as usize] = garis;
        o[GARIS_TERANG as usize] = nada_warna(c, -0.22, BIRU, 8., 1.);
        o[PEKAT as usize] = nada_warna(c, -0.14, BIRU, 6., 1.);
        o[KILAU as usize] = nada_warna(c, 0.12, KUNING, 8., 0.6);
        return o;
    }
    let asli = rgb(b.warna);
    let mut c = oklab::dari_rgb(asli);
    let (mut dasar, mut terang) = (asli, None);
    // bahan yang hampir putih butuh ruang untuk nada terangnya
    if c[0] > 0.86 {
        terang = Some(asli);
        dasar = nada_warna(c, -0.075, BIRU, 5., 1.1);
        c = oklab::dari_rgb(dasar);
    }
    let logam = b.logam > 0.5;
    let (turun, naik) = if logam { (1.25, 1.35) } else { (1., 1.) };
    let d = (c[0] * 0.23).clamp(0.06, 0.145) * turun;
    let u = ((1. - c[0]) * 0.27).clamp(0.045, 0.115) * naik;
    let kilau = match terang {
        Some(_) => 0.3, // putih paling terang yang ada
        None => u * if logam { 2.1 } else { 1.9 },
    };
    let garis = ((c[0] * 0.44).clamp(0.17, 0.36) - c[0]).min(-1.85 * d - 0.04);
    [
        nada_warna(c, garis, BIRU, 30., 0.85),
        nada_warna(c, -1.85 * d, BIRU, 22., 0.98),
        nada_warna(c, -d, BIRU, 12., 1.03),
        dasar,
        terang.unwrap_or_else(|| nada_warna(c, u, KUNING, 11., 1.06)),
        nada_warna(c, kilau, KUNING, 18., 0.72),
        nada_warna(c, (garis * 0.72).min(-2.1 * d), BIRU, 24., 0.95),
    ]
}

/// Tangga semua bahan. Warna yang nyaris sama antar bahan disatukan, seperti pelukis berbagi
/// warna gelap; `palet` memaksa semuanya ke warna yang ada.
pub fn tangga(bahan: &[Bahan], palet: Option<&[[u8; 3]]>) -> Vec<Tangga> {
    let mut o: Vec<Tangga> = bahan.iter().map(tangga_bahan).collect();
    if let Some(p) = palet.filter(|p| !p.is_empty()) {
        for t in &mut o {
            ke_palet(t, p)
        }
        return o;
    }
    let mut ada: Vec<([u8; 3], Lab)> = vec![];
    // warna dasar didahulukan, karena itu yang dipilih orang
    for n in [DASAR, TEDUH, TERANG, GARIS, PEKAT, KILAU, GARIS_TERANG] {
        for t in &mut o {
            // dua nada di tangga yang sama tidak boleh ikut menyatu
            let sendiri = *t;
            let c = &mut t[n as usize];
            let l = oklab::dari_rgb(*c);
            let batas = match n {
                GARIS => 0.07,
                GARIS_TERANG | PEKAT => 0.045,
                _ => 0.018,
            };
            match ada
                .iter()
                .filter(|a| oklab::jarak(a.1, l) < batas && !sendiri.contains(&a.0))
                .min_by(|a, b| oklab::jarak(a.1, l).total_cmp(&oklab::jarak(b.1, l)))
            {
                Some(a) => *c = a.0,
                None => ada.push((*c, l)),
            }
        }
    }
    o
}
fn ke_palet(t: &mut Tangga, palet: &[[u8; 3]]) {
    let lab: Vec<Lab> = palet.iter().map(|c| oklab::dari_rgb(*c)).collect();
    // rona lebih penting daripada terang: kayu yang sedikit kegelapan masih kayu
    let jauh = |a: Lab, b: Lab| {
        ((a[0] - b[0]).powi(2) + 2.5 * ((a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2))).sqrt()
    };
    let pilih = |c: [u8; 3], lo: f64, hi: f64| {
        let c = oklab::dari_rgb(c);
        let dekat = |i: &usize, j: &usize| jauh(lab[*i], c).total_cmp(&jauh(lab[*j], c));
        (0..lab.len())
            .filter(|i| lab[*i][0] >= lo && lab[*i][0] <= hi)
            .min_by(dekat)
            .or_else(|| (0..lab.len()).min_by(dekat))
            .unwrap_or(0)
    };
    let dasar = pilih(t[DASAR as usize], 0., 1.);
    let l = lab[dasar][0];
    let mut batas = l;
    let asal = *t;
    t[DASAR as usize] = palet[dasar];
    for n in [TEDUH, PEKAT, GARIS_TERANG, GARIS] {
        let i = pilih(asal[n as usize], 0., batas);
        t[n as usize] = palet[i];
        batas = batas.min(lab[i][0]);
    }
    batas = l;
    for n in [TERANG, KILAU] {
        let i = pilih(asal[n as usize], batas, 1.);
        t[n as usize] = palet[i];
        batas = batas.max(lab[i][0]);
    }
}

pub struct Aturan<'a> {
    pub w: usize,
    pub h: usize,
    /// piksel per meter
    pub skala: f64,
    pub nada: usize,
    pub garis: Garis,
    pub tangga: &'a [Tangga],
}
pub struct Jadi {
    pub warna: Vec<u8>,
    /// bagian yang memiliki tiap piksel, termasuk garis tepinya
    pub pemilik: Vec<u16>,
    pub normal: Vec<u8>,
}

#[derive(Clone, Copy)]
pub(super) struct Titik {
    pub bagian: u16,
    pub bahan: u16,
    pub nada: u8,
    z: f32,
    n: Vec3,
    pub p: Vec3,
    pub asal: Vec3,
}
const HAMPA: Titik = Titik {
    bagian: KOSONG,
    bahan: 0,
    nada: DASAR,
    z: f32::MIN,
    n: Vec3::ZERO,
    p: Vec3::ZERO,
    asal: Vec3::ZERO,
};
impl Titik {
    pub fn isi(&self) -> bool {
        self.bagian != KOSONG
    }
}

/// kisi piksel; di luar kanvas dianggap kosong
pub(super) struct Kisi {
    w: usize,
    h: usize,
    pub t: Vec<Titik>,
}
const SISI: [(i64, i64); 4] = [(0, -1), (-1, 0), (1, 0), (0, 1)];
impl Kisi {
    pub fn ke(&self, i: usize, dx: i64, dy: i64) -> Option<usize> {
        let (x, y) = ((i % self.w) as i64 + dx, (i / self.w) as i64 + dy);
        (x >= 0 && y >= 0 && x < self.w as i64 && y < self.h as i64)
            .then(|| y as usize * self.w + x as usize)
    }
    fn isi(&self, i: usize, dx: i64, dy: i64) -> bool {
        self.ke(i, dx, dy).is_some_and(|j| self.t[j].isi())
    }
    fn tetangga(&self, i: usize) -> impl Iterator<Item = usize> {
        let o = SISI.map(|(dx, dy)| self.ke(i, dx, dy));
        o.into_iter().flatten()
    }
}

fn nada_sampel(s: &Sampel, b: &Bahan, banyak: usize) -> u8 {
    if b.nyala.is_some() {
        return DASAR;
    }
    let n = Vec3::from_array(s.n).as_dvec3();
    let l = cahaya();
    // setengah Lambert: sisi yang membelakangi cahaya masih punya bentuk
    let t = 0.5 + 0.5 * n.dot(l);
    if banyak == 2 {
        return if t < 0.45 { TEDUH } else { DASAR };
    }
    let mengkilap = b.kasar < 0.5;
    if !s.rata && (mengkilap || banyak >= 5) {
        let tengah = (l + DVec3::Z).normalize();
        if n.dot(tengah) > if mengkilap { 0.955 } else { 0.985 } {
            return KILAU;
        }
    }
    match t {
        t if t < 0.2 && banyak >= 4 => PEKAT,
        t if t < 0.39 => TEDUH,
        t if t < 0.8 => DASAR,
        _ => TERANG,
    }
}

/// satu frame
pub fn lukis(m: &Model, l: &Layar, a: &Aturan) -> Jadi {
    let mut k = pilih(m, l, a);
    rapikan_siluet(&mut k);
    if k.t.iter().all(|t| !t.isi()) {
        return Jadi {
            warna: vec![0; a.w * a.h * 4],
            pemilik: vec![KOSONG; a.w * a.h],
            normal: vec![0; a.w * a.h * 4],
        };
    }
    lebur_gugus(&mut k, a);
    motif::bubuhkan(m, a, &mut k);
    bayangan_sentuh(&mut k, a);
    let garis = if a.garis == Garis::Tanpa {
        vec![false; a.w * a.h]
    } else {
        garis_dalam(m, &k, a)
    };
    for (t, _) in k.t.iter_mut().zip(&garis).filter(|x| *x.1) {
        t.nada = PEKAT
    }
    lebur_gugus(&mut k, a);
    warnai(&k, a)
}

/// Tiap piksel memilih bagian dengan sampel terbanyak. Bagian yang luasnya kecil (mata, gagang,
/// permata) diberi suara lebih, karena justru itu yang membuat bendanya dikenali.
fn pilih(m: &Model, l: &Layar, a: &Aturan) -> Kisi {
    let r = l.rapat;
    let mut luas = vec![0usize; m.bagian.len()];
    for s in l.s.iter().filter(|s| s.bagian != KOSONG) {
        luas[s.bagian as usize] += 1
    }
    let bobot: Vec<f64> = luas
        .iter()
        .map(|n| {
            (26. * (r * r) as f64 / (*n).max(1) as f64)
                .powf(0.35)
                .clamp(1., 2.1)
        })
        .collect();
    let mut isi = vec![0u16; a.w * a.h];
    let mut t = vec![HAMPA; a.w * a.h];
    let mut suara: Vec<(u16, u16)> = vec![];
    for (i, o) in t.iter_mut().enumerate() {
        let (x, y) = (i % a.w * r, i / a.w * r);
        let sampel = || {
            (0..r * r)
                .map(move |j| &l.s[(y + j / r) * l.lebar + x + j % r])
                .filter(|s| s.bagian != KOSONG)
        };
        suara.clear();
        for s in sampel() {
            isi[i] += 1;
            match suara.iter_mut().find(|v| v.0 == s.bagian) {
                Some(v) => v.1 += 1,
                None => suara.push((s.bagian, 1)),
            }
        }
        // seri dimenangkan nomor bagian yang lebih kecil, jadi hasilnya tidak bergantung urutan
        let nilai = |v: &(u16, u16)| v.1 as f64 * bobot[v.0 as usize];
        let Some(menang) = suara
            .iter()
            .max_by(|p, q| nilai(p).total_cmp(&nilai(q)).then(q.0.cmp(&p.0)))
            .map(|v| v.0)
        else {
            continue;
        };
        let bahan = m.bagian[menang as usize].bahan;
        let mut nada = [0u16; 7];
        let punya = || sampel().filter(|s| s.bagian == menang);
        for s in punya() {
            nada[nada_sampel(s, &m.adegan.bahan[bahan], a.nada) as usize] += 1
        }
        let n = (0..7u8).max_by_key(|n| nada[*n as usize]).unwrap_or(DASAR);
        // arah dan letaknya dari sampel senada saja, supaya dua sisi kotak tidak tercampur
        let (mut vn, mut vp, mut va, mut z, mut c) =
            (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, 0f32, 0f32);
        for s in punya().filter(|s| nada_sampel(s, &m.adegan.bahan[bahan], a.nada) == n) {
            vn += Vec3::from_array(s.n);
            vp += Vec3::from_array(s.p);
            va += Vec3::from_array(s.asal);
            z += s.z;
            c += 1.
        }
        *o = Titik {
            bagian: menang,
            bahan: bahan as u16,
            nada: n,
            z: z / c,
            n: vn.normalize_or_zero(),
            p: vp / c,
            asal: va.normalize_or_zero(),
        }
    }
    let mut k = Kisi { w: a.w, h: a.h, t };
    let penuh = (r * r) as u16;
    samakan_sisi(&mut k, &mut isi, penuh);
    let padat: Vec<bool> = isi.iter().map(|n| n * 2 >= penuh).collect();
    let ada = |j: Option<usize>| j.is_some_and(|j| padat[j]);
    // bentuk lebih tipis dari satu piksel tidak boleh terputus-putus
    let tipis: Vec<bool> = (0..isi.len())
        .map(|i| {
            isi[i] * 10 >= penuh * 3
                && ((!ada(k.ke(i, -1, 0)) && !ada(k.ke(i, 1, 0)))
                    || (!ada(k.ke(i, 0, -1)) && !ada(k.ke(i, 0, 1))))
        })
        .collect();
    for i in 0..isi.len() {
        if !padat[i] && !tipis[i] {
            k.t[i] = HAMPA
        }
    }
    k
}

/// Benda yang siluetnya nyaris simetris (selisihnya hanya sisa pembulatan bentuk 3D) dibuat
/// simetris betul: kedua sisi memakai rata-rata liputannya.
fn samakan_sisi(k: &mut Kisi, isi: &mut [u16], penuh: u16) {
    let padat = |n: u16| n * 2 >= penuh;
    let w = k.w;
    let seberang = |i: usize| i / w * w + w - 1 - i % w;
    let semua = isi.iter().filter(|n| padat(**n)).count();
    let beda = (0..isi.len()).filter(|i| padat(isi[*i]) != padat(isi[seberang(*i)]));
    let beda = beda.count();
    if beda == 0 || beda * 25 > semua {
        return;
    }
    for i in (0..isi.len()).filter(|i| i % w < w / 2) {
        let j = seberang(i);
        let rata = (isi[i] + isi[j]).div_ceil(2);
        for (ini, tepi) in [(i, 1i64), (j, -1)] {
            if padat(rata) && !k.t[ini].isi() {
                // piksel yang belum tersentuh benda mengikuti piksel di sebelah dalamnya
                let dalam = (1..4).filter_map(|d| k.ke(ini, tepi * d, 0));
                let Some(q) = dalam.into_iter().find(|q| k.t[*q].isi()) else {
                    continue;
                };
                k.t[ini] = k.t[q]
            }
            isi[ini] = rata
        }
    }
}

/// buang piksel lepas dan tonjolan satu piksel di sisi datar, tutup lekukan satu piksel
fn rapikan_siluet(k: &mut Kisi) {
    let mut ganti: Vec<(usize, Option<usize>)> = vec![];
    for i in 0..k.t.len() {
        let dekat: Vec<usize> = k.tetangga(i).filter(|j| k.t[*j].isi()).collect();
        if k.t[i].isi() {
            let sudut = (0..9).any(|j| j != 4 && k.isi(i, j % 3 - 1, j / 3 - 1));
            // `q` di arah (dx, dy): apakah sisi di belakangnya selebar lima piksel
            let tonjol = dekat.len() == 1
                && SISI.iter().any(|&(dx, dy)| {
                    k.isi(i, dx, dy)
                        && [-2, -1, 1, 2]
                            .iter()
                            .all(|s| k.isi(i, dx + dy * s, dy + dx * s))
                });
            if tonjol || !sudut {
                ganti.push((i, None))
            }
        } else if dekat.len() >= 3 {
            // pemiliknya yang paling jauh: lubang biasanya milik latar
            let j = dekat
                .iter()
                .min_by(|a, b| k.t[**a].z.total_cmp(&k.t[**b].z));
            ganti.push((i, j.copied()))
        }
    }
    // disalin dari keadaan sebelum ada yang diganti, supaya kedua sisi benda diperlakukan sama
    let isi: Vec<(usize, Titik)> = ganti
        .into_iter()
        .map(|(i, j)| (i, j.map_or(HAMPA, |j| k.t[j])))
        .collect();
    for (i, t) in isi {
        k.t[i] = t
    }
}

/// Gugus sewarna yang terlalu kecil ikut tetangganya yang sebahan. Bagian kecil yang memang
/// hanya sebesar itu (mata, paku) dibiarkan.
fn lebur_gugus(k: &mut Kisi, a: &Aturan) {
    let kecil = if a.w.min(a.h) >= 40 { 4 } else { 3 };
    let luas_bagian = gugus_terbesar(k);
    for _ in 0..2 {
        let mut sudah = vec![false; k.t.len()];
        let mut berubah = false;
        for awal in 0..k.t.len() {
            if sudah[awal] || !k.t[awal].isi() {
                continue;
            }
            let kunci = |t: &Titik| (t.bagian, t.nada);
            let (ini, mut gugus) = (kunci(&k.t[awal]), vec![awal]);
            sudah[awal] = true;
            let mut j = 0;
            while j < gugus.len() {
                // garis miring hanya bersambung lewat sudut, jadi delapan arah
                let pusat = gugus[j];
                for q in (0..9).filter_map(|q| k.ke(pusat, q % 3 - 1, q / 3 - 1)) {
                    if !sudah[q] && k.t[q].isi() && kunci(&k.t[q]) == ini {
                        sudah[q] = true;
                        gugus.push(q)
                    }
                }
                j += 1
            }
            if gugus.len() >= kecil {
                continue;
            }
            let mut pinggir: Vec<(usize, usize)> = vec![];
            for q in gugus.iter().flat_map(|i| k.tetangga(*i)) {
                if k.t[q].isi() && kunci(&k.t[q]) != ini {
                    match pinggir
                        .iter_mut()
                        .find(|p| kunci(&k.t[p.0]) == kunci(&k.t[q]))
                    {
                        Some(p) => p.1 += 1,
                        None => pinggir.push((q, 1)),
                    }
                }
            }
            let sebagian = luas_bagian[&ini.0] > gugus.len() * 2;
            let bahan = k.t[awal].bahan;
            let sebahan = pinggir.iter().filter(|p| k.t[p.0].bahan == bahan);
            let ke = sebahan.max_by_key(|p| p.1).copied().or_else(|| {
                // serpihan bagian besar yang terpotong: ikut siapa pun yang mengelilinginya
                let semua = pinggir.iter().filter(|_| sebagian && gugus.len() < 2);
                semua.max_by_key(|p| p.1).copied()
            });
            if let Some((q, _)) = ke {
                berubah = true;
                let t = k.t[q];
                for i in gugus {
                    k.t[i].nada = t.nada;
                    if t.bahan != bahan {
                        k.t[i] = Titik { n: k.t[i].n, ..t }
                    }
                }
            }
        }
        if !berubah {
            break;
        }
    }
}

/// luas gugus terbesar tiap bagian yang terlihat; sepasang mata tetap dua gugus kecil
fn gugus_terbesar(k: &Kisi) -> std::collections::BTreeMap<u16, usize> {
    let mut o = std::collections::BTreeMap::new();
    let mut sudah = vec![false; k.t.len()];
    for awal in 0..k.t.len() {
        if sudah[awal] || !k.t[awal].isi() {
            continue;
        }
        sudah[awal] = true;
        let (mut antre, mut n) = (vec![awal], 0usize);
        while let Some(i) = antre.pop() {
            n += 1;
            for q in k.tetangga(i) {
                if !sudah[q] && k.t[q].bagian == k.t[awal].bagian {
                    sudah[q] = true;
                    antre.push(q)
                }
            }
        }
        let besar = o.entry(k.t[awal].bagian).or_insert(0);
        *besar = n.max(*besar)
    }
    o
}

pub(super) fn gelapkan(t: &mut Titik, paling: u8) {
    t.nada = t.nada.saturating_sub(1).max(paling.min(t.nada))
}

/// Bibir tutup, atap, dan lengan menjatuhkan bayangan tipis ke bagian di bawahnya.
fn bayangan_sentuh(k: &mut Kisi, a: &Aturan) {
    let jauh = (a.h.min(a.w) / 32).clamp(1, 3) as i64;
    let tebal = (1.6 / a.skala) as f32;
    let kena: Vec<usize> = (0..k.t.len())
        .filter(|i| {
            let t = &k.t[*i];
            t.isi()
                && (1..=jauh).any(|d| {
                    k.ke(*i, 0, -d).is_some_and(|j| {
                        let o = &k.t[j];
                        o.isi() && o.bagian != t.bagian && o.z > t.z + tebal
                    })
                })
        })
        .collect();
    let paling = if a.nada >= 4 { PEKAT } else { TEDUH };
    for i in kena {
        gelapkan(&mut k.t[i], paling)
    }
}

/// Garis di dalam siluet: di piksel yang lebih jauh, tepat di sebelah bagian yang lebih dekat,
/// jadi bentuk di depan tetap utuh dan garisnya selalu satu piksel. Lipatan yang dua sisinya
/// senada diberi sisi terang (menonjol) atau gelap (mencekung).
fn garis_dalam(m: &Model, k: &Kisi, a: &Aturan) -> Vec<bool> {
    let px = (1. / a.skala) as f32;
    let warna = |t: &Titik| oklab::dari_rgb(a.tangga[t.bahan as usize][t.nada as usize]);
    (0..k.t.len())
        .map(|i| {
            let t = &k.t[i];
            if !t.isi() || t.nada <= PEKAT {
                return false;
            }
            SISI.iter().any(|&(dx, dy)| {
                let Some(j) = k.ke(i, dx, dy) else {
                    return false;
                };
                let o = &k.t[j];
                if !o.isi() {
                    return false;
                }
                // selisih kedalaman yang wajar untuk permukaan semiring ini
                let miring = |t: &Titik| {
                    let n = if dx != 0 { t.n.x } else { t.n.y };
                    (n / t.n.z.max(0.12)).abs() * px
                };
                let wajar = miring(t).max(miring(o)).min(5. * px);
                let putus = o.z - t.z > wajar * 1.4 + 2.2 * px;
                if putus {
                    // bagian jauh yang tinggal selebar satu piksel jangan habis jadi garis
                    return k
                        .ke(i, -dx, -dy)
                        .is_some_and(|q| k.t[q].isi() && k.t[q].bagian == t.bagian)
                        || oklab::jarak(warna(t), warna(o)) < 0.07;
                }
                if o.bagian == t.bagian {
                    // lipatan ke dalam tanpa beda nada: cukup di satu sisi, yang di bawah atau kanan
                    let cekung = (t.n - o.n).dot(t.p - o.p) < 0. && t.n.dot(o.n) < 0.75;
                    return cekung && t.nada == o.nada && (dy < 0 || dx < 0);
                }
                // dua bagian berimpit dengan warna yang susah dibedakan: beda bahan, atau sambungan
                // antara dua bagian yang bisa bergerak sendiri (tutup peti dan badannya)
                let engsel = |t: &Titik| m.bagian[t.bagian as usize].engsel;
                (t.bahan != o.bahan || engsel(t) != engsel(o))
                    && (dy < 0 || dx < 0)
                    && oklab::jarak(warna(t), warna(o)) < 0.045
            })
        })
        .collect()
}

fn warnai(k: &Kisi, a: &Aturan) -> Jadi {
    let mut o = Jadi {
        warna: vec![0; a.w * a.h * 4],
        pemilik: vec![KOSONG; a.w * a.h],
        normal: vec![0; a.w * a.h * 4],
    };
    let mut taruh = |i: usize, c: [u8; 3], bagian: u16, n: Vec3| {
        o.warna[i * 4..][..4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        o.normal[i * 4..][..4].copy_from_slice(&warna_normal(n));
        o.pemilik[i] = bagian
    };
    // tepi luar di sisi kena cahaya sedikit lebih terang, kecuali di gambar yang sangat kecil
    let pilihan = a.w.min(a.h) >= 32;
    for i in 0..k.t.len() {
        let t = &k.t[i];
        if t.isi() {
            taruh(
                i,
                a.tangga[t.bahan as usize][t.nada as usize],
                t.bagian,
                t.n,
            );
            continue;
        }
        if a.garis != Garis::Penuh {
            continue;
        }
        // isi di bawah atau di kanan berarti ini tepi atas atau kiri
        let sebelah = [(0, 1), (1, 0), (-1, 0), (0, -1)].map(|(dx, dy)| k.ke(i, dx, dy));
        let isi = |j: &Option<usize>| j.filter(|j| k.t[*j].isi());
        let Some(j) = sebelah.iter().find_map(isi) else {
            continue;
        };
        let terang = pilihan
            && sebelah[2..].iter().all(|j| isi(j).is_none())
            && k.t[j].nada >= DASAR
            && !sebelah[1..2].iter().any(|j| isi(j).is_some());
        let t = &k.t[j];
        let n = if terang { GARIS_TERANG } else { GARIS };
        let (dx, dy) = (
            (i % a.w) as f32 - (j % a.w) as f32,
            (j / a.w) as f32 - (i / a.w) as f32,
        );
        taruh(
            i,
            a.tangga[t.bahan as usize][n as usize],
            t.bagian,
            (t.n + Vec3::new(dx, dy, 0.) * 0.8).normalize_or(t.n),
        )
    }
    o
}

/// arah permukaan sebagai warna, sumbu y ke atas seperti yang dibaca Godot
pub fn warna_normal(n: Vec3) -> [u8; 4] {
    let b = |v: f32| ((v * 0.5 + 0.5).clamp(0., 1.) * 255.).round() as u8;
    [b(n.x), b(n.y), b(n.z.max(0.)), 255]
}

#[cfg(test)]
mod uji {
    use super::*;

    fn bahan(hex: [u8; 3], logam: f64) -> Bahan {
        Bahan {
            nama: "x".into(),
            warna: hex.map(|v| (v as f64 / 255.).powf(2.2)),
            kasar: 0.8,
            logam,
            nyala: None,
            tekstur: None,
            aus: 0.,
        }
    }

    #[test]
    fn tangga_naik_dan_ronanya_bergeser() {
        for (c, logam) in [
            ([0x8f, 0x5a, 0x2e], 0.),
            ([0x55, 0x5b, 0x66], 1.),
            ([0xf6, 0xef, 0xe4], 0.),
            ([0x2a, 0x23, 0x20], 0.),
            ([0x4f, 0x8f, 0x3a], 0.),
        ] {
            let t = &tangga(&[bahan(c, logam)], None)[0];
            let l: Vec<f64> = t[..6].iter().map(|c| oklab::dari_rgb(*c)[0]).collect();
            for (i, p) in l.windows(2).enumerate() {
                assert!(p[1] > p[0] + 0.012, "{c:?} nada {i}: {l:?}")
            }
            assert!(t[..6].contains(&c), "warna resep harus dipakai apa adanya");
        }
    }
    #[test]
    fn palet_ketat_hanya_memakai_warnanya() {
        let palet = [[20, 16, 30], [110, 60, 40], [180, 120, 70], [240, 230, 200]];
        let t = &tangga(&[bahan([0x8f, 0x5a, 0x2e], 0.)], Some(&palet))[0];
        assert!(t.iter().all(|c| palet.contains(c)), "{t:?}");
        let l = |n: u8| oklab::dari_rgb(t[n as usize])[0];
        assert!(l(GARIS) <= l(TEDUH) && l(TEDUH) <= l(DASAR) && l(DASAR) <= l(TERANG));
    }
}
