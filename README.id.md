# UniBlend

[English](README.md)

Membuat aset game dari resep teks pendek: benda 3D, karakter kartun, sprite 2D, animasi, dan musik. Bisa dipakai orang, bisa juga dipakai AI agent.

> UniBlend tidak berafiliasi dengan Blender Foundation, Unity Technologies, atau pengembang Sculta.

**Status: versi awal (0.1).** Ada CLI dan server MCP. Ada studio di browser. Belum ada paket Unity, dan hasilnya belum dicoba di Unity.

![Tong, peti, dan pohon dari resep](gambar/1-hasil-3d.png)

## Jenis aset baru

Ikon, tombol, dan tile 2D (`art`), efek suara (`sfx`), gerak lari, lompat, dan pukul untuk karakter, serta animasi banyak engsel untuk hewan dan robot. Gambar 2D juga punya layer, palet, dan tag animasi, dan keluar sebagai `.png`, `.aseprite`, dan `.json`. Contohnya: `hati`, `tombol`, `rumput`, `koin_putar`, `slime`, `koin`, `lompat`, `ledakan`, `robot`.

## Pasang

Butuh Rust 1.95 atau lebih baru.

```bash
cargo install --git https://github.com/HeinrichRaxwell/uniblend
```

## Coba

```bash
uniblend studio          # buka http://127.0.0.1:7878 di browser
uniblend contoh peti > peti.resep
uniblend buat peti.resep --ke hasil
uniblend lihat peti.resep --png peti.png
```

Hasilnya `peti.glb`, dua versi ringan, dan sprite `peti_buka.png`. Contoh lain: `uniblend contoh`.

Gambar 2D terbuka di editor piksel di studio: pensil, penghapus, isi warna, garis, kotak, oval, bayangan dari palet, pilih dan pindah, cermin, layer, frame, dan impor `.aseprite` atau `.png`. Lukisan tangan disimpan di `nama.tangan.aseprite` dan hanya jadi satu baris di resep, jadi AI agent bisa terus mengubah layer lain tanpa menghapusnya.

Resep tong lengkap:

```text
mat kayu #9a6236 roughness=.75
mat besi #4a4f57 metallic=1 roughness=.4
lathe papan kayu p=.36,0;.43,.3;.46,.6;.43,.9;.36,1.2 smooth=2 thickness=.05 arc=21.6 seg=2 n=16
band gelang besi follow=papan y=.09,.33,.87,1.11 width=.09 seg=32
lathe tutup kayu p=0,0;.33,0;.33,.05;0,.05 y=.05,1.08 seg=16
```

Kata kunci Indonesia (`mat`, `busur`, `engsel`, `orang`, ...) juga diterima. Bahasa lengkapnya: `uniblend panduan`.

## Kritik dan gaya proyek

Untuk resep `art`:

```bash
uniblend periksa slime.resep                  # masalah terukur, letaknya, dan perbaikannya
uniblend gaya slime.resep koin_putar.resep    # pelajari gaya dari aset yang disetujui
uniblend lihat slime.resep --teks             # pikselnya sebagai teks
```

`gaya` menulis `gaya.json` di folder resep. Sesudahnya `periksa` juga menyebut bagian yang menyimpang dari gaya proyek. Hasil kosong bukan bukti gambarnya bagus: pemeriksa ini memilih diam kalau ragu.

## Pakai dengan AI agent

Claude Code:

```bash
claude mcp add uniblend -- uniblend mcp --root .
```

Lalu minta, misalnya, "buat peti kayu yang bisa dibuka". Alatnya: `buat`, `ubah`, `lihat`, `periksa`, `gaya`, `contoh`, `ekspor`. Server hanya menulis di dalam `--root`.

Bentuk yang tersedia: kotak, bentuk putar, busur, garis luar yang ditebalkan (`extrude`), pipa (`pipe`), bentuk lebur untuk hewan dan batu (`blob`), dan pohon. Semua bisa diputar (`rotate`). Gayanya low-poly dan kartun, bukan realistis.

Salah ketik ditolak dengan saran:

```text
GAGAL baris 2: kunci 'bevl' tidak dikenal di 'box'. Maksudnya 'bevel'?
```

## Isi repo

| Folder | Isi |
| --- | --- |
| [ARSITEKTUR.md](ARSITEKTUR.md) | rancangan lengkap |
| [PANDUAN.md](PANDUAN.md) | bahasa resep, juga dikirim ke AI agent |
| `src/` | program |
| `contoh/` | resep, ikut tertanam di program |
| `tests/` | uji, termasuk pembanding dua mesin (Sculta) |
| `uji-sculta/` | benda yang sama ditulis langsung untuk Sculta, dan pengukur mesh |

Cara ikut menyumbang: [CONTRIBUTING.md](CONTRIBUTING.md).

## Yang belum beres

- Belum dicoba di Unity.
- Belum diuji dengan AI murah.
- Kelopak mata karakter masih bengkak saat menutup, dan gaya realistis tidak bisa.
- Belum ada batas waktu hitung.
- Pesan error dan dokumentasi masih berbahasa Indonesia.

## Lisensi

MIT. Benda keras bisa dihitung dengan [Sculta](https://github.com/wrong-nebula/sculta) buatan `wrong-nebula`, juga MIT. Daftar lengkapnya ada di [THIRD_PARTY.md](THIRD_PARTY.md).
