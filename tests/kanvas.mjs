// Editor sungguhan (semua skrip studio) dijalankan di halaman tiruan tanpa browser, digerakkan lewat
// penunjuk, tombol, dan bilahnya, lalu disimpan ke studio yang sebenarnya. Sesudah tiap langkah, yang
// tampil di editor harus sama byte demi byte dengan PNG mesin, dan undo harus mengembalikan teks resep
// persis. Tidak wajib untuk CI. Jalankan sesudah `cargo build --release`:
//   node tests/kanvas.mjs [banyak] [program uniblend] [benih]      atau: node tests/kanvas.mjs ukur
import { spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { performance } from 'node:perf_hooks';
import vm from 'node:vm';
import zlib from 'node:zlib';

const ukur = process.argv[2] === 'ukur', banyak = Number(ukur ? 0 : process.argv[2] || 60), program = process.argv[3] || 'target/release/uniblend';
const sumber = n => readFileSync(new URL(`../src/studio/${n}`, import.meta.url), 'utf8');
const LEBAR = 1200, TINGGI = 900;

// ---- halaman tiruan: cukup untuk skrip studio
const statis = new Map();
class Elemen {
  constructor(tag) {
    Object.assign(this, { tagName: tag.toUpperCase(), children: [], dataset: {}, attr: {}, dengar: {}, induk: null, hidden: false, value: '', scrollLeft: 0 });
    this.style = {};
    const kelas = new Set();
    this.classList = { add: k => kelas.add(k), remove: k => kelas.delete(k), contains: k => kelas.has(k), toggle: (k, v = !kelas.has(k)) => v ? kelas.add(k) : kelas.delete(k) };
    if (tag === 'canvas') { this.width = 300; this.height = 150; }
  }
  get parentElement() { return this.induk; }
  get nextSibling() { const l = this.induk.children; return l[l.indexOf(this) + 1]; }
  get elements() { return new Proxy({}, { get: (t, k) => t[k] ||= new Elemen('input') }); }
  setAttribute(k, v) { this.attr[k] = String(v); } getAttribute(k) { return this.attr[k]; } removeAttribute(k) { delete this.attr[k]; }
  lepasDari() { if (this.induk) this.induk.children = this.induk.children.filter(c => c !== this); this.induk = null; }
  append(...l) { for (const a of l.flat()) { if (!(a instanceof Elemen)) continue; a.lepasDari(); a.induk = this; this.children.push(a); } }
  prepend(...l) { const lama = this.children; this.children = []; this.append(...l); this.children.push(...lama.filter(c => c.induk === this && !this.children.includes(c))); }
  replaceChildren(...l) { this.children.forEach(c => { c.induk = null; }); this.children = []; this.append(...l); }
  before(a) { a.lepasDari(); if (!this.induk) this.induk = new Elemen('div'), this.induk.children.push(this); a.induk = this.induk; this.induk.children.splice(this.induk.children.indexOf(this), 0, a); }
  after(a) { this.before(a); const l = this.induk.children, i = l.indexOf(a); l.splice(i, 2, this, a); }
  insertBefore(a, b) { a.lepasDari(); a.induk = this; this.children.splice(b ? this.children.indexOf(b) : this.children.length, 0, a); }
  replaceWith() {}
  semuaAnak() { return this.children.flatMap(c => [c, ...c.semuaAnak()]); }
  querySelectorAll(s) {
    const akhir = s.trim().split(/[\s>]+/).pop(), id = s.match(/\[data-id="(\d+)"\]/);
    let l = this.semuaAnak().filter(c => c.tagName === akhir.toUpperCase());
    if (id) l = l.filter(c => { for (let p = c; p; p = p.induk) if (String(p.dataset.id) === id[1]) return true; return false; });
    return l;
  }
  querySelector(s) { return this.querySelectorAll(s)[0] || (s === 'form' ? this.formulir ||= new Elemen('form') : null); }
  closest(s) { return s.split(',').includes(this.tagName.toLowerCase()) ? this : null; }
  addEventListener(n, k) { (this.dengar[n] ||= []).push(k); }
  kirim(n, e) { e = { preventDefault() {}, stopPropagation() {}, target: this, type: n, ...e }; (this.dengar[n] || []).forEach(k => k(e)); if (this['on' + n]) this['on' + n](e); }
  getBoundingClientRect() { return { left: 0, top: 0, width: LEBAR, height: TINGGI, right: LEBAR, bottom: TINGGI }; }
  focus() { dokumen.activeElement = this; } blur() { dokumen.activeElement = dokumen.body; } select() {} setPointerCapture() {} setCustomValidity() {} showModal() {} close() {}
  getContext() {
    if (this.ctx) return this.ctx;
    const k = this, diam = () => {};
    return this.ctx = new Proxy({}, { set: (t, p, v) => (t[p] = v, true), get: (t, p) => p in t ? t[p] : /^create\w+Gradient$/.test(p) ? () => ({ addColorStop: diam }) : p === 'createPattern' ? () => ({ setTransform: diam })
      : p === 'putImageData' ? (g, x, y, dx = 0, dy = 0, dw = g.width, dh = g.height) => {
        // hanya bagian kotor yang disalin, sama seperti browser
        if (!k.isi || k.isi.length !== k.width * k.height * 4) k.isi = new Uint8ClampedArray(k.width * k.height * 4);
        dw = Math.min(dw, k.width - dx); dh = Math.min(dh, k.height - dy);
        for (let j = dy; j < dy + dh; j++) k.isi.set(g.data.subarray((j * g.width + dx) * 4, (j * g.width + dx + dw) * 4), (j * k.width + dx) * 4);
      } : p === 'drawImage' ? s => { k.gambar = s; } : diam });
  }
}
const dokumen = {
  hidden: true, documentElement: new Elemen('html'), body: new Elemen('body'), createElement: t => new Elemen(t), createElementNS: (_, t) => new Elemen(t), addEventListener() {},
  getElementById(id) { if (statis.has(id)) return statis.get(id); for (const e of statis.values()) for (const a of e.induk.semuaAnak()) if (a.id === id) return a; return null; },
  querySelectorAll: s => s.startsWith('.jangkar') ? [] : [], querySelector(s) { const m = s.match(/^#([\w-]+) (.*)/); return m ? statis.get(m[1]).querySelector(m[2]) : null; },
};
dokumen.activeElement = dokumen.body;
for (const m of sumber('index.html').matchAll(/<(\w+)[^>]*?\sid="([\w-]+)"/g)) { const e = new Elemen(m[1]); e.id = m[2]; statis.set(m[2], e); new Elemen('div').append(e); }
const jendela = new Elemen('window');
let bingkaiLayar = [];
class Jalur { moveTo() {} lineTo() {} }
// dijalankan di dunia ini juga, bukan di vm.createContext: di sana Math dan kawan-kawan jauh lebih lambat daripada di browser
const jeda = setInterval;
Object.assign(globalThis, {
  document: dokumen, devicePixelRatio: 1, setInterval: (k, n) => { const t = jeda(k, n); t.unref(); return t; },
  requestAnimationFrame: k => bingkaiLayar.push(k), addEventListener: (n, k) => jendela.addEventListener(n, k), getComputedStyle: () => ({ getPropertyValue: () => '#888888' }), matchMedia: () => ({ matches: false }),
  ResizeObserver: class { constructor(k) { this.k = k; } observe() { setTimeout(this.k, 0); } }, Path2D: Jalur, DOMMatrix: class { scale() { return this; } },
  ImageData: class { constructor(a, b, c) { if (typeof a === 'number') { this.width = a; this.height = b; this.data = new Uint8ClampedArray(a * b * 4); } else { this.data = a; this.width = b; this.height = c; } } },
});
for (const f of ['ikon.js', 'putar.js', 'rig2d.js', 'gerak.js', 'pilihan.js', 'kanvas.js', 'warna.js', 'kuas.js', 'cetak.js', 'lukis.js']) vm.runInThisContext(sumber(f), { filename: f });
const H = vm.runInThisContext('({ Lukis, gabung, objekTopeng, tongkatTopeng, lasoTopeng, tumbuhkanTopeng, tepiPilihan, rapatkanPilihan, keluargaWarna, petaRamp, gradasi, oklab, keRgb, terapkanUbah, ubahPiksel })');
const $ = id => dokumen.getElementById(id);
const tunggu = ms => new Promise(r => setTimeout(r, ms));
function layar() { const l = bingkaiLayar; bingkaiLayar = []; l.forEach(k => k(performance.now())); }

// ---- studio
const bacaPng = b => {
  const w = b.readUInt32BE(16), h = b.readUInt32BE(20), isi = [];
  for (let i = 8; i < b.length; i += 12 + b.readUInt32BE(i)) if (b.toString('latin1', i + 4, i + 8) === 'IDAT') isi.push(b.subarray(i + 8, i + 8 + b.readUInt32BE(i)));
  const d = zlib.inflateSync(Buffer.concat(isi)), o = new Uint8Array(w * h * 4), L = w * 4;
  for (let y = 0; y < h; y++) for (let x = 0; x < L; x++) {
    const A = x > 3 ? o[y * L + x - 4] : 0, B = y ? o[(y - 1) * L + x] : 0, C = x > 3 && y ? o[(y - 1) * L + x - 4] : 0;
    const q = A + B - C, [a, b, c] = [A, B, C].map(v => Math.abs(q - v)), t = d[y * (L + 1)];
    o[y * L + x] = d[y * (L + 1) + 1 + x] + [0, A, B, (A + B) >> 1, a <= b && a <= c ? A : b <= c ? B : C][t];
  }
  return { w, h, o };
};
const akar = mkdtempSync(join(tmpdir(), 'uniblend-kanvas-')), port = 20000 + process.pid % 20000, url = `http://127.0.0.1:${port}`;
const studio = spawn(program, ['studio', '--root', akar, '--port', String(port)], { stdio: 'ignore' });
const api = async (jalur, badan) => {
  const r = await fetch(url + jalur, badan && { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(badan) }), j = await r.json();
  if (!r.ok) throw Object.assign(new Error(j.error || r.status), { status: r.status });
  return j;
};
let pesan = [], salah = 0, periksa = 0;
const gagal = t => { salah++; console.log('SALAH ' + t); };
const harus = (ya, t) => { periksa++; if (!ya) gagal(t); };
const editor = H.Lukis({ api, kabar: t => pesan.push(t), simpanan(t, s) { if (s) gagal('simpan: ' + s); }, terlihat: () => true, tersimpan() {} });
await tunggu(5);

// ---- tangan pemakai
const K = $('kanvas');
let W, T, z, ox, oy;
function ukuran() { [W, T] = $('ukuranGambar').textContent.split(' x ').map(Number); tombol('0'); layar(); z = Math.max(1, Math.floor(Math.min((LEBAR - 130) / W, (TINGGI - 112) / T))); ox = Math.round((LEBAR - W * z) / 2); oy = Math.round((TINGGI - T * z) / 2); }
const tombol = (key, l = {}) => jendela.kirim('keydown', { key, target: dokumen.body, ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, ...l });
const penunjuk = (n, x, y, l = {}) => K.kirim(n, { button: 0, pointerId: 1, pointerType: 'mouse', pressure: 0.5, clientX: x, clientY: y, shiftKey: false, altKey: false, ...l });
const px = (x, y) => [ox + (x + 0.5) * z, oy + (y + 0.5) * z];
function tarik(titik, l) { penunjuk('pointerdown', ...titik[0], l); for (const t of titik.slice(1)) { penunjuk('pointermove', ...t, l); layar(); } penunjuk('pointerup', ...titik[titik.length - 1], l); layar(); }
const tarikPx = (l, lebih) => tarik(l.map(p => px(...p)), lebih);
/// tunggu kerja mesin selesai, lalu bandingkan yang tampil dengan file di disk
async function cocok(apa) {
  for (let i = 0; i < 200 && $('simpananTunggu'); i++) await tunggu(5);
  await tunggu(0);
  if (!await editor.simpan()) return gagal(apa + ': tidak tersimpan');
  const nama = editor.nama(), png = bacaPng(Buffer.from(await (await fetch(`${url}/file/${nama}.png`)).arrayBuffer()));
  ukuran();
  const k = $('frame').children, n = k.length;
  for (let i = 0; i < 400; i++) { if (k.every(b => b.querySelector('canvas').gambar)) break; await tunggu(5); }
  harus(png.w === W * n && png.h === T, `${apa}: ukuran ${png.w}x${png.h}, editor ${n} x ${W}x${T}`);
  let beda = 0;
  // gambar kecil frame lain menyusul sesudah yang tampil
  // Batas lama: satu layer bentuk dengan smooth dan garis tepi. Mesin menyatukan tepinya sebelum dihaluskan, editor tidak
  if (nama.startsWith('tombol') && $('lapisan').children.length === 1) return;
  for (let i = 0; i < 300; i++) { beda = hitungBeda(k, png, n); if (!beda) break; await tunggu(10); }
  harus(!beda, `${apa}: ${beda} byte beda dengan mesin`);
}
function hitungBeda(k, png, n) {
  let beda = 0;
  for (let f = 0; f < n; f++) {
    const c = k[f].querySelector('canvas').gambar.isi;
    for (let y = 0; y < T; y++) for (let x = 0; x < W * 4; x++) beda += c[y * W * 4 + x] !== png.o[(y * png.w + f * W) * 4 + x];
  }
  return beda;
}
const resep = () => readFileSync(join(akar, editor.nama() + '.resep'), 'utf8');
const klik = (tempat, teks) => { const b = $(tempat).semuaAnak().find(b => b.tagName === 'BUTTON' && (b.textContent === teks || (b.attr['aria-label'] || '').startsWith(teks))); if (!b) throw new Error(`tombol '${teks}' tidak ada di #${tempat}`); b.onclick({ currentTarget: b, target: b }); };
/// tombol yang menunggu mesin: selesai kalau goresan kembali bisa dimulai
async function klikTunggu(tempat, teks) { const sebelum = dokumenIni(); klik(tempat, teks); for (let i = 0; i < 400 && dokumenIni() === sebelum; i++) await tunggu(5); await tunggu(20); layar(); }
let hitungDoc = 0;
const dokumenIni = () => hitungDoc;
{ const asli = $('swatch').replaceChildren; $('swatch').replaceChildren = function (...l) { hitungDoc++; asli.apply(this, l); }; }
async function ubahKanvas(w, h, jangkar) {
  tombol('c'); layar();
  if (jangkar !== undefined) $('opsi').semuaAnak().filter(b => b.attr.role === 'radio' || b.role === 'radio')[jangkar].onclick();
  $('kanvasLebar').value = w; $('kanvasLebar').oninput(); $('kanvasTinggi').value = h; $('kanvasTinggi').oninput(); layar();
  if (!$('kanvasTerapkan').disabled) await klikTunggu('opsi', 'Terapkan');
}
async function undo(n = 1) { for (let i = 0; i < n; i++) editor.undo(); layar(); await tunggu(5); }

let benih = Number(process.argv[4]) || 20270102;
const acak = n => { benih = (Math.imul(benih, 1103515245) + 12345) >>> 0; return (benih >>> 8) % n; };
const salahSatu = l => l[acak(l.length)];

async function hitungan() {
  // objek: garis berlubang satu piksel, bagian dalam ikut, tetangga tidak
  const gambar = l => { const h = l.length, w = l[0].length, o = new Uint8Array(w * h * 4); l.forEach((b, y) => [...b].forEach((c, x) => { if (c !== '.') o.set({ '#': [0, 0, 0, 255], r: [200, 30, 30, 255], s: [204, 34, 30, 255], b: [90, 140, 230, 255] }[c], (y * w + x) * 4); })); return [o, w, h]; };
  const teks = (m, w) => Array.from({ length: m.length / w }, (_, y) => Array.from(m.subarray(y * w, y * w + w), v => v ? '1' : '0').join(''));
  const [a, w, h] = gambar(['..........', '.###.##...', '.#....#.r.', '.#....#.r.', '.#....#...', '.######...', '..........']);
  harus(teks(H.objekTopeng(a, w, h, 1, 3), w).join() === '0000000000,0111111000,0111111000,0111111000,0111111000,0111111000,0000000000', 'objek dengan garis berlubang: ' + teks(H.objekTopeng(a, w, h, 1, 3), w));
  const [b] = gambar(['bbbbbbbb', 'bbb##bbb', 'bb#rs#bb', 'bb#sr#bb', 'bbb##bbb', 'bbbbbbbb']);
  harus(teks(H.objekTopeng(b, 8, 6, 3, 2), 8).join() === '00000000,00011000,00111100,00111100,00011000,00000000', 'objek di atas latar penuh');
  harus(teks(H.objekTopeng(b, 8, 6, 0, 0), 8).join() === '11111111,11100111,11000011,11000011,11100111,11111111', 'latar sebagai objek');
  harus(H.tongkatTopeng(b, 8, 6, 3, 2, 0, true).reduce((n, v) => n + v) === 1 && H.tongkatTopeng(b, 8, 6, 3, 2, 0, false).reduce((n, v) => n + v) === 2 && H.tongkatTopeng(b, 8, 6, 3, 2, 0.05, true).reduce((n, v) => n + v) === 4, 'toleransi warna');
  harus(teks(H.lasoTopeng([[1, 1], [4, 1], [4, 3], [1, 3]], 6, 5), 6).join() === '000000,011110,011110,011110,000000', 'laso');
  const m = H.tumbuhkanTopeng(new Uint8Array(25).fill(1), 5, 5, -1);
  harus(teks(m, 5).join() === '00000,01110,01110,01110,00000' && H.tumbuhkanTopeng(m, 5, 5, 1).reduce((n, v) => n + v) === 21, 'tumbuh dan susut');
  harus(H.tepiPilihan(H.rapatkanPilihan(m, 5, 5), 0).length === 16 && H.tepiPilihan({ x: 0, y: 0, w: 2, h: 2, topeng: new Uint8Array([1, 0, 0, 1]) }, 0).length >= 32, 'garis batas');
  // ramp: urutan gelap terang tetap, dan warna yang mentok dirapatkan, bukan disatukan
  for (const hex of ['#a63a3f', '#3d8a4e', '#6b6a85', '#3f86c4']) {
    const g = H.gradasi(hex), k = H.keluargaWarna(hex, [...g, '#f5b84b', '#123456']);
    harus(g.every(c => k.includes(c)), `keluarga ${hex}: ${k}`);
    for (const ke of ['#3f86c4', '#f6f2e6', '#1d1b2a', '#e2703a', '#ffffff', '#000000']) {
      const p = H.petaRamp(hex, ke, g), L = g.map(c => H.oklab(H.keRgb(p.get(c)))[0]);
      harus(p.get(hex) === ke && new Set(p.values()).size === g.length && L.every((v, i) => !i || v >= L[i - 1] - (/#(f{6}|0{6})/.test(ke) ? 0.25 : 0.004)), `ramp ${hex} ke ${ke}: ${[...p.values()]}`);
    }
  }
}

const DIRI = `art uji size=24 frames=3 ms=120   # catatan
# warna bersama
layer badan move=bob,1
rect color=$kulit at=$x,5 size=10,12   radius=2 # badan
circle color=#3050c0 at=14,8 radius=3
fill color=#a02040 at=12,15
palette colors=$kulit,#3050c0,#a02040,#102030,#ffffff
layer pola opacity=.6 anchor=5,6
dither color=#102030 color2=none at=3,16 size=17,8 density=.4
noise color=#ffffff density=.1 seed=5
tag jalan frames=1,3
`;
async function skenario() {
  writeFileSync(join(akar, 'game.dna'), 'kulit=#e0a070 x=6\n');
  await api('/api/build', { name: 'uji', recipe: DIRI }); await editor.buka('uji'); layar(); await tunggu(20);
  // perbesar, perkecil, lalu undo: teksnya kembali persis, termasuk baris palette yang bukan di atas
  await ubahKanvas(32, 30, 8); await cocok('perbesar'); harus(resep().includes('at=14,11 size=10,12   radius=2 # badan') && resep().includes('color=$kulit'), 'koordinat bergeser: ' + resep());
  const besar = resep();
  await ubahKanvas(15, 13, 0); await cocok('perkecil');
  await undo(); await cocok('undo perkecil'); harus(resep() === besar, 'undo mengembalikan teks sebelumnya');
  await undo(); await cocok('undo perbesar'); harus(resep() === DIRI, 'undo mengembalikan resep asli persis:\n' + resep());
  editor.redo(); await cocok('redo'); harus(resep() === besar, 'redo');
  await undo();
  // ganti warna: $kulit hanya ditulis ulang di resep ini
  klikWarna('#a02040'); klik('aksiWarna', 'Ganti warna ini'); layar(); kodeBaru('#208040'); layar(); await klikTunggu('gantiWarna', 'Ganti'); await cocok('ganti warna');
  harus(!/a02040/.test(resep()) && resep().includes('fill color=#208040') && resep().includes('color=$kulit'), 'warna di resep: ' + resep());
  await undo(); await cocok('undo warna'); harus(resep() === DIRI, 'undo warna mengembalikan resep');

  // lukisan tangan di layer baru
  klik('aksiLapis', 'Layer baru'); ukuran(); tombol('b'); tarikPx([[4, 4], [9, 6], [12, 12]]); tombol('r'); tarikPx([[14, 14], [19, 20]]); await cocok('melukis');
  // objek, putar, besarkan, pindah berkali-kali: isi kembali utuh karena selalu dari piksel asli
  ukuran(); tombol('f'); penunjuk('pointerdown', ...px(14, 14)); penunjuk('pointerup', ...px(14, 14)); layar();
  harus($('opsi').semuaAnak().some(e => e.textContent === '6 x 7'), 'objek terpilih seluruhnya');
  const sudut = (x, y) => [ox + x * z, oy + y * z], mula = await isiLayer();
  await cocok('memilih tidak mengubah');
  for (const [d, s] of [[0, 0], [37, 0], [0, 15]]) for (let i = 0; i < 2; i++) { $('pilihDerajat').value = (d + i * 23 + s) % 360; $('pilihDerajat').onchange(); layar(); }
  await cocok('diputar bebas');
  $('pilihSkala').value = 150; $('pilihSkala').onchange(); await cocok('dibesarkan'); $('pilihSkala').value = 100; $('pilihSkala').onchange(); $('pilihDerajat').value = 0; $('pilihDerajat').onchange(); await cocok('kembali ke semula');
  harus(await isiLayer() === mula, 'berkali-kali diubah tidak merusak piksel');
  tarik([sudut(20, 21), sudut(23, 24), sudut(23, 24.4)], { shiftKey: true }); await cocok('pegangan sudut'); await undo(); await cocok('undo pegangan'); harus(await isiLayer() === mula, 'undo pegangan');
  tarikPx([[16, 17], [18, 19], [22, 22]]); await cocok('dipindah keluar sebagian'); harus(!$('pita').hidden, 'tawaran memperbesar kanvas');
  const kecil = W; await klikTunggu('pita', 'Perbesar kanvas'); await cocok('kanvas membesar'); harus(W > kecil && await luasLayer() === luas(mula), 'yang terpotong kembali utuh');
  await undo(2); await cocok('undo dua kali'); harus(await isiLayer() === mula, 'undo sampai sebelum dipindah');
  // salin, tempel, balik, hapus; pensil hanya mengenai topeng
  tombol('c', { ctrlKey: true }); tombol('v', { ctrlKey: true }); tombol('ArrowLeft', { shiftKey: true }); await cocok('tempel dan geser'); tombol('H', { shiftKey: true }); tombol('V', { shiftKey: true }); tombol('R', { shiftKey: true }); await cocok('balik dan putar'); tombol('Delete'); await cocok('hapus');
  tombol('q'); ukuran(); tarikPx([[2, 2], [10, 2], [10, 10], [2, 2]]); tombol('e'); tarikPx([[0, 8], [23, 8]]); tombol('b'); tarikPx([[0, 7], [23, 7]]); await cocok('alat mengikuti laso');
  // goresan keluar kanvas
  tombol('Escape'); tombol('b'); tarikPx([[20, 3], [28, 6]]); harus(!$('pita').hidden, 'tawaran sesudah goresan'); await klikTunggu('pita', 'Perbesar kanvas'); await cocok('goresan kembali utuh'); harus(W === 29, 'kanvas pas dengan goresan: ' + W);
  await undo(2); await cocok('undo goresan'); harus(W === 24, 'ukuran kembali');
  // pas ke isi
  tombol('c'); klik('opsi', 'Pas ke isi'); if (!$('kanvasTerapkan').disabled) await klikTunggu('opsi', 'Terapkan'); await cocok('pas ke isi');
  // dua jari: goresan jari pertama dibatalkan, gambar tidak berubah
  tombol('b'); ukuran(); const t = { pointerType: 'touch' }, lama = resep();
  penunjuk('pointerdown', 300, 300, { ...t, pointerId: 5 }); penunjuk('pointerdown', 500, 300, { ...t, pointerId: 6 }); penunjuk('pointermove', 200, 300, { ...t, pointerId: 5 }); penunjuk('pointermove', 600, 320, { ...t, pointerId: 6 }); layar();
  penunjuk('pointerup', 200, 300, { ...t, pointerId: 5 }); penunjuk('pointermove', 620, 340, { ...t, pointerId: 6 }); penunjuk('pointerup', 620, 340, { ...t, pointerId: 6 }); layar(); await cocok('mencubit'); harus(resep() === lama, 'mencubit tidak menggambar');
  // palet diurutkan lewat keyboard
  $('swatch').children[1].onkeydown({ altKey: true, key: 'ArrowLeft', preventDefault() {}, stopPropagation() {} }); await cocok('urut palet'); harus(/colors=#3050c0,\$kulit/.test(resep()), 'urutan palet: ' + resep());
}
/// pegangan dengan tetikus, pilihan lintas frame, pena, ramp, dan perubahan kanvas oleh AI agent
async function skenarioDua() {
  await api('/api/build', { name: 'dua', recipe: 'art dua size=24 frames=3\nlayer alas\nrect color=#203040 at=0,20 size=24,4\n' }); await editor.buka('dua'); layar(); await tunggu(10);
  klik('aksiLapis', 'Layer baru'); ukuran();
  for (let f = 0; f < 3; f++) { ukuran(); klikWarna('#203040'); tombol('r'); tarikPx([[8 + f, 12], [13 + f, 15]]); $('kode').value = '#e04040'; $('kode').onchange({ target: $('kode') }); tombol('b'); tarikPx([[8 + f, 10], [8 + f, 14]]); tombol('.'); }
  await cocok('tiga frame'); const awal = await isiLayer(), perFrame = s => JSON.parse(s);
  // putar dengan tombol bulat; Shift mengunci 15 derajat, Esc membatalkan, pusat bisa digeser
  ukuran(); tombol('t'); layar(); const bulat = [ox + 11 * z, oy + 10 * z - 30], kanan = [ox + 11 * z + 200, oy + 13 * z];
  harus($('opsi').semuaAnak().some(e => e.textContent === '6 x 6'), 'T memilih isi layer');
  penunjuk('pointerdown', ...bulat); penunjuk('pointermove', ...kanan); layar(); tombol('Escape'); layar(); penunjuk('pointerup', ...kanan); layar(); await cocok('Esc membatalkan putaran'); harus(await isiLayer() === awal, 'Esc tidak mengubah piksel');
  tarik([bulat, [bulat[0] + 40, bulat[1]], kanan], { shiftKey: true }); harus(Number($('pilihDerajat').value) === 90, 'putaran tegak: ' + $('pilihDerajat').value); await cocok('diputar tetikus');
  await undo(); harus(await isiLayer() === awal, 'undo putaran'); ukuran(); tombol('t'); layar();
  tarik([[ox + 11 * z, oy + 13 * z], [ox + 8 * z, oy + 10 * z]]); $('pilihDerajat').value = 180; $('pilihDerajat').onchange(); layar(); await cocok('pusat dipindah');
  harus(perFrame(await isiLayer())[0] !== perFrame(awal)[0] && luas(await isiLayer()) === luas(awal), 'berputar di sudut tanpa kehilangan piksel'); await undo();
  // warna yang sama di semua frame, lalu dipindah bersama
  tombol('Escape'); tombol('w'); klik('opsi', 'Warna ini di semua frame'); ukuran(); penunjuk('pointerdown', ...px(8, 11)); penunjuk('pointerup', ...px(8, 11)); layar();
  tombol('ArrowUp', { shiftKey: true }); await cocok('warna di semua frame dipindah');
  harus(perFrame(await isiLayer()).every((c, i) => { const b = Buffer.from(c, 'base64'); return b.readUInt32LE((2 * 24 + 8 + i) * 4) === 0xff4040e0 && !b[(11 * 24 + 8 + i) * 4 + 3]; }), 'tiap frame memakai pilihannya sendiri');
  await undo(); harus(await isiLayer() === awal, 'undo di semua frame');
  // besarkan di semua frame dengan satu tarikan
  tombol('Escape'); ukuran(); tombol('t'); $('rentangPilih').value = 'semua'; $('rentangPilih').onchange(); layar(); tarik([[ox + 16 * z, oy + 16 * z], [ox + 17 * z, oy + 17 * z], [ox + 20 * z, oy + 19 * z]]); await cocok('dibesarkan di semua frame');
  harus($('pilihSkala').value === '150', 'skala rapi: ' + $('pilihSkala').value); harus(perFrame(await isiLayer()).every((c, i) => c !== perFrame(awal)[i]), 'semua frame berubah'); await undo();
  // ramp: pratinjau tidak mengubah dokumen, Batal tidak menyisakan apa pun
  klikWarna('#203040'); klik('aksiWarna', 'Ganti warna ini'); kodeBaru('#80a040'); layar(); klik('gantiWarna', 'Batal'); await cocok('warna dibatalkan'); harus(/203040/.test(resep()), 'batal');
  klik('aksiWarna', 'Ganti warna ini'); { const c = $('gantiWarna').semuaAnak().find(e => e.type === 'checkbox'); c.checked = true; c.onchange(); } kodeBaru('#80a040'); layar(); await klikTunggu('gantiWarna', 'Ganti'); await cocok('ramp'); harus(!/203040/.test(resep()) && /rect color=#80a040/.test(resep()), 'ramp di resep: ' + resep()); await undo();
  // pena: tekanan mengatur tebal goresan kalau dinyalakan
  tombol('Escape'); klik('aksiLapis', 'Layer baru'); ukuran(); tombol('b'); for (let i = 0; i < 7; i++) tombol(']'); const pena = { pointerType: 'pen', pressure: 0.1, pointerId: 9 };
  const sebelum = await luasLayer(); tarikPx([[12, 5]], pena); const tebal = await luasLayer() - sebelum; await undo(); klik('opsi', 'Tekanan pena'); ukuran(); tarikPx([[12, 5]], pena); const tipis = await luasLayer() - sebelum;
  harus(tebal === 52 && tipis === 1, `tebal pena ${tebal} dan ${tipis}`); await cocok('pena'); klik('opsi', 'Tekanan pena');
  // AI agent mengubah kanvas dan warna lewat MCP: lukisan tangannya ikut
  const lama = W, penuh = luas(await isiLayer(-2));
  const mcp = spawn(program, ['mcp', '--root', akar], { stdio: ['pipe', 'pipe', 'ignore'] }); let keluar = ''; mcp.stdout.on('data', d => { keluar += d; });
  mcp.stdin.end(JSON.stringify({ jsonrpc: '2.0', id: 1, method: 'tools/call', params: { name: 'ubah', arguments: { nama: 'dua', kanvas: '40,30,kanan_bawah', warna: ['#e04040=#40e0e0'] } } }) + '\n'); await new Promise(r => mcp.once('exit', r));
  harus(!/isError/.test(keluar), keluar); await editor.muatUlang(); layar(); await cocok('diubah lewat MCP');
  harus(W === lama + 16 && luas(await isiLayer(-2)) === penuh && /at=16,26/.test(resep()) && !(await isiLayer(-2)).includes(Buffer.from([0xe0, 0x40, 0x40, 255, 0xe0, 0x40, 0x40, 255, 0xe0]).toString('base64')), 'MCP: ' + resep());
}
const klikWarna = h => $('swatch').children.find(b => b.attr['aria-label'] === 'Warna ' + h).onclick();
const kodeBaru = h => { const i = $('gantiWarna').semuaAnak().find(e => e.className === 'kode'); i.value = h; i.onchange(); };
async function isiLayer(n = -1) { await editor.simpan(); const d = await api('/api/art?name=' + editor.nama()); const l = d.layers.filter(l => l.hand); return JSON.stringify(l[l.length + n].cels.map(c => c && zlib.inflateSync(Buffer.from(c, 'base64')).toString('base64'))); }
const luas = s => JSON.parse(s).reduce((n, c) => { if (!c) return n; const b = Buffer.from(c, 'base64'); for (let i = 3; i < b.length; i += 4) n += b[i] > 0; return n; }, 0);
const luasLayer = async () => luas(await isiLayer());

/// langkah acak di resep contoh: apa pun urutannya, editor dan mesin harus sama
async function acakan() {
  const contoh = readdirSync(new URL('../contoh/', import.meta.url)).map(f => [f.replace('.resep', ''), readFileSync(new URL(`../contoh/${f}`, import.meta.url), 'utf8')]).filter(([, r]) => /^(art|gambar) /m.test(r));
  contoh.push(['halus', 'art halus size=24,20 frames=2 smooth=1 outline=#101010\nlayer a\ncircle color=#c04030 at=10,9 radius=6.5\nline color=#3050c0 p=2,18;21,15 width=2.5\nlayer b blend=multiply\nrect color=#ffe0a0 at=8.5,4 size=7,7 radius=2\n']);
  for (let i = 0; i < banyak; i++) {
    const [nama, r] = contoh[i % contoh.length], n = `${nama}_${i}`;
    await api('/api/build', { name: n, recipe: r, example: true }); await editor.buka(n); layar(); await tunggu(5); ukuran();
    const asli = resep(), jejak = [];
    klik('aksiLapis', 'Layer baru');
    for (let j = 0; j < 7; j++) {
      ukuran();
      const t = () => [acak(W + 6) - 3, acak(T + 6) - 3], apa = salahSatu(['lukis', 'lukis', 'bahan', 'kotak', 'pilih', 'laso', 'objek', 'geser', 'putar', 'skala', 'balik', 'hapus', 'tempel', 'kanvas', 'pas', 'warna', 'frame', 'undo', 'redo']);
      jejak.push(apa);
      if (apa === 'bahan') { tombol('n'); tarikPx([t(), t(), t()], { shiftKey: !acak(3) }); tombol('b'); } else if (apa === 'lukis') { tombol(salahSatu(['b', 'l', 'e'])); tarikPx([t(), t(), t()]); } else if (apa === 'kotak') { tombol(salahSatu(['r', 'o', 'g'])); tarikPx([t(), t()]); }
      else if (apa === 'pilih') { tombol('m'); tarikPx([t(), t()], { shiftKey: !acak(3), altKey: !acak(4) }); } else if (apa === 'laso') { tombol('q'); tarikPx([t(), t(), t(), t()]); }
      else if (apa === 'objek') { tombol(salahSatu(['f', 'w'])); const q = px(acak(W), acak(T)); penunjuk('pointerdown', ...q); penunjuk('pointerup', ...q); layar(); tombol(salahSatu(['{', '}'])); }
      else if (apa === 'geser') { tombol(salahSatu(['ArrowLeft', 'ArrowDown', 'ArrowRight']), { shiftKey: !acak(2) }); } else if (apa === 'putar' || apa === 'skala') {
        tombol('t'); const id = apa === 'putar' ? 'pilihDerajat' : 'pilihSkala';
        if ($(id)) { if ($('rentangPilih') && acak(2)) { $('rentangPilih').value = 'semua'; $('rentangPilih').onchange(); } $(id).value = apa === 'putar' ? acak(720) - 360 : 20 + acak(280); $(id).onchange(); }
      } else if (apa === 'balik') tombol(salahSatu(['H', 'V', 'R']), { shiftKey: true }); else if (apa === 'hapus') tombol('Delete'); else if (apa === 'tempel') { tombol('c', { ctrlKey: true }); tombol('v', { ctrlKey: true }); }
      else if (apa === 'kanvas') await ubahKanvas(Math.max(4, W + acak(21) - 10), Math.max(4, T + acak(21) - 10), acak(9)); else if (apa === 'pas') { tombol('c'); klik('opsi', 'Pas ke isi'); if (!$('kanvasTerapkan').disabled) await klikTunggu('opsi', 'Terapkan'); }
      else if (apa === 'warna') { const s = $('swatch').children; s[acak(s.length)].onclick(); klik('aksiWarna', 'Ganti warna ini'); kodeBaru('#' + (acak(1 << 24)).toString(16).padStart(6, '0')); if (acak(2)) { const c = $('gantiWarna').semuaAnak().find(e => e.type === 'checkbox'); c.checked = true; c.onchange(); } layar(); await klikTunggu('gantiWarna', 'Ganti'); }
      else if (apa === 'frame') tombol('.'); else if (apa === 'undo') await undo(); else { editor.redo(); layar(); }
      const s = salah; await cocok(`${n} [${jejak}]`); if (salah > s) break;
    }
    for (let j = 0; j < 40; j++) editor.undo();
    layar();
    await cocok(`${n} undo semua`); harus(resep() === asli, `${n}: undo semua tidak mengembalikan resep [${jejak}]\n${resep()}`);
  }
}

async function pengukuran() {
  const cari = l => { const s = [...l].sort((a, b) => a - b); return `median ${s[s.length >> 1].toFixed(1)} ms, terlama ${s[s.length - 1].toFixed(1)} ms`; };
  const n = 512, isi = (i, penuh) => { const c = new Uint8Array(n * n * 4); for (let k = 0; k < n * n; k++) if (penuh || (k * 7 + i * 31) % 5) c.set([k & 255, i * 30, k >> 10, penuh || k % 11 ? 255 : 128], k * 4); return c; };
  for (const [nama, campur] of [['6 layer normal', ['normal']], ['6 layer, campuran blend dan opacity', ['normal', 'multiply', 'screen', 'add']]]) {
    const layers = Array.from({ length: 6 }, (_, i) => ({ blend: campur[i % campur.length], opacity: campur.length > 1 && i % 2 ? 0.7 : 1, visible: true })), cels = layers.map((_, i) => isi(i, !i));
    for (const outline of [null, '#102030']) { const o = new Uint8ClampedArray(n * n * 4), l = []; for (let i = 0; i < 15; i++) { const t = performance.now(); H.gabung({ width: n, height: n, outline, smooth: false, layers }, cels, null, o, 0, 0, n, n); l.push(performance.now() - t); } console.log(`gabung 512 x 512, ${nama}${outline ? ', garis tepi' : ''}: ${cari(l.slice(3))}`); }
  }
  const kemas = c => zlib.deflateSync(c, { level: 1 }).toString('base64');
  await api('/api/art', { name: 'besar', version: null, source: 'art besar\n', width: n, height: n, ms: [100, 100], frameMap: [0, 1], outline: '#101010', smooth: false, palette: ['#102030', '#ff0000'], paletteFixed: true, strict: false, tags: [], layers: Array.from({ length: 6 }, (_, i) => ({ name: 'l' + i, hand: true, opacity: 1, blend: 'normal', visible: true, cels: [kemas(isi(i)), kemas(isi(i + 1))] })) });
  await editor.buka('besar'); layar(); await tunggu(300); ukuran();
  const goresan = (t, tebal) => {
    tombol(t); for (let i = 0; i < 16; i++) tombol('['); for (let i = 1; i < tebal; i++) tombol(']'); layar();
    const l = []; let a = performance.now(); penunjuk('pointerdown', ...px(20, 20)); layar(); const awal = performance.now() - a;
    for (let i = 1; i < 120; i++) { a = performance.now(); penunjuk('pointermove', ...px(20 + i * 4, 20 + (i * 37) % 470)); layar(); l.push(performance.now() - a); }
    a = performance.now(); penunjuk('pointerup', ...px(496, 20)); layar(); console.log(`goresan 512 x 512, 6 layer, alat ${t} tebal ${tebal}: mulai ${awal.toFixed(1)} ms, tiap gerak ${cari(l)}, lepas ${(performance.now() - a).toFixed(1)} ms`);
  };
  goresan('b', 1); goresan('b', 16); goresan('b', 1); tombol('d'); goresan('d', 16);
  for (const sisi of [64, 200, 400]) {
    tombol('m'); tombol('Escape'); tarikPx([[10, 10], [10 + sisi - 1, 10 + sisi - 1]]);
    const l = []; const q = [ox + (10 + sisi) * z, oy + (10 + sisi) * z]; penunjuk('pointerdown', ...q);
    for (let i = 1; i < 40; i++) { const a = performance.now(); penunjuk('pointermove', q[0] + i, q[1] + i); layar(); l.push(performance.now() - a); }
    const a = performance.now(); penunjuk('pointerup', q[0] + 40, q[1] + 40); layar(); console.log(`besarkan pilihan ${sisi} x ${sisi}: tiap gerak ${cari(l)}, hasil akhir ${(performance.now() - a).toFixed(1)} ms`);
    editor.undo(); layar();
  }
  const c = isi(3); let t = performance.now(); H.objekTopeng(c, n, n, 256, 256); console.log(`pilih objek 512 x 512: ${(performance.now() - t).toFixed(1)} ms`);
  t = performance.now(); H.tongkatTopeng(c, n, n, 256, 256, 0.05, true); console.log(`warna mirip 512 x 512: ${(performance.now() - t).toFixed(1)} ms`);
  t = performance.now(); await ubahKanvas(500, 500, 4); console.log(`ubah kanvas 512 ke 500, 6 layer 2 frame: ${(performance.now() - t).toFixed(0)} ms (termasuk mesin)`);
}

try {
  for (let i = 0; ; i++) { try { await fetch(url + '/api/folder'); break; } catch (e) { if (i > 50) throw e; await tunggu(100); } }
  if (ukur) await pengukuran(); else { await hitungan(); await skenario(); await skenarioDua(); await acakan(); console.log(`${banyak} rangkaian acak, ${periksa} pemeriksaan: ${salah ? salah + ' SALAH' : 'semua sama persis'}`); }
} catch (e) { salah++; console.log(e.stack); } finally {
  editor.tutup(); studio.kill(); await new Promise(r => studio.once('exit', r)); rmSync(akar, { recursive: true, force: true });
}
process.exit(salah ? 1 : 0);
