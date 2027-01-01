---
name: uniblend-3d-environment
description: Panduan membangun 3D Map, Arena, dan Prop Environment bertekstur PBR, konsisten via game.dna, anti-melayang, destructible Voronoi, dan siap collider di Godot/Unity.
---

# UniBlend 3D Environment & Level Design Skill

## 1. Kunci Tema Proyek dengan `game.dna`
Selalu buat 1 file `game.dna` di folder proyek sebelum membuat aset agar seluruh map, prop, karakter, VFX, dan audio seragam:
```text
dna dungeon_arena
palette stone=#555d6b brick=#5c433b wood=#8a623e metal=#455163 gold=#f0c038 magic=#00e5ff
surface wear=0.38
audio bpm=128 key=D scale=minor
```
Gunakan `$stone`, `$brick`, `$wear`, dll. di seluruh file `.resep`.

## 2. Bunuh Efek "Plastik Polos" dengan Procedural PBR
Selalu berikan `tex=` pada material bangunan & prop (otomatis membake Albedo + Normal Map ke dalam `.glb`):
- Lantai / ramp / barikade: `tex=concrete wear=$wear`
- Dinding / menara benteng: `tex=brick wear=$wear`
- Altar / reruntuhan / lantai batu: `tex=stone wear=$wear`
- Gerbang / kontainer / armor: `tex=metal wear=$wear metallic=0.82 roughness=0.32`
- Peti / jembatan / balok: `tex=wood wear=$wear`

## 3. Anti-Melayang, Simetri, Collider, & Destructible
- **Anti-melayang:** Gunakan Spatial Mate **`on=dasar.top`** atau **`on=platform.top`** alih-alih menebak koordinat Y manual.
- **Hemat 50% token:** Gunakan **`symmetry=x`**, **`symmetry=z`**, atau **`symmetry=xz`** untuk dinding, menara sudut, barikade, dan cover simetris.
- **Collider Godot 4 otomatis:** Tambahkan **`collider=mesh`** pada lantai/dinding utama agar node otomatis bernama `badan-col`.
- **Objek Bisa Hancur:** Tambahkan **`fracture=8 seed=11`** pada pilar, peti, atau barikade cover untuk menghasilkan 8 potongan solid Voronoi siap fisika hancur!
