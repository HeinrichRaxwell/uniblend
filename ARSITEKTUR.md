# Arsitektur UniBlend

UniBlend adalah software open source untuk membuat aset game (3D, sprite 2D, animasi, musik) dari resep teks pendek. Resepnya bisa ditulis orang lewat slider, atau ditulis AI agent seperti Claude Code, Codex, dan Antigravity.

> UniBlend tidak berafiliasi dengan Blender Foundation, Unity Technologies, atau pengembang Sculta. Nama produk mereka disebut hanya untuk menjelaskan kecocokan file dan sumber library.

| | |
| --- | --- |
| Status | Rancangan, dengan prototipe yang sudah jalan di folder `prototipe/` |
| Tanggal | 29 Desember 2026 |
| Lisensi | MIT |
| Bahasa kode | Rust, edisi 2024 |
| Tujuan utama aset | Unity 6 |

> **Catatan 0.2:** dokumen ini rancangan awal per 29 Desember 2026 dan tidak lagi mengikuti kode. Yang berbeda: satu crate di `src/`, studio memakai halaman web (bukan `egui`), server MCP ditulis sendiri (tanpa `rmcp`), dan ekspor yang ada untuk Godot. Keadaan sekarang ada di [README.id.md](README.id.md), [PANDUAN.md](PANDUAN.md), dan [CHANGELOG.md](CHANGELOG.md).

**Tanda yang dipakai di dokumen ini**

- 🟢 **Terbukti:** kodenya ada di `prototipe/` dan sudah dijalankan.
- 🟡 **Sebagian:** ada kodenya, tapi ada kekurangan yang disebut.
- ⚪ **Rencana:** belum ada kodenya. Bentuknya boleh berubah.

## Daftar isi

1. [Tujuan dan batas](#1-tujuan-dan-batas)
2. [Apa yang sudah terbukti](#2-apa-yang-sudah-terbukti)
3. [Gambaran sistem](#3-gambaran-sistem)
4. [Susunan crate dan folder](#4-susunan-crate-dan-folder)
5. [Aturan dasar dan tipe data](#5-aturan-dasar-dan-tipe-data)
6. [Bahasa resep](#6-bahasa-resep)
7. [Mesin benda keras](#7-mesin-benda-keras)
8. [Bentuk organik](#8-bentuk-organik)
9. [Karakter](#9-karakter)
10. [Animasi](#10-animasi)
11. [Sprite 2D](#11-sprite-2d)
12. [Musik dan suara](#12-musik-dan-suara)
13. [Pemeriksa mesh dan LOD](#13-pemeriksa-mesh-dan-lod)
14. [Ekspor dan Unity](#14-ekspor-dan-unity)
15. [Tampilan manual](#15-tampilan-manual)
16. [CLI](#16-cli)
17. [Server MCP untuk AI agent](#17-server-mcp-untuk-ai-agent)
18. [Pesan error](#18-pesan-error)
19. [Keamanan dan batas sumber daya](#19-keamanan-dan-batas-sumber-daya)
20. [Pengujian](#20-pengujian)
21. [Lisensi dan kredit](#21-lisensi-dan-kredit)
22. [Versi library](#22-versi-library)
23. [Urutan membangun](#23-urutan-membangun)
24. [Risiko](#24-risiko)
25. [Keputusan yang masih terbuka](#25-keputusan-yang-masih-terbuka)
26. [Panduan singkat untuk AI coding agent](#26-panduan-singkat-untuk-ai-coding-agent)

---

## 1. Tujuan dan batas

### Tujuan

1. **Hemat token.** AI menulis angka dan nama bentuk, bukan titik mesh, piksel, atau not satu per satu.
2. **Satu sumber.** File `.resep` adalah sumber semua hasil. Orang dan AI mengubah file yang sama.
3. **Hasil selalu diperiksa.** Mesh yang cacat tidak pernah dilaporkan sebagai OK.
4. **Ringan.** Jalan di laptop biasa, tanpa GPU khusus, tanpa server, tanpa akun.
5. **AI milik pengguna.** UniBlend tidak memanggil model AI sendiri, jadi proyek ini tidak menanggung biaya token.

### Yang bukan tujuan

- Bukan game engine. Game tetap dibuat di Unity.
- Bukan pengganti Blender untuk sculpting, melukis tekstur, atau wajah realistis.
- Bukan CAD untuk komponen mesin presisi.
- Bukan generator gambar atau 3D berbasis model AI.

### Batas yang sudah diketahui

| Batas | Keadaan sekarang |
| --- | --- |
| Unity | Belum satu pun hasil dibuka di Unity. GLB-nya baru lolos pemeriksa format resmi Khronos |
| AI murah | Belum ada uji model murah menulis resep. Semua contoh ditulis satu model AI yang sama |
| Karakter realistis | Tidak bisa dari resep ini. Yang terbukti hanya gaya kartun |
| Kelopak mata | Masih bengkak saat mata menutup |
| Tekstur gambar | Belum ada. Bahan baru berupa warna, kekasaran, dan logam |
| Musik | Loop-nya terbentuk, tapi belum dinilai orang dengan telinga |

---

## 2. Apa yang sudah terbukti

Semua angka diukur 29 Desember 2026 di Linux 4 inti. Token dihitung dengan tokenizer `o200k`, jadi di model lain angkanya sedikit berbeda.

### Benda

| Benda | Token resep | Token skrip Blender 5.3.1 | Token skrip Sculta | Segitiga | Celah mesh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Tong | 136 | 898 | 438 | 3.328 | 0 |
| Peti, dengan animasi dan sprite | 314 | 1.365 (tanpa sprite) | 457 (diam saja) | 636 | 0 |
| Pohon | 80 | 1.354 | 339 | 2.340 | 0 |

Panduan bahasa resepnya 337 token dan cukup dibaca AI sekali per sesi. Resep pohon paling pendek karena cara tumbuhnya sudah ditanam di mesin.

### Karakter

| Karakter | Token resep | Segitiga di detail 2 | Tulang | Ekspresi | Celah mesh |
| --- | ---: | ---: | ---: | ---: | ---: |
| Budi | 84 | 63.656 | 19 | 4 | 0 |
| Sari | 112 | 63.656 | 19 | 4 | 0 |
| Joko | 119 | 57.128 | 19 | 4 | 0 |

Untuk Budi, detail 0 menghasilkan 10.788 segitiga dan detail 1 menghasilkan 17.360. Dari 200 karakter dengan slider acak 0,7 sampai 1,35, semuanya tanpa celah. Bagus tidaknya 200 wajah itu belum dilihat satu per satu.

![Karakter dari resep](gambar/4-karakter.png)

### Sculta sebagai mesin yang bisa ditukar

Resep tong dan peti dihitung dua mesin lewat pintu yang sama: Sculta 0.6.0 sebagai library Rust, dan mesin cadangan buatan sendiri. Sembilan bagiannya lolos di keduanya, dengan jumlah segitiga yang sama dan beda volume paling besar 0,02%. Jalankan ulang dengan:

```bash
cd prototipe
cargo run --release --bin ujimesin -- ../contoh/tong.resep ../contoh/peti.resep
```

### Uji otomatis yang sudah ada

`cargo test --release` di `prototipe/` menjalankan empat uji:

- semua contoh resep jadi
- resep yang sama menghasilkan file GLB yang sama persis (di mesin yang sama)
- resep salah ditolak dengan nomor baris
- dua mesin benda keras sama-sama lolos

---

## 3. Gambaran sistem

Satu inti, tiga pintu. Pintu mana pun yang dipakai, resep yang sama memberi hasil yang sama.

```mermaid
flowchart LR
  subgraph Pintu
    UI["Tampilan manual<br/>slider dan pratinjau"]
    CLI["CLI<br/>uniblend"]
    MCP["Server MCP<br/>untuk AI agent"]
  end
  F[("File .resep<br/>satu-satunya sumber")]
  UI <--> F
  CLI <--> F
  MCP <--> F
  F --> P["Pembaca resep"]
  P --> R["Rencana aset"]
  R --> B["Pembuat bentuk"]
  R --> K["Pembuat karakter"]
  R --> M["Pembuat musik"]
  B --> C{"Pemeriksa"}
  K --> C
  C -- cacat --> E["Laporan error<br/>dengan nomor baris"]
  C -- lolos --> A["Animasi dan LOD"]
  A --> S["Sprite 2D"]
  A --> G["GLB"]
  S --> PNG["PNG dan data frame"]
  M --> W["WAV"]
  G --> U["Unity"]
  PNG --> U
  W --> U
```

### Alur satu kali pembuatan

1. **Baca.** Teks diubah jadi daftar perintah bertipe. Tiap nilai menyimpan nomor baris dan kolomnya.
2. **Cek nama dan nilai.** Nama perintah, kunci, bahan, dan bagian dicocokkan. Kesalahan dikumpulkan sekaligus, bukan satu per satu.
3. **Susun rencana.** Perintah diubah jadi rencana yang tidak bergantung pada mesin tertentu, misalnya `Padat::Potong(Kotak, Kotak)`.
4. **Hitung bentuk.** Tiap bagian dihitung terpisah, jadi bisa paralel dan bisa disimpan di cache.
5. **Periksa.** Bagian yang cacat menghentikan pembuatan. File lama tidak ditimpa.
6. **Turunkan hasil.** LOD, sprite, dan klip animasi dibuat dari mesh yang sudah lolos.
7. **Tulis.** Semua file ditulis ke folder sementara dulu, lalu dipindah sekaligus. Hasil setengah jadi tidak pernah terlihat.

Prototipe menjalankan langkah 1, 2, 4, 5, 6, dan sebagian 7. Pengumpulan banyak error sekaligus, cache, dan penulisan aman masih ⚪ rencana.

### Prinsip yang menjaga proyek tetap waras

- **Tabel perintah tunggal.** Nama perintah, kunci, nilai bawaan, batas, dan kalimat bantuannya ditulis di satu tabel. Pembaca resep, slider, panduan AI, dan dokumentasi semuanya membaca tabel itu.
- **Inti tidak tahu siapa pemakainya.** Crate inti tidak boleh bergantung ke UI, CLI, atau MCP.
- **Tiap rumus sesuai bendanya.** Tidak ada satu cara untuk semua bentuk.
- **Pengganti selalu mungkin.** Mesin luar hanya boleh dipanggil lewat trait milik sendiri.

---

## 4. Susunan crate dan folder

⚪ Susunan ini adalah target versi 0.1. Prototipe sekarang masih satu crate.

```text
uniblend/
├── ARSITEKTUR.md
├── README.md
├── LICENSE                  MIT
├── THIRD_PARTY.md           daftar library dan lisensinya
├── Cargo.toml               workspace
├── Cargo.lock               ikut disimpan
├── deny.toml                aturan lisensi yang boleh masuk
├── crates/
│   ├── uniblend-core/       mesh, matematika, pemeriksa, laporan, error
│   ├── uniblend-recipe/     tabel perintah, pembaca, penulis ulang, saran salah ketik
│   ├── uniblend-shape/      pintu mesin keras, Sculta, cadangan, pohon, batu, LOD
│   ├── uniblend-character/  kisi tubuh, slider, baju, rambut, rangka, ekspresi
│   ├── uniblend-motion/     engsel, klip, gerakan karakter
│   ├── uniblend-sprite/     gambar piksel dari model 3D
│   ├── uniblend-music/      pola, not, penyintesis
│   ├── uniblend-export/     GLB, PNG, WAV, manifest
│   ├── uniblend-app/        sesi, cache, ubah satu nilai, tulis aman
│   ├── uniblend-cli/        program `uniblend`, termasuk `uniblend mcp`
│   └── uniblend-ui/         program `uniblend-ui`
├── contoh/                  resep siap pakai
├── unity/                   paket Unity: com.uniblend.importer
├── uji/                     acuan hasil dan uji AI
└── prototipe/               bukti awal, dibekukan setelah 0.1
```

### Arah ketergantungan

Panah berarti "memakai". Tidak boleh ada panah balik.

```mermaid
flowchart TD
  ui[uniblend-ui] --> app[uniblend-app]
  cli[uniblend-cli] --> app
  app --> recipe[uniblend-recipe]
  app --> shape[uniblend-shape]
  app --> character[uniblend-character]
  app --> motion[uniblend-motion]
  app --> sprite[uniblend-sprite]
  app --> music[uniblend-music]
  app --> export[uniblend-export]
  shape --> core[uniblend-core]
  character --> core
  motion --> core
  sprite --> core
  music --> core
  export --> core
  recipe --> core
  shape -. "lewat trait SolidEngine" .-> sculta["Sculta 0.6.0"]
```

### Dari prototipe ke crate

| File prototipe | Isinya | Pindah ke |
| --- | --- | --- |
| `geo.rs` | mesh, pemeriksa, lathe, kotak, busur, potong, bentuk lebur, pohon | `core`, `shape` |
| `mesin.rs` | pintu mesin keras, adaptor Sculta, mesin cadangan | `shape` |
| `orang.rs` | seluruh karakter | `character`, `motion` |
| `keluar.rs` | penulis GLB dan sprite | `export`, `sprite` |
| `lagu.rs` | musik | `music` |
| `main.rs` | pembaca resep dan CLI | `recipe`, `cli` |

Kode prototipe ditulis padat supaya cepat terbukti. Saat dipindah, pecah jadi fungsi kecil, tambahkan uji per fungsi, dan jalankan `cargo fmt` serta `clippy`.

---

## 5. Aturan dasar dan tipe data

### Aturan yang berlaku di semua crate

| Hal | Aturan |
| --- | --- |
| Satuan | meter |
| Sumbu | tangan kanan, y ke atas, muka karakter ke arah +z (sama dengan glTF) |
| Sudut di resep | derajat |
| Arah sisi mesh | berlawanan jarum jam dilihat dari luar |
| Ketelitian | hitung dengan `f64`, tulis ke GLB dengan `f32` |
| Warna di resep | sRGB `#rrggbb` |
| Warna di memori dan GLB | linear |
| Titik nol benda | di lantai, tengah alas |
| Acak | hanya dari `seed`, dengan generator sendiri. Jam dan acak sistem dilarang |
| Urutan | pakai `BTreeMap` atau urutkan dulu sebelum menulis file |

Sculta memakai z ke atas. Titik `(x, y, z)` milik UniBlend sama dengan `(x, -z, y)` di Sculta. Perubahan sumbu ini hanya boleh ada di adaptornya.

### Tipe inti

Nama di bawah adalah target untuk 0.1. `Mesh` dan `Check` sudah ada di prototipe dengan nama `Mesh` dan `Cek`.

```rust
/// Sisi boleh segitiga, segi empat, atau lebih. Segi empat disimpan utuh sampai ekspor.
pub struct Mesh {
    pub positions: Vec<DVec3>,
    pub faces: Vec<Vec<u32>>,
}

pub struct Material { pub name: String, pub color: [f64; 3], pub roughness: f64, pub metallic: f64 }

pub struct Part {
    pub name: String,
    pub material: usize,
    pub mesh: Arc<Mesh>,
    pub joint: Option<usize>,   // engsel yang menggerakkan bagian ini
    pub smooth_angle: f64,      // derajat, bawaan 35
    pub source: Span,           // baris resep asalnya
}

pub struct Joint { pub name: String, pub pivot: DVec3, pub axis: DVec3 }

pub struct Clip { pub name: String, pub looped: bool, pub tracks: Vec<Track> }
pub struct Track { pub target: Target, pub keys: Vec<(f64, Value)> }

pub enum Asset {
    Prop(Prop),             // bagian, bahan, engsel, klip
    Character(Character),   // kulit, rangka, ekspresi, klip
    Song(Song),             // pola dan suara
}

/// Posisi teks. Semua nilai resep membawa ini supaya error dan slider tahu tempatnya.
#[derive(Clone, Copy)]
pub struct Span { pub line: u32, pub start: u32, pub end: u32 }
```

### Laporan

Semua pintu memakai struktur laporan yang sama. CLI menampilkannya sebagai teks, MCP sebagai data.

```rust
pub struct Report {
    pub ok: bool,
    pub name: String,
    pub size: [f64; 3],
    pub triangles: usize,
    pub parts: Vec<PartReport>,
    pub files: Vec<FileEntry>,
    pub diagnostics: Vec<Diagnostic>,
    pub elapsed_ms: f64,
}

pub struct Diagnostic {
    pub code: &'static str,       // misalnya "UB104"
    pub level: Level,             // Error, Warning
    pub span: Option<Span>,
    pub message: String,          // apa yang salah
    pub fix: Option<String>,      // satu tindakan yang bisa langsung dicoba
}
```

---

## 6. Bahasa resep

### Bentuk dasar

Satu perintah per baris:

```text
perintah nama [bahan] kunci=nilai kunci=nilai
```

Baris pertama menentukan jenis resep:

| Baris pertama | Jenis |
| --- | --- |
| `orang ...` | karakter |
| `lagu ...` | musik |
| lainnya | benda |

### Tata bahasa

Ini tata bahasa yang dibaca prototipe, ditulis dalam EBNF.

```ebnf
resep      = benda | karakter | musik ;

benda      = { [ perintah ] , [ komentar ] , baris_baru } ;
perintah   = mat | bentuk | lubang | pohon | engsel | anim | sprite ;
mat        = "mat" , nama , warna , { opsi } ;
bentuk     = ( "lathe" | "band" | "box" | "busur" ) , nama , nama_bahan , { opsi } ;
lubang     = "lubang" , nama_bagian , { opsi } ;
pohon      = "pohon" , nama , nama_bahan , { opsi } ;
engsel     = "engsel" , nama , { opsi } ;
anim       = "anim" , nama , "engsel=" nama , kunci , kunci , { kunci } ;
sprite     = "sprite" , nama_klip , { opsi } ;

karakter   = "orang" , nama , { slider } , baris_baru , { baris_orang } ;
baris_orang= ( "warna" , { opsi } | "gerak" , { nama_gerak } | "sprite" , nama_gerak , { opsi } ) , baris_baru ;

musik      = "lagu" , { opsi } , baris_baru , { jalur , baris_baru } ;
jalur      = "akor" , { derajat }
           | "melodi" , { langkah }
           | ( "petik" | "bass" | "pad" | "drum" ) , pola ;

opsi       = kunci_opsi , "=" , nilai ;
nilai      = angka | daftar | profil | nama | warna ;
daftar     = angka , { "," , angka } ;                 (* 1.2,.55,.7 *)
profil     = titik , { ";" , titik } ;                 (* .36,0;.43,.3 *)
titik      = angka , "," , angka ;
kunci      = detik , ":" , derajat_putar ;             (* .35:-112 *)
warna      = "#" , 6 * heksadesimal ;
komentar   = "#" , { karakter_apa_saja } ;
```

Tidak ada spasi di dalam nilai. Desimal memakai titik. `.5` sama dengan `0.5`.

🟡 Di prototipe, komentar belum bisa dipakai di baris `mat`, resep karakter, dan resep musik. Aturan untuk 0.1: `#` yang diikuti spasi selalu berarti komentar, di baris mana pun.

### Perintah benda

| Perintah | Kunci | Bawaan | Hasil |
| --- | --- | --- | --- |
| `mat nama #rrggbb` | `kasar`, `logam` | 0.8, 0 | bahan |
| `lathe nama bahan` | `p` wajib (r,y;r,y), `halus`, `tebal`, `arc`, `seg` | 1, 0, 360, 24 | profil yang diputar mengelilingi sumbu y |
| `band nama bahan` | `ikut` dan `y` wajib, `l`, `tebal`, `seg` | 0.08, 0.02, 24 | gelang yang mengikuti lengkung sebuah `lathe` |
| `box nama bahan` | `s` wajib (x,y,z), `bevel` | 0 | kotak |
| `busur nama bahan` | `r`, `l`, `tebal`, `dari`, `ke`, `seg` | 1, 1, 0, 0, 180, 24 | lengkung yang ditarik sepanjang x |
| `lubang bagian` | `s`, atau `r` dan `l`; `di` | | memotong bagian yang sudah ada |
| `pohon nama kulit` | `daun`, `tajuk`, `tengah` wajib, `seed`, `batang`, `gumpal`, `rdaun`, `segitiga`, `titik`, `langkah` | 1, 0.2, 8, 0.6, 2000, 200, 0.25 | batang dan daun |
| `engsel nama` | `di`, `sumbu`, `bagian` wajib | | titik putar untuk beberapa bagian |
| `anim nama` | `engsel` wajib, lalu `detik:derajat` | | klip gerak |
| `sprite klip` | `frame`, `ukuran`, `kamera`, `warna` | 1, 64, 30,25, 4 | lembar sprite |

**Penempatan** berlaku untuk semua bentuk, selalu dalam urutan ini:

1. `di=x,y,z` memindahkan bentuk.
2. `x=a,b,c` membuat salinan yang digeser sepanjang x. Untuk `band`, kunci ini tidak dipakai.
3. `y=a,b,c` membuat salinan yang digeser sepanjang y. Untuk `band`, `y` adalah tinggi tiap gelang.
4. `n=16` membuat salinan melingkar mengelilingi sumbu y.

`sudut` mengatur batas sudut halus untuk pencahayaan, bawaannya 35 derajat.

### Contoh: tong, 136 token 🟢

```text
mat kayu #9a6236 kasar=.75
mat besi #4a4f57 logam=1 kasar=.4
lathe papan kayu p=.36,0;.43,.3;.46,.6;.43,.9;.36,1.2 halus=2 tebal=.05 arc=21.6 seg=2 n=16
band gelang besi ikut=papan y=.09,.33,.87,1.11 l=.09 seg=32
lathe tutup kayu p=0,0;.33,0;.33,.05;0,.05 y=.05,1.08 seg=16
```

Satu papan melengkung selebar 21,6 derajat disalin 16 kali, jadi ada celah 0,9 derajat di antara papan.

### Contoh: peti yang bisa dibuka, 314 token 🟢

```text
mat kayu #8f5a2e kasar=.8
mat besi #555b66 logam=1 kasar=.45
mat emas #e0a72e logam=1 kasar=.3
box badan kayu s=1.2,.55,.7 di=0,.275,0 bevel=.025
lubang badan s=1.08,.5,.58 di=0,.31,0
box sabuk besi s=.1,.57,.74 di=0,.28,0 x=-.42,.42 bevel=.012
lubang sabuk s=1.3,.7,.64 di=0,.4,0
busur tutup kayu r=.35 tebal=.06 l=1.2 di=0,.55,0 seg=12
busur pipi kayu r=.3 l=.06 di=0,.55,0 x=-.57,.57 seg=12
busur pita besi r=.375 tebal=.05 l=.1 di=0,.55,0 x=-.42,.42 seg=12
box kunci emas s=.18,.2,.05 di=0,.55,.375 bevel=.015
engsel poros di=0,.55,-.35 sumbu=x bagian=tutup,pipi,pita,kunci
anim buka engsel=poros 0:0 .35:-112 .5:-98 .62:-105
sprite buka frame=6 ukuran=64 kamera=30,25
```

### Contoh: pohon, 80 token 🟢

```text
mat kulit #6b4a32 kasar=.95
mat hijau #4f8f3a kasar=.9
pohon batang kulit daun=hijau seed=7 batang=.2 tajuk=1.4,1.1,1.4 tengah=0,2.9,0 gumpal=9 rdaun=.62 segitiga=2500
```

### Contoh: karakter, 84 token 🟢

```text
orang budi rahang=1.05 alis=1.2 hidung=0.85 rambut=acak
warna kulit=#d99a6c rambut=#2a1c17 baju=#e2603f celana=#35507c sepatu=#f2eee6 mata=#5b3a20
gerak diam jalan lambai
sprite jalan frame=8 ukuran=96
```

### Contoh: musik, 123 token 🟢

```text
lagu bpm=112 nada=D skala=mayor
akor 1 5 6 4
melodi 5 - 3 5 6 5 3 2 | 2 - 5 - 7 5 2 . | 3 - 1 3 5 3 6 - | 5 4 3 2 1 - . .
petik 1.3.5.3.1.3.5.3.
bass 1.....1.5...1...
drum k.h.s.h.k.k.s.hh
```

### Rencana perluasan ⚪

Tambahkan hanya kalau ada benda contoh yang benar-benar membutuhkannya. Tiap perintah baru menambah panjang panduan yang dibaca AI.

| Perintah | Kegunaan | Tahap |
| --- | --- | --- |
| `versi 1` | mengunci arti resep lama saat bahasanya berubah | 0.1 |
| `tarik` | profil 2D ditebalkan, untuk papan nama dan pedang | 0.1 |
| `sapu` | profil ditarik mengikuti garis, untuk pipa dan tali | 0.1 |
| `cermin` | salinan yang dibalik | 0.1 |
| `batu`, `awan` | bentuk lebur dari `lebur()` yang sudah ada | 0.2 |
| `titik` | tempat menempelkan benda lain, misalnya tangan memegang pedang | 0.2 |
| `tabrakan` | bentuk sederhana untuk fisika game | 0.2 |
| `ikon` | bentuk 2D langsung tanpa model 3D | 0.3 |
| `efek` | efek suara pendek | 0.3 |

### Tabel perintah tunggal ⚪

Tabel ini harus dibuat sebelum menambah perintah baru.

```rust
pub struct KeySpec {
    pub name: &'static str,
    pub kind: Kind,                 // Number, Vec3, List, Profile, Name, Color, Choice
    pub required: bool,
    pub default: Option<&'static str>,
    pub range: Option<(f64, f64)>,  // batas slider, dan batas nilai wajar
    pub help: &'static str,         // satu kalimat pendek
}
pub struct CommandSpec {
    pub name: &'static str,
    pub needs_material: bool,
    pub keys: &'static [KeySpec],
    pub example: &'static str,
}
pub static COMMANDS: &[CommandSpec] = &[ /* ... */ ];
```

Yang dihasilkan otomatis dari tabel: validasi, saran salah ketik, slider di UI, panduan pendek untuk AI, dan halaman referensi.

---

## 7. Mesin benda keras

🟢 Pintu dan dua mesinnya sudah ada di `prototipe/src/mesin.rs`.

### Kenapa ada pintu sendiri

Sculta baru berumur beberapa minggu dan dikembangkan satu orang. Kalau arah atau lisensinya berubah, resep pengguna harus tetap jalan. Karena itu resep tidak pernah menyebut Sculta. Resep diterjemahkan dulu ke `Padat`, bentuk netral milik UniBlend.

```mermaid
flowchart LR
  R["Baris resep"] --> P["Padat<br/>bentuk netral"]
  P --> T{{"trait MesinKeras"}}
  T --> S["Sculta 0.6.0<br/>bawaan"]
  T --> L["Lokal<br/>geo.rs dan manifold-rust"]
  S --> M["Mesh milik UniBlend"]
  L --> M
  M --> C["Pemeriksa yang sama"]
```

### Kontraknya

```rust
pub enum Padat {
    Kotak { s: DVec3, bevel: f64 },
    Putar { profil: Vec<DVec2>, tebal: f64, arc: f64, seg: usize },
    Busur { r: f64, tebal: f64, l: f64, seg: usize },
    Geser(Box<Padat>, DVec3),
    Keliling(Box<Padat>, usize),
    Gabung(Vec<Padat>),
    Potong(Box<Padat>, Box<Padat>),
}

pub trait MesinKeras {
    fn nama(&self) -> &'static str;
    /// Hasilnya wajib mesh tertutup. Kalau tidak bisa, kembalikan alasan, jangan mesh cacat.
    fn buat(&mut self, p: &Padat) -> Result<Mesh, String>;
}
```

Aturan untuk mesin apa pun:

1. Menerima dan mengembalikan koordinat UniBlend (meter, y ke atas).
2. Mengembalikan mesh tertutup, atau alasan kenapa gagal.
3. Tidak membaca atau menulis file.
4. Memberi hasil yang sama untuk masukan yang sama.
5. Tetap diperiksa lagi oleh pemeriksa UniBlend. Laporan dari mesin tidak dipercaya begitu saja.

### Adaptor Sculta

`Padat` diterjemahkan ke satu baris bahasa Sculta-Pipe, dijalankan di memori, lalu mesh-nya diambil. Tidak ada proses terpisah dan tidak ada file sementara.

```rust
let mut adegan = sculta_core::Scene::new();
adegan.allow_fs_import = false; // resep tidak boleh membaca berkas
sculta_lang::eval_script(&mut adegan, sculta_lang::Dialect::Pipe, &baris)?;
let m = adegan.get_part("benda")?;
```

| `Padat` | Sculta |
| --- | --- |
| `Kotak` | `box(x,z,y)`, ditambah `bevel(all,b)` |
| `Putar` | `revolve([...])`, dan `intersect` dengan irisan kalau `arc` di bawah 360 |
| `Busur` | `extrude2d([...],plane="yz")` |
| `Geser` | `move(x,-z,y)` |
| `Keliling` | `union([... \| rot(0,0,sudut*i) for i in range(n)])` |
| `Gabung` | `union([...])` |
| `Potong` | `cut(...)` |

**Jebakan yang sudah ditemukan:** `revolve` di Sculta menganggap profil terbuka. Untuk kulit, titik pertama harus diulang di akhir. Kalau lupa, pesannya hanya "self-intersecting surface", tanpa menyebut profilnya terbuka. Adaptor sudah menutupnya otomatis.

### Kapan Sculta benar-benar dibutuhkan

Untuk tong dan peti, kedua mesin memberi hasil yang sama, dan mesin lokal lebih cepat: papan tong 0,2 ms, sedangkan Sculta 27 ms. Jadi mengganti Sculta itu realistis. Kelebihan Sculta ada di hal yang belum dimiliki mesin lokal:

- bukti bahwa permukaan tidak saling tembus
- UV otomatis (`unwrap`) dan tangent
- penyederhanaan mesh (`decimate`)
- `sweep`, `loft`, teks 3D, dan sketsa 2D dengan sudut membulat

UV dan bahan dari Sculta belum diambil adaptor. Itu pekerjaan 0.1.

### Memasang Sculta

```toml
sculta-core = { git = "https://github.com/wrong-nebula/sculta", rev = "b7079ac750f59270f8466f65af9dbf2e28db71de" }
sculta-lang = { git = "https://github.com/wrong-nebula/sculta", rev = "b7079ac750f59270f8466f65af9dbf2e28db71de" }
```

Itu commit rilis `v0.6.0`. Lisensinya berganti ke MIT pada 28 Desember 2026, dan rilis sampai `v0.5.1` masih GPL-3.0-or-later. **Jangan pernah menurunkan versinya.** Sculta tidak menerima pull request, hanya issue. Kalau butuh perbaikan mendesak, buat fork dari `v0.6.0` atau yang lebih baru.

---

## 8. Bentuk organik

🟢 Pohon sudah jadi. ⚪ Batu dan awan tinggal memakai fungsi yang sama.

### Pohon

```mermaid
flowchart LR
  A["Titik cahaya acak<br/>di dalam tajuk"] --> B["Ranting tumbuh<br/>ke arah cahaya"]
  B --> C["Tebal ranting<br/>dari jumlah anaknya"]
  C --> D["Kerucut bulat<br/>yang melebur"]
  B --> E["Ujung ranting<br/>dikelompokkan"]
  E --> F["Gumpalan daun"]
  D --> G["Mesh dari rumus jarak"]
  F --> G
  G --> H["Disederhanakan,<br/>diperiksa, diulang"]
```

1. **Kolonisasi ruang.** `titik` titik cahaya disebar di elips `tajuk`. Tiap ranting tumbuh sejauh `langkah` ke rata-rata arah titik terdekatnya. Titik yang sudah tercapai dihapus.
2. **Tebal ranting.** Beban ujung dijumlahkan ke induknya. Jari-jari = `batang` × (beban / beban total)^(1/2,3), paling tipis 7% dari batang.
3. **Daun.** Ujung ranting dikelompokkan jadi `gumpal` kelompok dengan k-means, lalu tiap kelompok jadi bola yang permukaannya bergelombang.
4. **Mesh.** Bentuk lebur dihitung dengan `fidget`, memakai Manifold Dual Contouring.
5. **Sederhanakan.** `meshopt` memangkas segitiga sampai anggaran. Hasilnya diperiksa. Kalau cacat, targetnya dikurangi 2% dan dicoba lagi, paling banyak 12 kali.

Untuk contoh pohon, batangnya turun dari 45.822 ke 840 segitiga dan baru bersih di percobaan kesembilan. Karena itu pemeriksaan ulang wajib ada.

🟡 Kalau 12 percobaan habis, prototipe tetap memakai hasil terakhir dan melaporkan CACAT. Untuk 0.1, kembalikan mesh terakhir yang bersih dan beri peringatan bahwa anggaran terlewati.

### Bentuk lebur untuk benda lain

`lebur(kerucut, k, benjol, dalam, target)` menerima daftar kerucut bulat dan menggabungnya dengan rumus minimum yang halus.

| Benda | Cara memakainya |
| --- | --- |
| Batu | 1 sampai 4 bola besar, `benjol` tinggi, lalu dipotong beberapa bidang |
| Awan | 6 sampai 12 bola, `k` besar, `benjol` kecil |
| Jamur, sayur | kerucut bulat bertumpuk |

Batasnya: bagian yang lebih tipis dari ukuran sel bisa hilang, dan segitiganya tidak mengikuti alur bentuk. Jangan pakai cara ini untuk wajah atau benda bersudut tajam.

---

## 9. Karakter

🟡 Gaya kartun sudah jadi. Kelopak mata, baju, tangan, dan kecocokan dengan Unity masih harus dibereskan.

### Ide utamanya

AI tidak pernah membuat mesh wajah. Satu kisi dasar disusun sekali di kode, dengan alur sisi melingkari mata dan mulut. Resep hanya menggeser angka. Susunan sisinya tidak pernah berubah, jadi rangka, ekspresi, dan baju selalu cocok.

Semua angka bentuk dasar ditulis sendiri untuk proyek ini. Tidak ada data dari MakeHuman, Anny, SMPL-X, atau model orang lain.

```mermaid
flowchart TD
  T["Tabel cincin<br/>tinggi, lebar, depan, belakang"] --> K["Kisi dasar<br/>1.066 sisi, 1.058 segi empat"]
  SL["Slider dari resep"] --> T
  K --> H["Dihaluskan Catmull-Clark<br/>0, 1, atau 2 kali"]
  H --> B["Baju: kulit digeser keluar"]
  B --> G["Digabung"]
  M["Bola mata"] --> G
  R["Rambut dan alis"] --> G
  G --> P["Proporsi kepala dan kaki"]
  P --> RG["Rangka 19 tulang"]
  P --> EX["4 ekspresi"]
  RG --> GLB["GLB"]
  EX --> GLB
```

### Langkah pembuatannya

1. **Cincin.** Badan, leher, dan kepala adalah tumpukan cincin 16 titik. Tiap cincin punya tinggi, setengah lebar, kedalaman depan, dan kedalaman belakang.
2. **Lubang.** Kisi dibuka di tempat lengan, mata, mulut, dan telinga. Tepi lubang disambung ke cincin baru.
3. **Anggota badan.** Lengan memakai cincin 8 titik, lalu telapak dengan 3 jari dan 1 jempol. Kaki memakai cincin 10 titik sampai ujung sepatu.
4. **Mata.** Tujuh cincin membentuk kelopak yang menempel di bola mata. Mulut memakai empat cincin sampai ke bagian dalam.
5. **Bobot tulang.** Ditulis per cincin, lalu ikut dihaluskan dengan rumus yang sama dengan posisi titik.
6. **Haluskan.** Catmull-Clark sebanyak `detail` kali.
7. **Baju.** Sisi yang ditandai baju, celana, atau sepatu digeser keluar mengikuti arah permukaan, dengan undakan di batasnya. Tubuh dan baju tetap satu mesh tertutup.
8. **Rambut.** Pita gemuk mengikuti permukaan kepala, berlapis dua atau tiga.
9. **Proporsi.** Kepala dibesarkan dari leher, kaki dipanjangkan dari pinggul. Sendi ikut dipindah.

### Slider

| Slider | Bawaan | Mengatur |
| --- | ---: | --- |
| `kepala`, `kaki`, `lengan` | 1 | ukuran atau panjang |
| `bahu`, `pinggang`, `gemuk` | 1 | bentuk badan |
| `rahang`, `pipi`, `dagu` | 1 | bentuk wajah |
| `mata`, `hidung`, `mulut`, `telinga`, `alis` | 1 | ukuran |
| `jarakmata`, `miringmata` | 0 | letak mata |
| `senyum` | 0.45 | bentuk mulut saat diam |
| `kedip`, `buka`, `marah` | 0 | ekspresi bawaan |
| `rambut` | `acak` | `acak`, `cepak`, `bob`, `ikal`, `botak` |
| `seed` | 1 | susunan helai rambut |
| `detail` | 2 | 0, 1, atau 2 kali dihaluskan |

Rentang yang sudah diuji tanpa celah: 0,7 sampai 1,35 untuk 14 slider yang bawaannya 1. Di luar itu ⚪ harus ditolak atau diberi peringatan.

Warna: `kulit`, `rambut`, `baju`, `celana`, `sepatu`, `mata`. Warna bibir diturunkan dari kulit, dan warna lis baju dari baju.

### Rangka

```text
Hips
├── Spine
│   └── Chest
│       ├── Neck
│       │   └── Head
│       ├── LeftShoulder  > LeftUpperArm  > LeftLowerArm  > LeftHand
│       └── RightShoulder > RightUpperArm > RightLowerArm > RightHand
├── LeftUpperLeg  > LeftLowerLeg  > LeftFoot
└── RightUpperLeg > RightLowerLeg > RightFoot
```

Nama dan susunannya mengikuti tulang Humanoid Unity, jadi 15 tulang wajibnya ada. Paling banyak 4 tulang per titik.

⚪ Dua hal yang harus dicek di Unity:

- Pose diamnya lengan turun sekitar 35 derajat, sedangkan Avatar Humanoid mengharapkan pose T. Skrip impor harus memutar lengan ke pose T saat membuat Avatar.
- glTFast tidak membuat Avatar Humanoid. Skrip impor yang harus melakukannya.

### Ekspresi

`senyum`, `kedip`, `buka`, dan `marah` disimpan sebagai morph target. Tiap ekspresi dihitung dengan membuat ulang karakter yang sama memakai angka lain, lalu mencatat selisih posisinya. Ini aman karena jumlah dan urutan titiknya sama.

Untuk lip sync, tambahkan bentuk mulut A, I, U, E, O dengan cara yang sama.

### Yang masih jelek dan cara memperbaikinya

| Masalah | Penyebab yang diduga | Langkah berikutnya |
| --- | --- | --- |
| Kelopak bengkak saat menutup | cincin kelopak berada 15 sampai 21% di luar bola mata supaya tidak tertembus | kecilkan jaraknya khusus saat menutup, dan masukkan bola mata sedikit ke dalam |
| Tangan sederhana | hanya 3 jari dan 1 jempol, tanpa tulang jari | cukup untuk kartun. Tulang jari menyusul |
| Baju menempel seperti kulit | baju adalah kulit yang digeser | tambah potongan baju: jaket, rok, topi, tas |
| Gaya umum | angka dasarnya belum dirancang orang yang paham gaya | satu orang di tim menetapkan gaya dan mengunci tabel cincin |
| Wajah polos | belum ada tekstur | tambah UV wajah dan gambar pipi, bintik, atau riasan |
| File besar di detail 2 | sekitar 4 MB, sebagian besar dari morph target | simpan ekspresi hanya untuk kepala, pakai detail 1 untuk game HP |

### Yang tetap butuh orang

Menentukan gaya khas, memoles mata dan mulut di kisi dasar, serta merancang potongan baju dan rambut baru. Itu dikerjakan sekali per gaya, lalu AI memakainya berulang kali.

---

## 10. Animasi

### Benda 🟢

Benda bergerak lewat `engsel`: satu titik putar, satu sumbu, dan daftar bagian yang ikut. Klip `anim` berisi pasangan `detik:derajat`. Tutup peti cukup empat titik, termasuk pantulan kecil di akhir.

Di GLB, tiap engsel jadi node sendiri dengan titik nol di porosnya. Klip menulis rotasi node itu.

⚪ Untuk 0.1: geser (`geser=x`), beberapa engsel dalam satu klip, engsel di dalam engsel, dan pilihan gerak halus.

### Karakter 🟢

Gerakan dihitung dari rumus gelombang, bukan ditulis per frame.

| Gerak | Lama | Cara kerjanya |
| --- | ---: | --- |
| `diam` | 2,4 detik | napas pelan di tulang punggung dan kepala |
| `jalan` | 1,0 detik | paha berayun 30 derajat, lutut menekuk saat kaki melayang, lengan berlawanan arah |
| `lambai` | 1,6 detik | lengan atas naik, lengan bawah berayun |

Klipnya berulang mulus karena rumusnya periodik. Karakter berjalan di tempat, jadi perpindahan posisi diatur oleh game.

⚪ Berikutnya: `lari`, `lompat`, `pukul`, `kena`, `jatuh`. Kaki bisa sedikit meluncur di lantai saat jalan, dan perbaikannya butuh perhitungan kaki menempel (IK). Untuk gerakan rumit, pakai gerakan jadi yang lisensinya jelas lewat Humanoid Unity.

---

## 11. Sprite 2D

🟢 Sprite digambar dari model 3D yang sama, langsung di ukuran piksel akhir.

### Kenapa bukan AI yang menggambar piksel

Sprite peti 6 frame butuh 6.131 token kalau ditulis piksel demi piksel. Dari resep, perintahnya satu baris.

### Langkahnya

1. Putar model sesuai `kamera=putar,tunduk`. Proyeksinya tanpa perspektif.
2. Hitung ukuran terbesar dari semua frame, supaya benda tidak membesar mengecil saat bergerak.
3. Gambar segitiga satu per satu ke kisi piksel, dengan catatan kedalaman. Tidak ada penghalusan tepi.
4. Ubah terang tiap piksel jadi satu dari `warna` tingkat untuk bahannya. Bagian gelap sedikit kebiruan, bagian terang sedikit kekuningan.
5. Beri garis tepi 1 piksel di luar benda, dan gelapkan piksel di atas batas antar bagian.
6. Susun frame berjajar ke kanan di satu PNG.

Hasil uji: peti 6 frame 64×64 dengan 15 warna, dan Budi berjalan 8 frame 96×96 dengan 46 warna. Tidak ada piksel setengah transparan.

![Sprite peti](gambar/2-sprite-peti.png)

### Yang ditambah untuk 0.1 ⚪

- `arah=4` atau `arah=8` untuk karakter yang dilihat dari beberapa sisi.
- `palet=nama` yang dikunci untuk seluruh game, supaya semua sprite serasi.
- Data frame di manifest: ukuran, titik tumpu, dan lama tiap frame.
- Titik tumpu di kaki, bukan di tengah gambar.

Ikon, tombol, dan tampilan menu lebih cocok dari bentuk 2D langsung. Itu perintah `ikon` di tahap 0.3.

---

## 12. Musik dan suara

🟡 Loop musik jadi dan sambungannya mulus menurut angka. Belum ada yang menilai dengan telinga.

### Cara kerjanya

```mermaid
flowchart LR
  A["Akor per bar"] --> N["Daftar bunyi"]
  M["Melodi 8 langkah per bar"] --> N
  P["Pola 16 langkah<br/>petik, bass, pad, drum"] --> N
  N --> S["Gelombang dari rumus"]
  S --> L["Ekor bunyi dibungkus<br/>ke awal lagu"]
  L --> W["WAV 44,1 kHz mono"]
```

| Jalur | Isi | Arti |
| --- | --- | --- |
| `akor` | `1 5 6 4` | satu akor per bar, angka 1 sampai 7 dalam skala |
| `melodi` | 8 langkah per bar | angka = nada, `-` = ditahan, `.` = diam, `\|` = hiasan |
| `petik`, `bass`, `pad` | 16 langkah per bar | angka = nada dari akor bar itu, `.` = diam |
| `drum` | 16 langkah per bar | `k` kick, `s` snare, `h` hi-hat |

Nada ditulis sebagai derajat skala, jadi AI sulit salah nada. Pola pendek diulang untuk semua bar. Contoh `tema.resep` 123 token, sedangkan daftar notnya satu per satu 924 token.

Loop mulus karena ekor bunyi yang melewati akhir lagu ditambahkan ke awalnya.

### Rencana ⚪

- Bagian lagu: `bagian a`, `bagian b`, lalu `susun a a b a`.
- Stereo, kompresor ringan, dan pilihan suara (`suara=kotak` untuk gaya 8-bit).
- Efek suara: `efek lompat naik=300,700 lama=.18`.
- Suara alat asli lewat SoundFont. Lisensi file suaranya harus dicek satu per satu.
- Ekspor OGG untuk file yang lebih kecil.

---

## 13. Pemeriksa mesh dan LOD

### Pemeriksaan

Prinsipnya: periksa dengan angka dulu, baru gambar. Angka tidak memakan token gambar dan menemukan cacat yang tidak kelihatan mata.

| Pemeriksaan | Aturan | Tingkat | Status |
| --- | --- | --- | --- |
| Sisi terbuka | tiap rusuk dipakai tepat 2 sisi | gagal | 🟢 |
| Rusuk bertumpuk | tidak ada rusuk dengan 3 sisi atau lebih | gagal | 🟢 |
| Arah sisi | dua sisi di satu rusuk berlawanan arah | gagal | 🟢 |
| Segitiga gepeng | tinggi segitiga di bawah 1,75% sisi terpanjangnya | peringatan | 🟢 dihitung, belum diperingatkan |
| Volume | harus lebih dari 0 | gagal | 🟡 dihitung saja |
| Titik tidak wajar | tidak ada NaN atau tak hingga | gagal | ⚪ |
| Saling tembus dalam satu bagian | tidak ada | gagal | 🟡 hanya lewat Sculta |
| Bagian melayang | tiap bagian menyentuh bagian lain atau lantai | peringatan | ⚪ |
| Tebal minimum | tidak ada dinding di bawah 5 mm | peringatan | ⚪ |
| Anggaran segitiga | sesuai batas resep | peringatan | ⚪ |

Pemeriksaan ini sudah terbukti berguna. Versi pertama tong punya 576 sisi terbalik, dan itu ketahuan dari angka sebelum ada gambarnya.

🟡 **Celah yang ditemukan di prototipe dan wajib ditutup di 0.1:**

- Kunci yang salah ketik diabaikan diam-diam. `bevl=.1` lolos sebagai OK tanpa bevel. Untuk 0.1 ini harus jadi error UB103.
- `tebal` yang lebih besar dari jari-jari menghasilkan 96 segitiga gepeng dan tetap OK. Untuk 0.1 ini harus jadi error UB203.
- Mesh karakter dipecah per bahan di GLB. Pemeriksa luar harus menggabungkan semua bahan dulu, kalau tidak batas antar bahan terbaca sebagai celah.

### LOD

Prototipe menulis tiga file: utuh, 50%, dan 20%, dengan `meshopt`. ⚪ Untuk 0.1:

- Target diatur per aset lewat `lod=1200,400,120` (jumlah segitiga), bukan persen.
- Benda dari `lathe` dan karakter dibuat ulang dengan `seg` atau `detail` lebih kecil, bukan dipangkas. Hasilnya lebih rapi.
- Bentuk siluet dibandingkan dari 8 arah. Kalau bedanya lebih dari 2% piksel, LOD itu ditolak.
- Semua LOD wajib lolos pemeriksa yang sama. Sekarang LOD belum diperiksa.

---

## 14. Ekspor dan Unity

### File yang keluar

Resep `peti.resep` menghasilkan:

| File | Isi | Status |
| --- | --- | --- |
| `peti.glb` | mesh, bahan, engsel, klip | 🟢 |
| `peti_lod1.glb`, `peti_lod2.glb` | versi ringan | 🟢 |
| `peti_buka.png` | lembar sprite | 🟢 |
| `tema.wav` | musik | 🟢 |
| `peti.uniblend.json` | manifest untuk Unity | ⚪ |

### Isi GLB

- glTF 2.0, meter, y ke atas, indeks 32 bit.
- Satu primitive per bahan. Bahan memakai `pbrMetallicRoughness` tanpa gambar.
- UV sekarang berupa proyeksi tiga arah sederhana. ⚪ UV sungguhan diambil dari `unwrap` Sculta.
- Benda: node `akar`, `badan`, lalu satu node per engsel.
- Karakter: 19 tulang, satu mesh berkulit, 4 morph target dengan nama di `extras.targetNames`.

Semua GLB contoh lolos `gltf-validator` Khronos tanpa error dan tanpa peringatan.

### Manifest ⚪

GLB tidak punya tempat baku untuk LOD, tanda klip berulang, dan potongan sprite. Karena itu ada satu file kecil di sampingnya.

```json
{
  "uniblend": 1,
  "nama": "peti",
  "resep": "peti.resep",
  "sidik": "sha256 dari isi resep dan versi mesin",
  "lod": [
    { "file": "peti.glb", "layar": 0.5 },
    { "file": "peti_lod1.glb", "layar": 0.2 },
    { "file": "peti_lod2.glb", "layar": 0.05 }
  ],
  "klip": [{ "nama": "buka", "detik": 0.62, "ulang": false }],
  "sprite": [{ "file": "peti_buka.png", "frame": 6, "lebar": 64, "tinggi": 64, "tumpu": [0.5, 0.0], "fps": 10 }],
  "humanoid": false
}
```

### Paket Unity ⚪

Pakai paket resmi `com.unity.cloud.gltfast` untuk membaca GLB. Versi terbaru yang dicek adalah 6.21.0, dan minimumnya Unity 6.0 LTS. Menurut dokumentasinya:

| Fitur | Keadaan di glTFast 6.21 | Yang harus dikerjakan paket UniBlend |
| --- | --- | --- |
| Impor GLB di Editor | didukung | tidak ada |
| Kulit dan tulang | didukung | tidak ada |
| Morph target | impor didukung | tidak ada |
| Animasi Legacy | didukung | tidak ada |
| Animasi Mecanim | klip terbaca, tapi tidak dipasang | buat AnimatorController dan tanda berulang |
| LOD (`MSFT_lod`) | belum ada | buat LODGroup dari manifest |
| Humanoid | tidak disebut | buat Avatar dengan pose T |

Alur paket `com.uniblend.importer`:

```mermaid
sequenceDiagram
  participant A as UniBlend
  participant F as Folder Assets
  participant G as glTFast
  participant I as Paket UniBlend
  A->>F: tulis GLB, PNG, WAV
  A->>F: tulis manifest paling akhir
  F->>G: GLB diimpor
  F->>I: manifest terdeteksi
  I->>I: susun LODGroup
  I->>I: potong sprite, filter Point, tanpa kompresi
  I->>I: tandai klip dan musik berulang
  I->>I: buat Avatar untuk karakter
  I->>F: simpan prefab
```

Kerangka untuk LOD, **belum pernah dijalankan di Unity**:

```csharp
using System.IO;
using System.Linq;
using UnityEditor;
using UnityEngine;

class UniBlendImporter : AssetPostprocessor
{
    [System.Serializable] class Lod { public string file; public float layar; }
    [System.Serializable] class Manifest { public string nama; public Lod[] lod; }

    static void OnPostprocessAllAssets(string[] imported, string[] deleted, string[] moved, string[] movedFrom)
    {
        foreach (var path in imported.Where(p => p.EndsWith(".uniblend.json"))) Build(path);
    }

    static void Build(string path)
    {
        var dir = Path.GetDirectoryName(path).Replace('\\', '/');
        var m = JsonUtility.FromJson<Manifest>(File.ReadAllText(path));
        var root = new GameObject(m.nama);
        try
        {
            var lods = m.lod.Select(l =>
            {
                var asset = AssetDatabase.LoadAssetAtPath<GameObject>($"{dir}/{l.file}");
                var go = (GameObject)PrefabUtility.InstantiatePrefab(asset, root.transform);
                return new LOD(l.layar, go.GetComponentsInChildren<Renderer>());
            }).ToArray();
            var group = root.AddComponent<LODGroup>();
            group.SetLODs(lods);
            group.RecalculateBounds();
            PrefabUtility.SaveAsPrefabAsset(root, $"{dir}/{m.nama}.prefab");
        }
        finally { Object.DestroyImmediate(root); }
    }
}
```

### Daftar cek pertama di Unity

Kerjakan ini paling awal, sebelum menambah fitur apa pun.

- [ ] `tong.glb` tampil dengan ukuran 0,92 × 1,20 × 0,92 meter dan berdiri di lantai
- [ ] warna kayu dan besi benar di URP
- [ ] klip `buka` di `peti.glb` memutar tutupnya, bukan bagian lain
- [ ] `budi.glb` menghadap +z, dan klip `jalan` berulang mulus
- [ ] empat ekspresi muncul sebagai BlendShape dengan nama yang benar
- [ ] Avatar Humanoid valid, dan satu klip Humanoid lain bisa dimainkan
- [ ] sprite tampil tajam dengan filter Point
- [ ] `tema.wav` berulang tanpa bunyi klik

---

## 15. Tampilan manual

⚪ Belum ada kodenya. Dibangun dengan `egui` dan `eframe`.

```text
┌───────────────┬──────────────────────────────┬──────────────────┐
│ Contoh        │                              │ badan (box)      │
│  tong         │                              │  s.x  ──●──  1.20│
│  peti      ◂  │         pratinjau 3D         │  s.y  ─●───  0.55│
│  pohon        │    putar, geser, perbesar    │  bevel ●───  .025│
│  budi         │                              │  bahan [kayu  ▾] │
│               │                              │                  │
│ Bagian        ├──────────────────────────────┤ Klip             │
│  badan     ◂  │ resep (teks, bisa diedit)    │  buka   ▶        │
│  sabuk        │ box badan kayu s=1.2,.55,.7  │                  │
│  tutup        │ lubang badan s=1.08,.5,.58   │ OK 636 segitiga  │
└───────────────┴──────────────────────────────┴──────────────────┘
```

### Aturan

- **Slider mengubah teks.** Tiap angka punya `Span`, jadi menggeser slider hanya mengganti angka itu di file. Komentar dan susunan baris tetap utuh.
- **Batas slider** diambil dari tabel perintah.
- **Undo** menyimpan isi resep, bukan keadaan 3D.
- **Saat digeser,** pratinjau memakai LOD ringan atau detail 0. Setelah dilepas, dihitung penuh.
- **Hitungan berjalan di thread terpisah.** Permintaan baru membatalkan yang lama.
- **Kalau gagal,** bentuk terakhir yang berhasil tetap tampil, dan barisnya ditandai merah.
- **Orang dan AI bersamaan.** UI memantau file resep. Kalau AI mengubahnya, UI memuat ulang dan perubahan itu bisa di-undo. Kalau keduanya mengubah baris yang sama, tampilkan dua versi dan biarkan orang memilih.

### Cache

Kunci cache tiap bagian adalah sidik dari perintah bagian itu, semua yang memengaruhinya, dan versi mesin. Menggeser slider `kunci` di peti tidak menghitung ulang `badan`.

---

## 16. CLI

🟡 Prototipe hanya punya `resep <file> <folder>`. ⚪ Bentuk untuk 0.1:

```text
uniblend buat <file.resep> [--ke FOLDER] [--json]   buat semua hasil
uniblend cek <file.resep> [--json]                  baca dan periksa, tanpa menulis file
uniblend ubah <file.resep> BAGIAN.KUNCI=NILAI       ganti satu nilai
uniblend lihat <file.resep> --png FILE [--dari depan|samping|atas|putar]
uniblend contoh [NAMA]                              daftar contoh, atau isi satu contoh
uniblend panduan [benda|orang|musik]                panduan pendek bahasa resep
uniblend mcp --root FOLDER                          server untuk AI agent
```

| Kode keluar | Arti |
| ---: | --- |
| 0 | berhasil |
| 1 | resep salah |
| 2 | cara memanggil salah |
| 3 | bentuk jadi, tapi tidak lolos pemeriksa |
| 4 | file tidak bisa dibaca atau ditulis |

Keluaran biasa dibuat pendek supaya hemat token saat dibaca agent. Contoh nyata dari prototipe:

```text
badan x1: 60 segitiga, 6/54 sisi segi empat, terbuka 0, nonmanifold 0, arah 0, gepeng 0, volume 0.152
OK peti: ukuran 1.20x0.93x0.78, 636 segitiga, 42 KB, 3 ms
sprite buka: 6 frame 64x64, 15 warna, 0 piksel setengah transparan
```

Untuk 0.1, baris per bagian hanya tampil dengan `--rinci` atau kalau ada masalah.

---

## 17. Server MCP untuk AI agent

⚪ Belum ada kodenya. Dibangun dengan `rmcp`, SDK Rust resmi MCP, lewat stdio.

### Lima alat

Semua alat bekerja di dalam `--root`. Targetnya, definisi kelima alat di bawah 800 token.

#### `buat`

Menulis resep lalu membuat hasilnya.

| Masukan | Tipe | Wajib | Arti |
| --- | --- | --- | --- |
| `nama` | teks | ya | nama aset, huruf kecil, angka, dan garis bawah |
| `resep` | teks | ya | isi resep lengkap |
| `timpa` | ya/tidak | tidak | bawaan tidak, supaya resep orang tidak tertimpa |

```json
{ "ok": true, "nama": "peti", "ukuran": [1.2, 0.93, 0.78], "segitiga": 636,
  "file": ["peti.resep", "peti.glb", "peti_lod1.glb", "peti_lod2.glb", "peti_buka.png"],
  "peringatan": [] }
```

#### `ubah`

Mengganti beberapa nilai tanpa mengirim ulang resep.

| Masukan | Tipe | Wajib | Arti |
| --- | --- | --- | --- |
| `nama` | teks | ya | aset yang diubah |
| `ganti` | daftar | ya | misalnya `["badan.bevel=.04", "kayu.warna=#a0703c"]` |
| `tambah` | teks | tidak | baris baru di akhir resep |
| `hapus` | daftar | tidak | nama bagian yang dihapus |

Semua perubahan berlaku bersama atau tidak sama sekali. Keluarannya sama dengan `buat`, ditambah `beda` yang berisi baris lama dan baru.

#### `lihat`

Memberi satu gambar kecil atau keadaan aset.

| Masukan | Tipe | Wajib | Arti |
| --- | --- | --- | --- |
| `nama` | teks | ya | aset |
| `gambar` | ya/tidak | tidak | bawaan tidak. Gambar memakan token, jadi hanya kalau diminta |
| `dari` | pilihan | tidak | `depan`, `samping`, `atas`, `putar` |

Tanpa gambar, keluarannya berisi resep, ukuran, dan daftar bagian.

#### `contoh`

| Masukan | Tipe | Wajib | Arti |
| --- | --- | --- | --- |
| `cari` | teks | tidak | misalnya "peti". Kosong berarti daftar semua contoh |

Keluarannya resep siap ubah. Mengubah contoh lebih mudah untuk AI murah daripada menulis dari nol.

#### `ekspor`

| Masukan | Tipe | Wajib | Arti |
| --- | --- | --- | --- |
| `nama` | daftar | ya | aset yang diekspor |
| `ke` | teks | ya | folder di dalam `--root`, misalnya `Assets/Aset` |

### Percakapan yang diharapkan

```mermaid
sequenceDiagram
  participant O as Orang
  participant A as AI agent
  participant U as UniBlend
  O->>A: buat peti kayu yang bisa dibuka
  A->>U: contoh cari="peti"
  U-->>A: resep peti
  A->>U: buat nama="peti_besar" resep="..."
  U-->>A: GAGAL baris 5, bahan kayuu tidak ada, yang ada kayu
  A->>U: buat dengan baris 5 diperbaiki
  U-->>A: OK, ukuran, segitiga, daftar file
  O->>A: tutupnya lebih tinggi
  A->>U: ubah tutup.r=.42
  U-->>A: OK, beda satu baris
```

### Kerangka server

Pola ini mengikuti README `rmcp`. Belum dikompilasi di proyek ini.

```rust
use rmcp::{ServiceExt, handler::server::wrapper::Parameters, schemars, tool, tool_router, transport::stdio};

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
struct Buat { nama: String, resep: String, #[serde(default)] timpa: bool }

#[derive(Clone)]
struct Server { sesi: std::sync::Arc<uniblend_app::Session> }

#[tool_router(server_handler)]
impl Server {
    #[tool(description = "Tulis resep dan buat asetnya. Balasan: OK dan ukuran, atau GAGAL dan nomor baris.")]
    fn buat(&self, Parameters(b): Parameters<Buat>) -> String {
        self.sesi.build(&b.nama, &b.resep, b.timpa).to_short_json()
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    Server::baru()?.serve(stdio()).await?.waiting().await?;
    Ok(())
}
```

Server stdio **tidak boleh** mencetak apa pun ke stdout selain pesan MCP. Log masuk ke stderr.

### Memasang di agent

Claude Code:

```bash
claude mcp add uniblend -- uniblend mcp --root .
```

Codex, di `~/.codex/config.toml`:

```toml
[mcp_servers.uniblend]
command = "uniblend"
args = ["mcp", "--root", "/folder/proyek"]
```

Antigravity, di `mcp_config.json`:

```json
{ "mcpServers": { "uniblend": { "command": "uniblend", "args": ["mcp", "--root", "/folder/proyek"] } } }
```

Agent yang tidak punya MCP tetap bisa memakai CLI. Keduanya memanggil fungsi yang sama.

---

## 18. Pesan error

AI murah bergantung pada pesan error untuk memperbaiki diri. Tiap pesan harus menjawab tiga hal: baris berapa, apa yang salah, dan apa yang bisa dicoba.

```text
GAGAL baris 5 [UB104]: bahan 'kayuu' tidak ada, yang ada: kayu, besi, emas. Coba: kayu
```

Pesan nyata dari prototipe sekarang:

```text
GAGAL baris 2: bahan 'kayuu' tidak ada, yang ada: kayu
GAGAL baris 2: perintah 'kubus' tidak dikenal
GAGAL baris 2: '1,1' harus 3 angka
GAGAL baris 1: rambut 'kribo' tidak ada, yang ada: acak, cepak, bob, ikal, botak
GAGAL baris 1: slider 'hidugn' tidak ada
GAGAL melodi 3 langkah, harusnya 16
```

### Daftar kode ⚪

| Kode | Arti | Isi `fix` |
| --- | --- | --- |
| UB101 | perintah tidak dikenal | perintah yang paling mirip |
| UB102 | kunci wajib belum ada | kunci dan contoh nilainya |
| UB103 | kunci tidak dikenal | kunci yang paling mirip |
| UB104 | nama bahan, bagian, atau engsel tidak ada | nama yang ada |
| UB105 | bentuk nilai salah | contoh nilai yang benar |
| UB106 | nilai di luar batas | batas bawah dan atas |
| UB107 | nama dipakai dua kali | nama lain |
| UB201 | mesh punya celah atau arah terbalik | bagian yang cacat, dan minta laporkan sebagai bug |
| UB202 | permukaan saling tembus | angka yang perlu dikecilkan |
| UB203 | dinding lebih tebal dari bendanya | `tebal` paling besar yang masih bisa |
| UB204 | hasil potong kosong | posisi alat potong dan ukuran bagian |
| UB205 | anggaran segitiga terlewati | jumlah sekarang dan targetnya |
| UB301 | waktu klip tidak urut | dua angka yang tertukar |
| UB302 | klip untuk sprite tidak ada | klip yang ada |
| UB401 | jumlah langkah musik salah | jumlah sekarang dan yang benar |
| UB501 | file di luar `--root` | folder yang boleh |
| UB502 | aset sudah ada | pakai `ubah`, atau `timpa` |

Aturan menulis pesan:

- Sebut nama dari resep, bukan nama fungsi di kode.
- Beri paling banyak satu saran.
- Kumpulkan paling banyak 5 error sekali jalan, urut dari baris teratas.
- Kalau mesin luar memberi pesan sendiri, terjemahkan dulu. Pesan aslinya masuk ke log.

---

## 19. Keamanan dan batas sumber daya

Resep bisa datang dari orang lain atau dari AI yang membaca teks orang lain. Anggap isinya tidak dipercaya.

| Risiko | Penjagaan |
| --- | --- |
| Menulis di luar proyek | semua jalur dicek terhadap `--root` setelah `..` dan symlink diselesaikan |
| Membaca file diam-diam | bahasa resep tidak punya perintah baca file. `allow_fs_import = false` di Sculta |
| Menjalankan program | tidak ada perintah untuk itu, dan tidak akan ditambah |
| Menghabiskan memori | batas di bawah |
| Nama file aneh | hanya `a-z`, `0-9`, dan `_`, paling panjang 64 huruf |
| Menimpa kerja orang | `buat` menolak nama yang sudah ada tanpa `timpa` |

| Batas bawaan ⚪ | Nilai |
| --- | ---: |
| Ukuran resep | 64 KB |
| Baris resep | 2.000 |
| Salinan per perintah | 1.024 |
| `seg` | 3 sampai 256 |
| Segitiga per aset | 200.000 |
| Ukuran sprite | 512 piksel, 64 frame |
| Lama musik | 5 menit |
| Waktu hitung | 30 detik |

Prototipe belum punya satu pun batas ini, jadi jangan dipakai untuk resep dari orang asing.

---

## 20. Pengujian

### Uji kode

| Jenis | Isi | Status |
| --- | --- | --- |
| Contoh | semua file di `contoh/` jadi tanpa cacat | 🟢 |
| Berulang | resep sama, file sama persis | 🟢 satu mesin |
| Salah | resep rusak ditolak dengan nomor baris | 🟢 dua kasus |
| Dua mesin | Sculta dan mesin lokal sama-sama lolos | 🟢 |
| Format | GLB lewat `gltf-validator` Khronos | 🟢 dijalankan manual |
| Acak | ribuan resep acak: jadi atau error rapi, tidak pernah macet | ⚪ |
| Slider | karakter acak tanpa celah | 🟢 200 karakter, manual |
| Gambar | bandingkan sprite dengan acuan, piksel demi piksel | ⚪ |
| Unity | impor semua contoh di Unity lewat uji Editor | ⚪ |

Uji di Windows, macOS, dan Linux bisa berbeda di angka terakhir karena fungsi sinus sistem. Jadi bandingkan file persis hanya di satu sistem, dan pakai toleransi 0,01 mm antar sistem.

### Uji AI ⚪

Ini bukti yang paling penting dan belum ada. Tanpa ini, klaim "bagus dengan AI murah" belum boleh ditulis di README.

1. Siapkan 10 benda yang memang dibutuhkan game kalian, masing-masing dengan satu kalimat permintaan.
2. Pilih 3 model: satu mahal dan dua murah.
3. Tiap model mencoba tiap benda 3 kali, dengan paling banyak 3 perbaikan per percobaan.
4. Ulangi dengan skrip Blender sebagai pembanding.
5. Catat: lolos pemeriksa atau tidak, jumlah token total, jumlah perbaikan, dan nilai orang 1 sampai 5 tanpa tahu model mana yang membuatnya.

Simpan permintaan, resep, dan hasilnya di `uji/ai/` supaya orang lain bisa mengulang.

### Sebelum menggabung kode

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --release
cargo deny check licenses
```

Prototipe belum mengikuti `fmt` dan `clippy`. Aturan ini berlaku untuk kode di `crates/`.

---

## 21. Lisensi dan kredit

### Lisensi proyek

UniBlend memakai **MIT**. Cocok dengan semua library di bawah, dan aset buatannya bebas dipakai di game komersial. Resep dan aset yang dibuat pengguna adalah milik pengguna.

### Kredit Sculta

UniBlend memakai Sculta sebagai mesin benda keras. Pembuatnya `wrong-nebula`, lisensinya MIT.

> Copyright (c) 2026 wrong-nebula and Sculta contributors

Kalimat itu dan teks lisensinya ada di `THIRD_PARTY.md`, dan harus ikut di setiap rilis program.

### Lisensi library

Hasil pemeriksaan semua paket yang ikut di prototipe:

| Lisensi | Contoh | Arti untuk proyek ini |
| --- | --- | --- |
| MIT, Apache-2.0, atau pilihan keduanya | Sculta, `glam`, `meshopt`, `manifold-rust` | bebas dipakai, sertakan teks lisensi |
| MPL-2.0 | keluarga `fidget` dan `dynasm` | bebas dipakai. Kalau file aslinya diubah, file itu harus dibuka dengan MPL |
| Zlib, BSL-1.0, 0BSD, CC0, Unlicense, Unicode-3.0 | `clipper2-rust`, `foldhash` | bebas dipakai, sertakan teks lisensi yang memintanya |

Tidak ada library yang wajib GPL. Satu paket, `r-efi`, menawarkan LGPL sebagai salah satu pilihan, dan UniBlend memakai pilihan MIT-nya.

### Aturan asal kode

- Jangan menyalin kode dari Blender, MakeHuman, MPFB, viczx-sculpt, atau Sculta sebelum `v0.6.0`. Semuanya GPL atau AGPL.
- Membaca cara kerja umum lalu menulis sendiri itu boleh.
- Data karakter harus buatan tim. Jangan memasukkan mesh atau tabel dari SMPL-X, karena lisensinya nonkomersial.
- Rekaman suara, SoundFont, dan gerakan jadi harus punya lisensi yang dicatat di `THIRD_PARTY.md`.
- Kode prototipe ditulis dengan bantuan AI. Kode AI tetap harus dibaca dan diuji orang sebelum digabung.

### Nama

`uniblend` belum dipakai di crates.io, npm, dan PyPI saat dicek 29 Desember 2026. Di GitHub sudah ada beberapa repo kecil dengan nama mirip, dan satu di antaranya, `creativedswork/UniBlenderScene`, membuat adegan Blender dari teks. "Blender" adalah merek terdaftar, dan UniBlend juga software 3D. Jadi mereknya harus dicek sebelum repo ini dibuka ke publik.

README dan halaman unduhan harus selalu memuat kalimat bahwa UniBlend tidak berafiliasi dengan Blender dan Unity. Jangan memakai logo, warna, atau ikon mereka.

---

## 22. Versi library

Dicek 29 Desember 2026 di crates.io, kecuali Sculta (GitHub dan npm) dan glTFast (dokumentasi Unity).

| Library | Versi | Lisensi | Dipakai untuk | Di prototipe |
| --- | --- | --- | --- | --- |
| Sculta | 0.6.0 | MIT | benda keras | ya |
| `manifold-rust` | 0.19.10 | Apache-2.0 | potong dan gabung cadangan | ya |
| `fidget` | 0.6.0 | MPL-2.0 | bentuk lebur | ya |
| `meshopt` | 0.7.0 | MIT atau Apache-2.0 | penyederhanaan mesh | ya |
| `glam` | 0.34.4 | MIT atau Apache-2.0 | vektor dan matriks | ya |
| `serde_json` | 1.0.157 | MIT atau Apache-2.0 | isi GLB dan laporan | ya |
| `png` | 0.18.1 | MIT atau Apache-2.0 | sprite | ya |
| `rmcp` | 3.17.1 | Apache-2.0 | server MCP | belum |
| `clap` | 4.6.10 | MIT atau Apache-2.0 | CLI | belum |
| `eframe`, `egui` | 0.38.1 | MIT atau Apache-2.0 | tampilan | belum |
| `notify` | 9.0.1 | CC0-1.0 | memantau file resep | belum |
| `rayon` | 1.12.0 | MIT atau Apache-2.0 | hitung paralel | belum |
| `cpal` | 0.18.2 | Apache-2.0 | memutar musik di UI | belum |
| glTFast (Unity) | 6.21.0 | Apache-2.0 | impor GLB | belum |

- **Rust minimum:** 1.95, karena `fidget` dan `eframe` memintanya. Prototipe diuji dengan 1.100.1.
- **Sculta tidak ada di crates.io.** Akibatnya, crate yang memakainya juga tidak bisa diterbitkan di crates.io. Bagikan lewat rilis GitHub dulu.
- **Naikkan versi satu per satu.** Jalankan semua contoh, lalu bandingkan hasilnya dengan acuan.

---

## 23. Urutan membangun

Tiap tahap punya syarat selesai. Jangan mulai tahap berikutnya sebelum syaratnya terpenuhi.

### Tahap 0: bukti di Unity

Buka semua contoh di Unity 6 dan isi [daftar cek](#daftar-cek-pertama-di-unity).

**Selesai kalau:** tong, peti, dan Budi tampil benar, dan semua masalahnya tercatat sebagai issue.

### Tahap 1: fondasi

Workspace, `core`, `recipe` dengan tabel perintah, `shape`, `export`, `app`, dan CLI.

**Selesai kalau:** semua resep contoh menghasilkan bentuk yang sama dengan prototipe, dan kunci salah ketik ditolak dengan saran.

### Tahap 2: AI agent

Server MCP dengan lima alat, perpustakaan contoh, dan panduan otomatis dari tabel.

**Selesai kalau:** Claude Code, Codex, dan Antigravity masing-masing berhasil membuat dan mengubah satu benda, dan [uji AI](#uji-ai-) sudah dijalankan sekali.

### Tahap 3: animasi, sprite, dan musik

Pindahkan dari prototipe, lalu tambah arah sprite, palet, bagian lagu, dan manifest.

**Selesai kalau:** peti yang terbuka, sprite 8 arah, dan satu loop musik dipakai di satu scene Unity.

### Tahap 4: tampilan manual

Pratinjau, slider, teks resep, undo, dan pantau file.

**Selesai kalau:** orang yang belum pernah memakai UniBlend bisa mengubah peti dan mengekspornya tanpa dibantu.

### Rilis 0.1

**Versi 0.1 = tahap 0 sampai 4, tanpa karakter.** Syaratnya: 10 benda yang kalian butuhkan masuk ke satu game kalian di Unity tanpa dibetulkan manual.

### Tahap 5: karakter, untuk 0.2

Perbaiki kelopak, tetapkan gaya, buat Avatar Humanoid, tambah baju dan gerakan.

**Selesai kalau:** tiga karakter berbeda berjalan di Unity memakai satu AnimatorController yang sama.

### Pembagian kerja untuk tiga orang

| Jalur | Isi | Bisa mulai setelah |
| --- | --- | --- |
| A | `core`, `recipe`, `shape`, CLI, MCP | langsung |
| B | paket Unity, manifest, uji di Unity | langsung, dengan GLB dari `prototipe/` |
| C | musik, sprite, lalu tampilan manual | musik dan sprite langsung, tampilan setelah tahap 1 |

Jalur B paling penting di awal, karena semua yang lain percuma kalau hasilnya tidak benar di Unity.

---

## 24. Risiko

| Risiko | Dampak | Penjagaan |
| --- | --- | --- |
| Sculta berhenti atau berubah lisensi | benda keras tidak berkembang | dikunci ke satu commit MIT, simpan fork, mesin cadangan selalu ikut diuji |
| Hasil bermasalah di Unity | seluruh tujuan gagal | tahap 0 dikerjakan paling awal |
| AI murah tetap salah menulis resep | alasan utama proyek melemah | uji AI di tahap 2, perbaiki contoh dan pesan error dulu |
| Saingan lebih cepat | sulit dikenal | fokus ke aset siap Unity, bukan ke mesin 3D |
| Semua aset terlihat mirip | game terasa generik | palet, contoh, dan kisi karakter dirancang orang yang paham gaya |
| Bahasa resep membengkak | token naik lagi | batas panduan 500 token per jenis resep |
| Nama mirip Blender dan Unity | keberatan dari pemilik merek | kalimat tidak berafiliasi, dan cek merek sebelum rilis publik |
| `fidget` atau `egui` berubah besar | banyak perbaikan | versi dikunci, dan dipanggil lewat satu file di tiap crate |

---

## 25. Keputusan yang masih terbuka

| Pertanyaan | Saran |
| --- | --- |
| Kata kunci resep bahasa Indonesia atau Inggris? | Inggris untuk rilis publik, karena kontributor dan model AI lebih terbiasa. Uji dulu keduanya di uji AI, dan ganti sebelum 0.1 supaya resep lama tidak rusak |
| Repo dibuka kapan? | setelah tahap 1, saat kodenya sudah bisa dibaca orang lain |
| Gaya visual karakter? | pilih satu gaya dulu, dan tunjuk satu orang sebagai penentu |
| Game mana yang jadi bahan uji? | satu game yang sudah ada, supaya 10 bendanya nyata |
| Target perangkat? | HP Android kelas menengah, karena itu yang paling ketat |

---

## 26. Panduan singkat untuk AI coding agent

Baca ini sebelum mengubah kode di repo ini.

1. Status 🟢, 🟡, dan ⚪ di dokumen ini benar per 29 Desember 2026. Cek kodenya sebelum menganggap sesuatu sudah ada.
2. Mulai dari tahap yang belum selesai di [urutan membangun](#23-urutan-membangun). Jangan melompat.
3. Jangan memanggil Sculta di luar adaptornya di `uniblend-shape`.
4. Jangan menurunkan versi Sculta di bawah 0.6.0. Versi lama berlisensi GPL.
5. Jangan menyalin kode atau data dari proyek yang disebut di [aturan asal kode](#aturan-asal-kode).
6. Perintah atau kunci baru harus masuk ke tabel perintah, contoh, dan uji dalam perubahan yang sama.
7. Pemeriksa mesh tidak boleh dilonggarkan supaya uji lolos.
8. Jangan memakai jam, acak sistem, atau urutan `HashMap` untuk hal yang memengaruhi file hasil.
9. Library baru perlu alasan, lisensi yang cocok, dan baris di `THIRD_PARTY.md`.
10. Jalankan `cargo test --release` sebelum bilang selesai, dan tulis apa yang belum diuji.

### Mulai dari sini

```bash
cd prototipe
cargo test --release
cargo run --release --bin resep -- ../contoh/peti.resep /tmp
```

Lalu buka `/tmp/peti.glb` di penampil GLB mana pun.

---

## Sumber

- Sculta: [repo](https://github.com/wrong-nebula/sculta), [paket npm](https://www.npmjs.com/package/sculta-3d)
- glTFast: [fitur 6.21](https://docs.unity3d.com/Packages/com.unity.cloud.gltfast@6.21/manual/features.html), [catatan perubahan](https://docs.unity3d.com/Packages/com.unity.cloud.gltfast@6.21/changelog/CHANGELOG.html)
- MCP: [SDK Rust](https://github.com/modelcontextprotocol/rust-sdk), [membuat server](https://modelcontextprotocol.io/docs/2026-07-28/develop/build-server)
- crates.io: [paket dengan ketergantungan Git](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html)
- SMPL-X: [lisensi model](https://smpl-x.is.tue.mpg.de/modellicense.html)
- MakeHuman: [lisensi](https://static.makehumancommunity.org/about/license.html)
