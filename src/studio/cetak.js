'use strict';
// Benda 3D di gambar 2D: dialog "Jadikan sprite 2D", dan pengaturan layer tertaut di inspector.
// Pikselnya selalu datang dari mesin (src/cetak); di sini tidak ada yang digambar ulang sendiri.

/// nama di resep, label, dan sudutnya: sama dengan PANDANG di src/cetak/mod.rs
const PANDANG = [['three', 'Serong'], ['iso', 'Isometrik 2:1'], ['top', 'Dari atas 3/4'], ['front', 'Depan'], ['side', 'Samping'], ['back', 'Belakang']];
const SUDUT_PANDANG = { three: [26.565, 30], iso: [45, 30], top: [0, 45], front: [0, 0], side: [90, 0], back: [180, 0] };
const NADA = [['', 'Otomatis'], ['2', '2 nada'], ['3', '3 nada'], ['4', '4 nada'], ['5', '5 nada']];
const GARIS_CETAK = [['', 'Otomatis'], ['full', 'Luar dan dalam'], ['inner', 'Hanya dalam'], ['none', 'Tanpa garis']];
const pilihanCetak = (isi, nilai, ubah, props) => {
  const s = el('select', { ...props, onchange: () => ubah(s.value) }, ...isi.map(([v, t]) => el('option', { value: v, textContent: t })));
  s.value = nilai;
  return s;
};

/// Kanvas diperbesar atau digeser: letak benda ikut. Dipakai siapa pun yang mengubah ukuran gambar.
function geserCetak(render, dx, dy, k = 1) {
  if (!render || !render.at) return render;
  const [x, y] = render.at.split(',').map(Number), b = v => String(Math.round(v * 1000) / 1000);
  return { ...render, at: `${b(x * k + dx)},${b(y * k + dy)}`, scale: render.scale && b(render.scale * k) };
}
/// tag berganti nama (`baru`) atau dihapus (null): clip=nama@tag ikut
function tagCetak(render, lama, baru) {
  if (!render || !render.clip || !render.clip.includes('@')) return render;
  const l = render.clip.split(';').map(k => { const [n, t] = k.split('@'); return t !== lama ? k : baru && `${n}@${baru}`; }).filter(Boolean);
  return { ...render, clip: l.join(';') || null };
}

/// Layer tertaut di editor. `d` menyediakan doc, ganti(layers) tanpa catatan undo, ubah(layer) dengan undo.
function Tautan(pakai, d) {
  const cap = {}; // versi benda yang terakhir dilihat; cel dari versi lain dianggap basi
  const gerakan = {};
  let tunda = 0, pas = false;
  const umum = doc => [doc.width, doc.height, doc.ms.length, doc.tags.map(t => [t.name, t.from, t.to]), !!doc.outline, doc.strict ? doc.palette : 0];
  const kunci = (doc, l) => JSON.stringify([umum(doc), l.render, cap[l.render.render]]);
  const tertaut = doc => doc.layers.filter(l => l.render);

  /// cel yang baru datang bersama dokumennya sudah pasti cocok
  function masuk(doc) {
    for (const l of doc.layers) if (l.render) { cap[l.render.render] = l.stamp; }
    for (const l of doc.layers) if (l.render) l.kunciCetak = kunci(doc, l);
    return doc;
  }
  function periksa() {
    const doc = d.doc();
    if (!doc || !tertaut(doc).some(l => l.kunciCetak !== kunci(doc, l))) return;
    clearTimeout(tunda);
    tunda = setTimeout(cetak, 40);
  }
  async function cetak() {
    const doc = d.doc();
    if (!doc) return;
    const l = tertaut(doc), minta = new Map(l.map(x => [x.id, kunci(doc, x)])), fit = pas;
    try {
      const r = await pakai.api('/api/render', {
        width: doc.width, height: doc.height, frames: doc.ms.length, outline: doc.outline, palette: doc.strict ? doc.palette : [], fit,
        tags: doc.tags, layers: l.map(x => ({ name: x.name, render: x.render })),
      });
      const cels = await Promise.all(r.layers.map(x => Promise.all(x.cels.map(bongkar))));
      const kini = d.doc();
      if (!kini || kini.name !== doc.name) return;
      let bergeser = false;
      const layers = kini.layers.map(x => {
        const i = l.findIndex(y => y.id === x.id);
        if (i < 0 || !x.render || kunci(kini, x) !== minta.get(x.id)) return x;
        const b = r.layers[i], baru = { ...x, cels: cels[i] };
        cap[x.render.render] = b.stamp;
        if (fit) { baru.render = { ...x.render, scale: b.scale, at: b.at }; bergeser = true; }
        baru.kunciCetak = kunci(kini, baru);
        return baru;
      });
      if (fit) pas = false;
      d.ganti(layers, bergeser);
      periksa();
    } catch (e) { pakai.kabar('Benda 3D tidak bisa dicetak: ' + e.message); }
  }

  /// bagian inspector untuk layer tertaut yang sedang dipilih
  function panel(tempat, l) {
    if (!l.render) { tempat.replaceChildren(); return; }
    const doc = d.doc(), r = l.render, nama = r.render;
    // layer lain dari benda dan pandangan yang sama (bayangan, bagian terpisah) ikut berubah
    const seregu = doc.layers.filter(x => x.render && x.render.render === nama && x.render.view === r.view && x.render.turn === r.turn && x.render.at === r.at).map(x => x.id);
    const regu = (baru, ulangPas) => {
      pas = pas || ulangPas;
      d.ubah(doc.layers.map(x => seregu.includes(x.id) ? { ...x, render: { ...x.render, ...baru, ...(ulangPas ? { scale: null, at: null } : {}) } } : x));
    };
    const sendiri = baru => d.ubah(doc.layers.map(x => x.id === l.id ? { ...x, render: { ...x.render, ...baru } } : x));
    const pandang = r.view || 'three', bebas = !SUDUT_PANDANG[pandang], sudut = bebas ? pandang.split(',').map(Number) : SUDUT_PANDANG[pandang];
    const angka = (i, tip) => el('input', { type: 'number', value: Math.round(sudut[i] * 10) / 10, step: 5, min: i ? -90 : -360, max: i ? 90 : 360, label: tip, title: tip, onchange: e => {
      const v = [...sudut], m = i ? 90 : 360; v[i] = Math.min(m, Math.max(-m, Number(e.target.value) || 0)); regu({ view: v.join(',') }, true);
    } });
    const baris = (teks, isi) => [el('label', { textContent: teks }), isi];
    const klip = gerakan[nama];
    if (!klip) {
      gerakan[nama] = [];
      pakai.api('/api/rig?name=' + encodeURIComponent(nama)).then(j => { gerakan[nama] = j.clips.map(k => k.name); const a = d.aktif(); if (a && a.render && a.render.render === nama) panel(tempat, a); }).catch(() => { delete gerakan[nama]; });
    }
    const biasa = !r.clip || (klip || []).includes(r.clip);
    const isiKlip = [['', 'Diam'], ...(klip || []).map(n => [n, n]), ...(biasa ? [] : [[r.clip, r.clip.replaceAll(';', ', ')]])];
    tempat.replaceChildren(
      el('div', { className: 'taut' }, ikon('object'), el('span', {}, 'Tertaut ke ', el('a', { href: '#/a/' + nama, textContent: nama })), tombolIkon('pas', 'Paskan ulang\nHitung lagi ukuran dan letak benda di kanvas', () => regu({}, true))),
      el('div', { className: 'sifat' },
        ...baris('Pandangan', pilihanCetak([...PANDANG, ['bebas', 'Sudut bebas']], bebas ? 'bebas' : pandang, v => regu({ view: v === 'bebas' ? sudut.join(',') : v }, v !== 'bebas'), { label: 'Pandangan benda 3D' })),
        ...(bebas ? baris('Putar, tunduk', el('div', { className: 'dua' }, angka(0, 'Putar mendatar, derajat'), angka(1, 'Menunduk, derajat'))) : []),
        ...(r.shadow === '1' ? baris('Isi', el('em', { textContent: 'Bayangan di lantai' })) : [
          ...baris('Nada', pilihanCetak(NADA, r.tones || '', v => sendiri({ tones: v || null }), { label: 'Banyak nada warna' })),
          ...baris('Garis', pilihanCetak(GARIS_CETAK, r.line || '', v => sendiri({ line: v || null }), { label: 'Garis tepi benda' }))]),
        ...(doc.ms.length > 1 ? baris('Gerakan', pilihanCetak(isiKlip, r.clip || '', v => regu({ clip: v || null }, false), { label: 'Gerakan benda 3D' })) : [])),
      el('div', { className: 'aksiGerak' }, el('button', { className: 'btn', textContent: 'Ubah jadi lukisan', title: 'Lepas dari benda 3D. Pikselnya tetap dan bisa dilukis langsung.', onclick: () => d.lepas(l) })));
  }
  return { masuk, periksa, panel };
}

/// dialog "Jadikan sprite 2D" untuk benda yang sedang dibuka
function DialogSprite(pakai) {
  const d = el('dialog', { id: 'dialogSprite' });
  d.setAttribute('aria-labelledby', 'judulSprite');
  document.body.append(d);
  let o = null, klip = [], urut = 0, putar = 0, tunda = 0, gambar = null;
  const MAKS = 32;

  const permintaan = () => ({
    asset: o.aset, view: o.view, width: o.sisi, height: o.sisi, turn: o.arah, frames: o.frame,
    ...(o.klip ? { clip: o.klip } : {}), ...(o.nada ? { tones: Number(o.nada) } : {}), ...(o.garis ? { line: o.garis } : {}), shadow: o.bayangan,
  });
  async function segarkan() {
    const u = ++urut;
    try {
      const j = await pakai.api('/api/sprite', { ...permintaan(), preview: true });
      const cels = await Promise.all(j.layers.map(l => Promise.all(l.cels.map(bongkar))));
      if (u !== urut || !d.open) return;
      const w = j.width, h = j.height, dok = { ...j, outline: null };
      gambar = { ms: j.ms, arah: o.arah > 1 && j.tags.length ? j.tags : [{ name: '', from: 0, to: j.ms.length - 1 }], warna: new Set(), frame: j.ms.map((_, f) => {
        const k = el('canvas', { width: w, height: h }), img = new ImageData(w, h);
        gabung(dok, cels.map(c => c[f]), null, img.data, 0, 0, w, h);
        k.getContext('2d').putImageData(img, 0, 0);
        return { k, img };
      }) };
      for (const f of gambar.frame) { const p = new Uint32Array(f.img.data.buffer); for (const c of p) if (c >>> 24 === 255) gambar.warna.add(c); }
      d.querySelector('.salah').textContent = '';
      tata(w, h);
    } catch (e) { if (u === urut && d.open) d.querySelector('.salah').textContent = e.message; }
  }
  /// satu kanvas per arah, semuanya bergerak bersama
  function tata(w, h) {
    const n = gambar.arah.length, kolom = n > 4 ? 4 : n > 1 ? 2 : 1, ruang = 296 / kolom - 8, k = Math.max(1, Math.floor(ruang / Math.max(w, h)));
    const lebar = Math.min(ruang, w * k), kotak = d.querySelector('.lihat');
    kotak.style.gridTemplateColumns = `repeat(${kolom}, auto)`;
    kotak.replaceChildren(...gambar.arah.map(t => { const c = el('canvas', { width: w, height: h, title: t.name.replaceAll('_', ' ') }); c.style.width = lebar + 'px'; return c; }));
    d.querySelector('.rincian').textContent = `${w * gambar.ms.length} x ${h} piksel, ${gambar.ms.length} frame, ${gambar.warna.size} warna`;
    clearTimeout(putar);
    let i = 0;
    const tik = () => {
      if (!d.open) return;
      gambar.arah.forEach((t, a) => { const c = kotak.children[a], f = gambar.frame[t.from + i % (t.to - t.from + 1)]; if (c && f) { const x = c.getContext('2d'); x.clearRect(0, 0, w, h); x.drawImage(f.k, 0, 0); } });
      i++; if (gambar.ms.length > n) putar = setTimeout(tik, gambar.ms[0]);
    };
    tik();
  }
  function ubah(baru) {
    o = { ...o, ...baru };
    o.frame = Math.min(o.frame, Math.floor(MAKS / o.arah));
    isi();
    clearTimeout(tunda); tunda = setTimeout(segarkan, 30);
  }
  function isi() {
    const maks = Math.floor(MAKS / o.arah);
    const pil = (daftar, nilai, kerja, nama) => el('div', { className: 'pracetak', role: 'group', ariaLabel: nama }, ...daftar.map(([v, t]) => el('button', { type: 'button', className: 'pil', tekan: v === nilai, textContent: t, onclick: () => kerja(v) })));
    const fokus = document.activeElement && d.contains(document.activeElement) ? document.activeElement.textContent : null;
    d.querySelector('.aturSprite').replaceChildren(
      el('label', {}, 'Pandangan', pilihanCetak(PANDANG, o.view, v => ubah({ view: v }))),
      el('div', { className: 'bidang' }, 'Ukuran', pil([24, 32, 48, 64, 96, 128].map(n => [n, n]), o.sisi, v => ubah({ sisi: v }), 'Ukuran')),
      el('div', { className: 'bidang' }, 'Arah hadap', pil([[1, 'Satu'], [4, '4 arah'], [8, '8 arah'], [16, 'Berputar']], o.arah, v => ubah(v === 16 ? { arah: 16, klip: '', frame: 1 } : { arah: v, frame: o.klip ? Math.max(4, o.frame) : 1 }), 'Arah hadap')),
      klip.length && o.arah !== 16 ? el('label', {}, 'Gerakan', pilihanCetak([['', 'Diam'], ...klip.map(k => [k, k])], o.klip, v => ubah({ klip: v, frame: v ? Math.max(o.frame, o.arah > 1 ? 4 : 6) : 1 }))) : null,
      o.klip ? el('label', {}, o.arah > 1 ? `Frame per arah (paling banyak ${maks})` : 'Frame', el('input', { type: 'number', min: 2, max: maks, value: o.frame, onchange: e => ubah({ frame: Math.min(maks, Math.max(1, Math.round(Number(e.target.value)) || 1)) }) })) : null,
      el('div', { className: 'row' }, el('label', {}, 'Nada warna', pilihanCetak(NADA, o.nada, v => ubah({ nada: v }))), el('label', {}, 'Garis tepi', pilihanCetak(GARIS_CETAK, o.garis, v => ubah({ garis: v })))),
      el('label', { className: 'centang' }, el('input', { type: 'checkbox', checked: o.bayangan, onchange: e => ubah({ bayangan: e.target.checked }) }), 'Bayangan di lantai, di layer sendiri'));
    if (fokus) { const b = [...d.querySelectorAll('.pil')].find(b => b.textContent === fokus); if (b) b.focus(); }
  }
  /// `bebas`: nama aset yang belum dipakai
  return async function buka(aset, bebas) {
    await pakai.simpan();
    klip = (await pakai.api('/api/rig?name=' + encodeURIComponent(aset))).clips.map(k => k.name);
    o = { aset, view: 'three', sisi: 48, arah: 1, klip: klip[0] || '', frame: klip.length ? 6 : 1, nada: '', garis: '', bayangan: false };
    d.replaceChildren(el('form', { onsubmit: async e => {
      e.preventDefault();
      const nama = e.target.elements.nama.value, b = e.submitter; b.disabled = true;
      try { await pakai.api('/api/sprite', { ...permintaan(), name: nama }); d.close(); pakai.ke(nama); }
      catch (x) { d.querySelector('.salah').textContent = x.message; }
      b.disabled = false;
    } },
    el('h2', { id: 'judulSprite', textContent: 'Jadikan sprite 2D' }),
    el('div', { className: 'duaKolom' },
      el('div', {}, el('div', { className: 'lihat', role: 'img', ariaLabel: 'Pratinjau sprite' }), el('p', { className: 'rincian' })),
      el('div', {}, el('label', {}, 'Nama ', el('input', { name: 'nama', required: true, pattern: '[a-z0-9_]{1,64}', title: 'huruf kecil, angka, dan _', value: bebas, autocomplete: 'off' })), el('div', { className: 'aturSprite' }))),
    el('p', { className: 'catat', textContent: 'Tetap tertaut ke benda 3D: kalau bendanya berubah, sprite ikut berubah dan lukisan Anda di atasnya tetap ada.' }),
    el('p', { className: 'salah', role: 'alert' }),
    el('div', { className: 'akhir' }, el('button', { type: 'button', className: 'btn', textContent: 'Batal', onclick: () => d.close() }), el('button', { className: 'btn utama', textContent: 'Buat dan buka' }))));
    isi(); d.showModal(); segarkan();
  };
}
