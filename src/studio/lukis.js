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

// ---- gabungan layer, sama rumusnya dengan mesin di seni.rs. `cels` sejajar dengan d.layers.
// Dikerjakan layer demi layer: piksel bening dilewati dan piksel penuh disalin sebagai satu bilangan,
// jadi 512 x 512 dengan banyak layer tetap muat di satu gambar layar.
function tumpukCel(o, o32, c, pekat, m, w, x0, y0, x1, y1) {
  const c32 = new Uint32Array(c.buffer, c.byteOffset, c.length / 4), cara = ['normal', 'multiply', 'screen', 'add'].indexOf(m), biasa = cara < 1;
  for (let y = y0; y < y1; y++) for (let j = y * w + x0, akhir = y * w + x1; j < akhir; j++) {
    const v = c32[j];
    if (v < 0x1000000) continue;
    const i = j * 4, sa = kali(v >>> 24, pekat), a = o[i + 3];
    if (biasa && sa === 255 && (!a || a === 255)) { o32[j] = v; continue; }
    if (!sa) continue;
    if (!a) { o32[j] = v; o[i + 3] = sa; continue; }
    const ra = sa + a - kali(sa, a);
    for (let k = i; k < i + 3; k++) {
      const bc = o[k], sc = c[k];
      const h = biasa ? sc : cara === 1 ? kali(bc, sc) : cara === 2 ? bc + sc - kali(bc, sc) : bc + sc > 255 ? 255 : bc + sc;
      o[k] = bc + ((kali(255 - a, sc) + kali(a, h) - bc) * sa / ra | 0);
    }
    o[i + 3] = ra;
  }
}
function gabung(d, cels, celTepi, o, x0, y0, x1, y1) {
  const w = d.width, h = d.height, L = urutRig(d.layers.map((l, i) => ({ l, cel: cels[i] })), cels.urutan).filter(q => q.l.visible && q.cel);
  const tepi = d.smooth && d.outline ? celTepi : null, o32 = new Uint32Array(o.buffer, o.byteOffset, w * h);
  const t32 = tepi && new Uint32Array(tepi.buffer, tepi.byteOffset, w * h);
  for (let y = y0; y < y1; y++) if (t32) o32.set(t32.subarray(y * w + x0, y * w + x1), y * w + x0); else o32.fill(0, y * w + x0, y * w + x1);
  for (const { l, cel } of L) tumpukCel(o, o32, cel, Math.round(l.opacity * 255), l.blend, w, x0, y0, x1, y1);
  if (!d.outline || tepi) return;
  // garis tepi: titik kosong di dekat titik berisi. Isi dihitung dulu, satu piksel lebih lebar
  const t = keRgb(d.outline), warna = (t[0] | t[1] << 8 | t[2] << 16 | 255 << 24) >>> 0, B = x1 - x0 + 2, ada = new Uint8Array(B * (y1 - y0 + 2));
  for (const { cel } of L) {
    const c32 = new Uint32Array(cel.buffer, cel.byteOffset, w * h);
    for (let y = Math.max(0, y0 - 1); y < Math.min(h, y1 + 1); y++) for (let x = Math.max(0, x0 - 1), j = (y - y0 + 1) * B + x - x0 + 1, i = y * w + x; x < Math.min(w, x1 + 1); x++, i++, j++) if (c32[i] > 0xffffff) ada[j] = 1;
  }
  for (let y = y0; y < y1; y++) for (let x = x0, j = (y - y0 + 1) * B + 1; x < x1; x++, j++) if (!ada[j] && (ada[j - 1] || ada[j + 1] || ada[j - B] || ada[j + B])) o32[y * w + x] = warna;
}

const PALET_AWAL = ['#1d1b2a', '#3b3552', '#6b6a85', '#b9bccb', '#f6f2e6', '#5a2336', '#a63a3f', '#e2703a', '#f5b84b', '#fbe88a', '#1f4a43', '#3d8a4e', '#9acb58', '#24437a', '#3f86c4', '#8fd3e0'];
const ALAT = [
  ['pensil', 'Pensil', 'B'], ['hapus', 'Penghapus', 'E'], ['ember', 'Isi warna', 'G'], ['pipet', 'Ambil warna', 'I'],
  ['garis', 'Garis', 'L'], ['kotak', 'Kotak', 'R'], ['oval', 'Oval', 'O'], ['bayang', 'Bayangan', 'D'], ['bahan', 'Kuas bahan', 'N'], ['pilih', 'Pilih dan ubah', 'M'], ['kanvas', 'Ukuran kanvas', 'C'], ['rig', 'Rig: gerakkan tokoh', 'K'],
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
  bahan: 'Rumput, kayu, batu, dan lainnya. Polanya mengikuti arah sapuan dan cahaya. Shift mengisi daerah.',
  pilih: 'Pilih daerah, lalu tarik untuk memindah, memutar, atau membesarkan. Q laso, W warna mirip, F satu objek, T seluruh isi layer.',
  kanvas: 'Tarik tepi gambar atau ketik ukurannya. Semua frame dan layer ikut.',
  rig: 'Tarik tangan, kaki, atau badan. Posenya menjadi kunci animasi.',
};

function Lukis(pakai) {
  const $ = id => document.getElementById(id);
  const buat = el;
  const kanvas = $('kanvas'), ctx = kanvas.getContext('2d');
  // alat Rig ada di rig2d.js; ini pintunya ke dokumen dan undo editor
  const rig = Rig2d({
    kanvas, doc: () => doc, f: () => f, layer: () => layer(), aktif: () => alat === 'rig', tampilan: () => ({ z, ox, oy, tirus }), potret: () => potret(), api: pakai.api, bungkus: d => bungkus(d),
    pasang(d) { doc = d; }, pilih(id) { aktif = id; lapisan(); opsi(); }, ubah: (d, c) => ubah(d, c), catat: p => catat(p), berubah: () => berubah(), segar: () => segar(), panel: () => panel(), opsi: () => opsi(),
    pita: (...a) => pita(...a), lebarkan: d => lebarkan(d), rapikan: d => rapikan(d), keFrame: i => keFrame(i), mulai: t => mulai(t), berhenti() { if (putar) berhenti(); },
  });
  let doc = null, versi = null, f = 0, aktif = 0;
  let alat = 'pensil', warna = '#f5b84b', ukuran = 1, isi = false, cerminX = false, cerminY = false;
  let bawang = false, ubin = false, kisi = true;
  let pilih = null, apung = null, goresan = null, geserTampilan = null, tikus = null, titikAkhir = null, spasi = false;
  let z = 1, ox = 0, oy = 0, pasDulu = true, diatur = false; // diatur: pengguna sudah memperbesar atau menggeser sendiri
  let urung = [], ulang = [];
  let kotor = false, menyimpan = null, tunda = 0, putar = 0, putarTag = null, konflik = false, urutan = 0, idBaru = 1;
  let tekanan = false, adaPena = false, jari = new Map(), cubit = null;
  const teksAsli = new WeakMap(); // dokumen yang sama persis dengan resep di disk, supaya undo mengembalikan teksnya apa adanya
  let tembolok = [[], []], lihatGerak = false, pilihTumpu = false, tambahGerak = 0, terjadwal = false, tirus = 1, sorot = null, tundaPeriksa = 0;

  const tautan = Tautan(pakai, {
    doc: () => doc, aktif: () => doc && layer(),
    /// hasil cetak baru: bukan perubahan pengguna, jadi tidak masuk undo
    ganti(layers, perluSimpan) { doc = { ...doc, layers }; if (perluSimpan) berubah(); segar(); lapisan(); if (!putar) garisWaktu(); },
    ubah: layers => ubah({ layers }), lepas: l => jadikanLukisan(l),
  });
  const layer = () => doc.layers.find(l => l.id === aktif) || doc.layers[doc.layers.length - 1];
  const indeks = () => doc.layers.indexOf(layer());

  // ---- bayangan otomatis, kuas bahan, dan perapian ada di kuas.js
  const kuas = Kuas({
    api: pakai.api, kabar: pakai.kabar, doc: () => doc, f: () => f, layer, frameCel: () => frameCel(), celBaru: () => celBaru(), taruhCel: c => taruhCel(c), potret: () => potret(),
    warna: () => warna, ukuran: () => ukuran, pilih: () => pilih, cermin: () => ({ x: cerminX, y: cerminY }), ubin: () => ubin, sedangGores: () => goresan && goresan.cel,
    boleh: (x, y) => !pilih || diPilihan(pilih, x, y, f),
    ubahLapis: (id, b, c) => ubahLapis(id, b, c), ubahLapisDiam: (id, b, c) => ubahDiam({ layers: doc.layers.map(l => l.id === id ? { ...l, ...b } : l) }, c), ubahDoc: (b, c) => ubahDiam(b, c),
    ganti: (id, b) => ubah(rapikan({ ...doc, layers: doc.layers.map(l => l.id === id ? { ...l, ...b } : l) })),
    simpanGoresan(sebelum) { catat(sebelum); berubah(); miniTerkait(); }, batal(sebelum) { doc = sebelum.doc; segar(); }, selesai() { goresan = null; segar(); },
    datang(fr) { if (!doc) return; if (fr === f) segar(); if (fr < doc.ms.length && !putar) gambarMini(fr); }, miniSemua: () => doc.ms.forEach((_, i) => gambarMini(i)),
    segar: () => segar(), pita: (...a) => pita(...a), opsi: () => opsi(), pilihWarna: h => pilihWarna(h), masukPalet: l => masukPalet(l), bolehLukis: () => bolehLukis(),
  });
  const celTampil = (d, fr, diam) => globalThis.celTampil(kuas.terang(d, fr), fr, diam);
  /// perubahan yang datang beruntun selama digeser: panelnya tidak disusun ulang
  function ubahDiam(baru, catatan) { if (catatan) catat(); doc = { ...doc, ...baru }; berubah(); }

  // ---- gabungan layer, disimpan per frame: [pose asli, sudah bergerak]
  const adaGerak = () => doc.layers.some(l => l.move) || adaRig(doc);
  /// melukis selalu di pose asli; gerak tampil saat diputar, di gambar kecil, atau kalau diminta
  const poseAsli = () => !putar && !lihatGerak && (alat !== 'rig' || rig.mengatur());
  const celTepi = (d, fr, asli) => { const t = asli ? d.outlineStill : d.outlineCels; return t && t[fr]; };
  function tanda(d, fr, asli) {
    const cels = celTampil(d, fr, true);
    return [d.outline, celTepi(d, fr, asli), d.width, d.height, ...d.layers.flatMap((l, i) => [cels[i], l.opacity, l.blend, l.visible]),
      ...(asli ? [] : [d.tags, d.ms.length, d.anims, ...d.layers.flatMap(l => [l.id, l.move, l.anchor, l.joint, l.tip, l.parent, l.bend, l.sole])])];
  }
  function rata(fr, rect, asli = poseAsli()) {
    asli = asli || !adaGerak();
    if (rect && goresan && goresan.cel) kuas.berubahDiTempat(goresan.cel);
    const t = tanda(doc, fr, asli), simpanan = tembolok[asli ? 0 : 1];
    let e = simpanan[fr];
    const sama = e && e.t.length === t.length && e.t.every((v, i) => v === t[i]);
    if (sama && !rect) return e;
    const { width: w, height: h } = doc;
    if (!e || e.img.width !== w || e.img.height !== h) {
      const k = buat('canvas', { width: w, height: h });
      e = simpanan[fr] = { kanvas: k, img: new ImageData(w, h), t: [] };
      rect = null;
    }
    const [x0, y0, x1, y1] = sama && rect ? [Math.max(0, rect[0] - 1), Math.max(0, rect[1] - 1), Math.min(w, rect[2] + 1), Math.min(h, rect[3] + 1)] : [0, 0, w, h];
    if (x1 <= x0 || y1 <= y0) return e; // goresannya seluruhnya di luar kanvas
    gabung(doc, celTampil(doc, fr, asli), celTepi(doc, fr, asli), e.img.data, x0, y0, x1, y1);
    e.kanvas.getContext('2d').putImageData(e.img, 0, 0, x0, y0, Math.max(0, x1 - x0), Math.max(0, y1 - y0));
    e.t = t;
    return e;
  }

  /// Ganti cel dengan salinan yang isinya masih sama. Gabungannya tidak perlu dihitung ulang seluruhnya;
  /// sesudah ini cukup `rata(f, kotak yang berubah)`.
  function tetapSama(kerja) {
    const asli = poseAsli() || !adaGerak(), e = tembolok[asli ? 0 : 1][f], t = e && tanda(doc, f, asli);
    const sah = e && e.t.length === t.length && e.t.every((v, i) => v === t[i]);
    kerja();
    if (sah) e.t = tanda(doc, f, asli);
  }

  // ---- tampilan kanvas
  let papanCatur = null;
  const warnaTema = n => getComputedStyle(document.documentElement).getPropertyValue(n).trim();
  function polaCatur() {
    if (!papanCatur) {
      const k = buat('canvas', { width: 2, height: 2 }), x = k.getContext('2d');
      x.fillStyle = warnaTema('--petak1'); x.fillRect(0, 0, 2, 2);
      x.fillStyle = warnaTema('--petak2'); x.fillRect(0, 0, 1, 1); x.fillRect(1, 1, 1, 1);
      papanCatur = ctx.createPattern(k, 'repeat');
    }
    // petaknya kelipatan piksel gambar, jadi tidak bertabrakan dengan kisi
    papanCatur.setTransform(new DOMMatrix([1, 0, 0, 1, ox, oy]).scale(z * Math.ceil(10 / z)));
    return papanCatur;
  }
  function pas() {
    diatur = false;
    const ruang = ubin ? 3 : 1;
    const sisi = 130 * tirus, tegak = 112 * tirus;
    z = Math.max(1, Math.floor(Math.min((kanvas.width - sisi) / (doc.width * ruang), (kanvas.height - tegak) / (doc.height * ruang))));
    ox = Math.round((kanvas.width - doc.width * z) / 2);
    oy = Math.round((kanvas.height - doc.height * z) / 2);
  }
  function lukis() {
    terjadwal = false;
    if (!doc || !kanvas.width) return ruangKanvas.gambar();
    ruangKanvas.sebelumGambar();
    // warna yang sedang dicoba hanya tampil di layar
    const asli = doc;
    doc = ruangWarna.pratinjau() || doc;
    try { lukisIsi(); } finally { doc = asli; }
    ruangKanvas.gambar();
  }
  function lukisIsi() {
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
    ctx.strokeStyle = 'rgba(0,0,0,.35)'; ctx.lineWidth = 1; ctx.strokeRect(ox - 0.5, oy - 0.5, W + 1, H + 1);
    $('skala').textContent = Math.round(z / tirus * 100) + '%';
    $('pose').textContent = adaGerak() && poseAsli() ? 'Pose asli. Putar untuk melihat geraknya' : '';
    if (putar) return;
    if (alat === 'rig') return void rig.gambar(ctx, warnaTema('--aksen'));
    const tumpu = layer().anchor;
    if (tumpu) {
      const x = ox + (tumpu[0] + 0.5) * z, y = oy + (tumpu[1] + 0.5) * z, r = 7 * tirus;
      for (const [c, l] of [['#000', 4], [warnaTema('--aksen'), 2]]) {
        ctx.strokeStyle = c; ctx.lineWidth = l * tirus;
        ctx.beginPath(); ctx.arc(x, y, r, 0, 7); ctx.moveTo(x - r * 1.6, y); ctx.lineTo(x + r * 1.6, y); ctx.moveTo(x, y - r * 1.6); ctx.lineTo(x, y + r * 1.6); ctx.stroke();
      }
      ctx.lineWidth = 1;
    }
    ctx.fillStyle = 'rgba(242,163,60,.75)';
    if (cerminX) ctx.fillRect(ox + W / 2 - 0.5, oy - 8, 1, H + 16);
    if (cerminY) ctx.fillRect(ox - 8, oy + H / 2 - 0.5, W + 16, 1);
    kuas.gambar(ctx, z, ox, oy, tirus, warnaTema('--aksen'));
    if (sorot && sorot.frame === f) {
      ctx.strokeStyle = '#000'; ctx.lineWidth = 4 * tirus; const t = 3 * tirus;
      ctx.strokeRect(ox + sorot.x * z - t, oy + sorot.y * z - t, sorot.w * z + 2 * t, sorot.h * z + 2 * t);
      ctx.strokeStyle = warnaTema('--aksen'); ctx.lineWidth = 2 * tirus; ctx.strokeRect(ox + sorot.x * z - t, oy + sorot.y * z - t, sorot.w * z + 2 * t, sorot.h * z + 2 * t);
      ctx.lineWidth = 1;
    }
    if (tikus && !geserTampilan && !cubit && alat !== 'pilih' && alat !== 'kanvas') {
      const s = ['pensil', 'hapus', 'bayang', 'garis', 'bahan'].includes(alat) ? ukuran : 1, o = s >> 1;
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
    berubah(); panel(); tautan.periksa();
  }
  const ubahLapis = (id, baru, catatan) => ubah({ layers: doc.layers.map(l => l.id === id ? { ...l, ...baru } : l) }, catatan);
  function berubah() {
    kotor = true; urutan++; sorot = null;
    pakai.simpanan('Belum tersimpan');
    clearTimeout(tunda);
    if (!konflik) tunda = setTimeout(simpan, 700);
    segar();
  }
  function langkah(dari, ke) {
    kuas.batalRapi();
    if (kuas.batalkan()) return;
    if (!dari.length || goresan || rig.menarik()) return;
    const s = dari.pop(), { width: w0, height: h0 } = doc;
    // langkah yang mengubah pilihan membawa pilihannya, juga piksel asli yang sedang melayang
    ke.push('pilih' in s ? { ...potret(), pilih, apung } : potret());
    ({ doc, f, aktif } = s);
    if ('pilih' in s) ({ pilih, apung } = s);
    else if (w0 !== doc.width || h0 !== doc.height) { pilih = null; apung = null; }
    if (w0 !== doc.width || h0 !== doc.height) { pasDulu = true; ruangKanvas.ulang(); }
    ruangKanvas.tutupTawaran();
    berubah(); panel(); tautan.periksa();
  }
  const undo = () => langkah(urung, ulang), redo = () => langkah(ulang, urung);

  async function bungkus(d) {
    return {
      name: d.name, version: versi, source: d.source, exact: teksAsli.get(d), width: d.width, height: d.height, ms: d.ms, frameMap: d.frameMap,
      outline: d.outline, smooth: d.smooth, palette: d.palette, paletteFixed: d.paletteFixed, strict: d.strict, tags: d.tags, anims: kirimAnims(d), light: d.light || null,
      layers: await Promise.all(d.layers.map(async l => ({
        name: l.name, opacity: l.opacity, blend: l.blend, visible: l.visible, move: l.move, anchor: l.anchor, shade: l.shade || null, ...kolomRig(d, l),
        ...(l.hand ? { cels: await Promise.all(l.cels.map(kemas)) } : { from: l.from, render: l.render }),
      }))),
    };
  }
  async function simpan() {
    clearTimeout(tunda);
    await kuas.tuntas();
    if (menyimpan) await menyimpan;
    if (!doc || !kotor || konflik) return !konflik;
    if (goresan || rig.menarik()) { tunda = setTimeout(simpan, 300); return false; }
    const d = doc, u = urutan;
    menyimpan = (async () => {
      pakai.simpanan('Menyimpan');
      try {
        const r = await pakai.api('/api/art', await bungkus(d));
        versi = r.version; teksAsli.set(d, r.recipe);
        if (u === urutan) { kotor = false; pakai.simpanan('Tersimpan'); }
        else tunda = setTimeout(simpan, 300);
        pakai.tersimpan(r); jadwalPeriksa();
        if (d.smooth && r.outlineCels) {
          const [t, diam] = await Promise.all([r.outlineCels, r.outlineStill].map(l => Promise.all(l.map(bongkar))));
          if (doc === d) { doc = { ...doc, outlineCels: t, outlineStill: diam }; teksAsli.set(doc, r.recipe); segar(); if (!putar) garisWaktu(); }
        }
        // frame kosong baru: bentuk resep yang tampil di semua frame ikut muncul di sana
        if (d.frameMap.includes(null) && d.layers.some(l => !l.hand)) {
          const b = await ambil(d.name);
          if (doc === d && b.ms.length === d.ms.length) {
            doc = { ...doc, source: b.source, frameMap: b.frameMap, outlineCels: b.outlineCels, outlineStill: b.outlineStill,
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
    const d = {
      name: nama, source: j.recipe, width: j.width, height: j.height, ms: j.ms, frameMap: j.ms.map((_, i) => i),
      outline: j.outline || null, smooth: !!j.smooth, outlineCels: j.outlineCels ? await buka(j.outlineCels) : null, outlineStill: j.outlineStill ? await buka(j.outlineStill) : null,
      palette: j.palette, paletteFixed: !!j.paletteFixed, strict: !!j.strict, tags: j.tags, light: j.light || null,
      layers: await Promise.all(j.layers.map(async l => ({
        id: idBaru++, name: l.name, hand: l.hand, from: l.hand ? null : l.name, opacity: l.opacity, blend: l.blend, visible: l.visible, move: l.move || null, anchor: l.anchor || null, shade: l.shade || null, render: l.render || null, stamp: l.stamp, cels: await buka(l.cels),
      }))),
    };
    return tautan.masuk({ ...d, ...terimaRig(d.layers, j.layers, j.anims) });
  }
  async function ambil(nama) {
    const j = await pakai.api('/api/art?name=' + encodeURIComponent(nama));
    const d = await jadiDoc(j, nama);
    d.versi = j.version; teksAsli.set(d, j.recipe);
    return d;
  }
  function pasangDoc(d, baru) {
    versi = d.versi; delete d.versi;
    if (baru) {
      ruangKanvas.ulang(true);
      urung = []; ulang = []; f = 0; pilih = null; pasDulu = true;
      // warna yang sudah ada di gambar lebih berguna daripada warna bawaan
      if (!d.palette.includes(warna)) warna = d.palette[Math.min(2, d.palette.length - 1)] || warna;
    }
    const nama = !baru && doc && doc.layers.some(l => l.id === aktif) ? layer().name : null;
    if (!baru && doc && (d.width !== doc.width || d.height !== doc.height)) pilih = null;
    doc = d; apung = null; kotor = false; ruangKanvas.ulang(); ruangWarna.ulang(); konflik = false; tembolok = [[], []]; kuas.lupa(); lihatGerak = pilihTumpu = false; titikAkhir = null;
    f = Math.min(f, d.ms.length - 1);
    const tangan = d.layers.filter(l => l.hand);
    aktif = (d.layers.find(l => l.name === nama) || tangan[tangan.length - 1] || d.layers[d.layers.length - 1]).id;
    berhenti(); pita(); panel(); segar(); jadwalPeriksa();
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

  // ---- kritik terukur dari mesin; gambar besar hanya diperiksa kalau diminta
  function jadwalPeriksa() {
    clearTimeout(tundaPeriksa); sorot = null;
    if (doc.width * doc.height * doc.ms.length <= 262144) tundaPeriksa = setTimeout(periksa, 500);
    else $('temuan').replaceChildren(buat('li', {}, buat('button', { className: 'btn', textContent: 'Periksa sekarang', onclick: periksa })));
  }
  async function periksa() {
    const d = doc, v = versi;
    if (!d) return;
    try {
      const l = await pakai.api('/api/critique?name=' + encodeURIComponent(d.name));
      if (!doc || doc.name !== d.name || versi !== v || kotor) return;
      const tingkat = { high: 'Perlu diperbaiki', medium: 'Sebaiknya diperbaiki', low: 'Saran' };
      $('temuan').replaceChildren(...(l.length ? l.map(t => buat('li', { className: t.severity }, buat('button', { tekan: false, onclick: e => {
        const nyala = e.currentTarget.getAttribute('aria-pressed') !== 'true';
        $('temuan').querySelectorAll('button').forEach(b => b.setAttribute('aria-pressed', false)); e.currentTarget.setAttribute('aria-pressed', nyala);
        sorot = nyala && t.frame ? { ...t, frame: t.frame - 1 } : null;
        if (sorot) { berhenti(); keFrame(sorot.frame); }
        segar();
      } }, buat('small', { textContent: tingkat[t.severity] + (t.frame && d.ms.length > 1 ? `, frame ${t.frame}` : '') }), t.message, t.fix ? buat('em', { textContent: t.fix }) : null)))
        : [buat('li', { className: 'redup', textContent: 'Tidak ada masalah teknis yang terdeteksi.' })]));
    } catch (e) { $('temuan').replaceChildren(buat('li', { className: 'redup', textContent: 'Belum bisa diperiksa: ' + e.message })); }
  }

  // ---- perubahan dari luar (AI agent, editor teks)
  setInterval(async () => {
    if (!doc || document.hidden || menyimpan || konflik || goresan || rig.menarik() || !pakai.terlihat()) return;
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
    ukuran = Math.min(16, Math.max(1, n)); topeng = topengBulat(ukuran);
    opsi(); segar();
  }
  function topengBulat(n) {
    const r = n / 2, o = n >> 1, t = [];
    for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
      if (n < 3 || (x + 0.5 - r) ** 2 + (y + 0.5 - r) ** 2 <= r * r + 0.3) t.push([x - o, y - o]);
    }
    return t;
  }
  /// tekanan pena mengatur tebal goresan; tetikus dan jari selalu setebal pilihan
  function ikutTekanan(e) {
    if (ukuran > 1) topeng = topengBulat(tekanan && e.pointerType === 'pen' ? Math.max(1, Math.round(ukuran * Math.min(1, e.pressure * 1.25))) : ukuran);
  }
  function tiap(x, y, kerja) {
    const { width: w, height: h } = doc;
    const satu = (x, y) => {
      if (ubin) { x = ((x % w) + w) % w; y = ((y % h) + h) % h; }
      if (x < 0 || y < 0 || x >= w || y >= h) {
        // dicatat supaya kanvas bisa ditawarkan membesar tanpa kehilangan goresannya
        const g = goresan;
        if (g.luar && !pilih && x > -512 && y > -512 && x < 1024 && y < 1024) g.batal ? g.luar.delete(x + ',' + y) : g.luar.set(x + ',' + y, [x, y]);
        return;
      }
      if (pilih && !diPilihan(pilih, x, y, f)) return;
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
      goresan.batal = true; tiap(b[0], b[1], i => goresan.cel.set(goresan.dasar.subarray(i, i + 4), i)); goresan.batal = false;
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
    const di = (x, y) => !pilih || diPilihan(pilih, x, y, f);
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
      pita(l.render ? `Layer "${l.name}" dicetak dari benda 3D ${l.render.render}.` : `Layer "${l.name}" dibentuk dari resep.`,
        ['Lukis di atasnya', () => { pita(); tambahLapis(); }],
        ['Ubah jadi lukisan', () => jadikanLukisan(l)]);
      return false;
    }
    if (!l.visible) { pita(`Layer "${l.name}" sedang disembunyikan.`, ['Tampilkan', () => { pita(); ubahLapis(l.id, { visible: true }); }]); return false; }
    return true;
  }
  /// pikselnya tetap, tapi tidak lagi mengikuti resep atau benda 3D
  const jadikanLukisan = l => { pita(); ubah(rapikan({ ...doc, layers: doc.layers.map(x => x.id === l.id ? { ...x, hand: true, from: null, render: null } : x) })); };
  /// lukisan yang bergerak disimpan sekali: melukis di frame mana pun mengubah lukisan yang tampil
  const frameCel = (l = layer(), fr = f) => l.hand ? sumberCel(rentangCel(doc, l), l.cels, fr) : fr;
  /// gambar kecil di garis waktu: frame yang tampil langsung, sisanya satu per satu supaya tidak tersendat
  let antreMini = [], tundaMini = 0;
  function miniNanti(l) {
    for (const i of l) if (i === f) gambarMini(i); else if (!antreMini.includes(i)) antreMini.push(i);
    const lanjut = () => {
      tundaMini = 0;
      if (!doc) { antreMini = []; return; }
      if (!goresan && antreMini.length) gambarMini(antreMini.shift());
      if (antreMini.length) tundaMini = setTimeout(lanjut, goresan ? 200 : 0);
    };
    if (antreMini.length && !tundaMini) tundaMini = setTimeout(lanjut, 0);
  }
  const miniTerkait = (l = [f]) => miniNanti(layer().move || ikutRig(doc, layer()) ? doc.ms.map((_, i) => i) : l);
  function celBaru() {
    const c = layer().cels[frameCel()];
    return c ? c.slice() : new Uint8Array(doc.width * doc.height * 4);
  }
  function taruhCel(cel) {
    const id = layer().id, ke = frameCel();
    doc = { ...doc, layers: doc.layers.map(l => l.id === id ? { ...l, cels: l.cels.map((c, i) => i === ke ? cel : c) } : l) };
  }
  function mulaiGoresan(x, y, kanan, shift) {
    const sebelum = potret(), cel = celBaru();
    const a = kanan && !['bayang', 'pilih'].includes(alat) ? (alat === 'pensil' ? 'hapus' : alat) : alat;
    const hapus = a === 'hapus' || (kanan && a !== 'bayang');
    goresan = {
      alat: a, sebelum, cel, dasar: cel.slice(), x0: x, y0: y, px: x, py: y, jejak: [], sudah: new Set(), peta: new Map(),
      warna: hapus ? [0, 0, 0, 0] : [...keRgb(warna), 255], memakai: !hapus && a !== 'bayang', arah: kanan || shift ? 1 : -1, rect: [1e9, 1e9, 0, 0],
      luar: !hapus && ['pensil', 'garis', 'kotak', 'oval'].includes(a) ? new Map() : null,
    };
    tetapSama(() => taruhCel(cel));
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
      g.cel.set(g.dasar); g.rect = [1e9, 1e9, 0, 0]; if (g.luar) g.luar.clear();
      if (g.alat === 'garis') jalur(g.x0, g.y0, x, y, titik); else bentuk(g.x0, g.y0, x, y);
      const r = g.rect;
      rata(f, [Math.min(lama[0], r[0]), Math.min(lama[1], r[1]), Math.max(lama[2], r[2]), Math.max(lama[3], r[3])]);
    } else if (g.alat !== 'ember') {
      g.rect = [1e9, 1e9, 0, 0]; // hanya ruas yang baru digabung ulang, bukan seluruh goresan
      jalur(g.px, g.py, x, y, g.alat === 'pensil' && ukuran === 1 ? titikRapi : titik);
      rata(f, g.rect);
    }
    g.px = x; g.py = y; segar();
  }
  function akhiriGoresan() {
    const g = goresan;
    if (kuas.garis.nyala() && g.mentah && g.mentah.length > 2 && ['pensil', 'hapus'].includes(g.alat)) { g.cel.set(g.dasar); for (const [x, y] of kuas.garis.jalur(g.mentah)) titik(x, y); rata(f, g.rect); }
    goresan = null;
    const a = piksel32(g.cel), b = piksel32(g.dasar);
    let beda = false;
    for (let i = 0; i < a.length && !beda; i++) beda = a[i] !== b[i];
    if (!beda) { doc = g.sebelum.doc; segar(); return; }
    titikAkhir = [g.px, g.py];
    catat(g.sebelum);
    if (g.memakai && !doc.palette.includes(warna)) { doc = { ...doc, palette: [...doc.palette, warna], paletteFixed: true }; palet(); }
    berubah(); miniTerkait(); ruangKanvas.sesudahGoresan(g);
  }

  // ---- penunjuk
  const posisi = e => {
    if (pasDulu) { pas(); pasDulu = false; } // goresan bisa datang sebelum gambar pertama tampil
    const r = kanvas.getBoundingClientRect(), x = (e.clientX - r.left) * tirus, y = (e.clientY - r.top) * tirus;
    return [Math.floor((x - ox) / z), Math.floor((y - oy) / z), x, y];
  };
  const titikAntara = e => { const l = e.getCoalescedEvents ? e.getCoalescedEvents() : []; return (l.length ? l : [e]).map(t => [...posisi(t), t]); };
  // ---- dua jari: menggeser dan memperbesar. Goresan yang baru saja dimulai jari pertama dibatalkan
  function mulaiCubit() {
    if (goresan) {
      if (goresan.alat === 'tunggu' || goresanPena) return; // telapak tangan saat memakai pena
      if (Date.now() - goresanMulai < 350 || !['pensil', 'hapus', 'bayang', 'ember'].includes(goresan.alat)) batalkan(); else lepas();
    }
    const [a, b] = [...jari.values()];
    geserTampilan = null; diatur = true;
    cubit = { jarak: Math.max(20, Math.hypot(a[0] - b[0], a[1] - b[1])), x: (a[0] + b[0]) / 2, y: (a[1] + b[1]) / 2, z, ox, oy };
  }
  function gerakCubit() {
    const [a, b] = [...jari.values()];
    if (!a || !b) return;
    const x = (a[0] + b[0]) / 2, y = (a[1] + b[1]) / 2;
    z = Math.min(96, Math.max(1, Math.round(cubit.z * Math.hypot(a[0] - b[0], a[1] - b[1]) / cubit.jarak)));
    ox = Math.round(x - (cubit.x - cubit.ox) * z / cubit.z); oy = Math.round(y - (cubit.y - cubit.oy) * z / cubit.z);
    segar();
  }
  function batalkan() {
    rig.lepas(true);
    if (kuas.batalkan() || !goresan) return;
    if (goresan.cel) { doc = goresan.sebelum.doc; goresan = null; segar(); } else if (goresan.alat === 'pipet') goresan = null; else ruangKanvas.batal();
  }
  let goresanMulai = 0, goresanPena = false, penunjuk = null;
  kanvas.addEventListener('pointerdown', e => {
    if (!doc) return;
    if (e.pointerType === 'pen' && !adaPena) { adaPena = true; opsi(); }
    if (e.pointerType === 'touch') {
      const [, , X, Y] = posisi(e);
      jari.set(e.pointerId, [X, Y]); kanvas.setPointerCapture(e.pointerId);
      if (jari.size === 2 && !cubit) return mulaiCubit();
      if (cubit || jari.size > 1) return;
    }
    if (goresan || geserTampilan) return;
    goresanMulai = Date.now(); goresanPena = e.pointerType === 'pen'; penunjuk = e.pointerId;
    if (document.activeElement && document.activeElement !== document.body) document.activeElement.blur();
    kanvas.setPointerCapture(e.pointerId);
    if (putar) berhenti();
    kuas.batalRapi();
    const [x, y, sx, sy] = posisi(e);
    if (alat === 'rig' && e.button === 0 && !spasi && !pilihTumpu) return rig.turun(sx, sy, e);
    if (e.button === 1 || spasi) { geserTampilan = { sx, sy, ox, oy }; diatur = true; e.preventDefault(); return; }
    if (e.button !== 0 && e.button !== 2) return;
    if (pilihTumpu) {
      pilihTumpu = false;
      if (x >= 0 && y >= 0 && x < doc.width && y < doc.height) { ubahLapis(layer().id, { anchor: [x, y] }); mulai(null); } else gerakan();
      return;
    }
    // posisi piksel di pose yang bergerak bukan tempat aslinya, jadi kembali dulu ke pose asli
    if (lihatGerak && adaGerak() && alat !== 'pipet' && !e.altKey) { lihatGerak = false; tampilan(); return; }
    if (ruangKanvas.turun(e, x, y, sx, sy)) return;
    if (alat === 'pipet' || e.altKey) { goresan = { alat: 'pipet' }; pipet(x, y); return; }
    ikutTekanan(e);
    if (!bolehLukis()) return;
    if (alat === 'bahan' && e.button === 0) { goresan = { alat }; kuas.mulai(x, y, (sx - ox) / z, (sy - oy) / z, e.shiftKey); return; }
    mulaiGoresan(x, y, e.button === 2, e.shiftKey);
    goresan.mentah = [[(sx - ox) / z, (sy - oy) / z]];
  });
  kanvas.addEventListener('pointermove', e => {
    if (!doc) return;
    const [x, y, sx, sy] = posisi(e);
    if (jari.has(e.pointerId)) { jari.set(e.pointerId, [sx, sy]); if (cubit) return gerakCubit(); }
    if ((goresan || geserTampilan) && e.pointerId !== penunjuk) return;
    tikus = [x, y];
    $('posisi').textContent = x >= 0 && y >= 0 && x < doc.width && y < doc.height ? `${x}, ${y}` : '';
    if (geserTampilan) { ox = Math.round(geserTampilan.ox + sx - geserTampilan.sx); oy = Math.round(geserTampilan.oy + sy - geserTampilan.sy); return segar(); }
    if (rig.menarik()) return rig.gerak(sx, sy, e);
    if (ruangKanvas.gerak(e, x, y, sx, sy)) return;
    if (!goresan) return segar();
    if (goresan.alat === 'pipet') return pipet(x, y);
    for (const [a, b, c, d, t] of titikAntara(e)) {
      const halus = [(c - ox) / z, (d - oy) / z];
      if (kuas.menyapu()) { kuas.gerak(...halus); continue; }
      if (goresan.mentah) goresan.mentah.push(halus);
      ikutTekanan(t); gerakGoresan(a, b, e.shiftKey);
    }
    if (kuas.menyapu()) segar();
  });
  function lepas(e) {
    if (e && e.pointerType === 'touch') {
      jari.delete(e.pointerId);
      // sesudah mencubit, jari yang tersisa tidak ikut menggambar
      if (cubit) { if (!jari.size) cubit = null; return; }
    }
    if (e && (goresan || geserTampilan) && e.pointerId !== penunjuk) return;
    geserTampilan = null; rig.lepas();
    if (!goresan || ruangKanvas.lepas()) return;
    if (goresan.alat === 'pipet') { goresan = null; return; }
    if (kuas.menyapu()) return kuas.lepas();
    akhiriGoresan(); topeng = topengBulat(ukuran);
  }
  kanvas.addEventListener('pointerup', lepas);
  kanvas.addEventListener('pointercancel', lepas);
  kanvas.addEventListener('pointerleave', () => { tikus = null; $('posisi').textContent = ''; segar(); });
  kanvas.addEventListener('contextmenu', e => e.preventDefault());
  kanvas.addEventListener('wheel', e => { e.preventDefault(); if (doc) { const [, , x, y] = posisi(e); perbesar(-e.deltaY, x, y); } }, { passive: false });

  // ---- bilah alat dan pilihannya
  // pola bahan butuh tempat, jadi kuasnya punya ukuran sendiri
  let ukuranLain = 8;
  function aturAlat(a) { const lama = alat; alat = a; if ((a === 'bahan') !== (lama === 'bahan')) { const u = ukuran; aturUkuran(ukuranLain); ukuranLain = u; } ruangKanvas.alatBaru(a); if (doc && lama !== a && [lama, a].includes('rig')) { rig.panel(); garisWaktu(); } $('alat').querySelectorAll('button').forEach(b => b.setAttribute('aria-pressed', b.dataset.alat === a)); opsi(); segar(); }
  $('alat').replaceChildren(...ALAT.flatMap(([id, nama, tombol]) => {
    const b = tombolIkon(id, `${nama} (${tombol})\n${PETUNJUK[id]}`, () => aturAlat(id));
    b.dataset.alat = id;
    return ['garis', 'bayang', 'kanvas'].includes(id) ? [buat('i'), b] : [b];
  }));
  const saklar = (i, tip, nyala, klik) => tombolIkon(i, tip, klik, { tekan: nyala });
  function opsi() {
    const o = [], garis = () => o.length && o.push(buat('i'));
    if (alat === 'bahan') o.push(...kuas.pilihan(), buat('i'));
    if (['pensil', 'hapus', 'bayang', 'garis', 'bahan'].includes(alat)) {
      const s = buat('input', { type: 'range', min: 1, max: 16, value: ukuran, id: 'ukuran', oninput: () => { aturUkuran(Number(s.value)); $('ukuran').focus(); } });
      o.push(buat('label', {}, 'Ukuran', s, buat('output', { textContent: ukuran })));
    }
    if (['pensil', 'hapus'].includes(alat)) o.push(saklar('rapi', 'Garis rapi\nGoresan dihaluskan dan anak tangganya diratakan saat dilepas', kuas.garis.nyala(), () => { kuas.garis.tukar(); opsi(); }));
    if (['kotak', 'oval'].includes(alat)) o.push(saklar('isi', 'Terisi penuh', isi, () => { isi = !isi; opsi(); }));
    if (!doc) return;
    if (alat === 'rig') o.push(...rig.opsi());
    else if (alat === 'pilih' || alat === 'kanvas') o.push(...ruangKanvas.opsi());
    else if (alat === 'pipet') o.push(buat('span', { className: 'catat', textContent: 'Klik warna di gambar' }));
    else {
      garis();
      o.push(saklar('cerminX', 'Cermin kiri-kanan', cerminX, () => { cerminX = !cerminX; opsi(); segar(); }), saklar('cerminY', 'Cermin atas-bawah', cerminY, () => { cerminY = !cerminY; opsi(); segar(); }));
    }
    if (['pensil', 'hapus', 'bayang'].includes(alat) && (adaPena || tekanan)) o.push(saklar('tekanan', 'Tekanan pena mengatur tebal goresan\nPilih ukuran lebih dari 1 dulu', tekanan, () => { tekanan = !tekanan; opsi(); }));
    $('opsi').replaceChildren(...o.filter(Boolean));
  }
  function tampilan() {
    $('tampilan').replaceChildren(
      saklar('kisi', 'Garis antar piksel', kisi, () => { kisi = !kisi; tampilan(); segar(); }),
      saklar('ubin', 'Ulangi 3 x 3\nUntuk memeriksa sambungan tile', ubin, () => { ubin = !ubin; pasDulu = true; tampilan(); segar(); }),
      adaGerak() ? saklar('gerak', 'Lihat gerak\nTampilkan pose yang sudah bergerak di frame ini', lihatGerak, () => { lihatGerak = !lihatGerak; berhenti(); tampilan(); }) : '',
      buat('i'), tombolIkon('kurang', 'Perkecil (-)', () => perbesar(-1)),
      buat('button', { id: 'skala', label: 'Paskan ke layar', data: { tip: 'Paskan ke layar (0)' }, onclick: () => { pas(); segar(); } }),
      tombolIkon('tambah', 'Perbesar (+)', () => perbesar(1)));
    segar();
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
    const ada = doc.palette.includes(warna);
    $('aksiWarna').replaceChildren(
      tombolIkon('bayang', 'Buat gradasi\nTambah bayangan dan cahaya dari warna ini', () => masukPalet(gradasi(warna)), { id: 'gradasi', disabled: doc.strict }),
      ada ? tombolIkon('buang', 'Hapus dari palet', buangWarna, { disabled: doc.palette.length < 2 })
        : tombolIkon('tambah', 'Tambah ke palet', () => masukPalet([warna]), { disabled: doc.strict }));
    kuas.usul();
    $('ketat').checked = doc.strict;
    $('pakaiTepi').checked = !!doc.outline;
    $('warnaTepi').value = doc.outline || '#1d1b2a'; $('warnaTepi').disabled = !doc.outline;
    ruangWarna.pasang();
  }
  const masukPalet = l => {
    const p = [...doc.palette]; for (const h of l) if (!p.includes(h)) p.push(h);
    ubah({ palette: p.slice(0, 256), paletteFixed: true });
  };
  $('warna').oninput = e => pilihWarna(e.target.value);
  $('kode').onchange = e => { const v = e.target.value.trim().toLowerCase().replace(/^#?/, '#'); if (/^#[0-9a-f]{6}$/.test(v)) pilihWarna(v); else palet(); };
  const buangWarna = () => {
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
  const bersih = s => s.trim().replace(/[\s=#;]+/g, '_').slice(0, 40);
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
  function miniLapis(l) {
    const k = document.querySelector(`#lapisan [data-id="${l.id}"] canvas`), c = l.cels[frameCel(l)];
    if (!k) return;
    const x = k.getContext('2d');
    x.clearRect(0, 0, k.width, k.height);
    if (c) x.putImageData(new ImageData(new Uint8ClampedArray(c), doc.width, doc.height), 0, 0);
  }
  const ukuranMini = s => { const m = s / Math.max(doc.width, doc.height); return `width:${doc.width * m}px;height:${doc.height * m}px`; };
  function lapisan() {
    $('lapisan').replaceChildren(...[...doc.layers].reverse().map(l => {
      const nama = buat('span', { textContent: l.name });
      const b = buat('button', { className: 'pilihLapis', onclick: () => { if (aktif !== l.id) { aktif = l.id; pilihTumpu = false; apung = null; pita(); tandaiLapis(); segar(); } } },
        buat('span', { className: 'mini' }, buat('canvas', { width: doc.width, height: doc.height, style: ukuranMini(26) })), nama, l.render ? buat('small', {}, ikon('object'), '3D') : l.hand ? null : buat('small', { textContent: 'resep' }));
      b.ondblclick = () => {
        const i = buat('input', { value: l.name, label: 'Nama layer' });
        let batal = false;
        i.onblur = () => { const n = namaUnik(i.value, doc.layers.filter(x => x.id !== l.id)); if (!batal && n !== l.name) ubahLapis(l.id, { name: n }); else lapisan(); };
        i.onkeydown = e => { if (e.key === 'Enter') i.blur(); if (e.key === 'Escape') { batal = true; i.blur(); } };
        b.replaceWith(i); i.focus(); i.select();
      };
      return buat('li', { data: { id: l.id } }, b, tombolIkon(l.visible ? 'tampak' : 'sembunyi', l.visible ? 'Sembunyikan' : 'Tampilkan', () => ubahLapis(l.id, { visible: !l.visible })));
    }));
    doc.layers.forEach(miniLapis);
    tandaiLapis();
  }
  function tandaiLapis() {
    const l = layer(), i = indeks(), n = doc.layers.length;
    $('lapisan').querySelectorAll('li').forEach(b => b.classList.toggle('on', Number(b.dataset.id) === l.id));
    $('aksiLapis').replaceChildren(
      tombolIkon('turun', 'Turunkan layer', aksiLapis.turun, { disabled: i === 0 }), tombolIkon('naik', 'Naikkan layer', aksiLapis.naik, { disabled: i === n - 1 }),
      tombolIkon('salin', 'Gandakan layer', aksiLapis.salin, { disabled: n >= 16 }), tombolIkon('buang', 'Hapus layer', aksiLapis.buang, { disabled: n < 2 }),
      tombolIkon('tambah', 'Layer baru', aksiLapis.tambah, { disabled: n >= 16 }));
    $('pekat').value = Math.round(l.opacity * 100); $('nilaiPekat').textContent = Math.round(l.opacity * 100) + '%';
    $('campur').value = l.blend;
    $('pekat').disabled = $('campur').disabled = doc.strict;
    tautan.panel($('taut'), l);
    if (alat === 'rig') rig.panel();
    gerakan(); kuas.panel();
  }
  let menggeser = false;
  $('pekat').oninput = e => { ubahLapis(layer().id, { opacity: e.target.value / 100 }, !menggeser); menggeser = true; };
  $('pekat').onchange = () => { menggeser = false; };
  $('campur').onchange = e => ubahLapis(layer().id, { blend: e.target.value });

  // ---- gerak layer
  const celSama = (a, b) => a === b || (!!a && !!b && a.length === b.length && a.every((v, i) => v === b[i]));
  const tiapLukisan = (d, kerja) => ({ ...d, layers: d.layers.map(l => { const a = l.hand ? rentangCel(d, l) : []; return a.length ? { ...l, cels: kerja(l.cels, a) } : l; }) });
  /// tiap frame memegang lukisannya sendiri, supaya aman sebelum frame atau geraknya diubah
  const lebarkan = d => tiapLukisan(d, (cels, a) => cels.map((_, i) => cels[sumberCel(a, cels, i)]));
  /// kebalikannya: lukisan yang sama cukup disimpan sekali. Gerak tanpa frame atau tag dibuang
  function rapikan(d) {
    const layers = d.layers.map(l => {
      if (!l.move) return l;
      const sisa = d.ms.length > 1 ? bacaGerak(l.move).filter(g => !g.tag || d.tags.some(t => t.name === g.tag)) : [];
      return { ...l, move: tulisGerak(sisa), anchor: sisa.some(g => GERAK[g.ke].tumpu) ? l.anchor : null };
    });
    return tiapLukisan({ ...d, layers, anims: rapikanAnims(d) }, (lama, a) => {
      const cels = [...lama];
      for (let i = cels.length - 1; i >= 0; i--) {
        const c = cels[i];
        cels[i] = null;
        if (!celSama(c, cels[sumberCel(a, cels, i)])) cels[i] = c;
      }
      return cels;
    });
  }
  /// satu frame jadi n frame yang sama, termasuk bentuk dari resep
  function perbanyak(d, n, ms) {
    const isi = a => a && Array(n).fill(a[0]);
    return { ...d, ms: Array(n).fill(ms), frameMap: isi(d.frameMap), outlineCels: isi(d.outlineCels), outlineStill: isi(d.outlineStill), layers: d.layers.map(l => ({ ...l, cels: isi(l.cels) })) };
  }
  const muatFrame = n => doc.layers.length * n * doc.width * doc.height <= 8388608;
  function aturGerak(l, daftar) {
    let d = lebarkan(doc);
    if (d.ms.length < 2 && daftar.length) {
      if (!muatFrame(8)) return pita('Gambar ini terlalu besar untuk ditambah frame.', ['Tutup', () => pita()]);
      d = perbanyak(d, 8, 120);
    }
    berhenti();
    ubah(rapikan({ ...d, layers: d.layers.map(x => x.id === l.id ? { ...x, move: tulisGerak(daftar) } : x) }));
    if (daftar.length) putarGerak(daftar[daftar.length - 1]);
  }
  const putarGerak = g => mulai((g && g.tag && doc.tags.find(t => t.name === g.tag)) || null);
  /// gambar satu frame langsung jadi animasi: geraknya ditebak dari letak gambar dan nama layer
  function hidupkan() {
    const { width: w, height: h } = doc, cels = celTampil(doc, 0, true);
    const kotak = cels.map((c, i) => c && doc.layers[i].visible ? badan([c], w, h).kotak() : null);
    const latar = kotak.map(k => !!k && k[2] - k[0] + 1 >= w && k[3] - k[1] + 1 >= h), isi = kotak.filter((k, i) => k && !latar[i]);
    if (!isi.length) return pita('Gambar sesuatu dulu, baru dihidupkan. Latar yang memenuhi kanvas dibiarkan diam.', ['Tutup', () => pita()]);
    const dasar = Math.max(...isi.map(k => k[3])), tinggi = dasar - Math.min(...isi.map(k => k[1])) + 1;
    const utama = (h - 1 - dasar) * 6 >= h ? 'float,2' : tinggi >= 48 ? 'breathe,2' : 'breathe,1';
    let rinci = false;
    const gerak = doc.layers.map((l, i) => {
      if (latar[i]) return null;
      const ada = p => p.test(l.name) && (rinci = true);
      if (ada(/rumput|daun|bunga|pohon|grass|leaf|flower|tree|plant/i)) return 'sway,2';
      if (ada(/mata|eye/i)) return 'blink,1;' + utama;
      return ada(/jubah|bendera|kain|cape|flag|cloth/i) ? 'wave,1;' + utama : utama;
    });
    const n = rinci && muatFrame(8) ? 8 : 4;
    if (!muatFrame(n)) return pita('Gambar ini terlalu besar untuk ditambah frame.', ['Tutup', () => pita()]);
    const d = perbanyak(doc, n, n === 8 ? 130 : 200);
    ubah(rapikan({ ...d, layers: d.layers.map((l, i) => ({ ...l, move: gerak[i] })) }));
    mulai(null);
  }
  function gerakan() {
    const l = layer(), daftar = bacaGerak(l.move), tempat = $('gerak'), tags = doc.tags.filter(t => t.to > t.from && !t.name.includes(';'));
    const ganti = (i, baru) => aturGerak(l, baru ? daftar.map((g, j) => j === i ? { ...g, ...baru } : g) : daftar.filter((_, j) => j !== i));
    const dipakai = (ke, tag, i) => daftar.some((g, j) => j !== i && g.ke === ke && g.tag === tag);
    const pilihan = (i, g) => {
      const s = buat('select', { label: 'Gerak layer', onchange: () => {
        const ke = Number(s.value);
        if (ke < 0) ganti(i, null); else if (g) ganti(i, { ke, kuat: GERAK[ke].kuat }); else aturGerak(l, [...daftar, { ke, kuat: GERAK[ke].kuat, tunda: 0, tag: null }]);
      } }, buat('option', { value: -1, textContent: g || !i ? 'Diam' : 'Pilih gerak tambahan' }),
      ...GERAK.map((x, ke) => buat('option', { value: ke, textContent: x.nama, disabled: dipakai(ke, g ? g.tag : null, i) })));
      s.value = g ? g.ke : -1;
      return s;
    };
    /// selama digeser hanya gambarnya yang dihitung ulang, supaya penggesernya tidak hilang dari jari
    const geser = (i, nama, kunci, min, max) => {
      const o = buat('span', { textContent: daftar[i][kunci] }), id = `gerak_${kunci}_${i}`;
      let mulaiGeser = true;
      const r = buat('input', { type: 'range', id, min, max, value: daftar[i][kunci] });
      r.oninput = () => {
        if (mulaiGeser) { catat(); mulaiGeser = false; }
        daftar[i] = { ...daftar[i], [kunci]: Number(r.value) }; o.textContent = r.value;
        doc = { ...doc, layers: doc.layers.map(x => x.id === l.id ? { ...x, move: tulisGerak(daftar) } : x) };
        berubah(); if (!putar) putarGerak(daftar[i]);
      };
      r.onchange = () => { mulaiGeser = true; };
      return [buat('label', { htmlFor: id, textContent: nama }), r, o];
    };
    const n = doc.ms.length, isi = [];
    daftar.forEach((g, i) => {
      const x = GERAK[g.ke], baris = buat('div', { className: 'sifat' }, buat('label', { textContent: 'Gerak' }), pilihan(i, g),
        ...geser(i, x.satuan || 'Kekuatan', 'kuat', 1, Math.max(x.maks, g.kuat)), ...geser(i, 'Terlambat', 'tunda', 0, Math.max(1, n - 1, g.tunda)));
      if (tags.length || g.tag) {
        const s = buat('select', { label: 'Bergerak di animasi', onchange: () => ganti(i, { tag: s.value || null }) }, buat('option', { value: '', textContent: 'Semua frame', disabled: dipakai(g.ke, null, i) }),
          ...tags.map(t => buat('option', { value: t.name, textContent: t.name, disabled: dipakai(g.ke, t.name, i) })));
        s.value = g.tag || '';
        baris.append(buat('label', { textContent: 'Saat' }), s);
      }
      isi.push(baris);
    });
    if (!daftar.length || tambahGerak === l.id) isi.push(buat('div', { className: 'sifat' }, buat('label', { textContent: 'Gerak' }), pilihan(daftar.length, null)));
    tambahGerak = 0;
    if (daftar.length) {
      const bertumpu = daftar.some(g => GERAK[g.ke].tumpu);
      isi.push(buat('div', { className: 'aksiGerak' },
        bertumpu ? buat('button', { className: 'btn', tekan: pilihTumpu, textContent: pilihTumpu ? 'Klik di gambar' : 'Atur titik tumpu', onclick: () => { berhenti(); pilihTumpu = !pilihTumpu; gerakan(); } }) : null,
        bertumpu && l.anchor ? buat('button', { className: 'btn', textContent: 'Otomatis', onclick: () => { pilihTumpu = false; ubahLapis(l.id, { anchor: null }); } }) : null,
        daftar.length < 4 ? buat('button', { className: 'btn', textContent: 'Tambah gerak', onclick: () => { tambahGerak = l.id; gerakan(); } }) : null));
      if (l.hand && l.cels.filter(c => !celKosong(c)).length === 1) isi.push(buat('p', { textContent: 'Cukup satu lukisan. Melukis di frame mana pun mengubah semuanya.' }));
    }
    if (n < 2) isi.push(buat('button', { className: 'btn', id: 'hidupkan', textContent: 'Hidupkan gambar', onclick: hidupkan }), buat('p', { textContent: 'Menambah frame dan gerak yang cocok. Gambarnya tidak berubah.' }));
    tempat.replaceChildren(...isi);
  }

  // ---- garis waktu
  function susunFrame(fungsi, tags, ke) {
    catat();
    f = ke;
    const d = lebarkan(doc);
    ubah(rapikan({ ...d, ms: fungsi(d.ms, 100), frameMap: fungsi(d.frameMap, null), tags: tags || d.tags, anims: geserAnims(d, tags || d.tags, fungsi(d.ms.map((_, i) => i), null)),
      outlineCels: d.outlineCels && fungsi(d.outlineCels, null), outlineStill: d.outlineStill && fungsi(d.outlineStill, null), layers: d.layers.map(l => ({ ...l, cels: fungsi(l.cels, null) })) }), false);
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
  function keFrame(i) { f = (i + doc.ms.length) % doc.ms.length; garisWaktu(); if (alat === 'rig') rig.panel(); if (['rig', 'pilih'].includes(alat)) opsi(); doc.layers.forEach(miniLapis); segar(); }
  function gambarMini(i) {
    const k = $('frame').children[i] && $('frame').children[i].querySelector('canvas');
    if (!k) return;
    const x = k.getContext('2d');
    x.clearRect(0, 0, k.width, k.height); x.drawImage(rata(i, null, false).kanvas, 0, 0);
    if (i === f) miniLapis(layer());
  }
  const gambarPutar = () => {
    $('putar').replaceChildren(ikon(putar ? 'jeda' : 'putar'));
    $('putar').setAttribute('aria-label', putar ? 'Jeda' : 'Putar'); $('putar').dataset.tip = (putar ? 'Jeda' : 'Putar') + ' (Enter)';
  };
  function garisWaktu() {
    const n = doc.ms.length;
    $('waktu').classList.toggle('satu', n < 2);
    gambarPutar();
    const gulir = $('frame').scrollLeft;
    $('frame').replaceChildren(...doc.ms.map((_, i) => buat('button', { className: i === f ? 'on' : '', label: `Frame ${i + 1}`, tekan: i === f, onclick: () => { berhenti(); keFrame(i); } },
      buat('span', { className: 'mini' }, buat('canvas', { width: doc.width, height: doc.height, style: ukuranMini(42) })), String(i + 1))));
    $('frame').scrollLeft = gulir;
    // yang sudah terhitung langsung tampil; sisanya menyusul kalau mulai terasa lama
    const sejak = performance.now();
    miniNanti(doc.ms.map((_, i) => i).filter(i => performance.now() - sejak > 12 || gambarMini(i)));
    $('aksiFrame').replaceChildren(
      tombolIkon('tambah', n < 2 ? 'Mulai animasi\nTambah frame kosong' : 'Frame kosong', () => aksiFrame.tambah(false), { disabled: n >= 32 }),
      tombolIkon('salin', 'Gandakan frame', () => aksiFrame.tambah(true), { disabled: n >= 32 }),
      ...(n < 2 ? [buat('span', { className: 'lama', textContent: 'Tambah frame untuk membuat animasi', style: 'align-self:center;margin-left:6px' })] : [
        tombolIkon('kiri', 'Geser frame ke kiri', () => aksiFrame.geser(-1), { disabled: f === 0 }), tombolIkon('kanan', 'Geser frame ke kanan', () => aksiFrame.geser(1), { disabled: f === n - 1 }),
        tombolIkon('buang', 'Hapus frame', aksiFrame.buang),
        saklar('bawang', 'Bayangan frame\nTampilkan frame sebelum dan sesudahnya', bawang, () => { bawang = !bawang; garisWaktu(); segar(); })]));
    $('lama').value = doc.ms[f];
    $('tag').replaceChildren(...doc.tags.map((t, i) => buat('button', { className: 'btn', data: { tip: 'Klik untuk memutar\nKlik dua kali untuk mengubah' }, onclick: () => mulai(t), ondblclick: () => dialogTag(i) }, t.name, buat('small', { textContent: `${t.from + 1}-${t.to + 1}` }))),
      tombolIkon('tambah', 'Beri nama animasi', () => dialogTag(-1)));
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
    tik(); gambarPutar();
  }
  function dialogTag(i) {
    berhenti();
    const t = doc.tags[i] || { name: '', from: 0, to: doc.ms.length - 1, direction: 'forward' }, d = $('dialogTag'), q = d.querySelector('form').elements;
    q.nama.value = t.name; q.dari.value = t.from + 1; q.sampai.value = t.to + 1; q.arah.value = t.direction;
    q.dari.max = q.sampai.max = doc.ms.length;
    $('buangTag').hidden = i < 0;
    $('buangTag').onclick = () => { d.close(); ubah(rapikan({ ...lebarkan(doc), tags: doc.tags.filter((_, j) => j !== i), layers: lebarkan(doc).layers.map(l => ({ ...l, render: tagCetak(l.render, t.name, null) })) })); };
    d.querySelector('form').onsubmit = e => {
      e.preventDefault();
      const dari = Number(q.dari.value) - 1, sampai = Number(q.sampai.value) - 1, lain = doc.tags.filter((_, j) => j !== i);
      q.sampai.setCustomValidity(sampai < dari ? 'Harus sama atau sesudah frame awal' : '');
      if (!e.target.reportValidity()) return;
      const b = { name: namaUnik(q.nama.value, lain), from: dari, to: sampai, direction: q.arah.value };
      const s = lebarkan({ ...doc, anims: (doc.anims || []).map(a => i >= 0 && a.tag === t.name ? { ...a, tag: b.name } : a) }), ganti = l => i < 0 || !l.move ? l : { ...l, move: tulisGerak(bacaGerak(l.move).map(g => g.tag === t.name ? { ...g, tag: b.name } : g)) };
      d.close(); ubah(rapikan({ ...s, layers: s.layers.map(ganti).map(l => i < 0 ? l : { ...l, render: tagCetak(l.render, t.name, b.name) }), tags: i < 0 ? [...doc.tags, b] : doc.tags.map((x, j) => j === i ? b : x) }));
    };
    q.sampai.oninput = q.dari.oninput = () => q.sampai.setCustomValidity('');
    d.showModal();
  }

  function panel() { rig.panel(); if (!putar) garisWaktu(); palet(); lapisan(); opsi(); tampilan(); $('ukuranGambar').textContent = `${doc.width} x ${doc.height}`; }

  // ---- tombol keyboard
  const sibuk = e => !doc || !pakai.terlihat() || e.target.closest('input,textarea,select,dialog') || document.querySelector('dialog[open]');
  addEventListener('keydown', e => {
    if (sibuk(e)) return;
    const k = e.key.toLowerCase();
    let pakaiTombol = true;
    if (alat === 'rig' && !e.ctrlKey && !e.metaKey && !e.altKey && rig.tombol(k)) return e.preventDefault();
    if (ruangKanvas.tombol(e, k)) return e.preventDefault();
    if (e.ctrlKey || e.metaKey) {
      if (k === 'z') e.shiftKey ? redo() : undo();
      else if (k === 'y') redo();
      else if (k === 's') simpan();
      else pakaiTombol = false;
    } else if (e.altKey) pakaiTombol = false;
    else if (k === ' ') { if (e.target.closest('button')) pakaiTombol = false; else spasi = true; }
    else if (k === 'escape') { pilihTumpu = false; gerakan(); pilih = null; apung = null; opsi(); segar(); }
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
  $('rapikan').onclick = () => kuas.rapikanLukisan();

  // ---- pintu untuk kanvas.js dan warna.js
  const pintu = {
    pakai, kanvas, catat, ubah, berubah, pita, segar, opsi, palet, layer, frameCel, bolehLukis, aturAlat, bungkus, titikAntara,
    potret, rata, tetapSama, mini: miniTerkait, kabar: t => pakai.kabar(t),
    pilihLapis(id) { aktif = id; pilihTumpu = false; tandaiLapis(); },
    geserTampilan(x, y) { ox += x * z; oy += y * z; if (!diatur) pasDulu = true; },
    /// ganti seluruh dokumen sebagai satu langkah; catatan undo sudah dibuat pemanggil
    pakaiDoc(d) { doc = d; titikAkhir = null; ubah({}, false); },
    get doc() { return doc; }, set doc(d) { doc = d; }, get f() { return f; }, get alat() { return alat; }, get putar() { return putar; },
    get pilih() { return pilih; }, set pilih(p) { pilih = p; }, get apung() { return apung; }, set apung(a) { apung = a; },
    get goresan() { return goresan; }, set goresan(g) { goresan = g; }, get warna() { return warna; }, set warna(h) { warna = h; },
    get z() { return z; }, get ox() { return ox; }, get oy() { return oy; }, get tirus() { return tirus; },
  };
  const ruangKanvas = RuangKanvas(pintu), ruangWarna = RuangWarna(pintu, ruangKanvas);
  aturAlat('pensil');

  return {
    buka, baru, muatUlang, undo, redo, simpan,
    nama: () => doc && doc.name,
    gantiTema() { papanCatur = null; if (doc) kuas.panel(); segar(); },
    tutup() { rig.tutup(); kuas.lupa(); clearTimeout(tunda); clearTimeout(tundaPeriksa); sorot = null; clearTimeout(putar); putar = 0; ruangKanvas.ulang(); ruangWarna.ulang(); pilih = null; apung = null; doc = null; kotor = false; konflik = false; },
  };
}
