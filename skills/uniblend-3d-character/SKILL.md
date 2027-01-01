---
name: uniblend-3d-character
description: Panduan spesialis membuat karakter 3D low-poly/stylized/chibi dengan proporsi akurat, tudung/helm berongga, pegangan senjata pas di tangan, dan hierarki rig Kinetic Chain di UniBlend.
---

# UniBlend 3D Character & Rigging Skill

## 1. Aturan Proporsi & Siluet (*Silhouette-First*)
- **Chibi (rasio kepala 1:2):** Kepala besar (`r=0.40–0.44`), badan mungil (`0.45–0.85m`), gunakan `sculpt` dengan `angle=70..75` agar permukaan mulus seperti *clay*.
- **Stylized Low-Poly / Heroik (tinggi ~1,75–2,0m):** Gunakan `angle=20..25` agar *facet* tajam terbaca jelas.
- **Jangan pernah membuat jubah/tudung dari kapsul bulat (`sculpt`)** (akan terlihat seperti kacang). Gunakan **`loft`** dengan `thick=0.04..0.06` (berongga), `jagged=0.08..0.18` (ujung kain sobek), dan **`cut`** miring (`rot=`) untuk melubangi bukaan wajah/visor!

## 2. Standar Pegangan Senjata Presisi
- Pastikan gagang pedang/tongkat **tepat menembus koordinat pusat kepalan tangan** (`tangan_r`), dengan `pommel` di belakang tangan dan `guard` + `bilah` mengarah ke depan-atas (`rot=-18,0,0`).
- Selalu verifikasi dengan `uniblend lihat <file.resep> --png preview.png --dari grid` (4 sudut sekaligus) sebelum selesai.

## 3. Standar Hierarki Rig *Kinetic Chain* (Wajib untuk Animasi Halus!)
Pisahkan torso dari kaki, dan pisahkan pergelangan tangan (senjata) dari lengan agar animasi tebasan tidak kaku (*stiff-arm*):
```text
hinge pinggul at=0,0.68,0 axis=y parts=sabuk
hinge torso_bone at=0,0.72,0 axis=y parent=pinggul parts=torso,dada_armor
hinge kepala_bone at=0,1.28,0 axis=y parent=torso_bone parts=wajah,helm
hinge jubah_bone at=0,1.22,-0.14 axis=x parent=torso_bone parts=jubah_belakang
hinge lengan_l at=-0.34,1.16,0 axis=x parent=torso_bone parts=bahu_l,lengan_l,tangan_l,perisai
hinge lengan_r at=0.34,1.16,0 axis=x parent=torso_bone parts=bahu_r,lengan_r,tangan_r
hinge pergelangan_r at=0.36,0.68,0.06 axis=x parent=lengan_r parts=pommel,gagang,guard,bilah
hinge kaki_l at=-0.13,0.66,0 axis=x parts=paha_l,boot_l
hinge kaki_r at=0.13,0.66,0 axis=x parts=paha_r,boot_r
```
