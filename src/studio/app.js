'use strict';
const $ = id => document.getElementById(id);
const JENIS = { art: 'Gambar', object: 'Objek 3D', character: 'Karakter', song: 'Musik', sfx: 'Efek suara', vfx: 'Efek visual', cel2d: 'Sprite halus', tileset: 'Tileset' };
const MULAI = {
  object: 'mat kayu #9a6236 roughness=.75\nbox kotak kayu size=1,1,1 at=0,.5,0 bevel=.06\n',
  character: 'character tokoh hair=messy\ncolor skin=#d99a6c hair=#2a1c17 shirt=#3f7f6b pants=#35507c shoes=#f2eee6\nmotion idle walk run jump\n',
  song: 'song bpm=104 key=C scale=minor\nchords 1 6 4 5\nmelody 5 - 3 - 1 - 2 3 | 4 - 3 - 1 - - . | 6 - 5 - 4 - 3 1 | 2 - - 3 2 - . .\npluck 1.3.5.3.1.3.5.3.\nbass 1.....1.5...1...\ndrum k...s...k.k.s...\n',
  sfx: 'sfx bunyi\ntone wave=square freq=520,880 time=.12 vol=.5 decay=4\n',
};
Object.assign(MULAI, {
  tileset: 'tileset padang size=16 variations=4 seed=3\nbase tanah color=#a9764a texture=dirt\nterrain rumput color=#5fa844 texture=grass edge=grass depth=4 shade=2\n',
  vfx: 'vfx ledakan style=burst color=#f2803c core=#fff3c4 frames=10 size=96\n',
  cel2d: 'cel2d jamur size=128 frames=8 fps=10 outline=#2a1626 thickness=2.6\ncapsule batang #f0dcc0 p=50,62,50,84 r=11,14 shade=#c9a98c\noval topi #c8413f at=50,46 r=32,22 shade=#8a2340 bob=2,0\noval bintik_a #f7e6cf at=38,42 r=6,5 no_outline=1 bob=2,0\noval bintik_b #f7e6cf at=60,36 r=5,4 no_outline=1 bob=2,0\noval mata_a #2a1626 at=45,75 r=2,3.4 no_outline=1\noval mata_b #2a1626 at=56,75 r=2,3.4 no_outline=1\n',
});
const penampil = Penampil($('gl'));
let terbuka = null, sprite = [], semua = [], contoh = [], saring = '', dipilih = new Set();

async function api(url, badan) {
  const r = await fetch(url, badan && { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(badan) });
  const j = await r.json();
  if (!r.ok) throw Object.assign(new Error(j.error || r.status), { status: r.status });
  return j;
}
function status(teks, buruk) { $('status').textContent = teks || ''; $('status').className = buruk ? 'bad' : ''; }
function simpanan(t, salah) { $('simpanan').textContent = t; $('simpanan').className = salah ? 'bad' : ''; }
function kabar(teks, tombol, klik) {
  const k = el('div', {}, teks, tombol ? el('button', { textContent: tombol, onclick: () => { k.remove(); klik(); } }) : null);
  $('kabar').replaceChildren(k);
  setTimeout(() => k.remove(), tombol ? 8000 : 4000);
}
const coba = kerja => async (...a) => { try { await kerja(...a); } catch (e) { kabar(e.message); } };
const mode = m => { document.body.dataset.mode = m; };
const bukaResep = ya => { document.body.classList.toggle('resep', ya); $('lihatResep').setAttribute('aria-pressed', ya); };
const berkas = l => $('files').replaceChildren(...l.map(f => el('a', { href: `/file/${f}?v=${Date.now()}`, download: f, textContent: f })));
const ke = nama => { const h = nama ? '#/a/' + nama : '#/'; if (location.hash === h) rute(); else location.hash = h; };

const editor = Lukis({
  api, simpanan(t, salah) { simpanan(t, salah); if (salah) status(salah, true); },
  terlihat: () => document.body.dataset.mode === 'dua',
  tersimpan(r) {
    if (document.activeElement !== $('recipe')) $('recipe').value = r.recipe;
    status(r.warnings.join('\n')); berkas(r.files);
  },
});

// ---- tema
function tema(t) { document.documentElement.dataset.tema = t; try { localStorage.tema = t; } catch { /* tidak diingat */ } editor.gantiTema(); ombak(); }
$('tema').onclick = () => tema(document.documentElement.dataset.tema === 'terang' ? 'gelap' : 'terang');

// ---- pustaka
function lalu(d) {
  const s = Date.now() / 1000 - d;
  if (s < 90) return 'baru saja';
  for (const [n, t] of [[86400 * 30, 'bulan'], [86400, 'hari'], [3600, 'jam'], [60, 'menit']]) if (s >= n) return `${Math.floor(s / n)} ${t} lalu`;
  return '';
}
function gambarSampul(jenis, url) {
  const s = el('span', { className: 'sampul' });
  if (['song', 'sfx'].includes(jenis)) s.append(ikon(jenis));
  else s.append(el('img', { src: url, alt: '', loading: 'lazy', className: ['art', 'vfx', 'tileset'].includes(jenis) ? 'piksel' : '', onerror: e => e.target.replaceWith(ikon(jenis)) }));
  return s;
}
function kartu() {
  const q = $('cari').value.trim().toLowerCase(), ada = [...new Set(semua.map(a => a.kind))];
  if (!ada.includes(saring)) saring = '';
  $('saring').replaceChildren(...(ada.length > 1 ? ['', ...Object.keys(JENIS).filter(k => ada.includes(k))] : []).map(k => el('button', { className: 'pil', tekan: k === saring, textContent: k ? JENIS[k] : 'Semua', onclick: () => { saring = k; kartu(); } })));
  const l = semua.filter(a => (!saring || a.kind === saring) && a.name.includes(q));
  $('kartu').classList.toggle('memilih', dipilih.size > 0);
  $('kartu').replaceChildren(...l.map(a => el('li', { className: 'kartu' + (dipilih.has(a.name) ? ' pilih' : '') },
    el('button', { className: 'buka', onclick: () => ke(a.name) }, gambarSampul(a.kind, `/api/thumb?name=${a.name}&v=${a.version}`), el('span', { className: 'nama', textContent: a.name }), el('span', { className: 'rinci', textContent: `${JENIS[a.kind] || a.kind}, ${lalu(a.modified)}` })),
    el('input', { type: 'checkbox', className: 'tandai', label: `Pilih ${a.name}`, checked: dipilih.has(a.name), onchange: e => { e.target.checked ? dipilih.add(a.name) : dipilih.delete(a.name); kartu(); } }),
    el('button', { className: 'ik lebih', label: `Menu ${a.name}`, onclick: e => menuAset(e.currentTarget, a) }, ikon('menu')))));
  const h = $('hampa');
  h.hidden = l.length > 0;
  if (!l.length) h.replaceChildren(...(semua.length
    ? [el('strong', { textContent: 'Tidak ada yang cocok' }), el('p', { textContent: 'Ubah kata pencarian atau pilih jenis lain.' }), el('button', { className: 'btn', textContent: 'Tampilkan semua', onclick: () => { $('cari').value = ''; saring = ''; kartu(); } })]
    : [el('strong', { textContent: 'Belum ada aset di proyek ini' }), el('p', { textContent: 'Buat sendiri, mulai dari salah satu contoh di bawah, atau minta AI agent Anda membuatnya. Aset baru langsung muncul di sini.' }), el('button', { className: 'btn utama', textContent: 'Buat aset', onclick: () => dialogBaru() })]));
  const p = $('pilihan');
  p.hidden = !dipilih.size;
  p.replaceChildren(el('span', { textContent: `${dipilih.size} dipilih` }),
    el('button', { className: 'btn', textContent: 'Ekspor ke Godot', onclick: coba(async () => { await ekspor([...dipilih], $('to').value.trim() || 'ekspor', 'godot'); dipilih.clear(); kartu(); }) }),
    el('button', { className: 'btn', textContent: 'Jadikan acuan gaya', title: 'Aset baru akan dibandingkan dengan gaya gambar-gambar ini', hidden: ![...dipilih].every(n => semua.some(a => a.name === n && a.kind === 'art')),
      onclick: coba(async () => { await api('/api/style', { names: [...dipilih] }); const n = dipilih.size; dipilih.clear(); kartu(); kabar(`Gaya proyek dipelajari dari ${n} gambar`); }) }),
    el('button', { className: 'btn', textContent: 'Hapus', onclick: coba(() => buang([...dipilih])) }),
    el('button', { className: 'btn', textContent: 'Batal', onclick: () => { dipilih.clear(); kartu(); } }));
}
async function muatPustaka() {
  const l = await api('/api/library');
  const sama = JSON.stringify(l) === JSON.stringify(semua);
  semua = l;
  dipilih = new Set([...dipilih].filter(n => l.some(a => a.name === n)));
  if (!sama || !$('kartu').children.length) kartu();
}
async function buang(nama) {
  const tanda = [];
  try { for (const n of nama) tanda.push((await api('/api/manage', { action: 'delete', name: n })).trash); }
  finally {
    dipilih.clear(); await muatPustaka();
    if (tanda.length) kabar(tanda.length === 1 ? `${nama[0]} dipindah ke sampah` : `${tanda.length} aset dipindah ke sampah`, 'Urungkan', coba(async () => { for (const t of tanda) await api('/api/manage', { action: 'restore', trash: t }); await muatPustaka(); }));
  }
}
function menuAset(tombol, a) {
  const m = $('menu'), r = tombol.getBoundingClientRect();
  const isi = (i, t, k) => el('button', { role: 'menuitem', onclick: () => { m.hidePopover(); k(); } }, ikon(i), t);
  m.replaceChildren(isi('pensil', 'Ganti nama', () => dialogNama(a, 'rename')), isi('salin', 'Gandakan', () => dialogNama(a, 'duplicate')), isi('buang', 'Hapus', coba(() => buang([a.name]))));
  m.showPopover();
  m.style.left = Math.min(r.left, innerWidth - m.offsetWidth - 12) + 'px';
  m.style.top = (r.bottom + m.offsetHeight + 8 > innerHeight ? r.top - m.offsetHeight - 4 : r.bottom + 4) + 'px';
  m.querySelector('button').focus();
}

// ---- dialog: aset baru, impor, contoh, ganti nama. Semuanya meminta nama lalu menjalankan `kerja(nama)`.
function bebas(nama) { let n = nama; for (let i = 2; semua.some(a => a.name === n); i++) n = `${nama}_${i}`; return n; }
function dialog({ judul, tombol, nama, jenis, kerja }) {
  const d = $('dialogBaru'), form = d.querySelector('form'), q = form.elements;
  let pilih = jenis ? 'art' : null;
  const gambar = () => {
    $('pilihJenis').hidden = !jenis; $('ukuranBaru').hidden = pilih !== 'art';
    $('pilihJenis').replaceChildren(...Object.keys(JENIS).map(k => el('button', { type: 'button', role: 'radio', ariaChecked: String(k === pilih), onclick: () => { pilih = k; gambar(); } }, ikon(k), JENIS[k])));
    $('pracetak').replaceChildren(...[16, 32, 48, 64, 128].map(n => el('button', { type: 'button', className: 'pil', tekan: q.lebar.value == n && q.tinggi.value == n, textContent: n, onclick: () => { q.lebar.value = q.tinggi.value = n; gambar(); } })));
  };
  gambar();
  $('judulBaru').textContent = judul; form.querySelector('.akhir .utama').textContent = tombol;
  $('salahBaru').textContent = ''; q.nama.value = nama || '';
  form.onsubmit = async e => {
    e.preventDefault();
    try { await kerja(q.nama.value, pilih, Number(q.lebar.value), Number(q.tinggi.value)); d.close(); }
    catch (e) { $('salahBaru').textContent = e.message; }
  };
  d.showModal(); q.nama.focus(); q.nama.select();
}
const buatResep = async (nama, resep) => {
  const r = await api('/api/build', { name: nama, recipe: resep, new: true });
  if (!r.ok) throw new Error(r.error);
  ke(nama);
};
function dialogBaru() {
  dialog({ judul: 'Buat aset', tombol: 'Buat', jenis: true, async kerja(nama, jenis, w, h) {
    if (jenis !== 'art') return buatResep(nama, MULAI[jenis]);
    await editor.baru(nama, w, h); editor.tutup(); ke(nama);
  } });
}
function dialogNama(a, aksi) {
  const ganti = aksi === 'rename';
  dialog({ judul: ganti ? `Ganti nama ${a.name}` : `Gandakan ${a.name}`, tombol: ganti ? 'Ganti nama' : 'Gandakan', nama: ganti ? a.name : bebas(a.name), async kerja(nama) {
    if (ganti && nama === a.name) return;
    await api('/api/manage', { action: aksi, name: a.name, to: nama }); await muatPustaka();
  } });
}
document.querySelectorAll('[data-tutup]').forEach(b => { b.onclick = () => b.closest('dialog').close(); });
$('buatBaru').onclick = dialogBaru;
$('cari').oninput = kartu;
$('impor').onclick = () => $('pilihFile').click();
async function impor(file) {
  const nama = file.name.replace(/\.[^.]*$/, '').toLowerCase().replace(/[^a-z0-9_]+/g, '_').slice(0, 60) || 'gambar';
  let isian;
  if (/\.png$/i.test(file.name)) {
    const g = await createImageBitmap(file, { premultiplyAlpha: 'none', colorSpaceConversion: 'none' });
    if (g.width < 4 || g.height < 4 || g.width > 512 || g.height > 512) throw new Error(`Gambar ${g.width} x ${g.height}. Batasnya 4 sampai 512 piksel per sisi.`);
    const k = el('canvas', { width: g.width, height: g.height }), x = k.getContext('2d');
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
  dialog({ judul: `Impor ${file.name}`, tombol: 'Impor', nama: bebas(nama), async kerja(nama) {
    await editor.baru(nama, 0, 0, isian); editor.tutup(); ke(nama);
    if (isian.warnings && isian.warnings.length) kabar(isian.warnings.join('. '));
  } });
}
$('pilihFile').onchange = e => { const f = e.target.files[0]; e.target.value = ''; if (f) impor(f).catch(e => kabar('Impor gagal: ' + e.message)); };
$('pustaka').ondragover = e => e.preventDefault();
$('pustaka').ondrop = e => { e.preventDefault(); const f = e.dataTransfer.files[0]; if (f) impor(f).catch(e => kabar('Impor gagal: ' + e.message)); };

// ---- membuka satu aset
// lembar frame mendatar; tiap frame sprite dari model 3D berbentuk kotak
function lembar(url, nama, sisi = 96, jumlah = 0) {
  const c = el('canvas'), img = new Image();
  img.onload = () => {
    const h = img.height, n = jumlah || Math.max(1, Math.round(img.width / h)), w = img.width / n, x = c.getContext('2d');
    c.width = w; c.height = h; c.style.width = c.style.height = sisi + 'px';
    let i = 0;
    const tik = () => { x.clearRect(0, 0, w, h); x.drawImage(img, i * w, 0, w, h, 0, 0, w, h); i = (i + 1) % n; };
    tik();
    if (n > 1) sprite.push(setInterval(tik, 110));
  };
  img.src = url;
  return el('figure', {}, c, nama || '');
}
function klip(l) {
  const k = $('klip');
  const pilih = i => { penampil.putar(i); [...k.children].forEach((b, j) => b.setAttribute('aria-pressed', j === i + 1)); };
  k.replaceChildren(...(l.length ? ['Diam', ...l] : []).map((n, i) => el('button', { className: 'pil', textContent: n, tekan: i === 0, onclick: () => pilih(i - 1) })));
}
async function tampilkan(a, tetap) {
  status(a.ok ? [a.summary, ...a.warnings].join('\n') : a.error, !a.ok);
  $('jenis').textContent = JENIS[a.kind] || a.kind;
  if (!a.ok) { if (!tetap) { mode('model'); klip([]); $('extra').replaceChildren(); if (penampil) penampil.kosong(); berkas([]); } return; }
  sprite.forEach(clearInterval); sprite = [];
  berkas(a.files);
  const url = f => `/file/${f}?v=${Date.now()}`;
  if (a.frames) {
    mode('dua');
    if (tetap && editor.nama() === a.name) await editor.muatUlang(); else { bukaResep(false); await editor.buka(a.name); }
    return status(a.warnings.join('\n'));
  }
  editor.tutup(); simpanan('');
  const wav = a.files.find(f => f.endsWith('.wav')), glb = a.files.find(f => f === a.name + '.glb');
  if (wav) { mode('suara'); return pilihSuara(a, url, tetap); }
  if (a.sheetFrames) {
    mode('lembar');
    return $('sprite').replaceChildren(lembar(url(a.name + '.png'), '', 384, a.sheetFrames));
  }
  if (a.kind === 'tileset') { mode('petak'); return petak(a, url, tetap); }
  mode('model');
  $('extra').replaceChildren(...a.files.filter(f => f.endsWith('.png') && !f.endsWith('_normal.png')).map(f => lembar(url(f), f)));
  if (!penampil) return status('Browser ini tidak mendukung WebGL2, jadi pratinjau 3D tidak tampil.', true);
  if (!glb) return penampil.kosong();
  const l = await penampil.muat(url(glb), tetap);
  if (l) klip(l);
}
$('build').onclick = async () => {
  const nama = terbuka;
  $('build').disabled = true; status('Sedang membuat');
  try { await tampilkan(await api('/api/build', { name: nama, recipe: $('recipe').value }), true); }
  catch (e) { status(e.message, true); }
  $('build').disabled = false;
};
$('recipe').onkeydown = e => { if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') $('build').click(); };
$('undo').onclick = editor.undo; $('redo').onclick = editor.redo;
$('lihatResep').onclick = async () => { const ya = !document.body.classList.contains('resep'); if (ya) await editor.simpan(); bukaResep(ya); };
// sesudah ekspor: yang ditulis, yang dibiarkan, dan catatan kalau ada file yang pernah diubah orang
async function ekspor(names, to, target) {
  const r = await api('/api/export', { names, to, target });
  kabar([`${r.written.length} file ditulis ke ${r.to}`, r.files.length > r.written.length ? `${r.files.length - r.written.length} sudah terbaru` : '', ...r.notes].filter(Boolean).join('. '));
}
$('formEkspor').onsubmit = coba(async e => {
  e.preventDefault(); await editor.simpan();
  await ekspor([terbuka], $('to').value.trim(), e.target.elements.target.value);
  $('menuEkspor').hidePopover();
});

// ---- tileset: melukis peta percobaan, tiap petak memilih ubinnya sendiri dari tetangganya
let peta = null;
async function petak(a, url, tetap) {
  const img = new Image(); img.src = url(a.name + '.png');
  const [k] = await Promise.all([fetch(url(a.name + '.json')).then(r => r.json()), img.decode()]);
  const w = 26, h = 16, isi = tetap && peta ? peta.isi : new Uint8Array(w * h);
  // bentuk awal: satu pulau dengan kolam, supaya semua jenis tepi langsung terlihat
  if (!(tetap && peta)) for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const d = ((x - 12.5) / 9) ** 2 + ((y - 7.5) / 5.4) ** 2, l = ((x - 15) / 3) ** 2 + ((y - 7.5) / 1.8) ** 2;
    isi[y * w + x] = k.index && new Set(k.index).size < 20 ? Number((y === 7 && x > 2 && x < 23) || (x === 8 && y > 2 && y < 13) || (x === 17 && y > 6 && y < 14)) : Number(d < 1 && l > 1);
  }
  peta = { k, img, w, h, isi };
  gambarPeta();
}
function gambarPeta() {
  const { k, img, w, h, isi } = peta, t = k.tile, c = $('petaUji'), x = c.getContext('2d'), b = k.bits;
  c.width = w * t; c.height = h * t;
  const ada = (i, j) => i >= 0 && j >= 0 && i < w && j < h && isi[j * w + i];
  for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) {
    let m = 0;
    for (const [n, dx, dy] of [['n', 0, -1], ['ne', 1, -1], ['e', 1, 0], ['se', 1, 1], ['s', 0, 1], ['sw', -1, 1], ['w', -1, 0], ['nw', -1, -1]]) if (ada(i + dx, j + dy)) m |= b[n];
    const dasar = ada(i, j) ? k.index[m] : k.base;
    if (dasar === null || dasar === undefined) continue;
    const no = dasar + (Math.imul(i * 73856093 ^ j * 19349663, 2654435761) >>> 16) % k.variations * k.variation_step;
    x.drawImage(img, no % k.columns * t, Math.floor(no / k.columns) * t, t, t, i * t, j * t, t, t);
  }
}
{
  const c = $('petaUji');
  let nilai = null;
  const isiPetak = e => {
    const r = c.getBoundingClientRect(), x = Math.floor((e.clientX - r.left) / r.width * peta.w), y = Math.floor((e.clientY - r.top) / r.height * peta.h);
    if (x < 0 || y < 0 || x >= peta.w || y >= peta.h || peta.isi[y * peta.w + x] === nilai) return;
    peta.isi[y * peta.w + x] = nilai; gambarPeta();
  };
  c.onpointerdown = e => { if (!peta) return; c.setPointerCapture(e.pointerId); nilai = e.button === 2 ? 0 : 1; isiPetak(e); };
  c.onpointermove = e => { if (nilai !== null) isiPetak(e); };
  c.onpointerup = c.onpointercancel = () => { nilai = null; };
  c.oncontextmenu = e => e.preventDefault();
}

// ---- suara
let puncak = [];
const SUASANA = { '': 'Lengkap', _calm: 'Tenang', _combat: 'Tegang', _boss: 'Bos' };
function pilihSuara(a, url, tetap) {
  const ada = Object.keys(SUASANA).filter(k => a.files.includes(`${a.name}${k}.wav`));
  // ganti suasana di tengah lagu: posisinya dipertahankan, seperti di dalam game
  const pakai = async (k, t) => {
    const s = $('suara'), di = s.currentTime, jalan = !s.paused;
    [...$('stem').children].forEach((b, i) => b.setAttribute('aria-pressed', ada[i] === k));
    await muatSuara(url(`${a.name}${k}.wav`), a.kind === 'song', t);
    if (t && di) s.currentTime = di;
    if (t && jalan) s.play();
  };
  $('stem').replaceChildren(...(ada.length > 1 ? ada : []).map(k => el('button', { className: 'pil', textContent: SUASANA[k], onclick: () => pakai(k, true) })));
  return pakai('', tetap);
}
async function muatSuara(url, ulang, tetap) {
  const s = $('suara');
  s.pause(); s.src = url;
  if (!tetap) { s.loop = ulang; $('ulangSuara').setAttribute('aria-pressed', ulang); }
  const d = (await new OfflineAudioContext(1, 1, 44100).decodeAudioData(await (await fetch(url)).arrayBuffer())).getChannelData(0), n = 220;
  puncak = Array.from({ length: n }, (_, i) => { let m = 0; for (let j = Math.floor(i * d.length / n); j < (i + 1) * d.length / n; j++) m = Math.max(m, Math.abs(d[j] || 0)); return m; });
  ombak();
}
function ombak() {
  const k = $('ombak'), s = $('suara'), r = devicePixelRatio || 1, w = k.clientWidth * r, h = k.clientHeight * r;
  if (!w || !puncak.length) return;
  if (k.width !== Math.round(w) || k.height !== Math.round(h)) { k.width = w; k.height = h; }
  const x = k.getContext('2d'), c = getComputedStyle(document.documentElement), di = s.duration ? s.currentTime / s.duration : 0, l = w / puncak.length;
  x.clearRect(0, 0, w, h);
  puncak.forEach((p, i) => { x.fillStyle = c.getPropertyValue(i / puncak.length < di ? '--aksen' : '--redup'); const t = Math.max(2 * r, p * h); x.fillRect(i * l, (h - t) / 2, Math.max(1, l - 2 * r), t); });
  const m = v => `${Math.floor(v / 60)}:${String(Math.floor(v % 60)).padStart(2, '0')}`;
  $('waktuSuara').textContent = s.duration ? `${m(s.currentTime)} / ${m(s.duration)}` : '';
}
function tombolSuara() { const p = !$('suara').paused; $('putarSuara').replaceChildren(ikon(p ? 'jeda' : 'putar')); $('putarSuara').setAttribute('aria-label', p ? 'Jeda' : 'Putar'); if (p) requestAnimationFrame(function jalan() { ombak(); if (!$('suara').paused) requestAnimationFrame(jalan); }); }
$('putarSuara').onclick = () => { const s = $('suara'); s.paused ? s.play() : s.pause(); };
$('ulangSuara').onclick = e => { const s = $('suara'); s.loop = !s.loop; e.currentTarget.setAttribute('aria-pressed', s.loop); };
$('ombak').onclick = e => { const s = $('suara'), r = e.target.getBoundingClientRect(); if (s.duration) { s.currentTime = (e.clientX - r.left) / r.width * s.duration; ombak(); } };
for (const e of ['play', 'pause', 'ended']) $('suara').addEventListener(e, tombolSuara);
for (const e of ['loadedmetadata', 'seeked']) $('suara').addEventListener(e, ombak);
addEventListener('resize', ombak);

// ---- alamat: #/ pustaka, #/a/nama satu aset
async function rute() {
  const nama = (location.hash.match(/^#\/a\/([a-z0-9_]{1,64})$/) || [])[1];
  if (editor.nama() && editor.nama() !== nama && !await editor.simpan()) { location.hash = '#/a/' + editor.nama(); return kabar('Selesaikan dulu perubahan di gambar ini.'); }
  $('suara').pause();
  if (!nama) { editor.tutup(); sprite.forEach(clearInterval); sprite = []; terbuka = null; simpanan(''); if (penampil) penampil.kosong(); mode('pustaka'); document.title = 'UniBlend Studio'; return muatPustaka(); }
  if (nama === editor.nama()) return;
  try {
    const a = await api('/api/asset?name=' + nama);
    terbuka = nama; $('judul').textContent = nama; document.title = nama + ' - UniBlend'; $('recipe').value = a.recipe; bukaResep(false);
    await tampilkan(a, false);
  } catch (e) { kabar(e.message); ke(''); }
}
addEventListener('hashchange', coba(rute));
// aset yang dibuat AI agent muncul sendiri di pustaka
setInterval(() => { if (!document.hidden && document.body.dataset.mode === 'pustaka' && !document.querySelector('dialog[open]')) muatPustaka().catch(() => {}); }, 3000);

(async () => {
  let t; try { t = localStorage.tema; } catch { /* tidak diingat */ }
  tema(t || (matchMedia('(prefers-color-scheme: light)').matches ? 'terang' : 'gelap'));
  tombolSuara();
  contoh = await api('/api/examples');
  $('contoh').replaceChildren(...contoh.map(c => el('li', { className: 'kartu' }, el('button', { className: 'buka', title: c.about, onclick: () => dialog({ judul: `Mulai dari ${c.name}`, tombol: 'Buat', nama: bebas(c.name), kerja: n => buatResep(n, c.recipe) }) },
    gambarSampul(c.kind, '/api/thumb?example=' + c.name), el('span', { className: 'nama', textContent: c.name })))));
  $('folder').textContent = 'Folder proyek: ' + (await api('/api/folder')).replace(/^\\\\\?\\/, '');
  const x = await api('/api/export');
  $('dasarEkspor').textContent = `Di dalam ${x.base.replace(/^\\\\\?\\/, '')}` + (x.outside ? '' : '. Untuk folder lain, jalankan studio dengan --ekspor-ke');
  $('targetMentah').hidden = x.outside;
  await rute();
})().catch(e => kabar(e.message));
