# Catatan perubahan

## 0.2.0-beta.1

Versi beta pertama: satu aplikasi untuk membuat dan mengelola aset game, dengan atau tanpa AI agent.

### Baru

- **Aplikasi desktop** `uniblend-studio`: jendela sendiri, ikon, tanpa jendela konsol, berhenti saat ditutup.
- **Studio**: pustaka aset bergambar (cari, saring, ganti nama, gandakan, hapus yang bisa dipulihkan), tema terang dan gelap.
- **Editor pixel art**: alat lukis, layer, palet, frame, tag, garis tepi otomatis, impor `.aseprite` dan `.png`. Lukisan tangan hanya satu baris di resep, jadi AI agent bisa mengubah layer lain tanpa menyentuhnya.
- **Rig 2D**: sendi ditebak dari layer, tangan dan kaki ditarik langsung, gerak jalan dan serang jadi kunci yang bisa diubah (`joint=`, `anim`, alat `rig`).
- **Kanvas dan pilihan pintar**: ubah ukuran tanpa merusak resep, pilih satu objek dengan satu klik, laso, warna mirip, putar dan skala yang selalu dihitung dari piksel asli, ganti warna atau satu ramp di semua frame, dua jari untuk menggeser dan memperbesar.
- **Bayangan otomatis** (`shade=`): cukup warnai polos, volume dan kilaunya dihitung dari satu arah cahaya (`light=`) dan bisa dimatikan kapan saja. **Kuas bahan** (`texture`): rumput, daun, bulu, kayu, batu, bata, logam, kain, sisik, air, pasir.
- **Garis rapi**, **Rapikan** dengan pratinjau, dan usul warna yang serasi.
- **Benda 3D jadi sprite 2D** (`render=`, tombol **Jadikan sprite 2D**): pixel art yang tetap tertaut ke bendanya, 4 atau 8 arah hadap sekaligus, bayangan di layer sendiri, dan polesan tangan yang tidak hilang saat bendanya diubah.
- **Editor animasi benda 3D**: klik satu bagian, putar dengan cincin, pose tersimpan di timeline. Bagian yang menyatu bisa diberi titik putar, dan `anim` menerima `axis=`.
- **Gerak otomatis** (`move=`): gambar diam bernapas, melompat, berkibar, berkedip, tanpa mengubah aslinya.
- **Tileset** 47 dan 16 ubin yang selalu bersambung, dengan terrain Godot 4.
- **Ruang suara**: kisi nada, usul akor dan melodi, enam variasi efek suara.
- **Pemeriksaan terukur** untuk gambar dan suara (`periksa`), dan acuan gaya proyek (`gaya`).
- **Ekspor Godot 4** siap pakai dan aman diulang (`ekspor --target godot`, `--ekspor-ke`).
- Tekstur PBR, emissive, pecahan, `loft`, `sculpt`, `on=`, `symmetry=`, `game.dna`, `vfx`, `cel2d`, dan stem musik.

### Dihapus

- **Karakter 3D** (`character`/`orang`, `motion`, contoh `budi`, `sari`, `joko`). UniBlend berfokus pada aset 2D; 3D untuk benda yang dipakai di game atau diubah menjadi sprite. Resep lama ditolak dengan penjelasan dan filenya tidak disentuh. Hewan dan boneka dari bentuk (`hinge`, `anim`) tetap ada.

### Berubah untuk resep lama

- Lembar `sprite` dari benda 3D digambar ulang: garis dalam, nada yang lebih bersih, dan siluet simetris. Nama file dan ukurannya sama.
- GLB membawa warna titik (bayangan halus), jadi sedikit lebih gelap.
- `sfx nama` tanpa `kind=` wajib punya baris `tone`.
- Musik dan efek suara terdengar sedikit berbeda: klik, aliasing, dan suara terpotong diperbaiki.
- Gambar 2D juga menulis `.aseprite` dan `.json`; sprite dari model 3D juga menulis `_normal.png` dan `.json`.

### Batas yang diketahui

- Belum ada ekspor Unity, atau sculpting dengan tangan.
- Ambang pemeriksaan gambar disetel dari contoh yang sedikit; anggap sebagai saran.
- File `.aseprite` diuji dengan pembaca dan encoder Aseprite, belum dibuka di aplikasinya.
