// Bukti bahwa pose rig di editor (src/studio/rig2d.js) sama persis dengan mesin (src/rig2d.rs).
// Kerangka, kunci, dan gambar acak disimpan lewat studio, lalu PNG mesin dibandingkan byte demi
// byte dengan hitungan editor. Jalankan sesudah `cargo build --release`:
//   node tests/rig2d.mjs [banyak] [program uniblend]
import { spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import vm from 'node:vm';
import zlib from 'node:zlib';

const banyak = Number(process.argv[2] || 300), program = process.argv[3] || 'target/release/uniblend';
const dunia = vm.createContext({ console });
for (const f of ['putar.js', 'rig2d.js', 'gerak.js', 'lukis.js']) vm.runInContext(readFileSync(new URL(`../src/studio/${f}`, import.meta.url), 'utf8'), dunia);
const { celTampil, gabung, sinCosRig, terimaRig, kirimAnims, kolomRig, RIG_KURVA } = vm.runInContext('({ celTampil, gabung, sinCosRig, terimaRig, kirimAnims, kolomRig, RIG_KURVA })', dunia);

let benih = 20270101;
const acak = n => { benih = (Math.imul(benih, 1103515245) + 12345) >>> 0; return (benih >>> 8) % n; };
const salahSatu = l => l[acak(l.length)];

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
const setengah = n => acak(2 * n + 1) / 2;
function dokumen(i) {
  const w = 8 + acak(41), h = 8 + acak(41), n = 1 + acak(10), tags = [];
  if (acak(3)) { const a = acak(n); tags.push({ name: 'a', from: a, to: a + acak(n - a), direction: 'forward' }); }
  const m = 1 + acak(6), sendi = Array.from({ length: m }, () => acak(5) > 0), urut = Array.from({ length: m }, (_, i) => i).sort((a, b) => a - b);
  const layers = urut.map(j => {
    const ujung = sendi[j] && acak(3) > 0, parent = j && acak(5) ? 1 + acak(j) : null;
    return { id: j + 1, name: 'l' + j, hand: true, opacity: acak(4) ? 1 : acak(101) / 100, blend: 'normal', visible: acak(8) > 0, move: n > 1 && !acak(4) ? salahSatu(['bob,1', 'swing,3', 'breathe', 'wave,2', 'blink']) : null, anchor: null,
      joint: sendi[j] ? [setengah(w), setengah(h)] : null, tip: ujung ? [setengah(w), setengah(h)] : null, parent, bend: sendi[j] && acak(2) ? salahSatu(['left', 'right']) : null, sole: ujung && !acak(3) ? 1 + acak(5) : 0,
      cels: Array.from({ length: n }, (_, f) => acak(f ? 4 : 6) === 0 || (!f && acak(5)) ? cel(w, h) : null) };
  });
  const anims = [];
  for (const l of layers) {
    if (!acak(4)) continue;
    const tag = tags.length && acak(3) ? 'a' : 'all', N = tag === 'a' ? tags[0].to - tags[0].from + 1 : n, reach = !!l.tip && acak(2) > 0, f = new Set([1 + acak(N + 1), 1 + acak(N + 1), 1]);
    anims.push({ tag, layer: l.id, reach, ease: salahSatu(RIG_KURVA), keys: [...f].sort((a, b) => a - b).map(f => ({ f, v: reach ? [acak(25) - 12, acak(25) - 12, acak(5) - 2, acak(181) - 90] : [acak(721) - 360, acak(9) - 4, acak(9) - 4, acak(5) - 2], swap: acak(8) ? null : 1 + acak(m) })) });
  }
  return { name: 'u' + i, version: null, source: `art u${i}\n`, width: w, height: h, ms: Array(n).fill(100), frameMap: Array.from({ length: n }, (_, i) => i),
    outline: acak(2) ? '#123456' : null, smooth: false, palette: [], paletteFixed: false, strict: false, tags, layers, anims };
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
const akar = mkdtempSync(join(tmpdir(), 'uniblend-rig-')), port = 20000 + process.pid % 20000;
const studio = spawn(program, ['studio', '--root', akar, '--port', String(port)], { stdio: 'ignore' });
const url = `http://127.0.0.1:${port}`;
const kirim = async (jalur, isi) => (await fetch(url + jalur, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(isi) })).json();
const bungkus = d => ({ ...d, anims: kirimAnims(d), layers: d.layers.map(l => ({ ...l, ...kolomRig(d, l), ...(l.hand ? {} : { from: l.name }), cels: l.hand ? l.cels.map(c => c && zlib.deflateSync(c).toString('base64')) : undefined })) });
async function buka(nama) {
  const d = await (await fetch(`${url}/api/art?name=${nama}`)).json();
  if (d.error) throw new Error(d.error);
  d.layers.forEach((l, i) => { l.id = i + 1; l.cels = l.cels.map(bongkar); });
  return { ...d, name: nama, source: d.recipe, frameMap: d.ms.map((_, i) => i), ...terimaRig(d.layers, d.layers, d.anims) };
}
let salah = 0, berpose = 0, ditolak = 0, frame = 0;
try {
  for (let i = 0; ; i++) {
    try { await fetch(url + '/api/folder'); break; } catch (e) { if (i > 50) throw e; await new Promise(r => setTimeout(r, 100)); }
  }
  // contoh yang sudah memakai rig, dan gerak jadi untuk contoh yang belum
  for (const [nama, aksi] of [['pengelana'], ['rubah'], ...['jalan', 'lari', 'diam', 'serang', 'lompat', 'sakit'].map(a => ['pengelana', a])]) {
    const recipe = readFileSync(new URL(`../contoh/${nama}.resep`, import.meta.url), 'utf8');
    const r = await kirim('/api/build', { name: nama, recipe });
    if (!r.ok) throw new Error(r.error);
    const d = await buka(nama);
    if (aksi) {
      // bentuk yang sama dari satu frame, geraknya diminta lewat pintu yang dipakai studio
      const satu = recipe.split(/\r?\n/).filter(b => !/^(tag|anim) /.test(b)).map(b => b.replace(/ frames=\d+| ms=\S+| move=\S+/g, '')).join('\n') + '\n';
      await kirim('/api/build', { name: 'satu', recipe: satu });
      const s = await buka('satu'), u = await kirim('/api/rig2d', { ...bungkus(s), action: aksi });
      if (!u.anims || !u.anims.length || u.tags[0].name !== aksi) throw new Error(JSON.stringify(u).slice(0, 300));
      // lukisan tangan yang belum tersimpan memberi gerak yang sama dengan bentuk resep
      const t = await kirim('/api/rig2d', { ...bungkus({ ...s, name: 'belum', layers: s.layers.map(l => ({ ...l, hand: true })) }), action: aksi });
      if (JSON.stringify(t.anims) !== JSON.stringify(u.anims)) { salah++; console.log(`BEDA gerak lukisan ${aksi}`); }
      continue;
    }
    const beda = bandingkan(d, await ambilPng(nama));
    if (beda) { salah++; console.log(`BEDA ${nama}: ${beda} byte`); }
  }
  // semua sudut bulat punya sin dan cos yang sama; nilainya dikunci di src/rig2d.rs
  const sidik = Array.from({ length: 360 }, (_, d) => sinCosRig(d)).flat().reduce((h, v) => Math.imul(h ^ v, 16777619) >>> 0, 2166136261);
  if (sidik !== 942227677) { salah++; console.log('sin dan cos BERBEDA:', sidik); }
  for (let i = 0; i < banyak; i++) {
    const d = dokumen(i), r = await fetch(url + '/api/art', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(bungkus(d)) });
    if (!r.ok) {
      const e = await r.text();
      // susunan yang memang ditolak mesin
      if (/butuh|dua baris/.test(e)) { ditolak++; continue; }
      throw new Error(`${i}: ${e}`);
    }
    const b = await buka(d.name), arti = d => JSON.stringify([d.layers.map(l => kolomRig(d, l)), kirimAnims(d).map(a => [a.tag, a.layer, a.reach, a.ease, a.keys])]), utuh = arti(d) === arti(b);
    const beda = bandingkan(d, await ambilPng(d.name));
    berpose += d.anims.length > 0;
    if (beda || !utuh) { salah++; console.log(`BEDA ${d.name}: ${beda} byte, utuh=${utuh}`); }
  }
} finally {
  studio.kill();
  await new Promise(r => studio.once('exit', r));
  rmSync(akar, { recursive: true, force: true });
}
console.log(`${banyak} rig acak (${berpose} berpose, ${ditolak} ditolak), ${frame} frame: ${salah ? salah + ' BERBEDA' : 'semua sama persis'}`);
process.exit(salah ? 1 : 0);
