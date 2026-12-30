---
name: uniblend-animation-vfx
description: Panduan animasi 3D penuh bobot (Kinetic Chain, Anticipation, Snap, Follow-Through), ekspor 2D Normal Map ala Dead Cells, dan VFX Flipbook 3-fase di UniBlend.
---

# UniBlend Animation & VFX Skill

## 1. Prinsip Animasi Berbobot (Anti-Robot / Anti-*Stiff Arm*)
- **Gunakan Kurva Easing:** Jangan biarkan animasi aksi memakai `linear`. Gunakan `ease=snap` untuk tebasan/serangan cepat, `ease=out` untuk ayunan mulus, dan `ease=inout` untuk gerakan idle/pintu.
- **Biomekanika Tebasan Pedang (*Kinetic Chain*):**
  1. **Anticipation (0–24%):** Pinggul turun (*dip*), torso memutar mundur dulu, ujung pedang tertinggal (*wrist drag*).
  2. **Drive & Snap (24–46%):** Kaki mendorong maju (*lunge step*), pinggul & torso memecut maju **lebih dulu** sebelum bahu & lengan menyusul, lengan kiri/perisai *counter-rotate* ke belakang.
  3. **Follow-Through (46–100%):** Ujung pedang melampaui tangan (*overshoot*), lalu kembali halus ke pose siaga.
- **Weapon Trail:** Gunakan pita dinamis yang menempel pada pangkal & ujung bilah pedang (bukan bentuk donat/torus mengambang).

## 2. *Dead Cells* 3D-to-2D Sprite + 2D Normal Map
- Menambahkan `sprite nama_anim frames=8 size=128` pada resep 3D otomatis mengekspor:
  - `aset_nama_anim.png` (sprite sheet)
  - `aset_nama_anim_normal.png` (2D Normal Map untuk *dynamic 2D lighting* di Godot `CanvasTexture` / Unity URP 2D!)
  - `aset_nama_anim.json` (metadata FPS, ukuran frame, jumlah kolom).

## 3. VFX Flipbook 3-Fase (`vfx`)
- Gunakan `vfx nama style=burst|fire|slash|aura color=$magic core=#ffffff frames=8 size=64 seed=7`.
- Ikuti aturan *Shape Before Color* dan tampilkan puncak ledakan secara singkat (18–24 FPS) agar tidak menutupi pandangan pemain.
