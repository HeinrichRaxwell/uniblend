---
name: uniblend-game-audio
description: Panduan membuat musik adaptif interaktif (calm/combat/boss stems), humanization organik, dan SFX 3-lapis (Transient + Body + Tail) di UniBlend.
---

# UniBlend Game Audio (BGM & SFX) Skill

## 1. Musik Adaptif Interaktif (`stems=yes`) + `humanize=`
Selalu aktifkan `humanize=0.20..0.30` agar musik tidak terdengar kaku seperti MIDI robot, dan gunakan `stems=yes` untuk menghasilkan 3 layer musik yang 100% sinkron untuk *crossfade* di game engine:
```text
song bpm=$bpm key=$key scale=$scale humanize=0.25 stems=yes
chords 1 6 7 1
melody 1 - 3 5 6 5 3 2 | 1 - 5 - 4 3 2 . | 6 - 5 4 3 4 5 - | 7 - 6 5 1 - . .
pluck 1.3.5.3.1.5.3.5.
bass 1.1.1...5.5.1...
drum k.h.s.h.k.k.s.hh
```
Output otomatis: `bgm.wav`, `bgm_calm.wav` (eksplorasi), `bgm_combat.wav` (pertarungan), `bgm_boss.wav` (intensitas boss).

## 2. SFX 3-Lapis (*Transient + Body + Tail*)
Gunakan perintah `sfx` untuk menghasilkan efek suara siap pakai dengan variasi pitch/seed. Satu file `.resep` berisi satu `sfx`, jadi tiap baris di bawah adalah file sendiri:
```text
sfx tebas kind=slash pitch=1.15 duration=0.22 seed=11
sfx pukul kind=hit pitch=0.95 duration=0.20 seed=22
sfx pecah kind=shatter pitch=0.85 duration=0.55 seed=33
sfx ambil kind=pickup pitch=1.10 duration=0.35 seed=44
sfx lari kind=dash pitch=1.25 duration=0.18 seed=55
```
Di game engine (Godot/Unity), selalu acak `pitch_scale` sebesar `±8–12%` setiap kali SFX diputar agar suara berulang tetap terasa hidup.
