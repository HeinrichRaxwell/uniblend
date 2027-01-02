'use strict';
// Alat lukis pintar: bayangan otomatis, kuas bahan, garis rapi, perapian, dan usul warna.
// Bayangan dan bahan dihitung server (src/kuas.rs) dengan kode yang sama dengan pembuat aset, jadi
// yang tampil tidak mungkin berbeda dari hasilnya. Di sini hanya urutan kerja dan tampilannya.

// ---- garis rapi: hanya untuk editor, jadi cukup di sini
/// Goresan tangan (titik dalam piksel, boleh pecahan) jadi jalur piksel yang mulus: getarannya
/// dihaluskan, sudut tajam dipertahankan, dan panjang anak tangganya teratur.
function garisRapi(titik) {
  const p = [];
  for (const q of titik) if (!p.length || Math.hypot(q[0] - p[p.length - 1][0], q[1] - p[p.length - 1][1]) > 0.4) p.push(q);
  // ujungnya selalu tepat di tempat jari dilepas
  if (titik.length > 1 && p[p.length - 1] !== titik[titik.length - 1]) { if (p.length > 1) p.pop(); p.push(titik[titik.length - 1]); }
  if (p.length < 3) return jalurPiksel(p);
  // jarak antar titik dibuat sama
  const r = [p[0]];
  let sisa = 1;
  for (let i = 1; i < p.length; i++) {
    let a = p[i - 1];
    const b = p[i];
    for (let d = Math.hypot(b[0] - a[0], b[1] - a[1]); d >= sisa; d = Math.hypot(b[0] - a[0], b[1] - a[1])) {
      a = [a[0] + (b[0] - a[0]) * sisa / d, a[1] + (b[1] - a[1]) * sisa / d];
      r.push(a); sisa = 1;
    }
    sisa -= Math.hypot(b[0] - a[0], b[1] - a[1]);
  }
  const akhir = p[p.length - 1], n0 = r.length;
  if (Math.hypot(akhir[0] - r[n0 - 1][0], akhir[1] - r[n0 - 1][1]) > 0.3) r.push(akhir); else if (n0 > 1) r[n0 - 1] = akhir;
  const n = r.length, tutup = n > 16 && Math.hypot(r[0][0] - akhir[0], r[0][1] - akhir[1]) <= 3 && r.some(q => Math.hypot(q[0] - r[0][0], q[1] - r[0][1]) > 5);
  if (tutup) r[n - 1] = r[0];
  // sudut tajam membagi goresan: belokan lebih dari 60 derajat dalam jendela lima titik
  const potong = [0], L = 5, tajam = [];
  for (let i = L; i < n - L; i++) {
    const a = [r[i][0] - r[i - L][0], r[i][1] - r[i - L][1]], b = [r[i + L][0] - r[i][0], r[i + L][1] - r[i][1]];
    tajam[i] = (a[0] * b[0] + a[1] * b[1]) / (Math.hypot(...a) * Math.hypot(...b) || 1);
  }
  for (let i = L; i < n - L; i++) if (tajam[i] < 0.5 && tajam.slice(Math.max(L, i - L), i + L + 1).every(v => v === undefined || v >= tajam[i]) && i - potong[potong.length - 1] >= L) potong.push(i);
  potong.push(n - 1);
  const o = [];
  for (let k = 1; k < potong.length; k++) {
    const s = r.slice(potong[k - 1], potong[k] + 1), m = s.length, [a, b] = [s[0], s[m - 1]], P = Math.hypot(b[0] - a[0], b[1] - a[1]);
    const jauh = P < 2 ? 9 : Math.max(...s.map(q => Math.abs((q[0] - a[0]) * (b[1] - a[1]) - (q[1] - a[1]) * (b[0] - a[0])) / P));
    let halus;
    if (jauh < 1.1) halus = [a, b];
    else {
      // dihaluskan dengan kedua ujungnya tetap: di luar ujung dicerminkan terbalik
      const sigma = Math.min(6, Math.max(1.5, m / 10)), R = Math.ceil(sigma * 2.5), lingkar = tutup && potong.length === 2;
      const di = i => lingkar ? s[((i % (m - 1)) + m - 1) % (m - 1)] : i < 0 ? [2 * a[0] - s[Math.min(m - 1, -i)][0], 2 * a[1] - s[Math.min(m - 1, -i)][1]]
        : i >= m ? [2 * b[0] - s[Math.max(0, 2 * m - 2 - i)][0], 2 * b[1] - s[Math.max(0, 2 * m - 2 - i)][1]] : s[i];
      halus = s.map((_, i) => {
        let x = 0, y = 0, w = 0;
        for (let j = -R; j <= R; j++) { const g = Math.exp(-j * j / (2 * sigma * sigma)), q = di(i + j); x += q[0] * g; y += q[1] * g; w += g; }
        return [x / w, y / w];
      });
      if (lingkar) halus[m - 1] = halus[0];
    }
    const j = langkahTeratur(jalurPiksel(halus));
    o.push(...(o.length ? j.slice(1) : j));
  }
  return o;
}
/// titik-titik dihubungkan jadi piksel yang bersambung lewat sisi atau sudut, tanpa siku
function jalurPiksel(p) {
  const o = [], taruh = (x, y) => {
    const n = o.length;
    if (n && o[n - 1][0] === x && o[n - 1][1] === y) return;
    if (n > 1 && Math.abs(o[n - 2][0] - x) === 1 && Math.abs(o[n - 2][1] - y) === 1 && (o[n - 1][0] === x || o[n - 1][1] === y)) o.pop();
    o.push([x, y]);
  };
  const b = p.map(q => [Math.floor(q[0]), Math.floor(q[1])]);
  if (b.length) taruh(...b[0]);
  for (let i = 1; i < b.length; i++) {
    const [x0, y0] = b[i - 1], [x1, y1] = b[i], n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0));
    for (let k = 1; k <= n; k++) taruh(Math.round(x0 + (x1 - x0) * k / n), Math.round(y0 + (y1 - y0) * k / n));
  }
  return o;
}
/// Panjang anak tangga diatur: rata untuk garis lurus, membesar atau mengecil searah untuk
/// lengkungan. Banyak langkahnya tidak berubah, jadi kedua ujungnya tetap di tempat.
function langkahTeratur(j) {
  const d = j.slice(1).map((q, i) => (q[0] - j[i][0]) + ',' + (q[1] - j[i][1])), o = [];
  for (let i = 0; i < d.length;) {
    // ruas terpanjang yang hanya memakai dua arah
    const dua = [d[i]];
    let k = i;
    while (k < d.length && (dua.includes(d[k]) || (dua.length < 2 && dua.push(d[k])))) k++;
    const ruas = d.slice(i, k), a = ruas.filter(x => x === dua[0]).length, [banyak, sedikit] = a * 2 >= ruas.length ? dua : [dua[1], dua[0]];
    const lari = [0];
    for (const x of ruas) if (x === banyak) lari[lari.length - 1]++; else lari.push(0);
    if (lari.length > 4) {
      // potongan pertama dan terakhir menyambung ke ruas sebelahnya, jadi dibiarkan
      const t = lari.slice(1, -1), n = t.length, rata = l => l.reduce((x, y) => x + y, 0) / l.length, beda = rata(t.slice(n >> 1)) - rata(t.slice(0, Math.max(1, n >> 1)));
      if (Math.abs(beda) < 0.75) {
        const jumlah = t.reduce((x, y) => x + y, 0), batas = q => Math.floor((jumlah * q + (n >> 1)) / n);
        t.forEach((_, q) => { t[q] = batas(q + 1) - batas(q); });
      } else t.sort((x, y) => beda > 0 ? x - y : y - x);
      lari.splice(1, n, ...t);
    }
    lari.forEach((n, q) => { if (q) o.push(sedikit); for (let x = 0; x < n; x++) o.push(banyak); });
    i = k;
  }
  const hasil = [j[0]];
  for (const s of o) { const [x, y] = s.split(',').map(Number), q = hasil[hasil.length - 1]; hasil.push([q[0] + x, q[1] + y]); }
  return j.length ? hasil : [];
}

// ---- isi shade=
const bacaTeduh = s => {
  const [n, ...l] = (s || 'auto').split(','), kuat = l.length && !isNaN(l[0]) ? Number(l.shift()) : 1;
  return { n, kuat, efek: l };
};
const tulisTeduh = t => [t.n, ...(t.kuat === 1 ? [] : [String(t.kuat)]), ...t.efek].join();
const CAHAYA_AWAL = [-0.5, -0.65];
const BAHAN_KUAS = [['grass', 'Rumput', '#5aa13e'], ['leaves', 'Daun', '#4f9e46'], ['fur', 'Bulu', '#a8693c'], ['wood', 'Kayu', '#a0693a'], ['stone', 'Batu', '#8b8f9a'], ['brick', 'Bata', '#b4593c'],
  ['metal', 'Logam', '#9fb0c6'], ['cloth', 'Kain', '#b43c58'], ['scales', 'Sisik', '#3f9e7a'], ['water', 'Air', '#3f86c4'], ['sand', 'Pasir', '#dcb877']];

/// `k`: pegangan ke editor di lukis.js
function Kuas(k) {
  const $ = id => document.getElementById(id), minta = b => k.api('/api/paint', b);
  let bahan = 'grass', isian = false, skala = 0, rapi = false, periksaRapi = null, tundaUsul = 0, usulUntuk = '';
  const hidup = l => !!l.shade;
  const celKunci = new WeakMap();
  let nomorCel = 1;
  const nomor = c => { if (!c) return 0; if (!celKunci.has(c)) celKunci.set(c, nomorCel++); return celKunci.get(c); };
  /// cel yang sedang digores berubah di tempat, jadi dianggap cel baru
  const berubahDiTempat = c => { if (c) celKunci.set(c, nomorCel++); };

  // ---- layer yang sudah disinari, per isi
  const simpanan = new Map(), terakhir = []; // kunci -> cels; frame -> { cels asal, cels jadi }
  const antre = new Map(); // frame -> permintaan terbarunya
  let sedang = false;
  function dasar(d, fr) {
    const sumber = d.layers.map(l => { const a = l.hand ? rentangCel(d, l) : []; return a.length ? sumberCel(a, l.cels, fr) : fr; });
    return { sumber, cels: d.layers.map((l, i) => l.cels[sumber[i]] || null) };
  }
  const kunciIsi = (d, cels) => [d.width, d.height, d.light, d.strict, d.paletteFixed ? d.palette : '', ...d.layers.map((l, i) => [nomor(cels[i]), l.shade, l.visible && Math.round(l.opacity * 255) > 0])].join('|');
  /// dokumen yang cel-nya di frame ini sudah disinari. Sebelum jawaban server datang, yang lama
  /// dipakai dengan piksel yang baru digores ditempel di atasnya
  function terang(d, fr) {
    if (!d.layers.some(hidup) || d.smooth) return d;
    const { sumber, cels } = dasar(d, fr), kunci = kunciIsi(d, cels);
    let jadi = simpanan.get(kunci);
    if (jadi) { simpanan.delete(kunci); simpanan.set(kunci, jadi); terakhir[fr] = { d: d.name, asal: cels.map(c => c && k.sedangGores() === c ? c.slice() : c), jadi }; }
    else {
      pesan(kunci, d, cels, fr);
      const lama = terakhir[fr];
      if (!lama || lama.d !== d.name || lama.jadi.length !== cels.length) return d;
      jadi = cels.map((c, i) => tambal(c, lama.asal[i], lama.jadi[i]));
    }
    return { ...d, layers: d.layers.map((l, i) => { if (jadi[i] === cels[i]) return l; const c = l.cels.slice(); c[sumber[i]] = jadi[i]; return { ...l, cels: c }; }) };
  }
  function tambal(baru, asal, jadi) {
    if (baru === asal) return jadi;
    if (!baru || !asal || !jadi || asal.length !== baru.length) return baru;
    const o = jadi.slice(), a = new Uint32Array(asal.buffer, asal.byteOffset, asal.length >> 2), b = new Uint32Array(baru.buffer, baru.byteOffset, a.length), c = new Uint32Array(o.buffer);
    for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) c[i] = b[i];
    return o;
  }
  const isiMinta = d => ({ action: 'shade', width: d.width, height: d.height, light: d.light, strict: d.strict, palette: d.paletteFixed ? d.palette : [] });
  function pesan(kunci, d, cels, fr) {
    // salinannya diambil sekarang: cel yang sedang digores berubah terus
    const a = antre.get(fr);
    if (!a || a[0] !== kunci) antre.set(fr, [kunci, d, cels.map(c => c && k.sedangGores() === c ? c.slice() : c)]);
    if (!sedang) jalankan();
  }
  async function jalankan() {
    sedang = true;
    while (antre.size) {
      // frame yang sedang dilihat didahulukan
      const fr = antre.has(k.f()) ? k.f() : antre.keys().next().value, [kunci, d, cels] = antre.get(fr);
      antre.delete(fr);
      if (simpanan.has(kunci)) { k.datang(fr); continue; }
      try {
        const b = isiMinta(d);
        b.layers = await Promise.all(d.layers.map(async (l, i) => ({ cel: await kemas(cels[i]), shade: l.shade, visible: l.visible && Math.round(l.opacity * 255) > 0 })));
        const r = await minta(b), jadi = await Promise.all(r.cels.map((c, i) => c ? bongkar(c) : cels[i]));
        simpanan.set(kunci, jadi);
        terakhir[fr] = { d: d.name, asal: cels, jadi };
        // bayangan gambar besar makan tempat; yang paling lama tidak dipakai dibuang
        while (simpanan.size > 64 || (simpanan.size > 4 && simpanan.size * d.width * d.height * d.layers.length > 1.6e7)) simpanan.delete(simpanan.keys().next().value);
        k.datang(fr);
      } catch (e) { k.kabar('Bayangan belum bisa dihitung: ' + e.message); break; }
    }
    sedang = false;
  }

  // ---- panel bayangan
  const aturTeduh = (l, t, catat) => k.ubahLapis(l.id, { shade: t && tulisTeduh(t) }, catat);
  let menggeser = false;
  const bola = el('canvas', { id: 'bola', width: 72, height: 72, tabIndex: 0, label: 'Arah cahaya. Geser dengan tombol panah' });
  bola.setAttribute('role', 'slider');
  function gambarBola() {
    const d = k.doc(), [lx, ly] = d.light || CAHAYA_AWAL, x = bola.getContext('2d'), gaya = getComputedStyle(document.documentElement), w = n => gaya.getPropertyValue(n).trim();
    x.clearRect(0, 0, 72, 72);
    const R = 30, g = x.createRadialGradient(36 + lx * 22, 36 + ly * 22, 2, 36 + lx * 12, 36 + ly * 12, 50);
    g.addColorStop(0, w('--teks')); g.addColorStop(0.9, w('--naik2'));
    x.fillStyle = document.documentElement.dataset.tema === 'terang' ? w('--naik2') : g;
    if (document.documentElement.dataset.tema === 'terang') { const t = x.createRadialGradient(36 + lx * 22, 36 + ly * 22, 2, 36, 36, 50); t.addColorStop(0, '#fff'); t.addColorStop(1, '#8a857b'); x.fillStyle = t; }
    x.beginPath(); x.arc(36, 36, R, 0, 7); x.fill();
    x.fillStyle = w('--aksen'); x.strokeStyle = w('--dasar'); x.lineWidth = 2;
    x.beginPath(); x.arc(36 + lx * R, 36 + ly * R, 6, 0, 7); x.fill(); x.stroke();
    const sudut = Math.round((Math.atan2(ly, lx) * 180 / Math.PI + 450) % 360);
    bola.setAttribute('aria-valuemin', 0); bola.setAttribute('aria-valuemax', 360); bola.setAttribute('aria-valuenow', sudut); bola.setAttribute('aria-valuetext', `dari ${sudut} derajat, 0 dari atas`);
  }
  function arahkan(x, y) {
    const p = Math.hypot(x, y), m = p > 0.95 ? 0.95 / p : 1, b = [x, y].map(v => Math.round(v * m * 20) / 20 || 0), l = k.doc().light;
    if (l && l[0] === b[0] && l[1] === b[1]) return;
    k.ubahDoc({ light: b }, !menggeser); menggeser = true; gambarBola();
  }
  const dariTitik = e => { const r = bola.getBoundingClientRect(); arahkan(((e.clientX - r.left) / r.width * 72 - 36) / 30, ((e.clientY - r.top) / r.height * 72 - 36) / 30); };
  bola.addEventListener('pointerdown', e => { bola.setPointerCapture(e.pointerId); menggeser = false; dariTitik(e); });
  bola.addEventListener('pointermove', e => { if (bola.hasPointerCapture(e.pointerId)) dariTitik(e); });
  bola.addEventListener('pointerup', () => { menggeser = false; k.miniSemua(); });
  bola.addEventListener('keydown', e => {
    const g = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
    if (!g) return;
    e.preventDefault(); e.stopPropagation(); menggeser = false;
    const [x, y] = k.doc().light || CAHAYA_AWAL; arahkan(x + g[0] * 0.1, y + g[1] * 0.1); menggeser = false;
  });

  function panel() {
    const d = k.doc(), l = k.layer(), t = bacaTeduh(l.shade), tempat = $('teduh'), nyala = hidup(l);
    if (!tempat) return;
    const isi = [el('label', { className: 'centang' }, el('input', { type: 'checkbox', id: 'pakaiTeduh', checked: nyala, disabled: d.smooth, onchange: e => aturTeduh(l, e.target.checked ? bacaTeduh('auto') : null) }), 'Bayangan otomatis')];
    if (d.smooth) isi.push(el('p', { textContent: 'Hanya untuk gambar tanpa tepi halus.' }));
    else if (!nyala) isi.push(el('p', { textContent: `Layer "${l.name}" cukup diwarnai polos. Bentuk, bayangan, dan kilaunya dibuatkan, dan bisa dimatikan kapan saja.` }));
    else {
      const efek = (kata, nama, tip, balik) => el('button', { className: 'pil', type: 'button', tekan: t.efek.includes(kata) !== !!balik, textContent: nama, title: tip,
        onclick: () => aturTeduh(l, { ...t, efek: t.efek.includes(kata) ? t.efek.filter(x => x !== kata) : [...t.efek, kata] }) });
      const nada = el('select', { id: 'nadaTeduh', onchange: e => aturTeduh(l, { ...t, n: e.target.value }) }, ...[['auto', 'Otomatis'], ['3', '3 nada'], ['4', '4 nada'], ['5', '5 nada'], ['0', 'Hanya efek']].map(([value, textContent]) => el('option', { value, textContent })));
      nada.value = t.n;
      const rupa = el('select', { id: 'rupaTeduh', onchange: e => aturTeduh(l, { ...t, efek: [...t.efek.filter(x => x !== 'flat' && x !== 'round'), ...(e.target.value ? [e.target.value] : [])] }) },
        ...[['', 'Otomatis'], ['round', 'Membulat'], ['flat', 'Datar bersudut']].map(([value, textContent]) => el('option', { value, textContent })));
      rupa.value = t.efek.find(x => x === 'flat' || x === 'round') || '';
      const angka = el('span', { textContent: Math.round(t.kuat * 100) + '%' });
      let awal = true;
      const kuat = el('input', { type: 'range', id: 'kuatTeduh', min: 30, max: 200, step: 10, value: t.kuat * 100, oninput: () => {
        angka.textContent = kuat.value + '%'; k.ubahLapisDiam(l.id, { shade: tulisTeduh({ ...bacaTeduh(k.layer().shade), kuat: kuat.value / 100 }) }, awal); awal = false;
      }, onchange: () => { awal = true; panel(); } });
      gambarBola();
      isi.push(el('div', { className: 'cahaya' }, bola, el('p', { textContent: 'Geser titik untuk memindah arah cahaya. Berlaku untuk semua layer.' })),
        el('div', { className: 'sifat' }, el('label', { htmlFor: 'kuatTeduh', textContent: 'Kekuatan' }), kuat, angka, el('label', { htmlFor: 'nadaTeduh', textContent: 'Nada' }), nada, el('label', { htmlFor: 'rupaTeduh', textContent: 'Bentuk' }), rupa),
        el('div', { className: 'efek', role: 'group', label: 'Efek bayangan' }, efek('cast', 'Jatuh ke bawah', 'Layer ini menjatuhkan bayangan ke layer di bawahnya'), efek('nocontact', 'Sambungan', 'Bagian yang tertutup bagian lain sedikit lebih gelap', true),
          efek('rim', 'Cahaya tepi', 'Garis cahaya tipis di sisi yang gelap'), efek('outline', 'Garis berwarna', 'Garis tepi memakai warna gelap dari isinya, lebih ringan di sisi terang')),
        el('button', { className: 'btn', id: 'jadikanLukisan', textContent: 'Jadikan lukisan', title: 'Bayangannya jadi piksel biasa supaya bisa dilanjutkan dengan tangan', onclick: jadikan }));
    }
    tempat.replaceChildren(...isi);
  }
  /// bayangan satu layer jadi piksel biasa; bayangan jatuhnya ke layer lain tetap otomatis
  async function jadikan() {
    const d = k.doc(), l = k.layer(), t = bacaTeduh(l.shade), jatuh = t.efek.includes('cast');
    try {
      const sudah = new Map(), cels = [], ke = d.layers.indexOf(l);
      for (let fr = 0; fr < l.cels.length; fr++) {
        const c = l.cels[fr];
        if (!c) { cels.push(null); continue; }
        // layer lain ikut dikirim supaya nadanya sama, tapi tanpa bayangan jatuhnya
        const semua = dasar(d, fr).cels; semua[ke] = c;
        const kunci = semua.map(nomor).join();
        if (!sudah.has(kunci)) {
          const b = isiMinta(d);
          b.layers = await Promise.all(d.layers.map(async (x, i) => ({ cel: await kemas(semua[i]), shade: x.shade && tulisTeduh({ ...bacaTeduh(x.shade), efek: bacaTeduh(x.shade).efek.filter(e => e !== 'cast') }), visible: true })));
          const r = await minta(b);
          sudah.set(kunci, r.cels[ke] ? await bongkar(r.cels[ke]) : c);
        }
        cels.push(sudah.get(kunci));
      }
      if (k.doc() !== d) return k.kabar('Gambarnya baru berubah. Coba sekali lagi.');
      k.ganti(l.id, { hand: true, from: null, cels, shade: jatuh ? '0,cast' : null });
      k.kabar('Bayangan sudah jadi lukisan. Ctrl+Z mengembalikannya.');
    } catch (e) { k.kabar(e.message); }
  }

  // ---- kuas bahan
  let sapuan = null;
  const benih = (x, y) => (Math.imul(x + 1, 73856093) ^ Math.imul(y + 1, 19349663) ^ Math.imul(bahan.length * 131 + bahan.charCodeAt(0), 83492791)) >>> 0;
  function kirimBahan(tambahan) {
    const d = k.doc();
    return minta({ action: 'material', width: d.width, height: d.height, light: d.light, strict: d.strict, palette: d.paletteFixed ? d.palette : [], material: bahan, color: k.warna(), ...(skala ? { scale: skala } : {}), ...tambahan });
  }
  /// cermin dan ulangan 3 x 3 berlaku untuk jalurnya, jadi cahayanya tetap dari arah yang sama
  function jalurSemua(p) {
    const { width: w, height: h } = k.doc(), { x: cx, y: cy } = k.cermin();
    let o = [p];
    if (cx) o = o.flatMap(s => [s, s.map(([x, y]) => [w - x, y])]);
    if (cy) o = o.flatMap(s => [s, s.map(([x, y]) => [x, h - y])]);
    if (k.ubin()) o = o.flatMap(s => [-1, 0, 1].flatMap(i => [-1, 0, 1].map(j => s.map(([x, y]) => [x + i * w, y + j * h]))));
    return o;
  }
  function tempelkan(s, px) {
    const o = s.dasar.slice(), w = k.doc().width;
    for (let i = 0; i < px.length; i += 4) if (px[i + 3] && k.boleh(i / 4 % w, Math.floor(i / 4 / w))) o.set(px.subarray(i, i + 4), i);
    k.taruhCel(o); s.cel = o; k.segar();
  }
  async function hitungSapuan(s) {
    if (s.kerja) { s.lagi = true; return s.kerja; }
    s.kerja = (async () => {
      do {
        s.lagi = false;
        // titik yang berdekatan tidak menambah apa-apa
        let p = s.titik; while (p.length > 1500) p = p.filter((_, i) => !(i & 1) || i === p.length - 1);
        const r = await kirimBahan(s.daerah ? { ...s.daerah, cel: s.cel64 || (s.cel64 = await kemas(s.dasar)), seed: s.benih } : { strokes: jalurSemua(p), size: k.ukuran(), seed: s.benih });
        if (sapuan !== s) return;
        tempelkan(s, await bongkar(r.cel) || new Uint8Array(s.dasar.length));
      } while (s.lagi);
    })();
    try { await s.kerja; } finally { s.kerja = null; }
  }
  /// true kalau goresan ini ditangani di sini
  function mulai(x, y, sx, sy, shift) {
    if (sapuan) return;
    const s = sapuan = { sebelum: k.potret(), dasar: k.celBaru(), titik: [[sx, sy]], benih: benih(x, y) };
    if (isian || shift) {
      const a = k.pilih();
      s.daerah = a ? { area: [Math.max(0, a.x), Math.max(0, a.y), a.w, a.h] } : { at: [x, y] };
      if (!a && (x < 0 || y < 0 || x >= k.doc().width || y >= k.doc().height)) { sapuan = null; k.selesai(); return; }
    }
    hitungSapuan(s).catch(gagal);
  }
  function gerak(sx, sy) {
    const s = sapuan;
    if (!s || s.daerah || s.lepas) return;
    const a = s.titik[s.titik.length - 1];
    if (Math.hypot(a[0] - sx, a[1] - sy) < 0.25) return;
    s.titik.push([sx, sy]); hitungSapuan(s).catch(gagal);
  }
  function gagal(e) { if (sapuan) { k.batal(sapuan.sebelum); sapuan = null; k.selesai(); } k.kabar(e.message); }
  /// cubitan dua jari atau Esc di tengah sapuan
  function batalkan() { const s = sapuan; if (!s) return false; sapuan = null; k.batal(s.sebelum); k.selesai(); return true; }
  let penutup = null;
  const lepas = () => penutup = akhiri();
  async function akhiri() {
    const s = sapuan;
    if (!s || s.lepas) return;
    s.lepas = true;
    try {
      while (s.kerja) await s.kerja;
    } catch (e) { return gagal(e); }
    if (sapuan !== s) return;
    sapuan = null; k.selesai();
    if (!s.cel || s.cel.every((v, i) => v === s.dasar[i])) return k.batal(s.sebelum);
    k.simpanGoresan(s.sebelum);
  }
  const pilihan = () => {
    const s = el('select', { id: 'jenisBahan', label: 'Bahan', onchange: () => {
      // warna bawaan hanya dipakai kalau warna sekarang masih warna bawaan bahan lain
      const lama = BAHAN_KUAS.find(b => b[0] === bahan)[2]; bahan = s.value;
      if (k.warna() === lama) k.pilihWarna(BAHAN_KUAS.find(b => b[0] === bahan)[2]);
      k.opsi();
    } }, ...BAHAN_KUAS.map(([value, textContent]) => el('option', { value, textContent })));
    s.value = bahan;
    const b = el('select', { id: 'skalaBahan', label: 'Besar pola', onchange: () => { skala = Number(b.value); } }, ...[[0, 'Pola otomatis'], [0.7, 'Pola halus'], [1, 'Pola sedang'], [1.5, 'Pola besar'], [2.2, 'Pola raksasa']].map(([value, textContent]) => el('option', { value, textContent })));
    b.value = skala;
    return [s, b, tombolIkon('ember', 'Isi daerah\nKlik daerah sewarna, atau pilih dulu kotaknya. Sama dengan menahan Shift', () => { isian = !isian; k.opsi(); }, { tekan: isian }),
      tombolIkon('pipet', 'Pakai warna bawaan bahan ini', () => k.pilihWarna(BAHAN_KUAS.find(x => x[0] === bahan)[2]), { disabled: k.doc().strict })];
  };

  // ---- rapikan lukisan, dengan pratinjau
  async function rapikanLukisan() {
    if (!k.bolehLukis()) return;
    const d = k.doc(), c = k.layer().cels[k.frameCel()];
    if (!c) return k.kabar('Layer ini masih kosong.');
    try {
      const r = await minta({ action: 'tidy', width: d.width, height: d.height, cel: await kemas(c) });
      if (k.doc() !== d) return;
      const rinci = [[r.stray, 'titik lepas'], [r.corners, 'siku garis'], [r.jagged, 'tepi bergerigi'], [r.banding, 'pita nada']].filter(x => x[0]).map(([n, t]) => `${t} ${n}`);
      if (!rinci.length) return k.kabar('Sudah rapi, tidak ada yang perlu diubah.');
      const jadi = await bongkar(r.cel) || new Uint8Array(c.length), beda = [];
      for (let i = 0; i < c.length; i += 4) if ([0, 1, 2, 3].some(j => c[i + j] !== jadi[i + j])) beda.push([i / 4 % d.width, Math.floor(i / 4 / d.width)]);
      const s = { ...k.potret() };
      k.taruhCel(jadi); periksaRapi = { beda, sebelum: s, jadi: k.doc() }; k.segar();
      const tutup = pakai => { const p = periksaRapi; periksaRapi = null; k.pita(); if (!p) return; if (pakai && k.doc() === p.jadi) k.simpanGoresan(p.sebelum); else if (k.doc() === p.jadi) k.batal(p.sebelum); k.segar(); };
      batalRapi = () => tutup(false);
      k.pita(`Pratinjau: ${beda.length} piksel berubah (${rinci.join(', ')}).`, ['Terapkan', () => tutup(true)], ['Batal', () => tutup(false)]);
    } catch (e) { k.kabar(e.message); }
  }
  let batalRapi = () => {};
  /// piksel yang akan diubah perapian, ditandai di kanvas
  function gambar(ctx, z, ox, oy, tirus, warna) {
    if (!periksaRapi) return;
    ctx.lineWidth = Math.max(1, tirus);
    for (const [x, y] of periksaRapi.beda) { ctx.strokeStyle = '#000'; ctx.strokeRect(ox + x * z + 1.5, oy + y * z + 1.5, z - 3, z - 3); ctx.strokeStyle = warna; ctx.strokeRect(ox + x * z + 0.5, oy + y * z + 0.5, z - 1, z - 1); }
    ctx.lineWidth = 1;
  }

  // ---- usul warna
  function usul() {
    const d = k.doc(), c = k.warna(), kunci = [c, d.strict, d.palette].join();
    if (kunci === usulUntuk || !$('usul')) return;
    usulUntuk = kunci; clearTimeout(tundaUsul);
    tundaUsul = setTimeout(async () => {
      try {
        const r = await minta({ action: 'colors', color: c, palette: d.palette, strict: d.strict });
        if (usulUntuk !== kunci) return;
        const kotak = (h, nama) => { const b = el('button', { type: 'button', title: `${nama} ${h}`, label: `${nama} ${h}`, onclick: () => k.pilihWarna(h) }); b.style.background = h; return b; };
        const pita = l => { const s = el('span', { className: 'nadaUsul' }); s.append(...l.map(h => { const i = el('i'); i.style.background = h; return i; })); return s; };
        $('usul').replaceChildren(
          el('div', { className: 'baris' }, el('span', { textContent: 'Nada dekat' }), r.darker ? kotak(r.darker, 'Bayangan') : null, r.lighter ? kotak(r.lighter, 'Cahaya') : null, !r.darker && !r.lighter ? el('small', { textContent: 'tidak ada di palet' }) : null),
          ...(r.harmony.length ? [el('details', {}, el('summary', { textContent: 'Warna yang serasi' }), ...r.harmony.map(u => el('button', { type: 'button', className: 'serasi', title: 'Tambah kelima nadanya ke palet', onclick: () => { k.masukPalet(u.ramp); k.pilihWarna(u.color); } }, pita(u.ramp), u.name)))] : []));
      } catch { $('usul').replaceChildren(); }
    }, 120);
  }

  return {
    /// yang tampil di frame ini sudah hasil mesin, bukan tambalan sementara
    siap: (d, fr) => d.smooth || !d.layers.some(hidup) || simpanan.has(kunciIsi(d, dasar(d, fr).cels)),
    terang, berubahDiTempat, panel, pilihan, mulai, gerak, lepas, batalkan, gambar, usul, rapikanLukisan,
    batalRapi: () => batalRapi(), meninjau: () => !!periksaRapi,
    menyapu: () => !!sapuan,
    /// sapuan yang sudah dilepas tapi belum selesai dihitung
    tuntas: () => sapuan && sapuan.lepas ? penutup : null,
    garis: { nyala: () => rapi, tukar: () => { rapi = !rapi; }, jalur: garisRapi },
    lupa() { simpanan.clear(); antre.clear(); terakhir.length = 0; sapuan = null; periksaRapi = null; batalRapi = () => {}; },
  };
}
if (typeof module !== 'undefined') module.exports = { garisRapi, langkahTeratur, jalurPiksel };
