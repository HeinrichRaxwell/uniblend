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

What you paint is kept in `name.tangan.aseprite` and appears in the recipe as one line, `layer name file=...`. An AI agent can keep editing the other layers as text while your painting stays. If it changes the asset while you have it open, the editor reloads and the change can be undone.

## What you can make

| Asset | First line of the recipe | Output | Examples |
|---|---|---|---|
| 3D object, animal, prop | `mat` | GLB, LODs, sprite PNG | `tong`, `peti`, `kucing`, `robot` |
| Cartoon character (idle, walk, run, jump, punch, wave) | `character` | GLB, sprite PNG | `budi` |
| 2D icon, button, tile, pixel art animation with layers, palette and tags | `art` | PNG, `.aseprite`, JSON | `hati`, `tombol`, `rumput`, `koin_putar`, `slime` |
| Sound effect | `sfx` | WAV | `koin`, `lompat`, `ledakan` |
| Music loop | `song` | WAV | `tema` |

## Command line

```bash
uniblend contoh                      # list examples
uniblend contoh peti > chest.resep
uniblend buat chest.resep --ke out   # build
uniblend lihat chest.resep --png chest.png
```

### Critique and project style

For `art` recipes only.

```bash
uniblend periksa slime.resep                  # measured problems, where they are, and a fix
uniblend gaya slime.resep koin_putar.resep    # learn the project style from approved art
uniblend lihat slime.resep --teks             # the pixels as text
```

`periksa` looks for stray pixels, uneven stair-steps, nubs on circles, pillow shading, banding, large flat areas, weak contrast, near-duplicate colors, ramps without hue shift, clipped shapes, thin silhouettes and animation errors (volume, foot position, duplicate frames, loop seam). It prefers to miss a problem over raising a false one, so an empty result is not proof of good art.

`gaya` writes `gaya.json` next to the recipes. After that, `periksa` also reports where an asset differs from the approved ones: outline, palette, tones, hue shift, contrast, light direction and size. Do not name an asset `gaya` in such a folder.

`lihat --teks` lists a color legend and then rows such as `14 5:2a8b.`: row 14 from column 5, two `a`, eight `b`, one empty. Later frames list only what changed. Crop with `--kotak x,y,w,h`, shrink with `--kecil N`. For the bundled examples it is about as long as the PNG in base64 (0.55 to 1.14 times); what it adds is exact positions.

## AI agents (MCP)

```bash
claude mcp add uniblend -- uniblend mcp --root .
```

For other agents that support MCP, run the command `uniblend` with the arguments `mcp --root /path/to/your/project`.

## Using assets in Unity

PNG and WAV files import directly. For `.glb` models, install the `com.unity.cloud.gltfast` package first.

## Limits

Low-poly and cartoon style only, with flat colors (no image textures). 2D art recipes are built from simple shapes; detail is painted by hand in the studio. Animals and objects are animated by rotating or moving separate parts, without skinning. No time limit on builds.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). The design document is [ARSITEKTUR.md](ARSITEKTUR.md) (Indonesian).

MIT license. Third-party libraries are listed in [THIRD_PARTY.md](THIRD_PARTY.md).
