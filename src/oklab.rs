//! Warna OKLab (rumus publik Björn Ottosson): jarak dua titik mendekati beda yang dilihat mata.

pub type Lab = [f64; 3];

pub fn dari_rgb(c: [u8; 3]) -> Lab {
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
        0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
    ]
}

fn linear(c: Lab) -> [f64; 3] {
    let l = (c[0] + 0.3963377774 * c[1] + 0.2158037573 * c[2]).powi(3);
    let m = (c[0] - 0.1055613458 * c[1] - 0.0638541728 * c[2]).powi(3);
    let s = (c[0] - 0.0894841775 * c[1] - 1.291485548 * c[2]).powi(3);
    [
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
    ]
}

/// warna di luar sRGB dikurangi jenuhnya, jadi terang dan ronanya tetap
pub fn ke_rgb(c: Lab) -> [u8; 3] {
    let c = [c[0].clamp(0., 1.), c[1], c[2]];
    let muat = |v: [f64; 3]| v.iter().all(|x| (-1e-4..=1.0001).contains(x));
    let mut hasil = linear(c);
    for i in (0..20).rev() {
        if muat(hasil) {
            break;
        }
        let k = i as f64 / 20.;
        hasil = linear([c[0], c[1] * k, c[2] * k]);
    }
    hasil.map(|v| {
        let v = v.clamp(0., 1.);
        let v = if v <= 0.0031308 {
            v * 12.92
        } else {
            1.055 * v.powf(1. / 2.4) - 0.055
        };
        (v * 255.).round() as u8
    })
}

pub fn jarak(a: Lab, b: Lab) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}
/// kejenuhan; di bawah kira-kira 0.03 mata melihatnya abu-abu
pub fn jenuh(c: Lab) -> f64 {
    c[1].hypot(c[2])
}
/// rona dalam derajat, 0 sampai 360
pub fn rona(c: Lab) -> f64 {
    c[2].atan2(c[1]).to_degrees().rem_euclid(360.)
}
/// beda dua sudut, 0 sampai 180
pub fn beda_sudut(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(360.);
    d.min(360. - d)
}

const KUNING: f64 = 105.;
const BIRU: f64 = 280.;

fn geser(c: Lab, dl: f64, tuju: f64, derajat: f64) -> [u8; 3] {
    let h = rona(c);
    let beda = (tuju - h + 540.).rem_euclid(360.) - 180.;
    let h = (h + beda.clamp(-derajat, derajat)).to_radians();
    let j = jenuh(c);
    ke_rgb([(c[0] + dl).clamp(0.05, 0.98), j * h.cos(), j * h.sin()])
}
/// lebih gelap sebesar `dl`, rona bergeser ke biru paling banyak `derajat`
pub fn teduh(c: Lab, dl: f64, derajat: f64) -> [u8; 3] {
    geser(c, -dl, BIRU, derajat)
}
/// lebih terang sebesar `dl`, rona bergeser ke kuning paling banyak `derajat`
pub fn terang(c: Lab, dl: f64, derajat: f64) -> [u8; 3] {
    geser(c, dl, KUNING, derajat)
}
/// Seberapa jauh cahaya lebih dekat ke kuning daripada bayangannya, dalam derajat.
/// Positif: cara yang lazim. Nol: gradasi hanya berubah terangnya.
pub fn geser_rona(gelap: Lab, terang: Lab) -> f64 {
    beda_sudut(rona(gelap), KUNING) - beda_sudut(rona(terang), KUNING)
}

pub fn hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn bolak_balik_dan_acuan() {
        for c in [
            [0, 0, 0],
            [255, 255, 255],
            [255, 0, 0],
            [63, 174, 85],
            [20, 50, 30],
        ] {
            assert_eq!(ke_rgb(dari_rgb(c)), c)
        }
        // nilai acuan merah dari tulisan Ottosson
        let m = dari_rgb([255, 0, 0]);
        assert!(jarak(m, [0.628, 0.2249, 0.1258]) < 1e-3, "{m:?}");
    }

    #[test]
    fn bayangan_ke_biru_cahaya_ke_kuning() {
        let merah = dari_rgb([224, 54, 79]);
        let gelap = dari_rgb(teduh(merah, 0.15, 15.));
        let terang = dari_rgb(super::terang(merah, 0.12, 15.));
        assert!(gelap[0] < merah[0] && terang[0] > merah[0]);
        assert!(beda_sudut(rona(gelap), BIRU) < beda_sudut(rona(merah), BIRU));
        assert!(beda_sudut(rona(terang), KUNING) < beda_sudut(rona(merah), KUNING));
    }
}
