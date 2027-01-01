//! Penulis file .aseprite (RGBA), dari spesifikasi format yang dipublikasikan Aseprite
//! (docs/ase-file-specs.md di repo mereka). Tidak ada kode Aseprite yang disalin.
use crate::seni::Gambar;
use std::io::Write;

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

pub fn tulis(g: &Gambar) -> Result<Vec<u8>, String> {
    let mut frame = vec![];
    for f in 0..g.n {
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
            c.extend([0u8; 7]); // z-index dan cadangan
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
    for v in [g.n, g.w, g.h, 32] {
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
