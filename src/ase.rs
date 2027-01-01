//! Penulis dan pembaca file .aseprite, dari spesifikasi format yang dipublikasikan Aseprite
//! (docs/ase-file-specs.md di repo mereka). Tidak ada kode Aseprite yang disalin.
use crate::seni::{Campur, Layer, MAKS_LAPIS, MAKS_PIKSEL, Tag};
use std::collections::HashMap;
use std::io::{Read, Write};

fn w16(o: &mut Vec<u8>, v: u16) {
    o.extend(v.to_le_bytes())
}
fn w32(o: &mut Vec<u8>, v: u32) {
    o.extend(v.to_le_bytes())
}
fn teks(o: &mut Vec<u8>, s: &str) {
    w16(o, s.len() as u16);
    o.extend(s.as_bytes())
}
fn potongan(jenis: u16, isi: Vec<u8>) -> Vec<u8> {
    let mut o = vec![];
    w32(&mut o, isi.len() as u32 + 6);
    w16(&mut o, jenis);
    o.extend(isi);
    o
}

/// isi satu file: semua cel sudah RGBA seukuran kanvas
pub struct Berkas {
    pub w: usize,
    pub h: usize,
    /// milidetik per frame
    pub durasi: Vec<u16>,
    pub palet: Vec<[u8; 3]>,
    pub lapis: Vec<Layer>,
    pub tag: Vec<Tag>,
    pub peringatan: Vec<String>,
}

pub fn tulis(g: &Berkas) -> Result<Vec<u8>, String> {
    tulis_urut(g, &[])
}
/// `urutan`: z-index tiap layer per frame; kosong berarti semuanya nol
pub fn tulis_urut(g: &Berkas, urutan: &[Vec<i16>]) -> Result<Vec<u8>, String> {
    let mut frame = vec![];
    for f in 0..g.durasi.len() {
        let mut isi: Vec<Vec<u8>> = vec![];
        if f == 0 {
            // profil warna sRGB
            let mut c = vec![];
            w16(&mut c, 1);
            c.extend([0u8; 14]);
            isi.push(potongan(0x2007, c));
            if !g.palet.is_empty() {
                let mut c = vec![];
                w32(&mut c, g.palet.len() as u32);
                w32(&mut c, 0);
                w32(&mut c, g.palet.len() as u32 - 1);
                c.extend([0u8; 8]);
                for p in &g.palet {
                    w16(&mut c, 0);
                    c.extend([p[0], p[1], p[2], 255]);
                }
                isi.push(potongan(0x2019, c));
            }
            for l in &g.lapis {
                let mut c = vec![];
                // 1 = tampak, 2 = bisa diedit
                w16(&mut c, if l.tampak { 3 } else { 2 });
                for v in [0, 0, 0, 0, l.campur.kode()] {
                    w16(&mut c, v);
                }
                c.extend([l.pekat, 0, 0, 0]);
                teks(&mut c, &l.nama);
                isi.push(potongan(0x2004, c));
            }
            if !g.tag.is_empty() {
                let mut c = vec![];
                w16(&mut c, g.tag.len() as u16);
                c.extend([0u8; 8]);
                for t in &g.tag {
                    w16(&mut c, t.dari as u16);
                    w16(&mut c, t.sampai as u16);
                    c.push(t.arah);
                    // ulang, cadangan, warna lama, byte tambahan
                    c.extend([0u8; 12]);
                    teks(&mut c, &t.nama);
                }
                isi.push(potongan(0x2018, c));
            }
        }
        for (i, l) in g.lapis.iter().enumerate() {
            if l.cel[f].as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
                continue;
            }
            let mut c = vec![];
            w16(&mut c, i as u16);
            c.extend([0u8; 4]); // x, y
            c.push(255);
            w16(&mut c, 2); // gambar terkompres zlib
            let z = urutan.get(f).and_then(|u| u.get(i)).copied().unwrap_or(0);
            c.extend(z.to_le_bytes());
            c.extend([0u8; 5]); // cadangan
            w16(&mut c, g.w as u16);
            w16(&mut c, g.h as u16);
            let mut z = flate2::write::ZlibEncoder::new(c, flate2::Compression::default());
            z.write_all(&l.cel[f]).map_err(|e| e.to_string())?;
            isi.push(potongan(0x2005, z.finish().map_err(|e| e.to_string())?));
        }
        let panjang: usize = 16 + isi.iter().map(Vec::len).sum::<usize>();
        w32(&mut frame, panjang as u32);
        w16(&mut frame, 0xF1FA);
        w16(&mut frame, isi.len() as u16);
        w16(&mut frame, g.durasi[f]);
        frame.extend([0u8; 2]);
        w32(&mut frame, isi.len() as u32);
        frame.extend(isi.into_iter().flatten());
    }
    let mut o = vec![];
    w32(&mut o, 128 + frame.len() as u32);
    w16(&mut o, 0xA5E0);
    for v in [g.durasi.len(), g.w, g.h, 32] {
        w16(&mut o, v as u16);
    }
    w32(&mut o, 1); // opacity layer berlaku
    w16(&mut o, g.durasi[0]);
    o.extend([0u8; 12]);
    w16(&mut o, g.palet.len() as u16);
    o.extend([1, 1]); // piksel persegi
    o.resize(128, 0);
    o.extend(frame);
    Ok(o)
}

struct Baca<'a>(&'a [u8]);
impl<'a> Baca<'a> {
    fn ambil(&mut self, n: usize) -> Result<&'a [u8], String> {
        if n > self.0.len() {
            return Err("file .aseprite rusak atau terpotong".into());
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Ok(a)
    }
    fn b(&mut self) -> Result<u8, String> {
        Ok(self.ambil(1)?[0])
    }
    fn w(&mut self) -> Result<usize, String> {
        let a = self.ambil(2)?;
        Ok(u16::from_le_bytes([a[0], a[1]]) as usize)
    }
    fn s(&mut self) -> Result<i64, String> {
        Ok(self.w()? as u16 as i16 as i64)
    }
    fn d(&mut self) -> Result<usize, String> {
        let a = self.ambil(4)?;
        Ok(u32::from_le_bytes([a[0], a[1], a[2], a[3]]) as usize)
    }
    fn teks(&mut self) -> Result<String, String> {
        let n = self.w()?;
        Ok(String::from_utf8_lossy(self.ambil(n)?).into_owned())
    }
}

/// buka zlib; hasilnya harus tepat `panjang` byte
pub fn buka_zlib(d: &[u8], panjang: usize) -> Result<Vec<u8>, String> {
    let mut o = vec![];
    flate2::read::ZlibDecoder::new(d)
        .take(panjang as u64 + 1)
        .read_to_end(&mut o)
        .map_err(|_| "data piksel rusak".to_string())?;
    if o.len() != panjang {
        return Err("ukuran data piksel tidak cocok".into());
    }
    Ok(o)
}

/// nama layer yang aman ditulis sebagai satu kata di resep, dan belum ada di `ada`
pub fn nama_layer(asli: &str, ada: &[String]) -> String {
    let mut n: String = asli
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .map(|c| {
            if c.is_whitespace() || matches!(c, '=' | '#') {
                '_'
            } else {
                c
            }
        })
        .take(40)
        .collect();
    if n.is_empty() || n == "tepi" {
        n = "layer".into()
    }
    let mut hasil = n.clone();
    let mut i = 2;
    while ada.contains(&hasil) {
        hasil = format!("{n}_{i}");
        i += 1;
    }
    hasil
}

struct LapisMentah {
    layer: Layer,
    grup: bool,
    latar: bool,
    tileset: usize,
}
struct CelMentah<'a> {
    lapis: usize,
    x: i64,
    y: i64,
    pekat: u8,
    jenis: usize,
    isi: Baca<'a>,
}
struct Ubin<'a> {
    w: usize,
    h: usize,
    n: usize,
    data: &'a [u8],
}

/// Baca file .aseprite: RGBA, grayscale, atau indexed; grup diratakan, tilemap jadi piksel.
pub fn baca(d: &[u8]) -> Result<Berkas, String> {
    let mut r = Baca(d);
    r.d()?;
    if r.w()? != 0xA5E0 {
        return Err("ini bukan file .aseprite".into());
    }
    let (n, w, h, bit) = (r.w()?, r.w()?, r.w()?, r.w()?);
    r.d()?;
    let kecepatan = r.w()?;
    r.ambil(8)?;
    let bening = r.b()?;
    r.ambil(128 - 29)?;
    if !(4..=512).contains(&w) || !(4..=512).contains(&h) {
        return Err(format!("ukuran {w}x{h} di luar batas 4 sampai 512 piksel"));
    }
    if !(1..=32).contains(&n) {
        return Err(format!("{n} frame, batasnya 32"));
    }
    let bpp = match bit {
        32 => 4,
        16 => 2,
        8 => 1,
        _ => return Err("mode warna file tidak dikenal".into()),
    };
    let (mut palet, mut palet_baru): (Vec<[u8; 4]>, bool) = (vec![], false);
    let mut lapis: Vec<LapisMentah> = vec![];
    let mut tag: Vec<Tag> = vec![];
    let mut ubin: HashMap<usize, Ubin> = HashMap::new();
    let mut cel: Vec<Vec<CelMentah>> = vec![];
    let (mut durasi, mut peringatan) = (vec![], vec![]);
    // tampak atau tidaknya grup di tiap kedalaman
    let mut induk: Vec<bool> = vec![];
    for _ in 0..n {
        let panjang = r.d()?;
        let mut f = Baca(r.ambil(panjang.saturating_sub(4))?);
        if f.w()? != 0xF1FA {
            return Err("frame di file .aseprite rusak".into());
        }
        let lama = f.w()?;
        let ms = f.w()?;
        f.ambil(2)?;
        let baru = f.d()?;
        durasi.push(if ms > 0 { ms } else { kecepatan }.clamp(10, 10_000) as u16);
        let mut cel_frame = vec![];
        for _ in 0..if baru > 0 { baru } else { lama } {
            let panjang = f.d()?;
            let jenis = f.w()?;
            let mut c = Baca(f.ambil(panjang.saturating_sub(6))?);
            match jenis {
                0x2004 => {
                    let tanda = c.w()?;
                    let tipe = c.w()?;
                    let dalam = c.w()?;
                    c.ambil(4)?;
                    let campur = c.w()?;
                    let pekat = c.b()?;
                    c.ambil(3)?;
                    let asli = c.teks()?;
                    let tileset = if tipe == 2 { c.d()? } else { 0 };
                    induk.truncate(dalam);
                    // layer referensi (64) bukan bagian dari gambar
                    let tampak = tanda & 1 > 0 && tanda & 64 == 0 && induk.iter().all(|t| *t);
                    induk.push(tampak);
                    if tipe == 1 && (pekat < 255 || campur > 0) {
                        peringatan.push(format!("opacity dan blend grup '{asli}' diabaikan"))
                    }
                    let campur = match campur {
                        0 => Campur::Normal,
                        1 => Campur::Kali,
                        2 => Campur::Layar,
                        16 => Campur::Tambah,
                        _ => {
                            peringatan
                                .push(format!("blend layer '{asli}' belum didukung, jadi normal"));
                            Campur::Normal
                        }
                    };
                    let ada: Vec<String> = lapis.iter().map(|l| l.layer.nama.clone()).collect();
                    lapis.push(LapisMentah {
                        layer: Layer {
                            nama: nama_layer(&asli, &ada),
                            pekat,
                            campur,
                            tampak,
                            tangan: true,
                            cel: vec![],
                        },
                        grup: tipe == 1,
                        latar: tanda & 8 > 0,
                        tileset,
                    });
                }
                0x2005 => {
                    let lapis = c.w()?;
                    let (x, y, pekat, jenis) = (c.s()?, c.s()?, c.b()?, c.w()?);
                    c.ambil(7)?;
                    cel_frame.push(CelMentah {
                        lapis,
                        x,
                        y,
                        pekat,
                        jenis,
                        isi: c,
                    });
                }
                0x2018 => {
                    let banyak = c.w()?;
                    c.ambil(8)?;
                    for _ in 0..banyak {
                        let (dari, sampai, arah) = (c.w()?, c.w()?, c.b()?);
                        c.ambil(12)?;
                        let asli = c.teks()?;
                        let ada: Vec<String> = tag.iter().map(|t| t.nama.clone()).collect();
                        if dari <= sampai && sampai < n {
                            tag.push(Tag {
                                nama: nama_layer(&asli, &ada),
                                dari,
                                sampai,
                                arah: arah.min(2),
                            });
                        }
                    }
                }
                0x2019 => {
                    if !palet_baru {
                        palet.clear();
                        palet_baru = true;
                    }
                    let (ukuran, dari, sampai) = (c.d()?, c.d()?, c.d()?);
                    c.ambil(8)?;
                    if ukuran > 65_536 || sampai >= ukuran {
                        return Err("palet file .aseprite rusak".into());
                    }
                    palet.resize(ukuran, [0, 0, 0, 255]);
                    for i in dari..=sampai {
                        let bernama = c.w()? & 1 > 0;
                        let p = c.ambil(4)?;
                        palet[i] = [p[0], p[1], p[2], p[3]];
                        if bernama {
                            c.teks()?;
                        }
                    }
                }
                0x0004 if !palet_baru => {
                    let mut i = 0;
                    for _ in 0..c.w()? {
                        i += c.b()? as usize;
                        let banyak = match c.b()? {
                            0 => 256,
                            b => b as usize,
                        };
                        for _ in 0..banyak {
                            let p = c.ambil(3)?;
                            if palet.len() <= i {
                                palet.resize(i + 1, [0, 0, 0, 255]);
                            }
                            palet[i] = [p[0], p[1], p[2], 255];
                            i += 1;
                        }
                    }
                }
                0x2023 => {
                    let (id, tanda, banyak) = (c.d()?, c.d()?, c.d()?);
                    let (tw, th) = (c.w()?, c.w()?);
                    c.ambil(16)?;
                    c.teks()?;
                    if tanda & 1 > 0 {
                        c.ambil(8)?;
                    }
                    if tanda & 2 > 0 {
                        let panjang = c.d()?;
                        ubin.insert(
                            id,
                            Ubin {
                                w: tw,
                                h: th,
                                n: banyak,
                                data: c.ambil(panjang)?,
                            },
                        );
                    }
                }
                _ => {}
            }
        }
        cel.push(cel_frame);
    }
    let isi = lapis.iter().filter(|l| !l.grup).count();
    if isi == 0 || isi > MAKS_LAPIS {
        return Err(format!("{isi} layer, batasnya 1 sampai {MAKS_LAPIS}"));
    }
    if isi * n * w * h > MAKS_PIKSEL {
        return Err("gambar terlalu berat: terlalu banyak piksel, frame, dan layer".into());
    }
    let warna = |p: &[u8], latar: bool| -> [u8; 4] {
        match bpp {
            4 => [p[0], p[1], p[2], p[3]],
            2 => [p[0], p[0], p[0], p[1]],
            _ if p[0] == bening && !latar => [0; 4],
            _ => palet.get(p[0] as usize).copied().unwrap_or([0; 4]),
        }
    };
    let mut petak: HashMap<usize, Vec<u8>> = HashMap::new();
    for (i, u) in &ubin {
        let luas = u.w.saturating_mul(u.h).saturating_mul(u.n);
        if u.w == 0 || u.h == 0 || luas > MAKS_PIKSEL {
            return Err("tileset terlalu besar".into());
        }
        petak.insert(*i, buka_zlib(u.data, luas * bpp)?);
    }
    for (f, isi) in cel.into_iter().enumerate() {
        for l in &mut lapis {
            l.layer
                .cel
                .push(vec![0u8; if l.grup { 0 } else { w * h * 4 }]);
        }
        for mut c in isi {
            let l = lapis
                .get_mut(c.lapis)
                .filter(|l| !l.grup)
                .ok_or("cel menunjuk layer yang tidak ada")?;
            if c.jenis == 1 {
                let dari = c.isi.w()?;
                if dari >= f {
                    return Err("cel tertaut ke frame yang salah".into());
                }
                l.layer.cel[f] = l.layer.cel[dari].clone();
                continue;
            }
            let (cw, ch) = (c.isi.w()?, c.isi.w()?);
            let latar = l.latar;
            let kanvas = &mut l.layer.cel[f];
            let mut taruh = |x: i64, y: i64, p: [u8; 4]| {
                let (x, y) = (x + c.x, y + c.y);
                if x >= 0 && y >= 0 && x < w as i64 && y < h as i64 && p[3] > 0 {
                    let a = (p[3] as u32 * c.pekat as u32 + 127) / 255;
                    let i = (y as usize * w + x as usize) * 4;
                    kanvas[i..i + 4].copy_from_slice(&[p[0], p[1], p[2], a as u8]);
                }
            };
            if cw.saturating_mul(ch) > MAKS_PIKSEL {
                return Err("cel terlalu besar".into());
            }
            match c.jenis {
                0 | 2 => {
                    let data = if c.jenis == 0 {
                        c.isi.ambil(cw * ch * bpp)?.to_vec()
                    } else {
                        buka_zlib(c.isi.0, cw * ch * bpp)?
                    };
                    for (i, p) in data.chunks(bpp).enumerate() {
                        taruh((i % cw) as i64, (i / cw) as i64, warna(p, latar))
                    }
                }
                3 => {
                    if c.isi.w()? != 32 {
                        return Err("format tilemap belum didukung".into());
                    }
                    let (id, balik_x, balik_y, silang) =
                        (c.isi.d()?, c.isi.d()?, c.isi.d()?, c.isi.d()?);
                    c.isi.ambil(10)?;
                    let (Some(u), Some(px)) = (ubin.get(&l.tileset), petak.get(&l.tileset)) else {
                        return Err("tileset ada di file lain, belum didukung".into());
                    };
                    let data = buka_zlib(c.isi.0, cw * ch * 4)?;
                    for (i, t) in data.chunks(4).enumerate() {
                        let t = u32::from_le_bytes([t[0], t[1], t[2], t[3]]) as usize;
                        let no = t & id;
                        if no == 0 || no >= u.n {
                            continue;
                        }
                        let (ox, oy) = ((i % cw * u.w) as i64, (i / cw * u.h) as i64);
                        for y in 0..u.h {
                            for x in 0..u.w {
                                let (mut sx, mut sy) = (x, y);
                                if t & silang > 0 {
                                    (sx, sy) = (sy.min(u.w - 1), sx.min(u.h - 1))
                                }
                                if t & balik_x > 0 {
                                    sx = u.w - 1 - sx
                                }
                                if t & balik_y > 0 {
                                    sy = u.h - 1 - sy
                                }
                                let j = ((no * u.h + sy) * u.w + sx) * bpp;
                                taruh(ox + x as i64, oy + y as i64, warna(&px[j..j + bpp], latar))
                            }
                        }
                    }
                }
                _ => return Err("jenis cel tidak dikenal".into()),
            }
        }
    }
    let mut unik: Vec<[u8; 3]> = vec![];
    for (i, p) in palet.iter().enumerate() {
        let c = [p[0], p[1], p[2]];
        if p[3] > 0 && !(bpp == 1 && i == bening as usize) && !unik.contains(&c) && unik.len() < 256
        {
            unik.push(c)
        }
    }
    Ok(Berkas {
        w,
        h,
        durasi,
        palet: unik,
        lapis: lapis
            .into_iter()
            .filter(|l| !l.grup)
            .map(|l| l.layer)
            .collect(),
        tag,
        peringatan,
    })
}
