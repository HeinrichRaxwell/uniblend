# UniBlend

[Bahasa Indonesia](README.id.md)

Make game assets from short text recipes: 3D models, cartoon characters, 2D icons and tiles, sprite animation, sound effects and music. Write recipes yourself or let an AI agent write them.

> UniBlend is not affiliated with the Blender Foundation, Unity Technologies, or the Sculta developers.

**Status: early (0.1), still experimental.** The output has not been tried in Unity yet. Error messages and the recipe guide are currently in Indonesian; recipe keywords work in English.

![Barrel, chest and tree made from recipes](gambar/1-hasil-3d.png)

## Download

Prebuilt apps for Windows, macOS (Apple silicon) and Linux are attached to each run of the [app workflow](https://github.com/HeinrichRaxwell/uniblend/actions/workflows/aplikasi.yml) (GitHub sign-in needed). Unpack and double-click `uniblend`: the studio opens in your browser and assets are saved in a `UniBlend-Aset` folder.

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

## What you can make

| Asset | First line of the recipe | Output | Examples |
|---|---|---|---|
| 3D object, animal, prop | `mat` | GLB, LODs, sprite PNG | `tong`, `peti`, `kucing`, `robot` |
| Cartoon character (idle, walk, run, jump, punch, wave) | `character` | GLB, sprite PNG | `budi` |
| 2D icon, button, tile, pixel art animation with layers, palette and tags | `art` | PNG, `.aseprite`, JSON | `hati`, `tombol`, `rumput`, `koin_putar`, `slime` |
| 2D visual effect flipbook | `vfx` | PNG, JSON | |
| Smooth inked 2D sprite animation | `cel2d` | PNG, JSON | |
| Tileset: 47 or 16 tiles that join seamlessly, from one or two materials | `tileset` | PNG atlas, JSON, Godot 4 `.tres`, sample map PNG | `padang`, `tebing`, `jalan` |
| Sound effect | `sfx` | WAV | `koin`, `lompat`, `ledakan` |
| Music loop | `song` | WAV | `tema` |

Colors and numbers shared by a whole project go in `game.dna` (`palette wall=#555d6b`) and are used in any recipe as `$wall`.

## Tilesets

```text
tileset padang size=16 variations=4 seed=3
base tanah color=#a9764a texture=dirt
terrain rumput color=#5fa844 texture=grass edge=grass depth=4 shade=2
```

Use `from=name` instead of `color=`/`texture=` to fill with an `art` asset of the same size from the same folder, including its hand-painted layers; extra frames become variations. Rebuild the tileset after changing that asset. `tiles=16` looks only at the four sides and is meant for paths and fences one cell wide. `cap` adds a top layer for platformers.

- **Godot 4**: copy `name.tres` and `name.png` into the same folder (the image path is relative), use the `.tres` as the TileSet and paint with its terrain. The `base` tile has no terrain: place it as a normal tile. No collision shapes are included.
- **Other engines**: in `name.json`, add up the `bits` of the filled neighbours (n=1, ne=2, e=4, se=8, s=16, sw=32, w=64, nw=128). `index[mask]` is the tile; column = index % `columns`, row = index / `columns`. Add `variation_step` × k for variation k. `base` is the base tile, or null.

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

## Using assets in Unity

PNG and WAV files import directly. For `.glb` models, install the `com.unity.cloud.gltfast` package first.

## Limits

Low-poly and cartoon style only, with flat colors or five built-in procedural textures (no custom image textures). 2D art recipes are built from simple shapes; detail is painted by hand in the studio. Animals and objects are animated by rotating or moving separate parts, without skinning. No time limit on builds.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). The design document is [ARSITEKTUR.md](ARSITEKTUR.md) (Indonesian).

MIT license. Third-party libraries are listed in [THIRD_PARTY.md](THIRD_PARTY.md).
