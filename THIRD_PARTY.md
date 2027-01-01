# Library pihak ketiga

Dipakai oleh program di `src/`, kecuali yang disebut hanya untuk uji. Kode library tidak disalin ke repo ini, tapi diunduh oleh Cargo. Teks lisensi lengkap harus ikut kalau program jadinya dibagikan.

| Library | Versi | Lisensi | Pembuat | Dipakai untuk |
| --- | --- | --- | --- | --- |
| [Sculta](https://github.com/wrong-nebula/sculta) (`sculta-core`, `sculta-lang`) | 0.6.0, commit `b7079ac` | MIT | wrong-nebula | hanya untuk uji dua mesin |
| [manifold-rust](https://crates.io/crates/manifold-rust) | 0.19.10 | Apache-2.0 | lihat crates.io | potong dan gabung |
| [fidget](https://crates.io/crates/fidget) | 0.6.0 | MPL-2.0 | Matt Keeter | bentuk lebur |
| [meshopt](https://crates.io/crates/meshopt) | 0.7.0 | MIT atau Apache-2.0 | lihat crates.io | penyederhanaan mesh |
| [glam](https://crates.io/crates/glam) | 0.34.4 | MIT atau Apache-2.0 | lihat crates.io | vektor dan matriks |
| [serde_json](https://crates.io/crates/serde_json) | 1.0.157 | MIT atau Apache-2.0 | lihat crates.io | JSON |
| [png](https://crates.io/crates/png) | 0.18.1 | MIT atau Apache-2.0 | lihat crates.io | gambar |
| [flate2](https://crates.io/crates/flate2) | 1.2.0 | MIT atau Apache-2.0 | lihat crates.io | kompresi zlib di file `.aseprite` |

Rilis Sculta sebelum 0.6.0 berlisensi GPL-3.0-or-later dan tidak boleh dipakai di sini.

## Teks lisensi Sculta

```text
MIT License

Copyright (c) 2026 wrong-nebula and Sculta contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
