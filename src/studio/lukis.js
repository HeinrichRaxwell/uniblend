'use strict';
// Editor pixel art. Dokumen diperlakukan tetap: tiap perubahan membuat susunan baru yang
// berbagi cel lama, jadi undo cukup menyimpan rujukannya. Cel hanya ditulis selama satu goresan.

const kali = (a, b) => { const t = a * b + 128; return ((t >> 8) + t) >> 8; };
const keRgb = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16));
const keHex = c => '#' + [0, 1, 2].map(i => c[i].toString(16).padStart(2, '0')).join('');

// ---- warna OKLab, dipakai gradasi dan alat bayangan
const linier = v => (v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
const gamma = v => Math.round(255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055));
function oklab([r, g, b]) {
  r = linier(r); g = linier(g); b = linier(b);
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s];
}
function dariOklch(L, C, H) {
  for (; ; C *= 0.95) {
    const a = C * Math.cos(H), b = C * Math.sin(H);
    const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3;
    const m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3;
    const s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
    const o = [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
      -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
      -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s];
    if (C < 0.002 || o.every(v => v > -0.0005 && v < 1.0005)) return o.map(v => gamma(Math.min(1, Math.max(0, v))));
  }
}
// bayangan bergeser ke ungu-biru dan cahaya ke kuning, bukan sekadar hitam dan putih
function gradasi(hex) {
  const [L, a, b] = oklab(keRgb(hex));
  const C = Math.hypot(a, b), H = Math.atan2(b, a);
  const geser = (tuju, maks) => {
    const d = Math.atan2(Math.sin(tuju - H), Math.cos(tuju - H));
    return H + Math.sign(d) * Math.min(Math.abs(d), maks);
  };
  const gelap = geser(-1.35, 1), terang = geser(1.75, 1), abu = C < 0.02;
  return [[-0.26, 0.5], [-0.13, 0.25], [0, 0], [0.1, 0.22], [0.19, 0.45]].map(([d, k]) => {
    if (!d) return hex;
    const tuju = d < 0 ? gelap : terang;
    const h = H + (tuju - H) * k;
    return keHex(dariOklch(Math.min(0.97, Math.max(0.1, L + d)), abu ? C + 0.012 : C * (d < 0 ? 0.92 : 0.85), abu ? (d < 0 ? -1.35 : 1.75) : h));
  });
}
// warna palet satu tingkat lebih gelap atau terang yang paling sewarna
function tetangga(hex, palet, arah) {
  const [L, a, b] = oklab(keRgb(hex));
  let baik = null, nilai = Infinity;
  for (const p of palet) {
    const [l, x, y] = oklab(keRgb(p));
    const d = (l - L) * arah;
    if (d < 0.02) continue;
    const n = d + 2.2 * Math.hypot(x - a, y - b);
    if (n < nilai) { nilai = n; baik = p; }
  }
  return baik || hex;
}

// ---- piksel lewat kabel: zlib lalu base64
const kemasan = new WeakMap();
async function alir(data, aliran) {
  return new Uint8Array(await new Response(new Blob([data]).stream().pipeThrough(aliran)).arrayBuffer());
}
async function kemas(cel) {
  if (!cel || cel.every(v => v === 0)) return null;
  if (!kemasan.has(cel)) {
    const z = await alir(cel, new CompressionStream('deflate'));
    let s = '';
    for (let i = 0; i < z.length; i += 8192) s += String.fromCharCode(...z.subarray(i, i + 8192));
    kemasan.set(cel, btoa(s));
  }
  return kemasan.get(cel);
}
async function bongkar(s) {
  if (!s) return null;
  const cel = await alir(Uint8Array.from(atob(s), c => c.charCodeAt(0)), new DecompressionStream('deflate'));
  kemasan.set(cel, s);
  return cel;
}

const IKON = {
  pensil: '.........##.|........#.##|.......#.#.#|......#...#.|.....#...#..|....#...#...|...#...#....|..#...#.....|.##..#......|.#.##.......|.###........|............',
  hapus: '............|......###...|.....#...#..|....#.....#.|...#.....##.|..#.....##..|.##....##...|.###..##....|..#####.....|...###......|............|.##########.',
  ember: '....#.......|...#.#......|...#..#.....|...##..#....|..#.#...#...|.#..#....#..|#.........#.|##########.#|.########..#|..######...#|...####.....|....##......',
  pipet: '........##..|.......####.|.....#.####.|......####..|.....#.##...|....#...##..|...#...#....|..#...#.....|.#...#......|.#..#.......|#.##........|#...........',
  garis: '..........##|..........##|.........#..|........#...|.......#....|......#.....|.....#......|....#.......|...#........|..#.........|##..........|##..........',
  kotak: '............|.##########.|.#........#.|.#........#.|.#........#.|.#........#.|.#........#.|.#........#.|.#........#.|.#........#.|.##########.|............',
  oval: '............|....####....|..##....##..|.#........#.|.#........#.|#..........#|#..........#|.#........#.|.#........#.|..##....##..|....####....|............',
  bayang: '....####....|..##..####..|.#....#####.|.#....#####.|#.....######|#.....######|#.....######|#.....######|.#....#####.|.#....#####.|..##..####..|....####....',
  pilih: '##.##..##.##|#..........#|............|#..........#|#..........#|............|............|#..........#|#..........#|............|#..........#|##.##..##.##',
  tampak: '............|............|....####....|..##....##..|.#...##...#.|#...####...#|#...####...#|.#...##...#.|..##....##..|....####....|............|............',
  sembunyi: '............|............|............|............|#..........#|.#........#.|..##....##..|.#..####..#.|....#..#....|...#....#...|............|............',
  putar: '............|..##........|..####......|..######....|..########..|..#########.|..#########.|..########..|..######....|..####......|..##........|............',
  jeda: '............|..###..###..|..###..###..|..###..###..|..###..###..|..###..###..|..###..###..|..###..###..|..###..###..|..###..###..|..###..###..|............',
  tambah: '............|.....##.....|.....##.....|.....##.....|.....##.....|.##########.|.##########.|.....##.....|.....##.....|.....##.....|.....##.....|............',
  salin: '............|.#######....|.#.....#....|.#..#######.|.#..#.....#.|.#..#.....#.|.#..#.....#.|.####.....#.|....#.....#.|....#.....#.|....#######.|............',
  buang: '............|....####....|.##########.|............|..########..|..#.#..#.#..|..#.#..#.#..|..#.#..#.#..|..#.#..#.#..|..#.#..#.#..|..########..|............',
  naik: '............|.....##.....|....####....|...######...|..########..|.....##.....|.....##.....|.....##.....|.....##.....|.....##.....|.....##.....|............',
  turun: '............|.....##.....|.....##.....|.....##.....|.....##.....|.....##.....|.....##.....|..########..|...######...|....####....|.....##.....|............',
  kiri: '............|............|....#.......|...##.......|..###.......|.##########.|.##########.|..###.......|...##.......|....#.......|............|............',
  kanan: '............|............|.......#....|.......##...|.......###..|.##########.|.##########.|.......###..|.......##...|.......#....|............|............',
};
function ikon(nama) {
  const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  s.setAttribute('viewBox', '0 0 12 12'); s.setAttribute('aria-hidden', 'true'); s.classList.add('ikon');
  const p = document.createElementNS('http://www.w3.org/2000/svg', 'path');
  p.setAttribute('d', IKON[nama].split('|').map((b, y) => [...b].map((c, x) => c === '#' ? `M${x} ${y}h1v1h-1z` : '').join('')).join(''));
  s.append(p);
  return s;
}

const PALET_AWAL = ['#1d1b2a', '#3b3552', '#6b6a85', '#b9bccb', '#f6f2e6', '#5a2336', '#a63a3f', '#e2703a', '#f5b84b', '#fbe88a', '#1f4a43', '#3d8a4e', '#9acb58', '#24437a', '#3f86c4', '#8fd3e0'];
const ALAT = [
  ['pensil', 'Pensil', 'B'], ['hapus', 'Penghapus', 'E'], ['ember', 'Isi warna', 'G'], ['pipet', 'Ambil warna', 'I'],
  ['garis', 'Garis', 'L'], ['kotak', 'Kotak', 'R'], ['oval', 'Oval', 'O'], ['bayang', 'Bayangan', 'D'], ['pilih', 'Pilih dan pindah', 'M'],
];
const PETUNJUK = {
  pensil: 'Klik kanan menghapus. Shift menyambung garis dari titik terakhir.',
  hapus: 'Menghapus piksel di layer aktif.',
  ember: 'Mengisi daerah sewarna yang tersambung. Shift mengganti warna itu di seluruh frame.',
  pipet: 'Mengambil warna dari gambar. Tahan Alt di alat lain untuk hal yang sama.',
  garis: 'Shift mengunci ke sudut 45 derajat.',
  kotak: 'Shift membuat persegi.',
  oval: 'Shift membuat lingkaran.',
  bayang: 'Menggelapkan satu tingkat memakai warna palet. Klik kanan atau Shift menerangkan.',
  pilih: 'Tarik untuk memilih, tarik lagi di dalamnya untuk memindah. Ctrl+C, Ctrl+V, Delete.',
};

function Lukis(pakai) {
  const $ = id => document.getElementById(id);
  const buat = (tag, props, ...anak) => { const e = Object.assign(document.createElement(tag), props); e.append(...anak); return e; };
  const kanvas = $('kanvas'), ctx = kanvas.getContext('2d');
  let doc = null, versi = null, f = 0, aktif = 0;
  let alat = 'pensil', warna = '#f5b84b', ukuran = 1, isi = false, cerminX = false, cerminY = false;
  let bawang = false, ubin = false, kisi = true;
  let pilih = null, apung = null, papan = null, goresan = null, geserTampilan = null, tikus = null, titikAkhir = null, spasi = false;
  let z = 1, ox = 0, oy = 0, pasDulu = true, diatur = false; // diatur: pengguna sudah memperbesar atau menggeser sendiri
  let urung = [], ulang = [];
  let kotor = false, menyimpan = null, tunda = 0, putar = 0, putarTag = null, konflik = false, urutan = 0, idBaru = 1;
  let tembolok = [], terjadwal = false, tirus = 1;

  const layer = () => doc.layers.find(l => l.id === aktif) || doc.layers[doc.layers.length - 1];
  const indeks = () => doc.layers.indexOf(layer());

  // ---- gabungan layer, sama rumusnya dengan mesin di seni.rs
  function gabung(d, fr, o, x0, y0, x1, y1) {
    const w = d.width, L = d.layers.filter(l => l.visible && l.cels[fr]);
    const tepi = d.smooth && d.outline && d.outlineCels ? d.outlineCels[fr] : null;
    for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) {
      const i = (y * w + x) * 4;
      let r = 0, g = 0, b = 0, a = 0;
      if (tepi) { r = tepi[i]; g = tepi[i + 1]; b = tepi[i + 2]; a = tepi[i + 3]; }
      for (const l of L) {
        const c = l.cels[fr], sa = kali(c[i + 3], Math.round(l.opacity * 255));
        if (!sa) continue;
        if (!a) { r = c[i]; g = c[i + 1]; b = c[i + 2]; a = sa; continue; }
        const ra = sa + a - kali(sa, a), m = l.blend;
        const campur = (bc, sc) => {
          const h = m === 'multiply' ? kali(bc, sc) : m === 'screen' ? bc + sc - kali(bc, sc) : m === 'add' ? Math.min(255, bc + sc) : sc;
          const s = kali(255 - a, sc) + kali(a, h);
          return bc + Math.trunc((s - bc) * sa / ra);
        };
        r = campur(r, c[i]); g = campur(g, c[i + 1]); b = campur(b, c[i + 2]); a = ra;
      }
      o[i] = r; o[i + 1] = g; o[i + 2] = b; o[i + 3] = a;
    }
    if (d.outline && !tepi) {
      const t = keRgb(d.outline), h = d.height;
      const ada = (x, y) => x >= 0 && y >= 0 && x < w && y < h && L.some(l => l.cels[fr][(y * w + x) * 4 + 3]);
      for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) {
        if (!ada(x, y) && (ada(x - 1, y) || ada(x + 1, y) || ada(x, y - 1) || ada(x, y + 1))) {
          const i = (y * w + x) * 4;
          o[i] = t[0]; o[i + 1] = t[1]; o[i + 2] = t[2]; o[i + 3] = 255;
        }
      }
    }
  }
  function tanda(d, fr) {
    return [d.outline, d.outlineCels && d.outlineCels[fr], d.width, d.height, ...d.layers.flatMap(l => [l.cels[fr], l.opacity, l.blend, l.visible])];
  }
  function rata(fr, rect) {
    const t = tanda(doc, fr);
    let e = tembolok[fr];
    const sama = e && e.t.length === t.length && e.t.every((v, i) => v === t[i]);
    if (sama && !rect) return e;
    const { width: w, height: h } = doc;
    if (!e || e.img.width !== w || e.img.height !== h) {
      const k = buat('canvas', { width: w, height: h });
      e = tembolok[fr] = { kanvas: k, img: new ImageData(w, h), t: [] };
      rect = null;
    }
    const [x0, y0, x1, y1] = sama && rect ? [Math.max(0, rect[0] - 1), Math.max(0, rect[1] - 1), Math.min(w, rect[2] + 1), Math.min(h, rect[3] + 1)] : [0, 0, w, h];
    gabung(doc, fr, e.img.data, x0, y0, x1, y1);
    e.kanvas.getContext('2d').putImageData(e.img, 0, 0);
    e.t = t;
    return e;
  }

  // ---- tampilan kanvas
  let papanCatur = null;
  function polaCatur() {
    if (!papanCatur) {
      const k = buat('canvas', { width: 2, height: 2 }), x = k.getContext('2d');
      x.fillStyle = '#3b404c'; x.fillRect(0, 0, 2, 2);
      x.fillStyle = '#414654'; x.fillRect(0, 0, 1, 1); x.fillRect(1, 1, 1, 1);
      papanCatur = ctx.createPattern(k, 'repeat');
    }
    // petaknya kelipatan piksel gambar, jadi tidak bertabrakan dengan kisi
    papanCatur.setTransform(new DOMMatrix([1, 0, 0, 1, ox, oy]).scale(z * Math.ceil(10 / z)));
    return papanCatur;
  }
  function pas() {
    diatur = false;
    const ruang = ubin ? 3 : 1;
    z = Math.max(1, Math.floor(Math.min(kanvas.width / (doc.width * ruang + 2), kanvas.height / (doc.height * ruang + 2))));
    ox = Math.round((kanvas.width - doc.width * z) / 2);
    oy = Math.round((kanvas.height - doc.height * z) / 2);
  }
  function lukis() {
    terjadwal = false;
    if (!doc || !kanvas.width) return;
    if (pasDulu) { pas(); pasDulu = false; }
    const { width: w, height: h } = doc, W = w * z, H = h * z;
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, kanvas.width, kanvas.height);
    ctx.imageSmoothingEnabled = false;
    ctx.fillStyle = polaCatur();
    ctx.fillRect(ox, oy, W, H);
    if (bawang && !putar) {
      for (const [fr, a] of [[f - 1, 0.35], [f + 1, 0.18]]) if (fr >= 0 && fr < doc.ms.length) {
        ctx.globalAlpha = a; ctx.drawImage(rata(fr).kanvas, ox, oy, W, H);
      }
      ctx.globalAlpha = 1;
    }
    const g = rata(f).kanvas;
    if (ubin) {
      ctx.globalAlpha = 0.55;
      for (let j = -1; j < 2; j++) for (let i = -1; i < 2; i++) if (i || j) ctx.drawImage(g, ox + i * W, oy + j * H, W, H);
      ctx.globalAlpha = 1;
    }
    ctx.drawImage(g, ox, oy, W, H);
    if (kisi && z >= 8 * tirus && !putar) {
      ctx.fillStyle = 'rgba(0,0,0,.16)';
      for (let x = 1; x < w; x++) ctx.fillRect(ox + x * z, oy, 1, H);
      for (let y = 1; y < h; y++) ctx.fillRect(ox, oy + y * z, W, 1);
    }
    ctx.strokeStyle = '#000'; ctx.lineWidth = 1; ctx.strokeRect(ox - 0.5, oy - 0.5, W + 1, H + 1);
    if (putar) return;
    ctx.fillStyle = 'rgba(242,163,60,.75)';
    if (cerminX) ctx.fillRect(ox + W / 2 - 0.5, oy - 8, 1, H + 16);
    if (cerminY) ctx.fillRect(ox - 8, oy + H / 2 - 0.5, W + 16, 1);
    if (pilih) {
      for (const [c, o] of [['#000', 0], ['#fff', 4]]) {
        ctx.strokeStyle = c; ctx.setLineDash([4, 4]); ctx.lineDashOffset = o;
        ctx.strokeRect(ox + pilih.x * z + 0.5, oy + pilih.y * z + 0.5, pilih.w * z - 1, pilih.h * z - 1);
      }
      ctx.setLineDash([]);
    }
    if (tikus && !geserTampilan && alat !== 'pilih') {
      const s = ['pensil', 'hapus', 'bayang', 'garis'].includes(alat) ? ukuran : 1, o = s >> 1;
      ctx.strokeStyle = '#000'; ctx.strokeRect(ox + (tikus[0] - o) * z - 0.5, oy + (tikus[1] - o) * z - 0.5, s * z + 1, s * z + 1);
      ctx.strokeStyle = '#fff'; ctx.strokeRect(ox + (tikus[0] - o) * z + 0.5, oy + (tikus[1] - o) * z + 0.5, s * z - 1, s * z - 1);
    }
  }
  function segar() { if (!terjadwal) { terjadwal = true; requestAnimationFrame(lukis); } }
  new ResizeObserver(() => {
    const r = kanvas.parentElement.getBoundingClientRect();
    tirus = devicePixelRatio || 1;
    const w = Math.round(r.width * tirus), h = Math.round(r.height * tirus);
    if (!w || !h) return;
    ox += Math.round((w - kanvas.width) / 2); oy += Math.round((h - kanvas.height) / 2);
    kanvas.width = w; kanvas.height = h;
    if (!diatur) pasDulu = true;
    lukis();
  }).observe(kanvas.parentElement);
  function perbesar(k, cx = kanvas.width / 2, cy = kanvas.height / 2) {
    const baru = Math.min(96, Math.max(1, k > 0 ? Math.max(z + 1, Math.round(z * 1.25)) : Math.min(z - 1, Math.round(z / 1.25))));
    ox = Math.round(cx - (cx - ox) * baru / z); oy = Math.round(cy - (cy - oy) * baru / z);
    z = baru; diatur = true; segar();
  }

  // ---- perubahan, undo, simpan
  const potret = () => ({ doc, f, aktif });
  function catat(p) {
    urung.push(p || potret()); ulang = [];
    if (urung.length > 200) urung.shift();
  }
  function ubah(baru, catatan = true) {
    if (catatan) catat();
    doc = { ...doc, ...baru };
    f = Math.min(f, doc.ms.length - 1);
    if (!doc.layers.some(l => l.id === aktif)) aktif = doc.layers[doc.layers.length - 1].id;
    berubah(); panel();
  }
  const ubahLapis = (id, baru, catatan) => ubah({ layers: doc.layers.map(l => l.id === id ? { ...l, ...baru } : l) }, catatan);
  function berubah() {
    kotor = true; urutan++;
    pakai.simpanan('Belum tersimpan');
    clearTimeout(tunda);
    if (!konflik) tunda = setTimeout(simpan, 700);
    segar();
  }
  function langkah(dari, ke) {
    if (!dari.length || goresan) return;
    ke.push(potret());
    ({ doc, f, aktif } = dari.pop());
    apung = null;
    if (pilih && (pilih.x + pilih.w > doc.width || pilih.y + pilih.h > doc.height)) pilih = null;
    berubah(); panel();
  }
  const undo = () => langkah(urung, ulang), redo = () => langkah(ulang, urung);

  async function bungkus(d) {
    return {
      name: d.name, version: versi, source: d.source, width: d.width, height: d.height, ms: d.ms, frameMap: d.frameMap,
      outline: d.outline, smooth: d.smooth, palette: d.palette, paletteFixed: d.paletteFixed, strict: d.strict, tags: d.tags,
      layers: await Promise.all(d.layers.map(async l => ({
        name: l.name, opacity: l.opacity, blend: l.blend, visible: l.visible,
        ...(l.hand ? { cels: await Promise.all(l.cels.map(kemas)) } : { from: l.from }),
      }))),
    };
  }
  async function simpan() {
    clearTimeout(tunda);
    if (menyimpan) await menyimpan;
    if (!doc || !kotor || konflik) return !konflik;
    if (goresan) { tunda = setTimeout(simpan, 300); return false; }
    const d = doc, u = urutan;
    menyimpan = (async () => {
      pakai.simpanan('Menyimpan');
      try {
        const r = await pakai.api('/api/art', await bungkus(d));
        versi = r.version;
        if (u === urutan) { kotor = false; pakai.simpanan('Tersimpan'); }
        else tunda = setTimeout(simpan, 300);
        pakai.tersimpan(r);
        if (d.smooth && r.outlineCels) {
          const t = await Promise.all(r.outlineCels.map(bongkar));
          if (doc === d) { doc = { ...doc, outlineCels: t }; segar(); if (!putar) garisWaktu(); }
        }
        // frame kosong baru: bentuk resep yang tampil di semua frame ikut muncul di sana
        if (d.frameMap.includes(null) && d.layers.some(l => !l.hand)) {
          const b = await ambil(d.name);
          if (doc === d && b.ms.length === d.ms.length) {
            doc = { ...doc, source: b.source, frameMap: b.frameMap, outlineCels: b.outlineCels,
              layers: doc.layers.map((l, i) => l.hand ? l : { ...l, from: l.name, cels: b.layers[i].cels }) };
            segar(); garisWaktu();
          }
        }
        return true;
      } catch (e) {
        if (e.status === 409) bentrok();
        else pakai.simpanan('Gagal menyimpan', e.message);
        return false;
      }
    })();
    const ok = await menyimpan;
    menyimpan = null;
    return ok;
  }

  async function jadiDoc(j, nama) {
    const buka = l => Promise.all(l.map(bongkar));
    return {
      name: nama, source: j.recipe, width: j.width, height: j.height, ms: j.ms, frameMap: j.ms.map((_, i) => i),
      outline: j.outline || null, smooth: !!j.smooth, outlineCels: j.outlineCels ? await buka(j.outlineCels) : null,
      palette: j.palette, paletteFixed: !!j.paletteFixed, strict: !!j.strict, tags: j.tags,
      layers: await Promise.all(j.layers.map(async l => ({
        id: idBaru++, name: l.name, hand: l.hand, from: l.hand ? null : l.name, opacity: l.opacity, blend: l.blend, visible: l.visible, cels: await buka(l.cels),
      }))),
    };
  }
  async function ambil(nama) {
    const j = await pakai.api('/api/art?name=' + encodeURIComponent(nama));
    const d = await jadiDoc(j, nama);
    d.versi = j.version;
    return d;
  }
  function pasangDoc(d, baru) {
    versi = d.versi; delete d.versi;
    if (baru) {
      urung = []; ulang = []; f = 0; pilih = null; pasDulu = true;
      // warna yang sudah ada di gambar lebih berguna daripada warna bawaan
      if (!d.palette.includes(warna)) warna = d.palette[Math.min(2, d.palette.length - 1)] || warna;
    }
    const nama = !baru && doc && doc.layers.some(l => l.id === aktif) ? layer().name : null;
    doc = d; apung = null; kotor = false; konflik = false; tembolok = []; titikAkhir = null;
    f = Math.min(f, d.ms.length - 1);
    const tangan = d.layers.filter(l => l.hand);
    aktif = (d.layers.find(l => l.name === nama) || tangan[tangan.length - 1] || d.layers[d.layers.length - 1]).id;
    berhenti(); pita(); panel(); segar();
    pakai.simpanan('Tersimpan');
  }
  async function buka(nama) { pasangDoc(await ambil(nama), true); }
  /// muat ulang dari disk; keadaan sekarang masih bisa dikembalikan dengan undo
  async function muatUlang() {
    const d = await ambil(doc.name);
    if (d.width !== doc.width || d.height !== doc.height) pasDulu = true;
    catat(); pasangDoc(d, false);
  }
  async function baru(nama, w, h, isian) {
    const kosong = { id: idBaru++, name: 'lukisan', hand: true, from: null, opacity: 1, blend: 'normal', visible: true, cels: [null] };
    const d = isian ? await jadiDoc({ ...isian, recipe: '', palette: isian.palette || [] }, nama) : {
      name: nama, width: w, height: h, ms: [100], frameMap: [0], outline: null, smooth: false, outlineCels: null,
      palette: PALET_AWAL, paletteFixed: true, strict: false, tags: [], layers: [kosong],
    };
    d.source = `art ${nama}\n`;
    if (isian) d.paletteFixed = d.palette.length > 0;
    versi = null;
    const r = await pakai.api('/api/art', await bungkus(d));
    d.versi = r.version;
    pasangDoc(d, true);
    pakai.tersimpan(r);
  }

  // ---- perubahan dari luar (AI agent, editor teks)
  setInterval(async () => {
    if (!doc || document.hidden || menyimpan || konflik || goresan || !pakai.terlihat()) return;
    const d = doc, v = versi;
    try {
      const kini = await pakai.api('/api/version?name=' + encodeURIComponent(d.name));
      if (kini === versi || v !== versi || menyimpan || !doc || doc.name !== d.name) return;
      if (kotor) return bentrok();
      await muatUlang();
      pita('Aset ini baru diubah di luar editor.', ['Urungkan perubahan itu', () => { pita(); undo(); }], ['Tutup', () => pita()]);
    } catch { /* studio mati atau resepnya sedang salah: coba lagi nanti */ }
  }, 1500);
  function bentrok() {
    konflik = true; clearTimeout(tunda);
    pakai.simpanan('Menunggu pilihan');
    const jalankan = kerja => async () => {
      try { await kerja(); } catch (e) { pakai.simpanan('Gagal', e.message); }
    };
    pita('Aset ini diubah di luar editor sementara ada lukisan yang belum tersimpan.',
      ['Gabungkan', jalankan(async () => {
        const b = await ambil(doc.name), milik = doc.layers.filter(l => l.hand), n = b.ms.length, { width: w, height: h } = doc;
        const sesuaikan = l => ({ ...l, cels: Array.from({ length: n }, (_, i) => b.width === w && b.height === h ? l.cels[i] || null : potong(l.cels[i], w, h, b.width, b.height)) });
        const sisa = milik.filter(l => !b.layers.some(x => x.hand && x.name === l.name));
        b.layers = b.layers.map(x => { const l = milik.find(l => x.hand && l.name === x.name); return l ? sesuaikan(l) : x; });
        for (const l of sisa) b.layers.push({ ...sesuaikan(l), name: namaUnik(l.name, b.layers) });
        catat(); pasangDoc(b, false); berubah();
      })],
      ['Pakai punya saya', jalankan(async () => {
        versi = await pakai.api('/api/version?name=' + encodeURIComponent(doc.name));
        konflik = false; pita(); berubah();
      })],
      ['Pakai yang baru', jalankan(muatUlang)]);
  }
  function potong(c, w, h, W, H) {
    if (!c) return null;
    const o = new Uint8Array(W * H * 4);
    for (let y = 0; y < Math.min(h, H); y++) o.set(c.subarray(y * w * 4, (y * w + Math.min(w, W)) * 4), y * W * 4);
    return o;
  }
  function pita(teks, ...tombol) {
    const p = $('pita');
    p.hidden = !teks;
    p.replaceChildren(buat('span', { textContent: teks || '' }), ...tombol.map(([t, k]) => buat('button', { className: 'btn', textContent: t, onclick: k })));
  }

  // ---- alat
  let topeng = [[0, 0]];
  function aturUkuran(n) {
    ukuran = Math.min(16, Math.max(1, n));
    const r = ukuran / 2, o = ukuran >> 1;
    topeng = [];
    for (let y = 0; y < ukuran; y++) for (let x = 0; x < ukuran; x++) {
      if (ukuran < 3 || (x + 0.5 - r) ** 2 + (y + 0.5 - r) ** 2 <= r * r + 0.3) topeng.push([x - o, y - o]);
    }
    opsi(); segar();
  }
  function tiap(x, y, kerja) {
    const { width: w, height: h } = doc;
    const satu = (x, y) => {
      if (ubin) { x = ((x % w) + w) % w; y = ((y % h) + h) % h; }
      if (x < 0 || y < 0 || x >= w || y >= h) return;
      if (pilih && (x < pilih.x || y < pilih.y || x >= pilih.x + pilih.w || y >= pilih.y + pilih.h)) return;
      const r = goresan.rect;
      r[0] = Math.min(r[0], x); r[1] = Math.min(r[1], y); r[2] = Math.max(r[2], x + 1); r[3] = Math.max(r[3], y + 1);
      kerja((y * w + x) * 4);
    };
    satu(x, y);
    if (cerminX) satu(w - 1 - x, y);
    if (cerminY) satu(x, h - 1 - y);
    if (cerminX && cerminY) satu(w - 1 - x, h - 1 - y);
  }
  function titik(x, y) {
    const g = goresan;
    for (const [dx, dy] of topeng) tiap(x + dx, y + dy, i => {
      if (g.alat === 'bayang') {
        if (g.sudah.has(i) || !g.dasar[i + 3]) return;
        g.sudah.add(i);
        const c = keHex(g.dasar.subarray(i, i + 3));
        if (!g.peta.has(c)) g.peta.set(c, keRgb(tetangga(c, doc.palette, g.arah)));
        g.cel.set(g.peta.get(c), i);
      } else g.cel.set(g.warna, i);
    });
  }
  function jalur(x0, y0, x1, y1, kerja) {
    const dx = Math.abs(x1 - x0), dy = -Math.abs(y1 - y0), sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1;
    let e = dx + dy;
    for (; ;) {
      kerja(x0, y0);
      if (x0 === x1 && y0 === y1) return;
      const e2 = 2 * e;
      if (e2 >= dy) { e += dy; x0 += sx; }
      if (e2 <= dx) { e += dx; y0 += sy; }
    }
  }
  /// goresan satu piksel tanpa siku: titik tengah di belokan L dikembalikan ke semula
  function titikRapi(x, y) {
    const j = goresan.jejak, n = j.length;
    if (n && j[n - 1][0] === x && j[n - 1][1] === y) return;
    titik(x, y); j.push([x, y]);
    if (n < 2) return;
    const [a, b] = [j[n - 2], j[n - 1]];
    const siku = Math.abs(a[0] - x) === 1 && Math.abs(a[1] - y) === 1 && (b[0] === a[0] || b[1] === a[1]) && (b[0] === x || b[1] === y);
    if (siku && !j.some((p, i) => i !== n - 1 && p[0] === b[0] && p[1] === b[1])) {
      j.splice(n - 1, 1);
      tiap(b[0], b[1], i => goresan.cel.set(goresan.dasar.subarray(i, i + 4), i));
      for (const p of j.slice(-4)) titik(p[0], p[1]);
    }
  }
  function bentuk(x0, y0, x1, y1) {
    const [l, t, r, b] = [Math.min(x0, x1), Math.min(y0, y1), Math.max(x0, x1), Math.max(y0, y1)];
    const taruh = (x, y) => tiap(x, y, i => goresan.cel.set(goresan.warna, i));
    const w = r - l + 1, h = b - t + 1;
    const dalam = goresan.alat === 'kotak' ? () => true
      : (x, y) => ((x + 0.5 - w / 2) / (w / 2)) ** 2 + ((y + 0.5 - h / 2) / (h / 2)) ** 2 <= 1;
    const ada = (x, y) => x >= 0 && y >= 0 && x < w && y < h && dalam(x, y);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      if (ada(x, y) && (isi || !ada(x - 1, y) || !ada(x + 1, y) || !ada(x, y - 1) || !ada(x, y + 1))) taruh(l + x, t + y);
    }
  }
  function ember(x, y, semua) {
    const { width: w, height: h } = doc, { cel, dasar, warna: c } = goresan;
    if (x < 0 || y < 0 || x >= w || y >= h) return;
    const p = new Uint32Array(dasar.buffer, dasar.byteOffset, w * h), cari = p[y * w + x];
    const di = (x, y) => !pilih || (x >= pilih.x && y >= pilih.y && x < pilih.x + pilih.w && y < pilih.y + pilih.h);
    goresan.rect = [0, 0, w, h];
    if (semua) { for (let i = 0; i < w * h; i++) if (p[i] === cari && di(i % w, i / w | 0)) cel.set(c, i * 4); return; }
    const sudah = new Uint8Array(w * h), antre = [y * w + x];
    sudah[antre[0]] = 1;
    while (antre.length) {
      const i = antre.pop(), x = i % w, y = i / w | 0;
      if (!di(x, y)) continue;
      cel.set(c, i * 4);
      for (const j of [x > 0 ? i - 1 : -1, x < w - 1 ? i + 1 : -1, y > 0 ? i - w : -1, y < h - 1 ? i + w : -1]) {
        if (j >= 0 && !sudah[j] && p[j] === cari) { sudah[j] = 1; antre.push(j); }
      }
    }
  }
  function pipet(x, y) {
    if (x < 0 || y < 0 || x >= doc.width || y >= doc.height) return;
    const d = rata(f).img.data, i = (y * doc.width + x) * 4;
    if (d[i + 3]) pilihWarna(keHex(d.subarray(i, i + 3)));
  }
  function bolehLukis() {
    const l = layer();
    if (!l.hand) {
      pita(`Layer "${l.name}" dibentuk dari resep.`,
        ['Lukis di atasnya', () => { pita(); tambahLapis(); }],
        ['Ubah jadi lukisan', () => { pita(); ubahLapis(l.id, { hand: true, from: null }); }]);
      return false;
    }
    if (!l.visible) { pita(`Layer "${l.name}" sedang disembunyikan.`, ['Tampilkan', () => { pita(); ubahLapis(l.id, { visible: true }); }]); return false; }
    return true;
  }
  function celBaru() {
    const c = layer().cels[f];
    return c ? c.slice() : new Uint8Array(doc.width * doc.height * 4);
  }
  function taruhCel(cel) {
    const id = layer().id;
    doc = { ...doc, layers: doc.layers.map(l => l.id === id ? { ...l, cels: l.cels.map((c, i) => i === f ? cel : c) } : l) };
  }
  function mulaiGoresan(x, y, kanan, shift) {
    const sebelum = potret(), cel = celBaru();
    const a = kanan && !['bayang', 'pilih'].includes(alat) ? (alat === 'pensil' ? 'hapus' : alat) : alat;
    const hapus = a === 'hapus' || (kanan && a !== 'bayang');
    goresan = {
      alat: a, sebelum, cel, dasar: cel.slice(), x0: x, y0: y, px: x, py: y, jejak: [], sudah: new Set(), peta: new Map(),
      warna: hapus ? [0, 0, 0, 0] : [...keRgb(warna), 255], memakai: !hapus && a !== 'bayang', arah: kanan || shift ? 1 : -1, rect: [1e9, 1e9, 0, 0],
    };
    taruhCel(cel);
    if (a === 'ember') ember(x, y, shift);
    else if (['garis', 'kotak', 'oval'].includes(a)) gerakGoresan(x, y, false);
    else if (shift && titikAkhir && a !== 'bayang') jalur(...titikAkhir, x, y, titik);
    else if (a === 'pensil' && ukuran === 1) titikRapi(x, y);
    else titik(x, y);
    rata(f, goresan.rect); segar();
  }
  function gerakGoresan(x, y, shift) {
    const g = goresan, lama = g.rect;
    if (['garis', 'kotak', 'oval'].includes(g.alat)) {
      if (shift) {
        const dx = x - g.x0, dy = y - g.y0, m = Math.max(Math.abs(dx), Math.abs(dy));
        if (g.alat !== 'garis') { x = g.x0 + m * (Math.sign(dx) || 1); y = g.y0 + m * (Math.sign(dy) || 1); }
        else if (Math.abs(dx) > 2 * Math.abs(dy)) y = g.y0;
        else if (Math.abs(dy) > 2 * Math.abs(dx)) x = g.x0;
        else { x = g.x0 + m * Math.sign(dx); y = g.y0 + m * Math.sign(dy); }
      }
      g.cel.set(g.dasar); g.rect = [1e9, 1e9, 0, 0];
      if (g.alat === 'garis') jalur(g.x0, g.y0, x, y, titik); else bentuk(g.x0, g.y0, x, y);
      const r = g.rect;
      rata(f, [Math.min(lama[0], r[0]), Math.min(lama[1], r[1]), Math.max(lama[2], r[2]), Math.max(lama[3], r[3])]);
    } else if (g.alat !== 'ember') {
      jalur(g.px, g.py, x, y, g.alat === 'pensil' && ukuran === 1 ? titikRapi : titik);
      rata(f, g.rect);
    }
    g.px = x; g.py = y; segar();
  }
  function akhiriGoresan() {
    const g = goresan; goresan = null;
    if (g.cel.every((v, i) => v === g.dasar[i])) { doc = g.sebelum.doc; segar(); return; }
    titikAkhir = [g.px, g.py];
    catat(g.sebelum);
    if (g.memakai && !doc.palette.includes(warna)) { doc = { ...doc, palette: [...doc.palette, warna], paletteFixed: true }; palet(); }
    berubah(); gambarMini(f);
  }

  // ---- pilihan
  function angkat() {
    const c = layer().cels[f];
    if (apung && apung.hasil === c && apung.x === pilih.x && apung.y === pilih.y) return;
    const { width: W } = doc, { x, y, w, h } = pilih, dasar = celBaru(), data = new Uint8Array(w * h * 4);
    for (let j = 0; j < h; j++) {
      const i = ((y + j) * W + x) * 4;
      data.set(dasar.subarray(i, i + w * 4), j * w * 4); dasar.fill(0, i, i + w * 4);
    }
    apung = { dasar, data, w, h };
  }
  function letakkan(x, y) {
    const { width: W, height: H } = doc, { dasar, data, w, h } = apung, cel = dasar.slice();
    for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) {
      const X = x + i, Y = y + j, s = (j * w + i) * 4;
      if (X >= 0 && Y >= 0 && X < W && Y < H && data[s + 3]) cel.set(data.subarray(s, s + 4), (Y * W + X) * 4);
    }
    taruhCel(cel);
    pilih = { x, y, w, h }; apung = { ...apung, hasil: cel, x, y };
  }
  function pindahPilihan(dx, dy) {
    if (!bolehLukis()) return;
    catat(); angkat(); letakkan(pilih.x + dx, pilih.y + dy); berubah(); gambarMini(f);
  }
  function salin() {
    if (!layer().cels[f]) return false;
    const p = pilih || { x: 0, y: 0, w: doc.width, h: doc.height };
    const data = new Uint8Array(p.w * p.h * 4), c = layer().cels[f], { width: W, height: H } = doc;
    for (let j = 0; j < p.h; j++) for (let i = 0; i < p.w; i++) {
      const X = p.x + i, Y = p.y + j;
      if (X >= 0 && Y >= 0 && X < W && Y < H) data.set(c.subarray((Y * W + X) * 4, (Y * W + X) * 4 + 4), (j * p.w + i) * 4);
    }
    papan = { w: p.w, h: p.h, data, x: p.x, y: p.y };
    return true;
  }
  function hapusPilihan() {
    if (!bolehLukis() || !layer().cels[f]) return;
    catat();
    const c = celBaru(), p = pilih || { x: 0, y: 0, w: doc.width, h: doc.height };
    for (let y = Math.max(0, p.y); y < Math.min(doc.height, p.y + p.h); y++) {
      c.fill(0, (y * doc.width + Math.max(0, p.x)) * 4, (y * doc.width + Math.min(doc.width, p.x + p.w)) * 4);
    }
    taruhCel(c); berubah(); gambarMini(f);
  }
  function tempel() {
    if (!papan || !bolehLukis()) return;
    catat(); aturAlat('pilih');
    apung = { dasar: celBaru(), data: papan.data, w: papan.w, h: papan.h };
    letakkan(papan.x, papan.y); berubah(); gambarMini(f);
  }
  function balik(tegak) {
    if (!bolehLukis() || !layer().cels[f]) return;
    catat();
    const semula = pilih;
    pilih = pilih || { x: 0, y: 0, w: doc.width, h: doc.height };
    angkat();
    const { w, h, data } = apung, o = new Uint8Array(data.length);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      const s = ((tegak ? h - 1 - y : y) * w + (tegak ? x : w - 1 - x)) * 4;
      o.set(data.subarray(s, s + 4), (y * w + x) * 4);
    }
    apung = { ...apung, data: o }; letakkan(pilih.x, pilih.y);
    if (!semula) { pilih = null; apung = null; }
    berubah(); gambarMini(f);
  }

  // ---- penunjuk
  const posisi = e => {
    const r = kanvas.getBoundingClientRect(), x = (e.clientX - r.left) * tirus, y = (e.clientY - r.top) * tirus;
    return [Math.floor((x - ox) / z), Math.floor((y - oy) / z), x, y];
  };
  kanvas.addEventListener('pointerdown', e => {
    if (!doc || goresan || geserTampilan) return;
    if (document.activeElement && document.activeElement !== document.body) document.activeElement.blur();
    kanvas.setPointerCapture(e.pointerId);
    if (putar) berhenti();
    const [x, y, sx, sy] = posisi(e);
    if (e.button === 1 || spasi) { geserTampilan = { sx, sy, ox, oy }; diatur = true; e.preventDefault(); return; }
    if (e.button !== 0 && e.button !== 2) return;
    if (alat === 'pipet' || e.altKey) { goresan = { alat: 'pipet' }; pipet(x, y); return; }
    if (alat === 'pilih') {
      const di = pilih && x >= pilih.x && y >= pilih.y && x < pilih.x + pilih.w && y < pilih.y + pilih.h;
      if (di && !bolehLukis()) return;
      goresan = { alat: 'pilih', pindah: di, x0: x, y0: y, asal: pilih, sebelum: potret() };
      if (!di) { pilih = null; apung = null; }
      segar(); return;
    }
    if (bolehLukis()) mulaiGoresan(x, y, e.button === 2, e.shiftKey);
  });
  kanvas.addEventListener('pointermove', e => {
    if (!doc) return;
    const [x, y, sx, sy] = posisi(e);
    tikus = [x, y];
    $('posisi').textContent = x >= 0 && y >= 0 && x < doc.width && y < doc.height ? `${x}, ${y}` : '';
    if (geserTampilan) { ox = Math.round(geserTampilan.ox + sx - geserTampilan.sx); oy = Math.round(geserTampilan.oy + sy - geserTampilan.sy); return segar(); }
    if (!goresan) return segar();
    if (goresan.alat === 'pipet') return pipet(x, y);
    if (goresan.alat === 'pilih') {
      const g = goresan, dx = x - g.x0, dy = y - g.y0;
      if (g.pindah) {
        if (!g.jalan && !dx && !dy) return;
        if (!g.jalan) { g.jalan = true; angkat(); }
        letakkan(g.asal.x + dx, g.asal.y + dy);
      } else {
        const j = (v, m) => Math.min(m - 1, Math.max(0, v));
        const a = [j(g.x0, doc.width), j(g.y0, doc.height)], b = [j(x, doc.width), j(y, doc.height)];
        g.jalan = g.jalan || dx || dy;
        if (g.jalan) pilih = { x: Math.min(a[0], b[0]), y: Math.min(a[1], b[1]), w: Math.abs(a[0] - b[0]) + 1, h: Math.abs(a[1] - b[1]) + 1 };
      }
      return segar();
    }
    const titikAntara = e.getCoalescedEvents ? e.getCoalescedEvents() : [];
    for (const t of titikAntara.length ? titikAntara : [e]) { const [a, b] = posisi(t); gerakGoresan(a, b, e.shiftKey); }
  });
  function lepas() {
    geserTampilan = null;
    if (!goresan) return;
    if (goresan.alat === 'pipet') { goresan = null; return; }
    if (goresan.alat === 'pilih') {
      const g = goresan; goresan = null;
      if (g.pindah && g.jalan) { catat(g.sebelum); berubah(); gambarMini(f); }
      opsi(); return segar();
    }
    akhiriGoresan();
  }
  kanvas.addEventListener('pointerup', lepas);
  kanvas.addEventListener('pointercancel', lepas);
  kanvas.addEventListener('pointerleave', () => { tikus = null; $('posisi').textContent = ''; segar(); });
  kanvas.addEventListener('contextmenu', e => e.preventDefault());
  kanvas.addEventListener('wheel', e => { e.preventDefault(); if (doc) { const [, , x, y] = posisi(e); perbesar(-e.deltaY, x, y); } }, { passive: false });

  // ---- bilah alat dan pilihannya
  function aturAlat(a) { if (a !== 'pilih') apung = null; alat = a; $('alat').querySelectorAll('button').forEach(b => b.setAttribute('aria-pressed', b.dataset.alat === a)); opsi(); segar(); }
  $('alat').replaceChildren(...ALAT.map(([id, nama, tombol]) => {
    const b = buat('button', { title: `${nama} (${tombol})`, onclick: () => aturAlat(id) }, ikon(id));
    b.dataset.alat = id; b.setAttribute('aria-label', nama);
    return b;
  }));
  const saklar = (teks, nyala, klik, judul) => {
    const b = buat('button', { className: 'saklar', textContent: teks, onclick: klik, title: judul || '' });
    b.setAttribute('aria-pressed', nyala);
    return b;
  };
  function opsi() {
    const o = [];
    if (['pensil', 'hapus', 'bayang', 'garis'].includes(alat)) {
      const s = buat('input', { type: 'range', min: 1, max: 16, value: ukuran, oninput: () => { aturUkuran(Number(s.value)); $('ukuran').focus(); }, id: 'ukuran' });
      o.push(buat('label', {}, 'Ukuran ', s, buat('output', { textContent: ukuran })));
    }
    if (['kotak', 'oval'].includes(alat)) o.push(saklar('Terisi', isi, () => { isi = !isi; opsi(); }));
    if (alat === 'pilih') {
      o.push(buat('button', { className: 'btn', textContent: 'Balik datar', onclick: () => balik(false) }), buat('button', { className: 'btn', textContent: 'Balik tegak', onclick: () => balik(true) }));
      if (pilih) o.push(buat('span', { className: 'redup', textContent: `${pilih.w} x ${pilih.h}` }));
    } else {
      o.push(saklar('Cermin kiri-kanan', cerminX, () => { cerminX = !cerminX; opsi(); segar(); }), saklar('Cermin atas-bawah', cerminY, () => { cerminY = !cerminY; opsi(); segar(); }));
    }
    o.push(buat('span', { className: 'petunjuk', textContent: PETUNJUK[alat] }));
    $('opsi').replaceChildren(...o);
  }
  function tampilan() {
    $('tampilan').replaceChildren(
      saklar('Kisi', kisi, () => { kisi = !kisi; tampilan(); segar(); }, 'Garis antar piksel'),
      saklar('Ubin', ubin, () => { ubin = !ubin; pasDulu = true; tampilan(); segar(); }, 'Ulangi gambar 3 x 3 untuk memeriksa sambungan tile'),
      buat('button', { className: 'btn', textContent: 'Pas', title: 'Paskan ke layar (0)', onclick: () => { pas(); segar(); } }),
    );
  }

  // ---- palet
  function pilihWarna(h) {
    if (doc.strict && !doc.palette.includes(h)) return;
    warna = h; if (alat === 'hapus' || alat === 'pipet') aturAlat('pensil');
    palet();
  }
  function palet() {
    const pilihan = $('warna'), kode = $('kode');
    pilihan.value = warna; kode.value = warna; pilihan.disabled = kode.disabled = doc.strict;
    $('swatch').replaceChildren(...doc.palette.map(h => {
      const b = buat('button', { title: h, onclick: () => pilihWarna(h) });
      b.style.background = h; b.setAttribute('aria-label', 'Warna ' + h); b.setAttribute('aria-pressed', h === warna);
      return b;
    }));
    $('tambahWarna').disabled = doc.strict || doc.palette.includes(warna);
    $('buangWarna').disabled = !doc.palette.includes(warna) || doc.palette.length < 2;
    $('gradasi').disabled = doc.strict;
    $('ketat').checked = doc.strict;
    $('pakaiTepi').checked = !!doc.outline;
    $('warnaTepi').value = doc.outline || '#1d1b2a'; $('warnaTepi').disabled = !doc.outline;
  }
  const masukPalet = l => {
    const p = [...doc.palette]; for (const h of l) if (!p.includes(h)) p.push(h);
    ubah({ palette: p.slice(0, 256), paletteFixed: true });
  };
  $('warna').oninput = e => pilihWarna(e.target.value);
  $('kode').onchange = e => { const v = e.target.value.trim().toLowerCase().replace(/^#?/, '#'); if (/^#[0-9a-f]{6}$/.test(v)) pilihWarna(v); else palet(); };
  $('tambahWarna').onclick = () => masukPalet([warna]);
  $('gradasi').onclick = () => masukPalet(gradasi(warna));
  $('buangWarna').onclick = () => {
    const p = doc.palette.filter(h => h !== warna); warna = p[0]; ubah({ palette: p, paletteFixed: true });
  };
  $('ketat').onchange = e => {
    if (e.target.checked && (doc.smooth || doc.layers.some(l => l.opacity < 1 || l.blend !== 'normal'))) {
      e.target.checked = false;
      return pita('Palet hanya bisa dikunci kalau semua layer memakai opacity 100% dan blend normal, tanpa smooth.', ['Tutup', () => pita()]);
    }
    if (e.target.checked && !doc.palette.includes(warna)) warna = doc.palette[0];
    ubah({ strict: e.target.checked, paletteFixed: true });
  };
  $('pakaiTepi').onchange = e => ubah({ outline: e.target.checked ? $('warnaTepi').value : null });
  $('warnaTepi').onchange = e => ubah({ outline: e.target.value });

  // ---- layer
  const bersih = s => s.trim().replace(/[\s=#]+/g, '_').slice(0, 40);
  function namaUnik(s, l = doc.layers) {
    let n = bersih(s) || 'layer'; if (n === 'tepi') n = 'layer';
    for (let i = 2, d = n; l.some(x => x.name === n); i++) n = `${d}_${i}`;
    return n;
  }
  function tambahLapis() {
    if (doc.layers.length >= 16) return pita('Paling banyak 16 layer.', ['Tutup', () => pita()]);
    const l = { id: idBaru++, name: namaUnik('lukisan'), hand: true, from: null, opacity: 1, blend: 'normal', visible: true, cels: doc.ms.map(() => null) };
    const a = [...doc.layers]; a.splice(indeks() + 1, 0, l);
    catat(); aktif = l.id; ubah({ layers: a }, false);
  }
  const aksiLapis = {
    tambah: tambahLapis,
    salin() {
      if (doc.layers.length >= 16) return;
      const l = { ...layer(), id: idBaru++, name: namaUnik(layer().name) }, a = [...doc.layers];
      a.splice(indeks() + 1, 0, l); catat(); aktif = l.id; ubah({ layers: a }, false);
    },
    naik() { tukar(1); }, turun() { tukar(-1); },
    buang() {
      if (doc.layers.length < 2) return;
      const i = indeks(), a = doc.layers.filter((_, j) => j !== i);
      catat(); aktif = a[Math.max(0, i - 1)].id; ubah({ layers: a }, false);
    },
  };
  function tukar(d) {
    const i = indeks(), j = i + d, a = [...doc.layers];
    if (j < 0 || j >= a.length) return;
    [a[i], a[j]] = [a[j], a[i]]; ubah({ layers: a });
  }
  const tombolIkon = (i, nama, klik, mati) => { const b = buat('button', { title: nama, onclick: klik, disabled: !!mati }, ikon(i)); b.setAttribute('aria-label', nama); return b; };
  function lapisan() {
    $('lapisan').replaceChildren(...[...doc.layers].reverse().map(l => {
      const nama = buat('button', { className: 'nama', title: 'Klik dua kali untuk mengganti nama', onclick: () => { aktif = l.id; apung = null; pita(); lapisan(); segar(); } }, buat('span', { textContent: l.name }));
      if (!l.hand) nama.append(buat('small', { textContent: 'resep' }));
      const b = buat('li', { className: l.id === layer().id ? 'on' : '' }, tombolIkon(l.visible ? 'tampak' : 'sembunyi', l.visible ? 'Sembunyikan' : 'Tampilkan', () => ubahLapis(l.id, { visible: !l.visible })), nama);
      nama.ondblclick = () => {
        const i = buat('input', { value: l.name });
        let batal = false;
        i.onblur = () => { const n = namaUnik(i.value, doc.layers.filter(x => x.id !== l.id)); if (!batal && n !== l.name) ubahLapis(l.id, { name: n }); else lapisan(); };
        i.onkeydown = e => { if (e.key === 'Enter') i.blur(); if (e.key === 'Escape') { batal = true; i.blur(); } };
        nama.replaceWith(i); i.focus(); i.select();
      };
      return b;
    }));
    const l = layer(), i = indeks(), n = doc.layers.length;
    $('aksiLapis').replaceChildren(
      tombolIkon('tambah', 'Layer baru', aksiLapis.tambah, n >= 16), tombolIkon('salin', 'Gandakan layer', aksiLapis.salin, n >= 16),
      tombolIkon('naik', 'Naikkan layer', aksiLapis.naik, i === n - 1), tombolIkon('turun', 'Turunkan layer', aksiLapis.turun, i === 0),
      tombolIkon('buang', 'Hapus layer', aksiLapis.buang, n < 2));
    $('pekat').value = Math.round(l.opacity * 100); $('nilaiPekat').textContent = Math.round(l.opacity * 100) + '%';
    $('campur').value = l.blend;
    $('pekat').disabled = $('campur').disabled = doc.strict;
  }
  let menggeser = false;
  $('pekat').oninput = e => { ubahLapis(layer().id, { opacity: e.target.value / 100 }, !menggeser); menggeser = true; };
  $('pekat').onchange = () => { menggeser = false; };
  $('campur').onchange = e => ubahLapis(layer().id, { blend: e.target.value });

  // ---- garis waktu
  function susunFrame(fungsi, tags, ke) {
    catat();
    f = ke;
    ubah({ ms: fungsi(doc.ms, 100), frameMap: fungsi(doc.frameMap, null), tags: tags || doc.tags,
      outlineCels: doc.outlineCels && fungsi(doc.outlineCels, null), layers: doc.layers.map(l => ({ ...l, cels: fungsi(l.cels, null) })) }, false);
  }
  const sisipTag = i => doc.tags.map(t => ({ ...t, from: t.from >= i ? t.from + 1 : t.from, to: t.to >= i - 1 ? t.to + 1 : t.to }));
  const aksiFrame = {
    tambah(gandakan) {
      if (doc.ms.length >= 32) return;
      const i = f + 1, ms = doc.ms[f];
      susunFrame((a, kosong) => [...a.slice(0, i), a === doc.ms ? ms : gandakan ? a[i - 1] : kosong, ...a.slice(i)], sisipTag(i), i);
    },
    buang() {
      if (doc.ms.length < 2) return;
      const i = f;
      susunFrame(a => a.filter((_, j) => j !== i), doc.tags.map(t => ({ ...t, from: t.from > i ? t.from - 1 : t.from, to: t.to >= i ? t.to - 1 : t.to })).filter(t => t.to >= t.from), Math.max(0, i - 1));
    },
    geser(d) {
      const i = f, j = f + d;
      if (j < 0 || j >= doc.ms.length) return;
      susunFrame(a => { const b = [...a]; [b[i], b[j]] = [b[j], b[i]]; return b; }, null, j);
    },
  };
  function keFrame(i) { f = (i + doc.ms.length) % doc.ms.length; apung = null; garisWaktu(); segar(); }
  function gambarMini(i) {
    const k = $('frame').children[i] && $('frame').children[i].querySelector('canvas');
    if (!k) return;
    const x = k.getContext('2d');
    x.clearRect(0, 0, k.width, k.height); x.drawImage(rata(i).kanvas, 0, 0);
  }
  function garisWaktu() {
    const n = doc.ms.length;
    $('putar').replaceChildren(ikon(putar ? 'jeda' : 'putar'));
    $('putar').setAttribute('aria-label', putar ? 'Jeda' : 'Putar');
    $('putar').disabled = n < 2;
    $('frame').replaceChildren(...doc.ms.map((_, i) => {
      const s = Math.min(44 / doc.width, 44 / doc.height), k = buat('canvas', { width: doc.width, height: doc.height });
      k.style.width = doc.width * s + 'px'; k.style.height = doc.height * s + 'px';
      const b = buat('button', { className: i === f ? 'on' : '', onclick: () => { berhenti(); keFrame(i); } }, k, buat('span', { textContent: i + 1 }));
      b.setAttribute('aria-label', `Frame ${i + 1}`); b.setAttribute('aria-pressed', i === f);
      return b;
    }));
    doc.ms.forEach((_, i) => gambarMini(i));
    $('aksiFrame').replaceChildren(
      tombolIkon('tambah', 'Frame kosong', () => aksiFrame.tambah(false), n >= 32), tombolIkon('salin', 'Gandakan frame', () => aksiFrame.tambah(true), n >= 32),
      tombolIkon('kiri', 'Geser frame ke kiri', () => aksiFrame.geser(-1), f === 0), tombolIkon('kanan', 'Geser frame ke kanan', () => aksiFrame.geser(1), f === n - 1),
      tombolIkon('buang', 'Hapus frame', aksiFrame.buang, n < 2),
      saklar('Bayangan frame', bawang, () => { bawang = !bawang; garisWaktu(); segar(); }, 'Tampilkan frame sebelum dan sesudahnya samar-samar'));
    $('lama').value = doc.ms[f];
    $('tag').replaceChildren(...doc.tags.map((t, i) => buat('button', { className: 'btn', textContent: `${t.name} ${t.from + 1}-${t.to + 1}`, title: 'Klik untuk memutar, klik dua kali untuk mengubah', onclick: () => mulai(t), ondblclick: () => dialogTag(i) })),
      buat('button', { className: 'btn', textContent: 'Animasi baru', onclick: () => dialogTag(-1) }));
  }
  $('lama').onchange = e => {
    const v = Math.min(10000, Math.max(10, Math.round(Number(e.target.value)) || 100));
    ubah({ ms: doc.ms.map((m, i) => i === f || $('semuaFrame').checked ? v : m) });
  };
  $('putar').onclick = () => putar ? (berhenti(), garisWaktu()) : mulai(null);
  function berhenti() { clearTimeout(putar); putar = 0; putarTag = null; if (doc) { garisWaktu(); segar(); } }
  function mulai(tag) {
    clearTimeout(putar); putarTag = tag;
    const a = tag ? tag.from : 0, b = tag ? tag.to : doc.ms.length - 1;
    let urut = Array.from({ length: b - a + 1 }, (_, i) => a + i);
    if (tag && tag.direction === 'reverse') urut.reverse();
    if (tag && tag.direction === 'pingpong') urut = [...urut, ...urut.slice(1, -1).reverse()];
    let i = 0;
    const tik = () => {
      if (urut[i] >= doc.ms.length) return berhenti();
      f = urut[i]; i = (i + 1) % urut.length;
      [...$('frame').children].forEach((c, j) => c.classList.toggle('on', j === f));
      putar = setTimeout(tik, doc.ms[f]); segar();
    };
    tik(); $('putar').replaceChildren(ikon('jeda')); $('putar').setAttribute('aria-label', 'Jeda');
  }
  function dialogTag(i) {
    berhenti();
    const t = doc.tags[i] || { name: '', from: 0, to: doc.ms.length - 1, direction: 'forward' }, d = $('dialogTag'), q = d.querySelector('form').elements;
    q.nama.value = t.name; q.dari.value = t.from + 1; q.sampai.value = t.to + 1; q.arah.value = t.direction;
    q.dari.max = q.sampai.max = doc.ms.length;
    $('buangTag').hidden = i < 0;
    $('buangTag').onclick = () => { d.close(); ubah({ tags: doc.tags.filter((_, j) => j !== i) }); };
    d.querySelector('form').onsubmit = e => {
      e.preventDefault();
      const dari = Number(q.dari.value) - 1, sampai = Number(q.sampai.value) - 1, lain = doc.tags.filter((_, j) => j !== i);
      q.sampai.setCustomValidity(sampai < dari ? 'Harus sama atau sesudah frame awal' : '');
      if (!e.target.reportValidity()) return;
      const b = { name: namaUnik(q.nama.value, lain), from: dari, to: sampai, direction: q.arah.value };
      d.close(); ubah({ tags: i < 0 ? [...doc.tags, b] : doc.tags.map((x, j) => j === i ? b : x) });
    };
    q.sampai.oninput = q.dari.oninput = () => q.sampai.setCustomValidity('');
    d.showModal();
  }

  function panel() { if (!putar) garisWaktu(); palet(); lapisan(); opsi(); tampilan(); $('ukuranGambar').textContent = `${doc.width} x ${doc.height}`; }

  // ---- tombol keyboard
  const sibuk = e => !doc || !pakai.terlihat() || e.target.closest('input,textarea,select,dialog') || document.querySelector('dialog[open]');
  addEventListener('keydown', e => {
    if (sibuk(e)) return;
    const k = e.key.toLowerCase();
    let pakaiTombol = true;
    if (e.ctrlKey || e.metaKey) {
      if (k === 'z') e.shiftKey ? redo() : undo();
      else if (k === 'y') redo();
      else if (k === 's') simpan();
      else if (k === 'c') salin();
      else if (k === 'x') { if (salin()) hapusPilihan(); }
      else if (k === 'v') tempel();
      else if (k === 'a') { aturAlat('pilih'); pilih = { x: 0, y: 0, w: doc.width, h: doc.height }; apung = null; opsi(); segar(); }
      else if (k === 'd') { pilih = null; apung = null; opsi(); segar(); }
      else pakaiTombol = false;
    } else if (e.altKey) pakaiTombol = false;
    else if (k === ' ') { if (e.target.closest('button')) pakaiTombol = false; else spasi = true; }
    else if (k === 'escape') { pilih = null; apung = null; opsi(); segar(); }
    else if (k === 'delete' || k === 'backspace') hapusPilihan();
    else if (k.startsWith('arrow') && pilih) pindahPilihan(k === 'arrowleft' ? -1 : k === 'arrowright' ? 1 : 0, k === 'arrowup' ? -1 : k === 'arrowdown' ? 1 : 0);
    else if (k === ',' || k === '.') keFrame(f + (k === '.' ? 1 : -1));
    else if (k === 'enter' && !e.target.closest('button')) $('putar').click();
    else if (k === '[' || k === ']') aturUkuran(ukuran + (k === ']' ? 1 : -1));
    else if (k === '+' || k === '=') perbesar(1);
    else if (k === '-') perbesar(-1);
    else if (k === '0') { pas(); segar(); }
    else {
      const a = ALAT.find(a => a[2].toLowerCase() === k);
      if (a) aturAlat(a[0]); else pakaiTombol = false;
    }
    if (pakaiTombol) e.preventDefault();
  });
  addEventListener('keyup', e => { if (e.key === ' ') spasi = false; });
  addEventListener('blur', () => { spasi = false; });
  addEventListener('beforeunload', e => { if (kotor) e.preventDefault(); });
  aturAlat('pensil');

  return {
    buka, baru, muatUlang, undo, redo, simpan,
    nama: () => doc && doc.name,
    tutup() { clearTimeout(tunda); clearTimeout(putar); putar = 0; doc = null; kotor = false; konflik = false; },
  };
}
