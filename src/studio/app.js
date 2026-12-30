'use strict';
const $ = id => document.getElementById(id);
const penampil = Penampil($('gl'));
let terbuka = null, sprite = [];

const buat = (tag, isi, props) => Object.assign(document.createElement(tag), { textContent: isi || '' }, props);
function status(teks, buruk) { $('status').textContent = teks; $('status').className = buruk ? 'bad' : ''; }
async function api(url, badan) {
  const r = await fetch(url, badan && { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(badan) });
  const j = await r.json();
  if (!r.ok) throw new Error(j.error || r.status);
  return j;
}

async function daftar() {
  const l = await api('/api/assets');
  $('assets').replaceChildren(...(l.length ? l.map(n => buat('button', n, { className: n === terbuka ? 'on' : '', onclick: () => buka(n) }))
    : [buat('button', 'belum ada', { disabled: true })]));
}

// lembar frame mendatar; tanpa `jumlah`, tiap frame dianggap kotak (sprite dari model 3D)
function lembar(url, nama, jumlah, besar) {
  const c = buat('canvas'), f = buat('figure'), img = new Image();
  f.append(c, buat('figcaption', nama));
  img.onload = () => {
    const h = img.height, n = jumlah || Math.max(1, Math.round(img.width / h)), w = img.width / n, x = c.getContext('2d');
    c.width = w; c.height = h;
    const skala = besar / Math.max(w, h);
    c.style.width = w * skala + 'px'; c.style.height = h * skala + 'px';
    let i = 0;
    const tik = () => { x.clearRect(0, 0, w, h); x.drawImage(img, i * w, 0, w, h, 0, 0, w, h); i = (i + 1) % n; };
    tik();
    if (n > 1) sprite.push(setInterval(tik, 110));
  };
  img.src = url;
  return f;
}

async function tampilkan(a, tetapSudut) {
  status(a.ok ? [a.summary, ...a.warnings.map(w => 'peringatan: ' + w)].join('\n') : a.error, !a.ok);
  if (!a.ok) return; // hasil terakhir yang berhasil tetap tampil
  sprite.forEach(clearInterval); sprite = [];
  const url = f => `/file/${f}?v=${Date.now()}`;
  $('files').replaceChildren(...a.files.map(f => buat('a', f + ' ', { href: url(f), download: f })));
  $('extra').replaceChildren(...a.files.filter(f => f.endsWith('.png')).map(f => lembar(url(f), f, a.frames, a.frames ? 256 : 128)),
    ...a.files.filter(f => f.endsWith('.wav')).map(f => buat('audio', '', { controls: true, loop: true, src: url(f) })));
  $('clip').replaceChildren(buat('option', 'diam di tempat', { value: -1 }));
  const glb = a.files.find(f => f === a.name + '.glb');
  $('view').style.display = $('bar').style.display = glb ? '' : 'none';
  if (!penampil) return;
  if (!glb) return penampil.kosong();
  const klip = await penampil.muat(url(glb), tetapSudut);
  if (klip) $('clip').append(...klip.map((n, i) => buat('option', n, { value: i })));
}

async function buka(nama) {
  try {
    const a = await api('/api/asset?name=' + encodeURIComponent(nama));
    terbuka = nama; $('name').value = nama; $('recipe').value = a.recipe; $('title').textContent = nama;
    if (!a.ok) { $('files').replaceChildren(); $('extra').replaceChildren(); penampil && penampil.kosong(); }
    await tampilkan(a, false);
    await daftar();
  } catch (e) { status(e.message, true); }
}

async function bangun() {
  const name = $('name').value.trim();
  $('build').disabled = true; status('sedang membuat...');
  try {
    const a = await api('/api/build', { name, recipe: $('recipe').value, new: name !== terbuka });
    const sama = name === terbuka;
    if (a.ok) { terbuka = name; $('title').textContent = name; }
    await tampilkan(a, sama);
    await daftar();
  } catch (e) { status(e.message, true); }
  $('build').disabled = false;
}

$('build').onclick = bangun;
$('recipe').addEventListener('keydown', e => { if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') bangun(); });
$('clip').onchange = () => penampil && penampil.putar(Number($('clip').value));
$('export').onclick = async () => {
  try {
    if (!terbuka) throw new Error('buat atau pilih aset dulu');
    const r = await api('/api/export', { name: terbuka, to: $('to').value.trim() });
    status(`diekspor ke ${r.to}: ${r.files.join(', ')}`);
  } catch (e) { status(e.message, true); }
};

(async () => {
  const contoh = await api('/api/examples');
  $('examples').replaceChildren(...contoh.map(c => buat('button', c.name, { title: c.about, onclick: () => {
    terbuka = null; $('name').value = c.name + '_saya'; $('recipe').value = c.recipe; $('title').textContent = c.about;
    status('Contoh dimuat. Tekan Buat.'); daftar();
  } })));
  await daftar();
  if (!penampil) status('Browser ini tidak mendukung WebGL2, jadi pratinjau 3D tidak tampil.', true);
})();

fetch('/api/folder').then(r => r.json()).then(f => { document.getElementById('folder').textContent = 'Folder: ' + f; });
