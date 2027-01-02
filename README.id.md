# UniBlend

[English](README.md)

Membuat aset game dari resep teks pendek: benda 3D, sprite 2D, animasi, dan musik. Bisa dipakai orang, bisa juga dipakai AI agent.

> UniBlend tidak berafiliasi dengan Blender Foundation, Unity Technologies, atau pengembang Sculta.

**Status: beta (0.2).** CLI, server MCP, dan studio di browser. Ekspor siap pakai untuk Godot 4; Unity belum. Lihat [CHANGELOG.md](CHANGELOG.md).

![Tong, peti, dan pohon dari resep](gambar/1-hasil-3d.png)

## Jenis aset baru

Ikon, tombol, dan tile 2D (`art`), efek suara (`sfx`), serta animasi banyak engsel untuk hewan dan robot. Gambar 2D juga punya layer, palet, dan tag animasi, dan keluar sebagai `.png`, `.aseprite`, dan `.json`. Contohnya: `hati`, `tombol`, `rumput`, `koin_putar`, `slime`, `koin`, `lompat`, `ledakan`, `robot`.

Bahan bisa bertekstur (`tex`), efek gambar dibuat dengan `vfx`, dan sprite 2D halus bergaris tinta dengan `cel2d`. Warna dan angka bersama satu proyek ditulis sekali di `game.dna`, lalu dipakai sebagai `$nama`.

## Tileset

```text
tileset padang size=16 variations=4 seed=3
base tanah color=#a9764a texture=dirt
terrain rumput color=#5fa844 texture=grass edge=grass depth=4 shade=2
```

Dari satu atau dua bahan jadi 47 ubin yang semuanya bersambung (`tiles=16` untuk jalan atau pagar selebar satu petak). Contohnya: `padang`, `tebing` (platformer, dengan `cap`), `jalan`. Pakai `from=nama` sebagai ganti `color=`/`texture=` untuk mengisi dengan aset `art` berukuran sama di folder yang sama, termasuk lukisan tangannya; frame berikutnya jadi variasi. Buat ulang tileset setelah aset itu berubah.

- **Godot 4**: taruh `nama.tres` dan `nama.png` di satu folder (jalur gambarnya relatif), pakai `.tres` sebagai TileSet, lalu lukis dengan terrain-nya. Ubin `base` tidak punya terrain: taruh sebagai ubin biasa. Bentuk tabrakan hanya ada di ekspor Godot (di bawah), untuk tileset platformer.
- **Mesin lain**: di `nama.json`, jumlahkan `bits` tetangga yang terisi (n=1, ne=2, e=4, se=8, s=16, sw=32, w=64, nw=128). `index[jumlah]` adalah nomor ubin; kolom = nomor % `columns`, baris = nomor / `columns`. Tambah `variation_step` × k untuk variasi ke-k. `base` adalah ubin dasar, atau null.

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

Benda 3D terbuka di editor animasi: klik satu bagian, tarik cincinnya, dan posenya tersimpan di timeline. Bagian yang belum bisa bergerak bisa diberi titik putar, dan gerak satu sisi bisa disalin ke seberang.

Resep tong lengkap:

```text
mat kayu #9a6236 roughness=.75
mat besi #4a4f57 metallic=1 roughness=.4
lathe papan kayu p=.36,0;.43,.3;.46,.6;.43,.9;.36,1.2 smooth=2 thickness=.05 arc=21.6 seg=2 n=16
band gelang besi follow=papan y=.09,.33,.87,1.11 width=.09 seg=32
lathe tutup kayu p=0,0;.33,0;.33,.05;0,.05 y=.05,1.08 seg=16
```

### Gerak dari satu gambar diam

Gambar cukup sekali, lalu beri layer `move=`. Pikselnya digeser, digandakan, atau dibuang utuh, jadi tidak ada warna baru atau tepi kabur, dan lukisan aslinya tidak berubah.

```text
art slime size=32,40 frames=8 ms=90 outline=#12303a
layer badan move=hop,12
circle color=#34b08a at=16,31 radius=10,7
layer mata move=blink;hop,12
rect color=#12303a at=13,29 size=2,3
rect color=#12303a at=18,29 size=2,3
```

Bentuknya `move=jenis,kekuatan,tunda@tag`, beberapa gerak dipisah `;` (paling banyak 4). Kekuatan dalam piksel, tunda dalam frame, dan `@tag` membatasi gerak ke satu animasi; ketiganya boleh dihilangkan.

| Jenis | Indonesia | Gerak |
| --- | --- | --- |
| `breathe` | `napas` | dada naik, kepala menyusul, kaki tetap di tempat |
| `hop` | `lompat` | jongkok, memanjang, puncak, mendarat gepeng |
| `bob` | `langkah` | badan turun dua kali per putaran, untuk berjalan |
| `float` | `apung` | naik-turun pelan |
| `shake` | `getar` | getaran mendatar yang mereda |
| `sway` | `lambai` | melentur dari pangkalnya, seperti rumput |
| `wave` | `kibar` | gelombang menjauh dari tiang, seperti bendera |
| `swing` | `ayun` | mengayun di titik tumpu, seperti kaki dan lengan |
| `blink` | `kedip` | mata menutup di akhir putaran; kekuatan = lama tertutup dalam frame |

- Layer dengan gerak yang sama persis bergerak sebagai satu badan, jadi mata tetap di tempatnya saat badan meregang. Tempat meregangnya dipilih di baris yang paling sedikit rinciannya.
- `anchor=x,y` adalah titik yang diam untuk `sway` (bawaan: dasar), `wave` (kiri), dan `swing` (atas).
- Gambarnya harus punya lebih dari satu frame. Lukisan tangan cukup ada di satu frame; frame yang kosong memakainya juga.
- Di studio: pilih gerak di bagian Layer, atau klik **Hidupkan gambar** untuk gambar satu frame. Kanvas menampilkan pose asli untuk dilukis; geraknya tampil saat diputar, di gambar kecil, atau lewat tombol Lihat gerak.

Contoh lengkap: `kesatria` (diam dan jalan) dan `slime_lompat`.

#### Kanvas, pilihan, dan warna

| Tombol | Alat |
| --- | --- |
| C | Ukuran kanvas: tarik tepinya, ketik angkanya, atau **Pas ke isi**. Koordinat di resep ikut digeser; `$nama` dan komentar tetap. |
| M, Q, W, F | Pilih kotak, laso, warna mirip, atau satu objek utuh. Shift menambah, Alt mengurangi. |
| T | Pilih seluruh isi layer, lalu geser, putar, atau besarkan dengan pegangannya. Selalu dihitung dari piksel asli, jadi tidak rusak walau diulang. |

**Ganti warna ini** di bagian Warna mengubah satu warna, atau seluruh ramp-nya, di semua frame dan layer. Untuk AI agent: `ubah` dengan `kanvas="48,48,bawah"` atau `"pas,1"`, dan `warna=["#lama=#baru"]`.

#### Bayangan dan bahan

```
art apel size=32 light=-.5,-.65
layer buah shade=auto,rim
circle color=#c8383c at=16,18 radius=10
layer rumput
texture kind=grass color=#5aa13e p=2,30;30,30 width=6
```

`shade=nada,kekuatan,efek`: nada `auto`, `3`, `4`, `5`, atau `0` (hanya efek); kekuatan 0.3 sampai 2; efek `cast`, `rim`, `outline`, `flat`, `round`, `nocontact`. Gambarnya tetap polos di resep. Di studio, **Cahaya dan bayangan** punya bola cahaya yang bisa digeser, dan **Jadikan lukisan** membuatnya jadi piksel biasa.

Kuas bahan (N) mengikuti arah sapuan; Shift mengisi daerah. Contoh: `petualang` dan `pulau`.

#### Benda 3D jadi sprite

Buka benda 3D, lalu **Jadikan sprite 2D**: pilih pandangan, ukuran, arah hadap, dan gerakannya. Hasilnya gambar 2D yang bisa dilukis di atasnya dan tetap mengikuti bendanya.

```
art robot_arah size=44 frames=32 ms=130
layer bayangan render=robot clip=jalan view=iso turn=8 shadow=1 opacity=0.3
layer robot render=robot clip=jalan view=iso turn=8
```

`view`: `three`, `iso`, `top`, `front`, `side`, `back`, atau `putar,tunduk` dalam derajat. `turn=8` membuat satu tag per arah. Lewat terminal: `uniblend sprite robot.resep --pandang iso --arah 8 --klip jalan --bayangan`. Contoh: `peti_sprite` dan `robot_arah`.

#### Rig: tarik tangan dan kakinya

Gambar tiap bagian tubuh sekali di layernya sendiri, lalu satu perintah:

```bash
uniblend rig tokoh.resep diam jalan serang
```

Sendi ditebak dari nama layer (Indonesia atau Inggris) dan dari tempat layer saling menempel, lalu gerak diam, jalan, dan serang ditulis sebagai baris `anim` biasa. Ada juga `lari`, `lompat`, `sakit`, dan `tebak` untuk sendinya saja.

```text
layer paha_kanan parent=badan joint=28,29.5
layer betis_kanan parent=paha_kanan joint=28,36.5 tip=28,43.5 bend=right sole=2
anim jalan layer=betis_kanan type=reach 1:6,0 5:-6,0 7:0,-3 9:6,0
anim serang layer=lengan ease=inout 1:0 2:-185 4:-70,0,0,2 9:0
```

Kunci berbentuk `frame:derajat,x,y,urutan@layer_lain`; yang sesudah derajat boleh dihilangkan. Dengan `type=reach` kuncinya letak telapak dalam piksel dan lututnya mengikuti, jadi kaki yang menapak tidak tergelincir. Nomor frame dihitung dari awal tag, dan satu frame sesudah yang terakhir adalah awal putaran berikutnya. Putaran tidak menambah warna dan lukisannya tidak berubah. Rig tidak bisa dipakai bersama `smooth=1`.

Di studio, pilih alat Rig (K): **Pose** untuk menarik anggota badan, **Sendi** untuk membetulkan titik putar. Kuncinya tampil di bawah frame dan bisa digeser. Contoh: `pengelana` dan `rubah`.

Kata kunci Indonesia (`mat`, `busur`, `engsel`, `orang`, ...) juga diterima. Bahasa lengkapnya: `uniblend panduan`.

## Musik dan efek suara

Di studio, musik dibuka sebagai kisi langkah dengan pilihan akor di atas tiap bar, dan hanya nada dalam skala yang ditawarkan. Efek suara punya penggeser dan tombol Variasi. Perubahan ditulis ke resep; baris lain, komentar, dan `$variabel` tetap. Lewat CLI:

```bash
uniblend gubah tema.resep akor --suasana sedih   # ceria, tenang, megah, sedih, tegang; ikut mengatur skala
uniblend gubah tema.resep melodi --seed 2        # melodi yang mengikuti akornya
uniblend gubah koin.resep variasi                # enam variasi; --pilih 3 memakai yang ketiga
uniblend periksa tema.resep                      # bass bentrok, tanpa jeda, loop tidak menyambung, dan lainnya
```

## Kritik dan gaya proyek

Untuk resep `art`:

```bash
uniblend periksa slime.resep                  # masalah terukur, letaknya, dan perbaikannya
uniblend gaya slime.resep koin_putar.resep    # pelajari gaya dari aset yang disetujui
uniblend lihat slime.resep --teks             # pikselnya sebagai teks
```

`gaya` menulis `gaya.json` di folder resep. Sesudahnya `periksa` juga menyebut bagian yang menyimpang dari gaya proyek. Hasil kosong bukan bukti gambarnya bagus: pemeriksa ini memilih diam kalau ragu.

## Ekspor ke Godot 4

```bash
uniblend ekspor game-saya --ke aset --target godot          # semua resep di game-saya
uniblend ekspor game-saya slime peti --ke aset --target godot
```

`--ke` dihitung dari folder resep dan harus ada di dalamnya, jadi simpan resep di proyek Godot (atau di atasnya). Tiap aset menjadi satu folder, misalnya `aset/slime/`:

- `art`, `vfx`, `cel2d`: `.tscn` berisi `AnimatedSprite2D`, satu animasi per tag (`default` kalau tanpa tag), lengkap dengan durasi, ulangan, reverse, dan pingpong.
- Benda: `.glb`; klip yang menyambung berulang, `collider=mesh` menjadi benda statis. Baris `sprite` menjadi `_sprite.tscn` dengan normal map. File `_lod` tidak ikut karena Godot membuatnya sendiri.
- `tileset`: `.tscn` berisi `TileMapLayer` dengan terrain. Tileset ber-`cap` tanpa `base` juga punya tabrakan rata.
- `song`: `.wav` dengan titik ulang. Dengan `stems=yes` ada `.tres` `AudioStreamSynchronized`: calm 0 dB, combat dan boss -60 dB. Masing-masing campuran penuh, jadi tukar volumenya, jangan dijumlahkan.
- `sfx`: `.tres` `AudioStreamRandomizer` dengan sedikit variasi nada.

Filter nearest untuk `art` dan sprite dari 3D, linear untuk `smooth=1`, `vfx`, dan `cel2d`. Titik asal di kaki untuk `art` bertag, `cel2d`, dan sprite dari 3D; di tengah untuk `art` lain, `vfx`, dan kamera yang menunduk lebih dari 60 derajat. Semua berulang kecuali nama sekali jalan (serang, lompat, mati, buka, attack, jump, ...) serta `vfx` `burst` dan `slash`.

Ekspor lagi setelah mengubah resep: hanya file yang berubah yang ditulis, file yang tidak dipakai lagi dibuang, dan uid tetap, jadi scene Anda tidak rusak. Catatannya di `uniblend.json`; ikutkan di git, jangan diubah. `.tscn` yang Anda ubah tidak pernah ditimpa, sedangkan `.tres` yang diubah akan tertimpa kalau asetnya berubah. File buatan Godot (`.import`, tekstur dari GLB) tidak disentuh.

## Pakai dengan AI agent

Claude Code:

```bash
claude mcp add uniblend -- uniblend mcp --root .
```

Lalu minta, misalnya, "buat peti kayu yang bisa dibuka". Alatnya: `buat`, `ubah`, `lihat`, `periksa`, `gubah`, `gaya`, `contoh`, `ekspor`. Server hanya menulis di dalam `--root`.

Bentuk yang tersedia: kotak, bentuk putar, busur, garis luar yang ditebalkan (`extrude`), pipa (`pipe`), bentuk lebur untuk hewan dan batu (`blob`), dan pohon. Ada juga jubah berongga (`loft`) dan bentuk lebur yang bisa dicekungkan (`sculpt`). Semua bisa diputar (`rotate`), ditempel ke bagian lain (`on`), dicerminkan (`symmetry`), dan dipecah (`fracture`). Gayanya low-poly dan kartun, bukan realistis.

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

Cara ikut menyumbang: [CONTRIBUTING.md](CONTRIBUTING.md).

## Yang belum beres

- Belum dicoba di Unity.
- Belum diuji dengan AI murah.
- Gaya realistis dan karakter 3D tidak bisa. Untuk tokoh, pakai gambar 2D.
- Belum ada batas waktu hitung.
- Pesan error dan dokumentasi masih berbahasa Indonesia.

## Lisensi

MIT. Benda keras bisa dihitung dengan [Sculta](https://github.com/wrong-nebula/sculta) buatan `wrong-nebula`, juga MIT. Daftar lengkapnya ada di [THIRD_PARTY.md](THIRD_PARTY.md).
