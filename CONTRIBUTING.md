# Ikut menyumbang

```bash
cargo test --release
cargo fmt
cargo clippy --all-targets -- -D warnings
```

Uji pertama mengunduh Sculta dari GitHub, hanya untuk pembanding dua mesin.

## Aturan

- Perintah atau kunci baru masuk ke tabel di `src/tabel.rs`, `PANDUAN.md`, sebuah contoh, dan uji, dalam perubahan yang sama.
- Pemeriksa mesh tidak boleh dilonggarkan supaya uji lolos.
- Resep yang sama harus memberi file yang sama: jangan pakai jam, acak sistem, atau urutan `HashMap` untuk isi file.
- Jangan menyalin kode atau data dari Blender, MakeHuman, MPFB, SMPL-X, atau Sculta sebelum 0.6.0 (GPL, AGPL, atau nonkomersial).
- Gerak layer dihitung dua kali, di `src/gerak.rs` dan `src/studio/gerak.js`. Ubah keduanya bersamaan, lalu jalankan `node tests/gerak.mjs`.
- Rig 2D juga dihitung dua kali, di `src/rig2d.rs` dan `src/studio/rig2d.js`. Ubah keduanya bersamaan, lalu jalankan `node tests/rig2d.mjs`.
- Library baru perlu alasan, lisensi yang cocok, dan baris di `THIRD_PARTY.md`.

Lisensi sumbangan: MIT.
