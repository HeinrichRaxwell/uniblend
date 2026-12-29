# UniBlend

Membuat aset game dari resep teks pendek: benda 3D, karakter kartun, sprite 2D, animasi, dan musik. Bisa dipakai orang, bisa juga dipakai AI agent.

> UniBlend tidak berafiliasi dengan Blender Foundation, Unity Technologies, atau pengembang Sculta.

**Status: rancangan dan prototipe.** Belum ada tampilan manual, server MCP, atau paket Unity. Hasilnya belum dicoba di Unity.

![Tong, peti, dan pohon dari resep](gambar/1-hasil-3d.png)

## Coba

Butuh Rust 1.95 atau lebih baru.

```bash
cd prototipe
cargo run --release --bin resep -- ../contoh/peti.resep /tmp
```

Hasilnya `peti.glb`, dua versi ringan, dan sprite `peti_buka.png` di `/tmp`. Contoh lain ada di `contoh/`: `tong`, `pohon`, `budi`, `sari`, `joko`, dan `tema` (musik).

Resep tong lengkap:

```text
mat kayu #9a6236 kasar=.75
mat besi #4a4f57 logam=1 kasar=.4
lathe papan kayu p=.36,0;.43,.3;.46,.6;.43,.9;.36,1.2 halus=2 tebal=.05 arc=21.6 seg=2 n=16
band gelang besi ikut=papan y=.09,.33,.87,1.11 l=.09 seg=32
lathe tutup kayu p=0,0;.33,0;.33,.05;0,.05 y=.05,1.08 seg=16
```

## Isi repo

| Folder | Isi |
| --- | --- |
| [ARSITEKTUR.md](ARSITEKTUR.md) | rancangan lengkap, mana yang terbukti dan mana yang rencana |
| `prototipe/` | kode Rust yang sudah jalan |
| `contoh/` | resep |
| `uji-sculta/` | benda yang sama ditulis langsung untuk Sculta, dan pengukur mesh |
| `gambar/` | gambar hasil |

## Uji

```bash
cd prototipe
cargo test --release
```

## Yang belum beres

- Belum dicoba di Unity.
- Belum diuji dengan AI murah.
- Kelopak mata karakter masih bengkak saat menutup, dan gaya realistis tidak bisa.
- Kunci resep yang salah ketik belum ditolak.
- Belum ada batas ukuran, jadi jangan jalankan resep dari orang asing.

## Lisensi

MIT. Benda keras bisa dihitung dengan [Sculta](https://github.com/wrong-nebula/sculta) buatan `wrong-nebula`, juga MIT. Daftar lengkapnya ada di [THIRD_PARTY.md](THIRD_PARTY.md).
