# UniBlend

[Bahasa Indonesia](README.id.md)

Make game assets from short text recipes: 3D props, 2D icons and tiles, sprite animation, sound effects and music. Write recipes yourself or let an AI agent write them.

> UniBlend is not affiliated with the Blender Foundation, Unity Technologies, or the Sculta developers.

**Status: beta (0.2).** CLI, MCP server and browser studio, with engine-ready export for Godot 4. Unity export is not available yet. The app, error messages and the recipe guide are in Indonesian for now; recipe keywords work in English. See [CHANGELOG.md](CHANGELOG.md).

![Barrel, chest and tree made from recipes](gambar/1-hasil-3d.png)

## Download

Prebuilt apps for Windows, macOS (Apple silicon) and Linux are attached to each run of the [app workflow](https://github.com/HeinrichRaxwell/uniblend/actions/workflows/aplikasi.yml) (GitHub sign-in needed). Unpack and double-click `uniblend-studio`: UniBlend opens in its own window (using the Edge or Chrome you already have, or your normal browser if there is none) and stops when you close it. It works offline. Assets are saved in `Documents/UniBlend`; pass a folder to use another one. `uniblend` is the command-line version.

The builds are not code-signed. Windows: choose **More info > Run anyway**. macOS: right-click the file and choose **Open**.

## Build from source

Needs Rust 1.95 or newer and a C++ compiler.

```bash
cargo install --git https://github.com/HeinrichRaxwell/uniblend
```

## Studio

```bash
uniblend studio
```

Open http://127.0.0.1:7878 to edit recipes, rotate models, play animations, sprites and music, and export. It only listens on your own machine.

2D assets open in a pixel editor: pencil, eraser, fill, line, rectangle, ellipse, palette shading, select and move, mirror, layers, frames, onion skin, tile preview and a palette with automatic outline. It imports `.aseprite` and `.png`.

Music opens in a step grid: melody, pluck, bass, pad and drums, with a chord menu above every bar. Only notes of the chosen scale are offered, and notes that fit the chord are lighter. Sound effects get sliders, an envelope drawing and **Variasi**, which plays six similar sounds to choose from. Edits are saved into the recipe; untouched lines, comments and `$variables` stay as they were.

What you paint is kept in `name.tangan.aseprite` and appears in the recipe as one line, `layer name file=...`. An AI agent can keep editing the other layers as text while your painting stays. If it changes the asset while you have it open, the editor reloads and the change can be undone.

Any layer can move without being redrawn: pick a motion in the Layer section, or press **Hidupkan gambar** on a one-frame drawing. See [Motion from one still drawing](#motion-from-one-still-drawing).

3D objects open in an animation editor: click a part, drag its rings, and the pose is stored as a key on the timeline. Parts that are still fixed can be given a pivot, and motion on one side can be mirrored to the other.

## What you can make

| Asset | First line of the recipe | Output | Examples |
|---|---|---|---|
| 3D object, animal, prop | `mat` | GLB, LODs, sprite PNG | `tong`, `peti`, `kucing`, `robot` |
| 2D icon, button, tile, pixel art animation with layers, palette and tags | `art` | PNG, `.aseprite`, JSON | `hati`, `tombol`, `rumput`, `koin_putar`, `slime`, `kesatria`, `slime_lompat` |
| 2D visual effect flipbook | `vfx` | PNG, JSON | |
| Smooth inked 2D sprite animation | `cel2d` | PNG, JSON | |
| Tileset: 47 or 16 tiles that join seamlessly, from one or two materials | `tileset` | PNG atlas, JSON, Godot 4 `.tres`, sample map PNG | `padang`, `tebing`, `jalan` |
| Sound effect | `sfx` | WAV | `koin`, `lompat`, `ledakan` |
| Music loop | `song` | WAV | `tema` |

Colors and numbers shared by a whole project go in `game.dna` (`palette wall=#555d6b`) and are used in any recipe as `$wall`.

## Motion from one still drawing

Draw once, then give the layer `move=`. Whole pixels are shifted, duplicated or dropped, so there are no new colors or blurred edges, and the original painting is never changed.

```text
art slime size=32,40 frames=8 ms=90 outline=#12303a
layer body move=hop,12
circle color=#34b08a at=16,31 radius=10,7
layer eyes move=blink;hop,12
rect color=#12303a at=13,29 size=2,3
rect color=#12303a at=18,29 size=2,3
```

The form is `move=kind,amount,delay@tag`, with up to 4 motions separated by `;`. Amount is in pixels, delay in frames, and `@tag` limits the motion to one animation. All three are optional.

| Kind | Motion |
| --- | --- |
| `breathe` | chest rises, head follows, feet stay planted |
| `hop` | crouch, stretch, peak, squash on landing |
| `bob` | body dips twice per loop, for walking |
| `float` | slow up and down |
| `shake` | horizontal shake that dies out |
| `sway` | bends from its base, like grass |
| `wave` | ripples away from the pole, like a flag |
| `swing` | swings around a pivot, like legs and arms |
| `blink` | eyes close at the end of the loop; amount = closed frames |

- Layers with exactly the same motion move as one body, so eyes keep their place while the body stretches. Stretching happens in the rows with the least detail.
- `anchor=x,y` is the fixed point for `sway` (default: bottom), `wave` (left) and `swing` (top).
- The art needs more than one frame. A hand painting only has to exist in one of them; empty frames reuse it.
- In the studio the canvas shows the still pose, which is what you paint on. The motion shows during playback, in the frame thumbnails, and with the Lihat gerak button.

Full examples: `kesatria` (idle and walk) and `slime_lompat`.

#### Rig: drag hands and feet

Draw each body part once on its own layer, then run one command:

```bash
uniblend rig hero.resep diam jalan serang
```

Joints are guessed from layer names (Indonesian or English) and from where layers touch, then idle, walk and attack are written as ordinary `anim` lines. Also available: `lari`, `lompat`, `sakit`, and `tebak` for joints only.

```text
layer paha_kanan parent=badan joint=28,29.5
layer betis_kanan parent=paha_kanan joint=28,36.5 tip=28,43.5 bend=right sole=2
anim jalan layer=betis_kanan type=reach 1:6,0 5:-6,0 7:0,-3 9:6,0
anim serang layer=lengan ease=inout 1:0 2:-185 4:-70,0,0,2 9:0
```

A key is `frame:degrees,x,y,order@other_layer`; everything after the degrees is optional. With `type=reach` the key is the foot position in pixels and the knee follows, so a planted foot never slides. Frame numbers count from the start of the tag, and the frame after the last one is the start of the next loop. Rotation never adds colors and the painting is not changed. Rig needs `smooth=0`.

In the studio, pick the Rig tool (K): **Pose** drags limbs, **Sendi** corrects joints. Keys appear under the frames and can be dragged. Examples: `pengelana` and `rubah`.

## Tilesets

```text
tileset padang size=16 variations=4 seed=3
base tanah color=#a9764a texture=dirt
terrain rumput color=#5fa844 texture=grass edge=grass depth=4 shade=2
```

Use `from=name` instead of `color=`/`texture=` to fill with an `art` asset of the same size from the same folder, including its hand-painted layers; extra frames become variations. Rebuild the tileset after changing that asset. `tiles=16` looks only at the four sides and is meant for paths and fences one cell wide. `cap` adds a top layer for platformers.

- **Godot 4**: copy `name.tres` and `name.png` into the same folder (the image path is relative), use the `.tres` as the TileSet and paint with its terrain. The `base` tile has no terrain: place it as a normal tile. No collision shapes are included; the Godot export below adds them to platformer tilesets.
- **Other engines**: in `name.json`, add up the `bits` of the filled neighbours (n=1, ne=2, e=4, se=8, s=16, sw=32, w=64, nw=128). `index[mask]` is the tile; column = index % `columns`, row = index / `columns`. Add `variation_step` × k for variation k. `base` is the base tile, or null.

## Godot folder elsewhere

`uniblend studio --root my_assets --ekspor-ke D:/games/my_game` lets Godot exports go into that game folder. Only the command line can set it, so an AI agent cannot pick an outside folder by itself.

## Command line

```bash
uniblend contoh                      # list examples
uniblend contoh peti > chest.resep
uniblend buat chest.resep --ke out   # build
uniblend lihat chest.resep --png chest.png
```

### Critique and project style

`periksa` works on `art`, `song` and `sfx`; the other two are for `art` only.

```bash
uniblend periksa slime.resep                  # measured problems, where they are, and a fix
uniblend gaya slime.resep koin_putar.resep    # learn the project style from approved art
uniblend lihat slime.resep --teks             # the pixels as text
```

`periksa` looks for stray pixels, uneven stair-steps, nubs on circles, pillow shading, banding, large flat areas, weak contrast, near-duplicate colors, ramps without hue shift, clipped shapes, thin silhouettes and animation errors (volume, foot position, duplicate frames, loop seam). It prefers to miss a problem over raising a false one, so an empty result is not proof of good art.

For sound it reports a bass or a held melody note that clashes with the chord, a melody without rests or with too wide a range, a loop that does not lead back to its start, parts that drown the melody, and effects that are too quiet, late, shrill or too low for small speakers.

`gaya` writes `gaya.json` next to the recipes. After that, `periksa` also reports where an asset differs from the approved ones: outline, palette, tones, hue shift, contrast, light direction and size. Do not name an asset `gaya` in such a folder.

`lihat --teks` lists a color legend and then rows such as `14 5:2a8b.`: row 14 from column 5, two `a`, eight `b`, one empty. Later frames list only what changed. Crop with `--kotak x,y,w,h`, shrink with `--kecil N`. For the bundled examples it is about as long as the PNG in base64 (0.55 to 1.14 times); what it adds is exact positions.

### Music and sound helpers

```bash
uniblend gubah tema.resep akor --suasana sedih   # write a chord progression (ceria, tenang, megah, sedih, tegang)
uniblend gubah tema.resep melodi --seed 2        # write a melody that follows the chords
uniblend gubah koin.resep variasi                # list six variations of an effect
uniblend gubah koin.resep variasi --pilih 3      # keep one
```

The same input and seed always give the same result. The chosen mood also sets the scale.

## AI agents (MCP)

```bash
claude mcp add uniblend -- uniblend mcp --root .
```

For other agents that support MCP, run the command `uniblend` with the arguments `mcp --root /path/to/your/project`.

## Using assets in Godot 4

```bash
uniblend ekspor my-game --ke assets/art --target godot          # every recipe in my-game
uniblend ekspor my-game slime peti --ke assets/art --target godot
```

`--ke` is relative to the recipe folder and must stay inside it, so keep the recipes in the Godot project (or above it). Each asset becomes a folder, `assets/art/slime/`:

| Asset | Files | Ready to use |
|---|---|---|
| `art`, `vfx`, `cel2d` | `.tscn`, `.tres`, `.png` | `AnimatedSprite2D` with one animation per tag (`default` without tags), frame durations, loop, reverse and pingpong |
| 3D object | `.glb`; with `sprite` lines also `_sprite.tscn`, `_sprite.tres` and PNGs | looping clips loop, `collider=mesh` becomes a static body, sprites use their normal map. No `_lod` files: Godot makes its own |
| `tileset` | `.tscn`, `.tres`, `.png` | `TileMapLayer` with terrain. Tilesets with `cap` and no `base` also get flat collision |
| `song` | `.wav`, loop points included; with `stems=yes` also `.tres` | `AudioStreamSynchronized`: calm at 0 dB, combat and boss at -60 dB. Each is a full mix, so crossfade them, do not add them up |
| `sfx` | `.tres`, `.wav` | `AudioStreamRandomizer` with slight pitch variation |

- Filter: nearest for `art` and sprites rendered from 3D, linear for `smooth=1`, `vfx` and `cel2d`.
- Origin: at the feet for `art` with tags, `cel2d` and sprites from 3D; at the centre for other `art`, `vfx` and cameras looking down more than 60 degrees.
- Loop: everything loops except one-shot names (attack, jump, hit, die, open, serang, lompat, buka, ...) and `vfx` `burst` and `slash`. A 3D clip must also end in its starting pose.
- Export again after changing a recipe. Only changed files are written, files the asset no longer has are removed, and uids stay the same, so your scenes keep working. `uniblend.json` keeps track: commit it, do not edit it. A `.tscn` you edited is never overwritten; an edited `.tres` is, once its asset changes. To customise, instance or inherit the scene instead of editing it.
- Files Godot creates (`.import`, textures extracted from a GLB) are never touched, also when their source is removed.

## Using assets in Unity

PNG and WAV files import directly. For `.glb` models, install the `com.unity.cloud.gltfast` package first.

## Limits

No 3D characters: draw characters in 2D. Low-poly and cartoon style only, with flat colors or five built-in procedural textures (no custom image textures). 2D art recipes are built from simple shapes; detail is painted by hand in the studio. Animals and objects are animated by rotating or moving separate parts, without skinning. No time limit on builds.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). The design document is [ARSITEKTUR.md](ARSITEKTUR.md) (Indonesian).

MIT license. Third-party libraries are listed in [THIRD_PARTY.md](THIRD_PARTY.md).
