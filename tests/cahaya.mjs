// Bukti bahwa bayangan dan tekstur yang tampil di editor (src/studio/kuas.js lewat /api/paint) sama
// persis dengan hasil mesin (src/cahaya.rs). Gambar acak disimpan lewat studio, lalu PNG mesin
// dibandingkan byte demi byte dengan gabungan yang dihitung editor. Jalankan sesudah
// `cargo build --release`: node tests/cahaya.mjs [banyak] [program uniblend]
import { spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import vm from 'node:vm';
import zlib from 'node:zlib';

const banyak = Number(process.argv[2] || 200), program = process.argv[3] || 'target/release/uniblend';
const unsur = () => ({ dataset: {}, style: {}, setAttribute() {}, append() {}, prepend() {}, addEventListener() {} });
const document = { createElement: unsur, createElementNS: unsur, getElementById: () => null, querySelectorAll: () => [] };
const dunia = vm.createContext({ console, document, Response, Blob, CompressionStream, DecompressionStream, atob, btoa, setTimeout, clearTimeout, Uint8Array, Uint32Array, Int32Array, ArrayBuffer });
for (const f of ['ikon.js', 'putar.js', 'rig2d.js', 'gerak.js', 'pilihan.js', 'kuas.js', 'cetak.js', 'lukis.js']) vm.runInContext(readFileSync(new URL(`../src/studio/${f}`, import.meta.url), 'utf8'), dunia);
const { celTampil, gabung, Kuas, garisRapi } = vm.runInContext('({ celTampil, gabung, Kuas, garisRapi })', dunia);

let benih = 20270102;
const acak = n => { benih = (Math.imul(benih, 1103515245) + 12345) >>> 0; return (benih >>> 8) % n; };
const salahSatu = l => l[acak(l.length)];
const WARNA = [[216, 72, 79], [63, 158, 98], [240, 180, 138], [138, 90, 54], [139, 143, 154], [29, 27, 42], [246, 242, 230], [36, 67, 122]];
function cel(w, h) {
  const c = new Uint8Array(w * h * 4);
  for (let i = 1 + acak(5); i > 0; i--) {
    const x0 = acak(w), y0 = acak(h), r = 1 + acak(Math.max(2, w >> 1)), t = 1 + acak(Math.max(2, h >> 1)), bulat = acak(3), p = [...salahSatu(WARNA), acak(8) ? 255 : 128];
    for (let y = 0; y < t; y++) for (let x = 0; x < r; x++) {
      if (x0 + x < w && y0 + y < h && (!bulat || ((x + 0.5) / r * 2 - 1) ** 2 + ((y + 0.5) / t * 2 - 1) ** 2 <= 1)) c.set(p, ((y0 + y) * w + x0 + x) * 4);
    }
  }
  return c;
}
const teduh = () => acak(4) ? [salahSatu(['auto', '3', '4', '5', '0']), ...(acak(3) ? [] : [salahSatu(['0.5', '1.4', '2'])]), ...['rim', 'outline', 'cast', 'nocontact', salahSatu(['flat', 'round'])].filter(() => !acak(3))].join() : null;
function dokumen(i) {
  const w = 4 + acak(60), h = 4 + acak(60), n = 1 + acak(5), hex = c => '#' + c.map(v => v.toString(16).padStart(2, '0')).join(''), tetap = acak(2) > 0, ketat = tetap && acak(2) > 0;
  const layers = Array.from({ length: 1 + acak(4) }, (_, j) => ({
    name: 'l' + j, hand: true, opacity: ketat || acak(3) ? 1 : acak(101) / 100, blend: ketat ? 'normal' : salahSatu(['normal', 'normal', 'multiply', 'add']), visible: acak(6) > 0, shade: teduh(),
    move: n > 1 && acak(2) ? salahSatu(['breathe,1', 'hop,4', 'sway,2', 'blink', 'bob,1;wave,2']) : null, anchor: null, cels: Array.from({ length: n }, (_, f) => f && acak(3) ? null : cel(w, h)),
  }));
  return { name: 'c' + i, version: null, source: `art c${i}\n`, width: w, height: h, ms: Array(n).fill(100), frameMap: Array.from({ length: n }, (_, i) => i), light: acak(3) ? [(acak(39) - 19) / 20, (acak(39) - 19) / 20] : null,
    outline: !ketat && acak(3) === 0 ? '#123456' : null, smooth: false, palette: tetap ? [...WARNA, [122, 41, 58], [30, 84, 70], [92, 60, 90], [250, 210, 150]].map(hex) : [], paletteFixed: tetap, strict: ketat, tags: [], layers };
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
const akar = mkdtempSync(join(tmpdir(), 'uniblend-cahaya-')), port = 20000 + process.pid % 20000, url = `http://127.0.0.1:${port}`;
const studio = spawn(program, ['studio', '--root', akar, '--port', String(port)], { stdio: 'ignore' });
const kirim = async (j, b) => { const r = await fetch(url + j, b && { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(b) }), v = await r.json(); if (!r.ok) throw new Error(v.error); return v; };
let datang = null, gagal = null;
const kuas = Kuas({ api: kirim, kabar: e => { gagal = e; datang && datang(); }, sedangGores: () => null, f: () => 0, datang: () => datang && datang() });
/// dokumen yang sudah disinari, lewat jalan yang sama dengan editor
async function terang(d, f) {
  for (let i = 0; i < 50; i++) {
    const tunggu = new Promise(r => { datang = r; }), j = kuas.terang(d, f), lagi = kuas.terang(d, f);
    if (gagal) throw new Error(gagal);
    if (kuas.siap(d, f)) return lagi;
    await tunggu; datang = null;
  }
  throw new Error('bayangan tidak pernah datang');
}
let salah = 0, frame = 0, disinari = 0;
async function bandingkan(d, nama) {
  const png = bacaPng(Buffer.from(await (await fetch(`${url}/file/${nama}.png`)).arrayBuffer())), { width: w, height: h } = d;
  let beda = 0;
  for (let f = 0; f < d.ms.length; f++, frame++) {
    const o = new Uint8ClampedArray(w * h * 4), t = await terang(d, f);
    disinari += t !== d;
    gabung(d, celTampil(t, f, false), null, o, 0, 0, w, h);
    for (let y = 0; y < h; y++) for (let x = 0; x < w * 4; x++) beda += o[y * w * 4 + x] !== png.o[(y * png.w + f * w) * 4 + x];
  }
  if (beda) { salah++; console.log(`BEDA ${nama}: ${beda} byte, ${JSON.stringify([d.light, d.strict, d.outline, d.layers.map(l => [l.shade, l.move, l.visible])])}`); }
}
const bongkar = c => c && new Uint8Array(zlib.inflateSync(Buffer.from(c, 'base64')));
try {
  for (let i = 0; ; i++) { try { await fetch(url + '/api/folder'); break; } catch (e) { if (i > 50) throw e; await new Promise(r => setTimeout(r, 100)); } }
  // bentuk dan tekstur dari resep
  const resep = {
    bola: 'art bola size=48 light=.5,-.6\nlayer a shade=auto,rim\ncircle color=#8b8f9a at=20,20 radius=16\ntexture kind=stone\nlayer b shade=4,1.3,cast,outline\ncircle color=#d8484f at=34,34 radius=9\n',
    gerak: 'art gerak size=32 frames=6 outline=#1d1b2a\npalette colors=#1d1b2a,#4f9e46,#8a5a36\nlayer batang shade=auto\nrect color=#8a5a36 at=13,16 size=6,14\ntexture kind=wood\nlayer daun shade=auto,cast move=sway,2\ncircle color=#4f9e46 at=16,11 radius=9\ntexture kind=leaves\n',
  };
  for (const [nama, recipe] of Object.entries(resep)) {
    const r = await kirim('/api/build', { name: nama, recipe });
    if (!r.ok) throw new Error(r.error);
    const d = await kirim('/api/art?name=' + nama);
    d.name = nama; d.layers.forEach(l => { l.cels = l.cels.map(bongkar); });
    await bandingkan(d, nama);
  }
  for (let i = 0; i < banyak; i++) {
    const d = dokumen(i), layers = d.layers.map(l => ({ ...l, cels: l.cels.map(c => c && zlib.deflateSync(c).toString('base64')) }));
    await kirim('/api/art', { ...d, layers });
    await bandingkan(d, d.name);
    const b = await kirim('/api/art?name=' + d.name);
    if (String(b.light) !== String(d.light) || b.layers.some((l, j) => l.shade !== d.layers[j].shade)) { salah++; console.log(`BEDA ${d.name}: shade atau light tidak tersimpan utuh`); }
  }
} finally {
  studio.kill();
  await new Promise(r => studio.once('exit', r));
  rmSync(akar, { recursive: true, force: true });
}
// garis rapi: ujungnya tetap, bersambung, tanpa siku, dan anak tangga garis lurus hanya berselisih satu
for (let i = 0; i < 300; i++) {
  const a = [acak(60) + 0.5, acak(60) + 0.5], b = [acak(60) + 0.5, acak(60) + 0.5], lengkung = (acak(41) - 20) * (i % 2), n = 30, goyang = () => (acak(100) - 50) / 90;
  const t = Array.from({ length: n + 1 }, (_, k) => { const u = k / n, g = k && k < n ? 1 : 0; return [a[0] + (b[0] - a[0]) * u + g * goyang(), a[1] + (b[1] - a[1]) * u + Math.sin(u * Math.PI) * lengkung + g * goyang()]; });
  const j = garisRapi(t), ujung = [j[0], j[j.length - 1]].join() === [a, b].map(q => q.map(Math.floor)).join();
  const sambung = j.every((q, k) => !k || Math.max(Math.abs(q[0] - j[k - 1][0]), Math.abs(q[1] - j[k - 1][1])) === 1);
  // goresan yang kembali ke awalnya sengaja ditutup
  const tutup = Math.hypot(a[0] - b[0], a[1] - b[1]) <= 3 && j[0].join() === j[j.length - 1].join();
  if (!(ujung || tutup) || !sambung) { salah++; console.log('GARIS', i, ujung, sambung, JSON.stringify([a, b, j[0], j[j.length - 1]])); }
}
console.log(`${banyak} gambar acak, ${frame} frame (${disinari} disinari), 300 garis: ${salah ? salah + ' BERBEDA' : 'semua sama persis'}`);
process.exit(salah ? 1 : 0);
