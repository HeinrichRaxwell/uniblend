//! Satu tabel perintah. Dari sini datang pemeriksaan resep, saran salah ketik, batas nilai,
//! dan kata kunci Inggris/Indonesia. Keluarannya resep seragam (Indonesia) untuk pembaca.

pub const MAKS_BYTE: usize = 64 * 1024;
pub const MAKS_BARIS: usize = 2000;
pub const MAKS_SALINAN: usize = 1024;
pub const MAKS_SEGITIGA: usize = 200_000;
pub const MAKS_BERAT: usize = 16;
const MAKS_BUNYI: usize = 32;

#[derive(Clone, Copy)]
pub enum Jenis {
    /// angka dalam batas
    A(f64, f64),
    /// bilangan bulat dalam batas
    B(f64, f64),
    /// daftar angka: paling sedikit, paling banyak, batas tiap angka
    D(usize, usize, f64, f64),
    /// profil r,y;r,y
    P,
    /// nama atau daftar nama
    N,
    Warna,
    /// warna, atau none untuk menghapus
    Cat,
    /// titik x,y dalam piksel
    Titik,
    /// garis luar x,y;x,y;...
    Garis,
    /// jalur x,y,z;x,y,z;...
    Jalur,
    /// potongan lebur: x,y,z,r atau x,y,z,r,x,y,z,r
    Gumpal,
    /// piksel x,y;x,y;... paling sedikit satu
    Bintang,
    /// daftar warna #rrggbb,#rrggbb
    Palet,
    Pilih(&'static [&'static str]),
}
use Jenis::*;

pub struct Kunci {
    pub id: &'static str,
    pub en: &'static str,
    pub jenis: Jenis,
    pub wajib: bool,
}
const fn k(id: &'static str, en: &'static str, jenis: Jenis) -> Kunci {
    Kunci {
        id,
        en,
        jenis,
        wajib: false,
    }
}
const fn w(id: &'static str, en: &'static str, jenis: Jenis) -> Kunci {
    Kunci {
        id,
        en,
        jenis,
        wajib: true,
    }
}

pub struct Perintah {
    pub id: &'static str,
    pub en: &'static str,
    pub kunci: &'static [Kunci],
}

const JAUH: f64 = 100.;
const DI: Kunci = k("di", "at", D(3, 3, -JAUH, JAUH));
const X: Kunci = k("x", "x", D(1, 64, -JAUH, JAUH));
const Y: Kunci = k("y", "y", D(1, 64, -JAUH, JAUH));
const N_: Kunci = k("n", "n", B(1., 1024.));
const SEG: Kunci = k("seg", "seg", B(1., 256.));
const SUDUT: Kunci = k("sudut", "angle", A(0., 180.));
const PUTAR: Kunci = k("putar", "rotate", D(3, 3, -360., 360.));
const UKURAN_SISI: Jenis = D(3, 3, 0.001, JAUH);

static BENDA: &[Perintah] = &[
    Perintah {
        id: "mat",
        en: "mat",
        kunci: &[
            k("kasar", "roughness", A(0., 1.)),
            k("logam", "metallic", A(0., 1.)),
        ],
    },
    Perintah {
        id: "lathe",
        en: "lathe",
        kunci: &[
            PUTAR,
            w("p", "p", P),
            k("halus", "smooth", B(1., 8.)),
            k("tebal", "thickness", A(0., 10.)),
            k("arc", "arc", A(0.1, 360.)),
            SEG,
            DI,
            X,
            Y,
            N_,
            SUDUT,
        ],
    },
    Perintah {
        id: "band",
        en: "band",
        kunci: &[
            PUTAR,
            w("ikut", "follow", N),
            w("y", "y", D(1, 64, -JAUH, JAUH)),
            k("l", "width", A(0.001, 10.)),
            k("tebal", "thickness", A(0.001, 10.)),
            SEG,
            DI,
            N_,
            SUDUT,
        ],
    },
    Perintah {
        id: "box",
        en: "box",
        kunci: &[
            PUTAR,
            w("s", "size", UKURAN_SISI),
            k("bevel", "bevel", A(0., 10.)),
            DI,
            X,
            Y,
            N_,
            SUDUT,
        ],
    },
    Perintah {
        id: "busur",
        en: "arch",
        kunci: &[
            PUTAR,
            k("r", "radius", A(0.001, JAUH)),
            k("tebal", "thickness", A(0., JAUH)),
            k("l", "length", A(0.001, JAUH)),
            k("dari", "from", A(-360., 360.)),
            k("ke", "to", A(-360., 360.)),
            SEG,
            DI,
            X,
            Y,
            N_,
            SUDUT,
        ],
    },
    Perintah {
        id: "lubang",
        en: "cut",
        kunci: &[
            PUTAR,
            k("s", "size", UKURAN_SISI),
            k("r", "radius", A(0.001, JAUH)),
            k("l", "length", A(0.001, JAUH)),
            SEG,
            DI,
        ],
    },
    Perintah {
        id: "pohon",
        en: "tree",
        kunci: &[
            PUTAR,
            w("daun", "leaves", N),
            w("tajuk", "crown", D(3, 3, 0.05, 30.)),
            w("tengah", "center", D(3, 3, -30., 30.)),
            k("seed", "seed", B(0., 1e9)),
            k("batang", "trunk", A(0.01, 5.)),
            k("gumpal", "clumps", B(1., 64.)),
            k("rdaun", "leaf_radius", A(0.05, 10.)),
            k("segitiga", "triangles", B(100., 50_000.)),
            k("titik", "points", B(10., 2000.)),
            k("langkah", "step", A(0.05, 5.)),
            DI,
            X,
            Y,
            N_,
            SUDUT,
        ],
    },
    Perintah {
        id: "engsel",
        en: "hinge",
        kunci: &[
            w("di", "at", D(3, 3, -JAUH, JAUH)),
            w("sumbu", "axis", Pilih(&["x", "y", "z"])),
            w("bagian", "parts", N),
        ],
    },
    Perintah {
        id: "anim",
        en: "anim",
        kunci: &[
            w("engsel", "hinge", N),
            k(
                "jenis",
                "type",
                Pilih(&["putar", "geser", "rotate", "move"]),
            ),
        ],
    },
    Perintah {
        id: "sprite",
        en: "sprite",
        kunci: &[
            k("frame", "frames", B(1., 64.)),
            k("ukuran", "size", B(8., 512.)),
            k("kamera", "camera", D(2, 2, -360., 360.)),
            k("warna", "colors", B(2., 16.)),
        ],
    },
    Perintah {
        id: "tarik",
        en: "extrude",
        kunci: &[
            w("p", "p", Garis),
            w("l", "depth", A(0.001, JAUH)),
            PUTAR,
            DI,
            X,
            Y,
            N_,
            SUDUT,
        ],
    },
    Perintah {
        id: "pipa",
        en: "pipe",
        kunci: &[
            w("p", "path", Jalur),
            k("r", "radius", D(1, 2, 0.002, 10.)),
            k("halus", "smooth", B(1., 8.)),
            k("seg", "seg", B(3., 64.)),
            PUTAR,
            DI,
            X,
            Y,
            N_,
            SUDUT,
        ],
    },
    Perintah {
        id: "lebur",
        en: "blob",
        kunci: &[
            w("p", "pieces", Gumpal),
            k("k", "blend", A(0.001, 2.)),
            k("benjol", "bumps", A(0., 0.5)),
            k("segitiga", "triangles", B(100., 20_000.)),
            PUTAR,
            DI,
            X,
            Y,
            N_,
            SUDUT,
        ],
    },
];

const fn s(id: &'static str, en: &'static str) -> Kunci {
    k(id, en, A(0.5, 2.0))
}
static ORANG: &[Perintah] = &[
    Perintah {
        id: "orang",
        en: "character",
        kunci: &[
            s("kepala", "head"),
            s("kaki", "legs"),
            s("lengan", "arms"),
            s("bahu", "shoulders"),
            s("pinggang", "waist"),
            s("gemuk", "weight"),
            s("rahang", "jaw"),
            s("pipi", "cheeks"),
            s("dagu", "chin"),
            s("mata", "eyes"),
            s("hidung", "nose"),
            s("mulut", "mouth"),
            s("telinga", "ears"),
            s("alis", "brows"),
            k("jarakmata", "eye_gap", A(-1., 1.)),
            k("miringmata", "eye_tilt", A(-1., 1.)),
            k("senyum", "smile", A(0., 1.)),
            k("kedip", "blink", A(0., 1.)),
            k("buka", "open", A(0., 1.)),
            k("marah", "angry", A(0., 1.)),
            k(
                "rambut",
                "hair",
                Pilih(&[
                    "acak", "cepak", "bob", "ikal", "botak", "messy", "buzz", "curly", "bald",
                ]),
            ),
            k("seed", "seed", B(0., 1e9)),
            k("detail", "detail", B(0., 2.)),
        ],
    },
    Perintah {
        id: "warna",
        en: "color",
        kunci: &[
            k("kulit", "skin", Warna),
            k("rambut", "hair", Warna),
            k("baju", "shirt", Warna),
            k("celana", "pants", Warna),
            k("sepatu", "shoes", Warna),
            k("mata", "eyes", Warna),
        ],
    },
    Perintah {
        id: "gerak",
        en: "motion",
        kunci: &[],
    },
    Perintah {
        id: "sprite",
        en: "sprite",
        kunci: &[
            k("frame", "frames", B(1., 64.)),
            k("ukuran", "size", B(8., 512.)),
            k("putar", "yaw", A(-360., 360.)),
            k("tunduk", "pitch", A(-90., 90.)),
        ],
    },
];

static LAGU: &[Perintah] = &[
    Perintah {
        id: "lagu",
        en: "song",
        kunci: &[
            k("bpm", "bpm", A(40., 300.)),
            k(
                "nada",
                "key",
                Pilih(&[
                    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
                ]),
            ),
            k("skala", "scale", Pilih(&["mayor", "minor", "major"])),
        ],
    },
    Perintah {
        id: "akor",
        en: "chords",
        kunci: &[],
    },
    Perintah {
        id: "melodi",
        en: "melody",
        kunci: &[],
    },
    Perintah {
        id: "petik",
        en: "pluck",
        kunci: &[],
    },
    Perintah {
        id: "bass",
        en: "bass",
        kunci: &[],
    },
    Perintah {
        id: "pad",
        en: "pad",
        kunci: &[],
    },
    Perintah {
        id: "drum",
        en: "drum",
        kunci: &[],
    },
];

const CAT: Kunci = w("warna", "color", Cat);
const FRAME: Kunci = k("frame", "frames", D(1, 32, 1., 32.));
const PIKSEL: Jenis = D(2, 2, -1024., 1024.);
static GAMBAR: &[Perintah] = &[
    Perintah {
        id: "gambar",
        en: "art",
        kunci: &[
            k("s", "size", D(1, 2, 4., 512.)),
            k("frame", "frames", B(1., 32.)),
            k("tepi", "outline", Warna),
            k("halus", "smooth", B(0., 1.)),
            k("ms", "ms", D(1, 32, 10., 10_000.)),
        ],
    },
    Perintah {
        id: "palet",
        en: "palette",
        kunci: &[
            w("daftar", "colors", Palet),
            k("ketat", "strict", B(0., 1.)),
        ],
    },
    Perintah {
        id: "lapis",
        en: "layer",
        kunci: &[
            k("pekat", "opacity", A(0., 1.)),
            k(
                "campur",
                "blend",
                Pilih(&["normal", "multiply", "screen", "add"]),
            ),
            k("tampak", "visible", B(0., 1.)),
            k("berkas", "file", N),
        ],
    },
    Perintah {
        id: "tag",
        en: "tag",
        kunci: &[
            w("frame", "frames", D(1, 2, 1., 32.)),
            k("ms", "ms", B(10., 10_000.)),
            k(
                "arah",
                "direction",
                Pilih(&["forward", "reverse", "pingpong"]),
            ),
        ],
    },
    Perintah {
        id: "titik",
        en: "pixel",
        kunci: &[CAT, w("p", "p", Bintang), FRAME],
    },
    Perintah {
        id: "ember",
        en: "fill",
        kunci: &[CAT, w("di", "at", PIKSEL), FRAME],
    },
    Perintah {
        id: "arsir",
        en: "dither",
        kunci: &[
            CAT,
            k("warna2", "color2", Cat),
            k("di", "at", PIKSEL),
            k("s", "size", D(1, 2, 1., 1024.)),
            k("peluang", "density", A(0., 1.)),
            k("pola", "pattern", Pilih(&["bayer", "random"])),
            k("seed", "seed", B(0., 1e9)),
            FRAME,
        ],
    },
    Perintah {
        id: "kotak",
        en: "rect",
        kunci: &[
            CAT,
            k("di", "at", PIKSEL),
            k("s", "size", D(1, 2, 0.5, 1024.)),
            k("r", "radius", A(0., 512.)),
            FRAME,
        ],
    },
    Perintah {
        id: "bulat",
        en: "circle",
        kunci: &[
            CAT,
            k("di", "at", PIKSEL),
            k("r", "radius", D(1, 2, 0.5, 1024.)),
            FRAME,
        ],
    },
    Perintah {
        id: "poli",
        en: "poly",
        kunci: &[CAT, w("p", "p", Titik), FRAME],
    },
    Perintah {
        id: "garis",
        en: "line",
        kunci: &[
            CAT,
            w("p", "p", Titik),
            k("l", "width", A(0.5, 256.)),
            FRAME,
        ],
    },
    Perintah {
        id: "bintik",
        en: "noise",
        kunci: &[
            CAT,
            k("peluang", "density", A(0., 1.)),
            k("seed", "seed", B(0., 1e9)),
            FRAME,
        ],
    },
];
static EFEK: &[Perintah] = &[
    Perintah {
        id: "efek",
        en: "sfx",
        kunci: &[],
    },
    Perintah {
        id: "bunyi",
        en: "tone",
        kunci: &[
            k(
                "gelombang",
                "wave",
                Pilih(&["square", "sine", "saw", "triangle", "noise"]),
            ),
            k("frek", "freq", D(1, 8, 20., 12000.)),
            k("lama", "time", A(0.01, 3.)),
            k("keras", "vol", A(0., 1.)),
            k("mulai", "start", A(0., 3.)),
            k("luruh", "decay", A(0., 30.)),
        ],
    },
];
static UBIN: &[Perintah] = &[
    Perintah {
        id: "ubin",
        en: "tileset",
        kunci: &[
            k("s", "size", B(8., 64.)),
            k("isi", "tiles", Pilih(&["47", "16"])),
            k("variasi", "variations", B(1., 8.)),
            k("seed", "seed", B(0., 1e9)),
        ],
    },
    Perintah {
        id: "dasar",
        en: "base",
        kunci: &[WARNA_UBIN, TEKSTUR, RINCI, DARI, JAHIT],
    },
    Perintah {
        id: "medan",
        en: "terrain",
        kunci: &[
            WARNA_UBIN,
            TEKSTUR,
            RINCI,
            DARI,
            JAHIT,
            TEPI,
            k("dalam", "depth", B(0., 21.)),
            k("kilau", "rim", B(0., 4.)),
            k("bayang", "shade", B(0., 8.)),
            k("bulat", "round", B(0., 32.)),
        ],
    },
    Perintah {
        id: "tudung",
        en: "cap",
        kunci: &[
            WARNA_UBIN,
            TEKSTUR,
            RINCI,
            DARI,
            JAHIT,
            TEPI,
            k("dalam", "depth", B(1., 32.)),
        ],
    },
];
const WARNA_UBIN: Kunci = k("warna", "color", Palet);
const TEKSTUR: Kunci = k("tekstur", "texture", Pilih(crate::ubin::TEKSTUR));
const RINCI: Kunci = k("rinci", "detail", A(0., 1.));
const DARI: Kunci = k("dari", "from", N);
const JAHIT: Kunci = k("jahit", "mend", B(0., 1.));
const TEPI: Kunci = k(
    "tepi",
    "edge",
    Pilih(&["grass", "stone", "soft", "straight"]),
);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Macam {
    Benda,
    Orang,
    Lagu,
    Gambar,
    Efek,
    Ubin,
}

pub fn daftar_perintah(m: Macam) -> &'static [Perintah] {
    match m {
        Macam::Benda => BENDA,
        Macam::Orang => ORANG,
        Macam::Lagu => LAGU,
        Macam::Gambar => GAMBAR,
        Macam::Efek => EFEK,
        Macam::Ubin => UBIN,
    }
}

/// Buang komentar: `#` di awal baris, atau token `#...` yang bukan warna.
pub fn tanpa_komentar(baris: &str) -> &str {
    if baris.trim_start().starts_with('#') {
        return "";
    }
    let mut mulai = 0;
    for t in baris.split(char::is_whitespace) {
        if t.starts_with('#') && !warna_sah(t) {
            return &baris[..mulai];
        }
        mulai += t.len()
            + baris[mulai + t.len()..]
                .chars()
                .next()
                .map_or(0, char::len_utf8);
    }
    baris
}
pub fn warna_sah(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn macam(teks: &str) -> Macam {
    match teks
        .lines()
        .filter_map(|b| tanpa_komentar(b).split_whitespace().next())
        .next()
    {
        Some("orang" | "character") => Macam::Orang,
        Some("lagu" | "song") => Macam::Lagu,
        Some("gambar" | "art") => Macam::Gambar,
        Some("efek" | "sfx") => Macam::Efek,
        Some("ubin" | "tileset") => Macam::Ubin,
        _ => Macam::Benda,
    }
}

fn jarak(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut r: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut diag = r[0];
        r[0] = i + 1;
        for j in 0..b.len() {
            let n = (diag + (x != b[j]) as usize)
                .min(r[j] + 1)
                .min(r[j + 1] + 1);
            diag = r[j + 1];
            r[j + 1] = n;
        }
    }
    r[b.len()]
}
fn saran<'a>(salah: &str, pilihan: impl Iterator<Item = &'a str>) -> String {
    pilihan
        .map(|p| (jarak(salah, p), p))
        .min()
        .filter(|(d, p)| *d <= 2 && *d < p.len().max(salah.len()))
        .map_or(String::new(), |(_, p)| format!(". Maksudnya '{p}'?"))
}

fn angka(v: &str, lo: f64, hi: f64) -> Result<f64, String> {
    let x: f64 = v.parse().map_err(|_| format!("'{v}' bukan angka"))?;
    if !x.is_finite() || x < lo || x > hi {
        return Err(format!("nilai {v} di luar batas {lo} sampai {hi}"));
    }
    Ok(x)
}
fn periksa(j: Jenis, v: &str) -> Result<(), String> {
    match j {
        A(lo, hi) => {
            angka(v, lo, hi)?;
        }
        B(lo, hi) => {
            if angka(v, lo, hi)?.fract() != 0. {
                return Err(format!("'{v}' harus bilangan bulat"));
            }
        }
        D(min, maks, lo, hi) => {
            let l: Vec<&str> = v.split(',').collect();
            if l.len() < min || l.len() > maks {
                return Err(if min == maks {
                    format!("'{v}' harus {min} angka")
                } else {
                    format!("daftar '{v}' harus {min} sampai {maks} angka")
                });
            }
            for x in l {
                angka(x, lo, hi)?;
            }
        }
        P => {
            let t: Vec<&str> = v.split(';').collect();
            if t.len() < 2 || t.len() > 64 {
                return Err("profil butuh 2 sampai 64 titik r,y".into());
            }
            for x in &t {
                let d: Vec<&str> = x.split(',').collect();
                if d.len() != 2 {
                    return Err(format!("titik '{x}' harus r,y"));
                }
                angka(d[0], 0., JAUH)?;
                angka(d[1], -JAUH, JAUH)?;
            }
            if t.windows(2).any(|p| p[0] == p[1]) {
                return Err("dua titik profil berurutan tidak boleh sama".into());
            }
        }
        N => {
            if v.is_empty() {
                return Err("nama kosong".into());
            }
        }
        Garis => {
            let p: Vec<(f64, f64)> = v
                .split(';')
                .map(|t| {
                    let (x, y) = t
                        .split_once(',')
                        .ok_or_else(|| format!("titik '{t}' harus x,y"))?;
                    Ok((angka(x, -JAUH, JAUH)?, angka(y, -JAUH, JAUH)?))
                })
                .collect::<Result<_, String>>()?;
            if p.len() < 3 || p.len() > 128 {
                return Err("garis luar butuh 3 sampai 128 titik".into());
            }
            if bersilangan(&p) {
                return Err("garis luar bersilangan atau menyentuh dirinya sendiri".into());
            }
        }
        Jalur => {
            let t: Vec<&str> = v.split(';').collect();
            if t.len() < 2 || t.len() > 32 {
                return Err("jalur butuh 2 sampai 32 titik x,y,z".into());
            }
            for x in &t {
                periksa(D(3, 3, -JAUH, JAUH), x)?;
            }
            if t.windows(2).any(|p| p[0] == p[1]) {
                return Err("dua titik jalur berurutan tidak boleh sama".into());
            }
        }
        Gumpal => {
            let t: Vec<&str> = v.split(';').collect();
            if t.len() > 64 {
                return Err("paling banyak 64 potongan".into());
            }
            for x in t {
                let d: Vec<&str> = x.split(',').collect();
                if d.len() != 4 && d.len() != 8 {
                    return Err(format!("potongan '{x}' harus x,y,z,r atau x,y,z,r,x,y,z,r"));
                }
                for (i, a) in d.iter().enumerate() {
                    if i % 4 == 3 {
                        angka(a, 0.01, 10.)?;
                    } else {
                        angka(a, -30., 30.)?;
                    }
                }
            }
        }
        Cat => {
            if v != "none" {
                periksa(Warna, v)?
            }
        }
        Titik => {
            let p: Vec<&str> = v.split(';').collect();
            if p.len() < 2 || p.len() > 128 {
                return Err("butuh 2 sampai 128 titik x,y".into());
            }
            for x in p {
                periksa(D(2, 2, -1024., 1024.), x)?;
            }
        }
        Bintang => {
            let p: Vec<&str> = v.split(';').collect();
            if p.len() > 1024 {
                return Err("paling banyak 1024 titik per baris".into());
            }
            for x in p {
                periksa(D(2, 2, -1024., 1024.), x)?;
            }
        }
        Palet => {
            let p: Vec<&str> = v.split(',').collect();
            if p.len() > 256 {
                return Err("palet paling banyak 256 warna".into());
            }
            for x in p {
                periksa(Warna, x)?;
            }
        }
        Warna => {
            if !warna_sah(v) {
                return Err(format!("warna '{v}' salah, contoh #8f5a2e"));
            }
        }
        Pilih(l) => {
            if !l.contains(&v) {
                return Err(format!("'{v}' tidak ada, yang ada: {}", l.join(", ")));
            }
        }
    }
    Ok(())
}

/// apakah dua sisi yang tidak bertetangga saling memotong atau bersentuhan
fn bersilangan(p: &[(f64, f64)]) -> bool {
    let n = p.len();
    let arah = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| {
        let v = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
        if v.abs() < 1e-12 { 0. } else { v.signum() }
    };
    let di_kotak = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| {
        c.0 >= a.0.min(b.0) && c.0 <= a.0.max(b.0) && c.1 >= a.1.min(b.1) && c.1 <= a.1.max(b.1)
    };
    (0..n).any(|i| {
        (i + 1..n).any(|j| {
            if p[i] == p[j] {
                return true;
            }
            if j == i + 1 || (i == 0 && j == n - 1) {
                return false;
            }
            let (a, b, c, d) = (p[i], p[(i + 1) % n], p[j], p[(j + 1) % n]);
            let (x, y, z, w) = (arah(a, b, c), arah(a, b, d), arah(c, d, a), arah(c, d, b));
            (x * y < 0. && z * w < 0.)
                || (x == 0. && di_kotak(a, b, c))
                || (y == 0. && di_kotak(a, b, d))
                || (z == 0. && di_kotak(c, d, a))
                || (w == 0. && di_kotak(c, d, b))
        })
    })
}

/// Periksa satu baris, kembalikan bentuk seragamnya.
fn baris_seragam(m: Macam, w: &[&str]) -> Result<String, String> {
    let daftar = daftar_perintah(m);
    let p = daftar
        .iter()
        .find(|p| p.id == w[0] || p.en == w[0])
        .ok_or_else(|| {
            format!(
                "perintah '{}' tidak dikenal{}",
                w[0],
                saran(w[0], daftar.iter().flat_map(|p| [p.id, p.en]))
            )
        })?;
    let inggris = w[0] == p.en;
    let mut o = vec![p.id.to_string()];
    if m == Macam::Lagu && p.id != "lagu" {
        o.extend(w[1..].iter().map(|s| s.to_string()));
        return Ok(o.join(" "));
    }
    let mut ada: Vec<&str> = vec![];
    let mut posisi = 0;
    for t in &w[1..] {
        if let Some((n, v)) = t.split_once('=') {
            let kc = p
                .kunci
                .iter()
                .find(|k| k.id == n || k.en == n)
                .ok_or_else(|| {
                    format!(
                        "kunci '{n}' tidak dikenal di '{}'{}",
                        w[0],
                        saran(n, p.kunci.iter().map(|k| if inggris { k.en } else { k.id }))
                    )
                })?;
            if ada.contains(&kc.id) {
                return Err(format!("kunci '{n}' ditulis dua kali"));
            }
            periksa(kc.jenis, v).map_err(|e| format!("{n}: {e}"))?;
            ada.push(kc.id);
            o.push(format!("{}={v}", kc.id));
        } else {
            posisi += 1;
            if m == Macam::Benda && p.id == "mat" && posisi == 2 && !warna_sah(t) {
                return Err(format!("warna '{t}' salah, contoh #8f5a2e"));
            }
            if m == Macam::Benda && p.id == "anim" && posisi >= 2 {
                let (d, s) = t
                    .split_once(':')
                    .ok_or_else(|| format!("'{t}' harus detik:sudut"))?;
                angka(d, 0., 600.)?;
                angka(s, -36_000., 36_000.)?;
            }
            o.push(t.to_string());
        }
    }
    for kc in p.kunci.iter().filter(|k| k.wajib) {
        if !ada.contains(&kc.id) {
            return Err(format!(
                "'{}=' belum ada",
                if inggris { kc.en } else { kc.id }
            ));
        }
    }
    if m == Macam::Benda && p.id == "anim" && posisi < 3 {
        return Err("anim butuh minimal dua detik:sudut".into());
    }
    Ok(o.join(" "))
}

/// Periksa seluruh resep. Berhasil: resep seragam dengan nomor baris yang sama.
pub fn seragamkan(teks: &str) -> Result<String, String> {
    if teks.len() > MAKS_BYTE {
        return Err(format!("resep lebih dari {} KB", MAKS_BYTE / 1024));
    }
    if teks.lines().count() > MAKS_BARIS {
        return Err(format!("resep lebih dari {MAKS_BARIS} baris"));
    }
    let m = macam(teks);
    let berat = teks
        .lines()
        .filter(|b| {
            matches!(
                b.split_whitespace().next(),
                Some("pohon" | "tree" | "lebur" | "blob")
            )
        })
        .count();
    if berat > MAKS_BERAT {
        return Err(format!(
            "paling banyak {MAKS_BERAT} pohon dan lebur per resep"
        ));
    }
    let (mut o, mut salah, mut isi) = (vec![], vec![], false);
    for (no, baris) in teks.lines().enumerate() {
        let w: Vec<&str> = tanpa_komentar(baris).split_whitespace().collect();
        if w.is_empty() {
            o.push(String::new());
            continue;
        }
        isi = true;
        match baris_seragam(m, &w) {
            Ok(b) => o.push(b),
            Err(e) => {
                if salah.len() < 5 {
                    salah.push(format!("baris {}: {e}", no + 1))
                }
                o.push(String::new())
            }
        }
    }
    if !isi {
        return Err("resep kosong".into());
    }
    if !salah.is_empty() {
        return Err(salah.join("\n"));
    }
    let hasil = o.join("\n");
    if m == Macam::Efek && hasil.lines().filter(|b| b.starts_with("bunyi")).count() > MAKS_BUNYI {
        return Err(format!("paling banyak {MAKS_BUNYI} bunyi per efek"));
    }
    if m == Macam::Lagu {
        periksa_lagu(&hasil)?
    }
    if m == Macam::Benda {
        periksa_tebal(&hasil)?
    }
    Ok(hasil)
}

fn periksa_lagu(t: &str) -> Result<(), String> {
    let (mut bpm, mut bar) = (120., 0);
    for (no, b) in t.lines().enumerate() {
        let w: Vec<&str> = b.split_whitespace().collect();
        match w.first() {
            Some(&"lagu") => {
                for x in &w[1..] {
                    if let Some(v) = x.strip_prefix("bpm=") {
                        bpm = v.parse().unwrap_or(120.)
                    }
                }
            }
            Some(&"akor") => {
                bar = w.len() - 1;
                if let Some(a) = w[1..]
                    .iter()
                    .find(|a| !matches!(a.parse::<i32>(), Ok(1..=7)))
                {
                    return Err(format!("baris {}: akor '{a}' harus 1-7", no + 1));
                }
            }
            Some(&"melodi") => {
                if let Some(a) = w[1..].iter().find(|a| {
                    !matches!(**a, "-" | "." | "|") && !matches!(a.parse::<i32>(), Ok(-14..=21))
                }) {
                    return Err(format!(
                        "baris {}: melodi '{a}' harus angka -14 sampai 21, '-', atau '.'",
                        no + 1
                    ));
                }
            }
            _ => {}
        }
    }
    if bar as f64 * 240. / bpm > 300. {
        return Err("lagu lebih dari 5 menit".into());
    }
    Ok(())
}
/// kulit tidak boleh lebih tebal dari jari-jarinya
fn periksa_tebal(t: &str) -> Result<(), String> {
    for (no, b) in t.lines().enumerate() {
        let w: Vec<&str> = b.split_whitespace().collect();
        let ambil = |n: &str| w.iter().find_map(|t| t.strip_prefix(n));
        let tebal: f64 = ambil("tebal=").and_then(|v| v.parse().ok()).unwrap_or(0.);
        let batas = match w.first() {
            Some(&"lathe") => ambil("p=").map(|p| {
                p.split(';')
                    .filter_map(|t| t.split(',').next()?.parse::<f64>().ok())
                    .fold(0., f64::max)
            }),
            Some(&"busur") => Some(ambil("r=").and_then(|v| v.parse().ok()).unwrap_or(1.)),
            _ => None,
        };
        if let Some(r) = batas
            && tebal > 0.
            && tebal >= r
        {
            return Err(format!(
                "baris {}: tebal {tebal} harus lebih kecil dari jari-jari {r}",
                no + 1
            ));
        }
    }
    Ok(())
}
