//! Musik dari pola: akor + pola -> not -> WAV yang nyambung saat diulang (+ opsional adaptive stems).
use std::cell::Cell;
use std::collections::HashMap;
use std::f64::consts::TAU;

pub const SR: usize = 44100;

/// WAV mono 16 bit
pub fn wav(s: &[f64], gain: f64) -> Vec<u8> {
    let n = s.len() as u32 * 2;
    let mut w = Vec::with_capacity(44 + n as usize);
    w.extend(b"RIFF");
    w.extend((36 + n).to_le_bytes());
    w.extend(b"WAVEfmt ");
    // panjang, PCM mono, laju, byte per detik, 2 byte per sampel 16 bit
    for x in [16u32, 1 | 1 << 16, SR as u32, SR as u32 * 2, 2 | 16 << 16] {
        w.extend(x.to_le_bytes())
    }
    w.extend(b"data");
    w.extend(n.to_le_bytes());
    for s in s {
        w.extend((((s * gain).clamp(-1., 1.) * 32767.) as i16).to_le_bytes())
    }
    w
}

pub fn puncak(s: &[f64]) -> f64 {
    s.iter().fold(0f64, |a, b| a.max(b.abs()))
}

pub fn buat(t: &str, ke: &str) -> Result<String, String> {
    let (mut ringkas, gain) = buat_mode(t, ke, "full", f64::MAX)?;
    let ada_lapis = t
        .lines()
        .find(|b| b.starts_with("lagu"))
        .is_some_and(|b| b.contains("lapis=ya") || b.contains("lapis=yes"));
    if ada_lapis && let Some(stem) = ke.strip_suffix(".wav") {
        // kerasnya tidak boleh melebihi versi lengkap, supaya melodinya tidak melompat
        // lebih keras saat game berpindah ke suasana tanpa drum
        // combat isinya sama dengan versi lengkap
        std::fs::copy(ke, format!("{stem}_combat.wav")).map_err(|e| e.to_string())?;
        for m in ["calm", "boss"] {
            buat_mode(t, &format!("{stem}_{m}.wav"), m, gain)?;
        }
        ringkas.push_str(" (+3 adaptive stems: calm, combat, boss)");
    }
    Ok(ringkas)
}

/// Generator SFX 3-lapis (Transient + Body + Tail) murni di Rust
pub fn buat_sfx(t: &str, ke: &str) -> Result<String, String> {
    let (buf, jenis, durasi) = sfx(t)?;
    let w = wav(&buf, 1.);
    std::fs::write(ke, &w).map_err(|e| format!("tidak bisa menulis {ke}: {e}"))?;
    Ok(format!(
        "OK efek {jenis}: {durasi:.2} detik, {} KB",
        w.len() / 1024
    ))
}

/// gelombang `sfx kind=` dengan puncak 0.88, nama jenisnya, dan lamanya
pub fn sfx(t: &str) -> Result<(Vec<f64>, &str, f64), String> {
    let sr = SR;
    let mut jenis = "hit";
    let mut pitch = 1.0f64;
    let mut durasi = 0.35f64;
    let mut seed = 1337u32;

    for b in t.lines() {
        let w: Vec<&str> = b.split_whitespace().collect();
        if w.first() != Some(&"efek") {
            continue;
        }
        for tok in &w[1..] {
            if let Some((k, v)) = tok.split_once('=') {
                match k {
                    "jenis" => jenis = v,
                    "nada" => pitch = v.parse().map_err(|_| "pitch salah")?,
                    "durasi" => durasi = v.parse().map_err(|_| "durasi salah")?,
                    "benih" => seed = v.parse::<f64>().map_err(|_| "seed salah")? as u32,
                    _ => {}
                }
            }
        }
    }

    let n = (durasi * sr as f64).round().max(1000.0) as usize;
    let mut buf = vec![0.0f64; n];
    let mut rng = seed.max(1);
    let mut noise = || -> f64 {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        (rng as f64 / u32::MAX as f64) * 2.0 - 1.0
    };

    let mut lp = 0.0f64;
    for i in 0..n {
        let tm = i as f64 / sr as f64;
        let u = tm / durasi;
        let ns = noise();
        let s = match jenis {
            "slash" => {
                // Whoosh tajam: bandpass noise menyapu frekuensi + metalik ringan
                let alpha = (0.04 + 0.35 * (1.0 - u)).clamp(0.01, 0.9);
                lp += (ns - lp) * alpha;
                let hp = ns - lp;
                let env = (tm / 0.018).min(1.0) * (1.0 - u).powf(1.8);
                let ring = (TAU * (620.0 * pitch * (1.0 - 0.55 * u)) * tm).sin() * 0.28;
                (hp * 0.85 + ring) * env
            }
            "shatter" | "explosion" => {
                // Transient retak tajam + body bass berat + tail puing batu jatuh
                let trans = ns * (-tm * 90.0).exp() * 0.9;
                let freq = (130.0 * pitch) * (-tm * 6.5).exp() + 34.0;
                let body = (TAU * freq * tm).sin() * (-tm * 6.0).exp() * 0.95;
                lp += (ns - lp) * 0.14;
                let crumble =
                    lp * (1.0 - u).powf(1.5) * (0.5 + 0.5 * (TAU * 26.0 * tm).sin()) * 0.7;
                trans + body + crumble
            }
            "pickup" => {
                // Chime kristal 2-nada naik berkilau
                let f1 = 587.33 * pitch; // D5
                let f2 = 880.0 * pitch; // A5
                // fasa nada kedua melanjutkan nada pertama, supaya pergantiannya tidak berbunyi klik
                let ganti = durasi * 0.35;
                let fasa = f1 * tm.min(ganti) + f2 * (tm - ganti).max(0.);
                let env = (tm / 0.008).min(1.0) * (-tm * 5.5).exp();
                ((TAU * fasa).sin() + 0.35 * (TAU * fasa * 2.0).sin()) * env * 0.8
            }
            "dash" => {
                // Angin cepat menyapu naik-turun
                lp += (ns - lp) * 0.22;
                let env = (tm / 0.015).min(1.0) * (1.0 - u).powf(1.4);
                let sub = (TAU * (240.0 * pitch * (1.0 - 0.5 * u)) * tm).sin() * 0.35;
                (lp * 0.85 + sub) * env
            }
            _ => {
                // "hit": klik transient + pukulan sub-bass bertenaga
                let click = ns * (-tm * 120.0).exp() * 0.8;
                let freq = 180.0 * pitch * (-tm * 18.0).exp() + 55.0;
                let punch = (TAU * freq * tm).sin() * (-tm * 14.0).exp() * 1.1;
                click + punch
            }
        };
        // pudar singkat di ujung: tanpa ini suara terpotong dan berbunyi klik
        let pudar = (durasi * 0.25).min(0.01);
        buf[i] = s * ((n - 1 - i) as f64 / sr as f64 / pudar).min(1.);
    }

    let gain = 0.88 / puncak(&buf).max(1e-6);
    buf.iter_mut().for_each(|x| *x *= gain);
    Ok((buf, jenis, durasi))
}

fn buat_mode(t: &str, ke: &str, mode: &str, maks: f64) -> Result<(String, f64), String> {
    let (o, not) = bunyikan(t, mode, None)?;
    let total = o.len();
    let g = (0.89 / puncak(&o).max(1e-9)).min(maks);
    let lompat = (o[0] - o[total - 1]).abs() * g;
    let mx = o.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0., f64::max) * g;
    std::fs::write(ke, wav(&o, g)).map_err(|e| e.to_string())?;
    Ok((
        format!(
            "OK lagu: {:.1} detik, {not} bunyi, puncak {:.2} dB, lompatan di sambungan {lompat:.4} (terbesar di dalam lagu {mx:.4})",
            total as f64 / SR as f64,
            20. * 0.89f64.log10()
        ),
        g,
    ))
}

/// Gelombang lagu sebelum dikeraskan, dan jumlah bunyinya. `hanya`: satu jalur saja.
pub fn bunyikan(t: &str, mode: &str, hanya: Option<&str>) -> Result<(Vec<f64>, usize), String> {
    let sr = SR;
    let (mut bpm, mut akar, mut skala, mut manusiawi) =
        (120., 0i32, vec![0, 2, 4, 5, 7, 9, 11], 0.0f64);
    let mut akor: Vec<i32> = vec![];
    let mut jalur: Vec<(&str, Vec<&str>)> = vec![];
    for b in t.lines() {
        let w: Vec<&str> = b.split_whitespace().collect();
        match w.first() {
            None => {}
            Some(&"lagu") => {
                for x in &w[1..] {
                    let (k, v) = x.split_once('=').ok_or("harus kunci=nilai")?;
                    match k {
                        "bpm" => bpm = v.parse().map_err(|_| "bpm salah")?,
                        "nada" => {
                            akar = [
                                "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
                            ]
                            .iter()
                            .position(|n| *n == v)
                            .ok_or(format!("nada '{v}' tidak ada"))?
                                as i32
                        }
                        "skala" => {
                            skala = match v {
                                "mayor" | "major" => vec![0, 2, 4, 5, 7, 9, 11],
                                "minor" => vec![0, 2, 3, 5, 7, 8, 10],
                                _ => return Err(format!("skala '{v}' tidak ada")),
                            }
                        }
                        "manusiawi" => manusiawi = v.parse().map_err(|_| "manusiawi salah")?,
                        "lapis" => {}
                        _ => return Err(format!("'{k}' tidak dikenal")),
                    }
                }
            }
            Some(&"akor") => {
                akor = w[1..]
                    .iter()
                    .map(|a| a.parse().map_err(|_| format!("akor '{a}' harus 1-7")))
                    .collect::<Result<_, _>>()?
            }
            Some(j) if hanya.is_some_and(|h| h != *j) => {}
            Some(j) => jalur.push((j, w[1..].to_vec())),
        }
    }
    if akor.is_empty() {
        return Err("akor belum ada".into());
    }
    let lk = 60. / bpm / 4.;
    let per = (lk * sr as f64).round() as usize;
    let total = akor.len() * 16 * per;
    let mut o = vec![0f64; total];
    let mut banyak = 0;
    // nomor not menentukan acakan humanize; harus sama di semua suasana supaya tetap sinkron
    let nomor = Cell::new(0u32);
    let nada = |der: i32, ok: i32| {
        let d = der - 1;
        440. * 2f64.powf(
            (akar + skala[d.rem_euclid(7) as usize] + 12 * (d.div_euclid(7) + ok) - 9) as f64 / 12.,
        )
    };
    let mut simpanan: HashMap<(u8, u64, u64), Vec<f64>> = HashMap::new();
    let mut bunyi = |mulai: usize, f: f64, pj: f64, jenis: u8, v: f64| {
        banyak += 1;
        nomor.set(nomor.get() + 1);
        let (mulai, v) = if manusiawi > 0.0 {
            let mut h = nomor.get().wrapping_mul(747796405).wrapping_add(2891336453);
            h ^= h >> 16;
            let r1 = (h as f64 / u32::MAX as f64) * 2.0 - 1.0;
            h = h.wrapping_mul(277803737);
            h ^= h >> 16;
            let r2 = (h as f64 / u32::MAX as f64) * 2.0 - 1.0;
            let dt = (r1 * 0.010 * manusiawi * sr as f64).round() as isize;
            let m2 = ((mulai as isize + dt).rem_euclid(total as isize)) as usize;
            let v2 = v * (1.0 + r2 * 0.18 * manusiawi);
            (m2, v2)
        } else {
            (mulai, v)
        };
        let n = ((pj + 0.12) * sr as f64) as usize;
        let mut acak = 22222u32;
        let mut gelombang = |i: usize| {
            let t = i as f64 / sr as f64;
            let env = (t / 0.006).min(1.)
                * (-t.min(pj) * [2.2, 3.5, 1.2][jenis.min(2) as usize]).exp()
                // lepasnya mulai dari keras terakhir, jadi tidak ada lompatan
                * (1. - (t - pj) / 0.12).clamp(0., 1.);
            let ujung = ((pj + 0.12 - t) / 0.03).min(1.);
            match jenis {
                0 => {
                    let mut a = 0.;
                    for h in [1., 3., 5.] {
                        if f * h < 9000. {
                            a += (TAU * f * h * t).sin() / (h * h)
                        }
                    }
                    a * env
                }
                1 => ((TAU * f * t).sin() + 0.3 * (TAU * 2. * f * t).sin()) * env,
                2 => (TAU * f * t).sin() * env * 0.7,
                3 => {
                    (TAU * (45. * t + 9. * (1. - (-t * 30.).exp()))).sin()
                        * (-t * 11.).exp()
                        * ujung
                }
                j => {
                    acak ^= acak << 13;
                    acak ^= acak >> 17;
                    acak ^= acak << 5;
                    (acak as f64 / u32::MAX as f64 * 2. - 1.)
                        * (-t * if j == 4 { 20. } else { 70. }).exp()
                        * ujung
                }
            }
        };
        // pola mengulang not yang sama puluhan kali, jadi gelombangnya dihitung sekali saja
        let kunci = (jenis, f.to_bits(), pj.to_bits());
        if !simpanan.contains_key(&kunci) {
            if simpanan.len() >= 128 {
                simpanan.clear()
            }
            simpanan.insert(kunci, (0..n).map(&mut gelombang).collect());
        }
        for (i, s) in simpanan[&kunci].iter().enumerate() {
            o[(mulai + i) % total] += s * v
        }
    }; // ekor bunyi dibungkus ke awal supaya loop nyambung
    // langkah yang kosong di semua jalur drum; suasana bos mengisinya dengan hi-hat tipis
    let mut sunyi = [true; 16];
    for (_, pola) in jalur.iter().filter(|j| j.0 == "drum") {
        for (s, c) in sunyi.iter_mut().zip(pola.join("").chars().cycle()) {
            *s &= c == '.'
        }
    }
    let mut isi_bos = mode == "boss";
    for (j, pola) in &jalur {
        let teks = pola.join("");
        match *j {
            "drum" => {
                if mode == "calm" {
                    let n = teks.chars().cycle().take(16).filter(|c| *c != '.').count();
                    nomor.set(nomor.get() + (n * akor.len()) as u32);
                    continue;
                }
                for bar in 0..akor.len() {
                    for (i, c) in teks.chars().cycle().take(16).enumerate() {
                        let m = (bar * 16 + i) * per;
                        let boost = if mode == "boss" { 1.25 } else { 1.0 };
                        match c {
                            'k' => bunyi(m, 0., 0.2, 3, 0.9 * boost),
                            's' => bunyi(m, 0., 0.15, 4, 0.35 * boost),
                            'h' => bunyi(m, 0., 0.05, 5, 0.14 * boost),
                            '.' => {
                                if isi_bos && sunyi[i] && i % 2 == 1 {
                                    let n = nomor.get();
                                    bunyi(m, 0., 0.04, 5, 0.10);
                                    nomor.set(n);
                                }
                            }
                            _ => return Err(format!("drum '{c}' tidak dikenal")),
                        }
                    }
                }
                isi_bos &= teks.is_empty();
            }
            "bass" | "pad" | "petik" => {
                for (bar, a) in akor.iter().enumerate() {
                    for (i, c) in teks.chars().cycle().take(16).enumerate() {
                        if c == '.' {
                            continue;
                        }
                        let x = c
                            .to_digit(10)
                            .ok_or(format!("{j} '{c}' harus angka atau titik"))?
                            as i32;
                        let m = (bar * 16 + i) * per;
                        match *j {
                            "bass" => bunyi(m, nada(a + x - 1, -2), lk * 2.5, 1, 0.5),
                            "petik" => bunyi(m, nada(a + x - 1, 0), lk * 2., 0, 0.2),
                            _ => {
                                for k in [0, 2, 4] {
                                    bunyi(m, nada(a + k, -1), lk * 15., 2, 0.11)
                                }
                            }
                        }
                    }
                }
            }
            "melodi" => {
                let l: Vec<&str> = pola.iter().filter(|x| **x != "|").copied().collect();
                let mut i = 0;
                while i < l.len() {
                    let mut p = 1;
                    while i + p < l.len() && l[i + p] == "-" {
                        p += 1
                    }
                    if l[i] != "." && l[i] != "-" {
                        let x: i32 = l[i]
                            .parse()
                            .map_err(|_| format!("melodi '{}' harus angka", l[i]))?;
                        bunyi(i * 2 * per, nada(x, 0), lk * 2. * p as f64, 0, 0.42)
                    }
                    i += p
                }
                if l.len() != akor.len() * 8 {
                    return Err(format!(
                        "melodi {} langkah, harusnya {}",
                        l.len(),
                        akor.len() * 8
                    ));
                }
            }
            _ => return Err(format!("jalur '{j}' tidak dikenal")),
        }
    }
    Ok((o, banyak))
}

#[cfg(test)]
mod uji {
    use super::*;

    fn lompatan(s: &[f64]) -> f64 {
        s.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0., f64::max)
    }

    #[test]
    fn efek_berakhir_pelan_dan_tanpa_klik() {
        for j in ["slash", "hit", "shatter", "pickup", "dash", "explosion"] {
            for d in [0.05, 0.12, 0.35] {
                let (s, _, _) = sfx(&format!("efek x jenis={j} durasi={d}")).unwrap();
                let ekor = puncak(&s[s.len() - 20..]);
                assert!(ekor < 0.05, "{j} {d}: {ekor}");
            }
        }
        // pickup hanya gelombang sinus: lompatan besar berarti fasanya putus
        let (s, _, _) = sfx("efek x jenis=pickup").unwrap();
        let tengah = (0.35 * 0.35 * SR as f64) as usize;
        let (di, biasa) = (
            lompatan(&s[tengah - 3..tengah + 3]),
            lompatan(&s[tengah + 200..tengah + 800]),
        );
        assert!(di <= biasa * 1.1, "{di} {biasa}");
    }

    #[test]
    fn not_berhenti_tanpa_lompatan() {
        // pad ditahan 15 langkah, lalu dilepas; sekitar lepasnya tidak boleh ada klik
        let (s, _) = bunyikan("lagu bpm=90\nakor 1 1\npad 1...............", "full", None).unwrap();
        let lepas = (60. / 90. / 4. * 15. * SR as f64) as usize;
        let (di, biasa) = (
            lompatan(&s[lepas - 5..lepas + 5]),
            lompatan(&s[lepas - 2000..lepas - 100]),
        );
        assert!(di <= biasa * 1.1, "{di} {biasa}");
    }

    #[test]
    fn semua_suasana_tetap_sinkron() {
        let t = "lagu manusiawi=1\nakor 1 4\ndrum k.s.\nmelodi 1 2 3 4 5 4 3 2 1 . . . 5 . . .";
        let u = |m| bunyikan(t, m, None).unwrap().0;
        let (lengkap, tenang) = (u("full"), u("calm"));
        let drum = bunyikan(t, "full", Some("drum")).unwrap().0;
        let beda = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum::<f64>();
        // lengkap dikurangi drum harus persis melodi di suasana tenang
        let sisa: Vec<f64> = lengkap.iter().zip(&drum).map(|(a, b)| a - b).collect();
        assert!(beda(&sisa, &tenang) < 1e-6);
    }

    #[test]
    fn dua_jalur_drum_tidak_menggandakan_isian_bos() {
        let n = |t: &str| bunyikan(t, "boss", None).unwrap().1;
        let satu = n("lagu\nakor 1\ndrum k.......s.......");
        assert_eq!(satu, 2 + 8);
        assert_eq!(
            n("lagu\nakor 1\ndrum k.......s.......\ndrum hh.............."),
            4 + 7
        );
    }
}
