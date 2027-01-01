// Bukti bahwa gerak layer di editor (src/studio/gerak.js) sama persis dengan mesin (src/gerak.rs).
// Gambar acak disimpan lewat studio, lalu PNG mesin dibandingkan byte demi byte dengan hitungan
// editor. Tidak wajib untuk CI. Jalankan sesudah `cargo build --release`:
//   node tests/gerak.mjs [banyak] [program uniblend]
import { spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import vm from 'node:vm';
import zlib from 'node:zlib';

const banyak = Number(process.argv[2] || 300), program = process.argv[3] || 'target/release/uniblend';
const dunia = vm.createContext({ console });
for (const f of ['putar.js', 'rig2d.js', 'gerak.js', 'lukis.js']) vm.runInContext(readFileSync(new URL(`../src/studio/${f}`, import.meta.url), 'utf8'), dunia);
const { celTampil, gabung } = vm.runInContext('({ celTampil, gabung })', dunia);

let benih = 20270101;
const acak = n => { benih = (Math.imul(benih, 1103515245) + 12345) >>> 0; return (benih >>> 8) % n; };
const salahSatu = l => l[acak(l.length)];
const JENIS = ['blink', 'swing', 'sway', 'wave', 'breathe', 'hop', 'bob', 'float', 'shake'];

function cel(w, h) {
  const c = new Uint8Array(w * h * 4);
  for (let i = 1 + acak(4); i > 0; i--) {
    const x0 = acak(w), y0 = acak(h), r = 1 + acak(Math.max(2, w >> 1)), t = 1 + acak(Math.max(2, h >> 1)), bulat = acak(2);
    const p = [acak(4) * 80, acak(4) * 80, acak(4) * 80, acak(5) ? 255 : 1 + acak(255)];
    for (let y = 0; y < t; y++) for (let x = 0; x < r; x++) {
      if (x0 + x < w && y0 + y < h && (!bulat || ((x + 0.5) / r * 2 - 1) ** 2 + ((y + 0.5) / t * 2 - 1) ** 2 <= 1)) c.set(p, ((y0 + y) * w + x0 + x) * 4);
    }
  }
  return c;
}
function gerak(n, tags) {
  if (!acak(5)) return null;
  const o = new Map();
  for (let i = 1 + acak(3); i > 0; i--) {
    const j = salahSatu(JENIS), tag = tags.length && acak(2) ? '@' + salahSatu(tags).name : '';
    o.set(j + tag, j + salahSatu(['', `,${1 + acak(6)}`, `,${1 + acak(32)},${acak(32)}`]) + tag);
  }
  return [...o.values()].join(';');
}
function dokumen(i) {
  const w = 4 + acak(45), h = 4 + acak(45), n = 2 + acak(12), tags = [];
  if (acak(2)) { const a = acak(n); tags.push({ name: 'a', from: a, to: a + acak(n - a), direction: 'forward' }); }
  if (acak(2)) tags.push({ name: 'b', from: 0, to: n - 1, direction: 'forward' });
  const sama = gerak(n, tags);
  const layers = Array.from({ length: 1 + acak(4) }, (_, j) => ({
    name: 'l' + j, hand: true, opacity: acak(3) ? 1 : acak(101) / 100, blend: salahSatu(['normal', 'normal', 'multiply', 'screen', 'add']), visible: acak(6) > 0,
    move: acak(2) ? sama : gerak(n, tags), anchor: acak(2) ? [acak(60), acak(60)] : null,
    cels: Array.from({ length: n }, (_, f) => acak(f ? 4 : 5) === 0 || (!f && acak(4)) ? cel(w, h) : null),
  }));
  return { name: 'u' + i, version: null, source: `art u${i}\n`, width: w, height: h, ms: Array(n).fill(100), frameMap: Array.from({ length: n }, (_, i) => i),
    outline: acak(2) ? '#123456' : null, smooth: false, palette: [], paletteFixed: false, strict: false, tags, layers };
}
/// banyak byte yang beda antara hitungan editor dan PNG mesin
function bandingkan(d, png) {
  const { width: w, height: h } = d;
  let beda = 0;
  for (let f = 0; f < d.ms.length; f++) {
    const o = new Uint8ClampedArray(w * h * 4);
    gabung(d, celTampil(d, f, false), d.outlineCels && d.outlineCels[f], o, 0, 0, w, h);
    for (let y = 0; y < h; y++) for (let x = 0; x < w * 4; x++) beda += o[y * w * 4 + x] !== png.o[(y * png.w + f * w) * 4 + x];
    frame++;
  }
  return beda;
}
function bacaPng(b) {
  const w = b.readUInt32BE(16), h = b.readUInt32BE(20), isi = [];
  for (let i = 8; i < b.length; i += 12 + b.readUInt32BE(i)) if (b.toString('latin1', i + 4, i + 8) === 'IDAT') isi.push(b.subarray(i + 8, i + 8 + b.readUInt32BE(i)));
  const d = zlib.inflateSync(Buffer.concat(isi)), o = new Uint8Array(w * h * 4), L = w * 4;
  for (let y = 0; y < h; y++) for (let x = 0; x < L; x++) {
    const A = x > 3 ? o[y * L + x - 4] : 0, B = y ? o[(y - 1) * L + x] : 0, C = x > 3 && y ? o[(y - 1) * L + x - 4] : 0;
    const q = A + B - C, [a, b, c] = [A, B, C].map(v => Math.abs(q - v)), t = d[y * (L + 1)];
    o[y * L + x] = d[y * (L + 1) + 1 + x] + [0, A, B, (A + B) >> 1, a <= b && a <= c ? A : b <= c ? B : C][t];
  }
  return { w, h, o };
}

const bongkar = c => c && new Uint8Array(zlib.inflateSync(Buffer.from(c, 'base64')));
const ambilPng = async nama => bacaPng(Buffer.from(await (await fetch(`${url}/file/${nama}.png`)).arrayBuffer()));
const akar = mkdtempSync(join(tmpdir(), 'uniblend-gerak-')), port = 20000 + process.pid % 20000;
const studio = spawn(program, ['studio', '--root', akar, '--port', String(port)], { stdio: 'ignore' });
const url = `http://127.0.0.1:${port}`;
let salah = 0, bergerak = 0, frame = 0;
try {
  for (let i = 0; ; i++) {
    try { await fetch(url + '/api/folder'); break; } catch (e) { if (i > 50) throw e; await new Promise(r => setTimeout(r, 100)); }
  }
  // bentuk dari resep, juga yang bertepi halus
  for (const nama of ['kesatria', 'slime_lompat', 'kesatria_halus']) {
    let recipe = readFileSync(new URL(`../contoh/${nama.replace('_halus', '')}.resep`, import.meta.url), 'utf8');
    if (nama.endsWith('_halus')) recipe = recipe.replace('frames=12', 'frames=12 smooth=1').replace('strict=1', '');
    const r = await (await fetch(url + '/api/build', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ name: nama, recipe }) })).json();
    if (!r.ok) throw new Error(r.error);
    const d = await (await fetch(`${url}/api/art?name=${nama}`)).json();
    d.layers.forEach(l => { l.cels = l.cels.map(bongkar); });
    d.outlineCels = d.outlineCels && d.outlineCels.map(bongkar);
    const beda = bandingkan(d, await ambilPng(nama));
    if (beda) { salah++; console.log(`BEDA ${nama}: ${beda} byte`); }
  }
  for (let i = 0; i < banyak; i++) {
    const d = dokumen(i);
    const layers = d.layers.map(l => ({ ...l, cels: l.cels.map(c => c && zlib.deflateSync(c).toString('base64')) }));
    const r = await fetch(url + '/api/art', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ ...d, layers }) });
    if (!r.ok) throw new Error(`${i}: ${await r.text()}\n${d.layers.map(l => l.move).join('\n')}`);
    // yang dibuka kembali harus pose asli, bukan yang sudah bergerak
    const buka = await (await fetch(`${url}/api/art?name=${d.name}`)).json();
    const isi = c => c && c.some(v => v) ? c : Buffer.alloc(0), utuh = d.layers.every((l, j) => l.move === buka.layers[j].move && String(l.anchor) === String(buka.layers[j].anchor)
      && l.cels.every((c, f) => Buffer.compare(isi(c), isi(bongkar(buka.layers[j].cels[f]))) === 0));
    const beda = bandingkan(d, await ambilPng(d.name));
    bergerak += d.layers.some(l => l.move);
    if (beda || !utuh) { salah++; console.log(`BEDA ${d.name}: ${beda} byte, utuh=${utuh}, ${JSON.stringify(d.layers.map(l => [l.move, l.anchor]))}`); }
  }
} finally {
  studio.kill();
  await new Promise(r => studio.once('exit', r));
  rmSync(akar, { recursive: true, force: true });
}
console.log(`${banyak} gambar acak (${bergerak} bergerak), ${frame} frame: ${salah ? salah + ' BERBEDA' : 'semua sama persis'}`);
process.exit(salah ? 1 : 0);
