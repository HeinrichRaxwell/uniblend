'use strict';
const $ = id => document.getElementById(id);
const penampil = Penampil($('gl'));
let terbuka = null, sprite = [];

const buat = (tag, isi, props) => Object.assign(document.createElement(tag), { textContent: isi || '' }, props);
function status(teks, buruk) { $('status').textContent = teks; $('status').className = buruk ? 'bad' : ''; }
async function api(url, badan) {
  const r = await fetch(url, badan && { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(badan) });
  const j = await r.json();
  if (!r.ok) throw Object.assign(new Error(j.error || r.status), { status: r.status });
  return j;
}

const dua = ya => { document.body.classList.toggle('dua', ya); if (!ya) editor.tutup(); };
const bukaResep = ya => { document.body.classList.toggle('resep', ya); $('lihatResep').setAttribute('aria-pressed', ya); };
function berkas(l) {
  $('files').replaceChildren(...l.flatMap(f => [buat('a', f, { href: `/file/${f}?v=${Date.now()}`, download: f }), ' ']));
}
const editor = Lukis({
  api,
  terlihat: () => document.body.classList.contains('dua'),
  simpanan(t, salah) { $('simpanan').textContent = t; $('simpanan').className = salah ? 'bad' : ''; if (salah) status(salah, true); },
  tersimpan(r) {
    if (document.activeElement !== $('recipe')) $('recipe').value = r.recipe;
    status([r.summary, ...r.warnings.map(w => 'peringatan: ' + w)].join('\n')); berkas(r.files);
  },
});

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
  berkas(a.files);
  if (a.frames) {
    if (tetapSudut && editor.nama() === a.name) await editor.muatUlang();
    else { bukaResep(false); await editor.buka(a.name); }
    dua(true);
    return;
  }
  dua(false); $('simpanan').textContent = '';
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
    if (editor.nama() && !await editor.simpan()) return status('Selesaikan dulu perubahan di gambar yang terbuka.', true);
    const a = await api('/api/asset?name=' + encodeURIComponent(nama));
    terbuka = nama; $('name').value = nama; $('recipe').value = a.recipe; $('title').textContent = nama;
    if (!a.ok) { dua(false); $('files').replaceChildren(); $('extra').replaceChildren(); penampil && penampil.kosong(); }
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

$('undo').onclick = editor.undo;
$('redo').onclick = editor.redo;
$('lihatResep').onclick = async () => {
  const ya = !document.body.classList.contains('resep');
  if (ya) await editor.simpan();
  bukaResep(ya);
};

// gambar baru dan impor memakai dialog yang sama; `isian` adalah gambar yang diimpor
function dialogBaru(nama, isian) {
  const d = $('dialogBaru'), form = d.querySelector('form'), q = form.elements;
  $('judulBaru').textContent = isian ? 'Impor gambar' : 'Gambar baru';
  $('ukuranBaru').hidden = !!isian; $('ukuranBaru').style.display = isian ? 'none' : '';
  $('salahBaru').textContent = ''; q.nama.value = nama;
  form.onsubmit = async e => {
    e.preventDefault();
    try {
      if (editor.nama() && !await editor.simpan()) throw new Error('Selesaikan dulu perubahan di gambar yang terbuka.');
      sprite.forEach(clearInterval); sprite = [];
      await editor.baru(q.nama.value, Number(q.lebar.value), Number(q.tinggi.value), isian);
      terbuka = q.nama.value; $('name').value = terbuka; $('title').textContent = terbuka;
      bukaResep(false); dua(true); d.close(); await daftar();
      if (isian && isian.warnings && isian.warnings.length) status(isian.warnings.join('\n'));
    } catch (e) { $('salahBaru').textContent = e.message; }
  };
  d.showModal();
}
document.querySelectorAll('[data-tutup]').forEach(b => { b.onclick = () => b.closest('dialog').close(); });
$('gambarBaru').onclick = () => dialogBaru('');
$('impor').onclick = () => $('pilihFile').click();
$('pilihFile').onchange = async e => {
  const file = e.target.files[0]; e.target.value = '';
  if (!file) return;
  const nama = file.name.replace(/\.[^.]*$/, '').toLowerCase().replace(/[^a-z0-9_]+/g, '_').slice(0, 64);
  try {
    let isian;
    if (/\.png$/i.test(file.name)) {
      const g = await createImageBitmap(file, { premultiplyAlpha: 'none', colorSpaceConversion: 'none' });
      if (g.width < 4 || g.height < 4 || g.width > 512 || g.height > 512) throw new Error(`Gambar ${g.width} x ${g.height}. Batasnya 4 sampai 512 piksel per sisi.`);
      const k = buat('canvas', '', { width: g.width, height: g.height }), x = k.getContext('2d');
      x.drawImage(g, 0, 0);
      const px = new Uint8Array(x.getImageData(0, 0, g.width, g.height).data), warna = new Set();
      for (let i = 0; i < px.length && warna.size <= 64; i += 4) if (px[i + 3]) warna.add(keHex(px.subarray(i, i + 3)));
      isian = { width: g.width, height: g.height, ms: [100], tags: [], palette: warna.size <= 64 ? [...warna] : [],
        layers: [{ name: 'lukisan', hand: true, opacity: 1, blend: 'normal', visible: true, cels: [await kemas(px)] }] };
    } else {
      const b = new Uint8Array(await file.arrayBuffer());
      let s = '';
      for (let i = 0; i < b.length; i += 8192) s += String.fromCharCode(...b.subarray(i, i + 8192));
      isian = await api('/api/import', { data: btoa(s) });
    }
    dialogBaru(nama, isian);
  } catch (e) { status('Impor gagal: ' + e.message, true); }
};

(async () => {
  const contoh = await api('/api/examples');
  $('examples').replaceChildren(...contoh.map(c => buat('button', c.name, { title: c.about, onclick: async () => {
    if (editor.nama() && !await editor.simpan()) return status('Selesaikan dulu perubahan di gambar yang terbuka.', true);
    dua(false); bukaResep(false); $('simpanan').textContent = ''; $('files').replaceChildren();
    terbuka = null; $('name').value = c.name + '_saya'; $('recipe').value = c.recipe; $('title').textContent = c.about;
    status('Contoh dimuat. Tekan Buat.'); daftar();
  } })));
  await daftar();
  if (!penampil) status('Browser ini tidak mendukung WebGL2, jadi pratinjau 3D tidak tampil.', true);
})();

fetch('/api/folder').then(r => r.json()).then(f => { document.getElementById('folder').textContent = 'Folder: ' + f; });
