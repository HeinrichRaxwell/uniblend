'use strict';
// Ruang suara: pemutar, kisi not untuk `song`, dan pengatur `sfx`. Dokumennya datang dari
// /api/sound; tiap perubahan disimpan sendiri dan ditulis balik ke resep oleh mesin.
function Suara(pakai) {
  const $ = id => document.getElementById(id);
  const NADA = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'];
  const SKALA = { major: [0, 2, 4, 5, 7, 9, 11], minor: [0, 2, 3, 5, 7, 8, 10] };
  const BAGIAN = { melody: 'Melodi', pluck: 'Petikan', bass: 'Bass', pad: 'Pad' };
  const CERITA = {
    melody: 'Nada yang diingat pemain. Klik untuk menaruh, tarik ke samping untuk menahan.',
    pluck: 'Petikan kecil pengisi latar.', bass: 'Nada rendah penopang akor.', pad: 'Akor panjang yang lembut.',
    drum: 'Ketukan. Boleh lebih dari satu sekaligus.',
  };
  const SUASANA = { '': 'Lengkap', _calm: 'Tenang', _combat: 'Tegang', _boss: 'Bos' };
  const JADI = { hit: 'Pukulan', slash: 'Tebasan', dash: 'Melesat', pickup: 'Ambil benda', shatter: 'Pecah', explosion: 'Ledakan' };
  const GELOMBANG = { square: 'Kotak, gaya 8-bit', sine: 'Halus', triangle: 'Segitiga, lembut', saw: 'Gergaji, tajam', noise: 'Desis' };
  const MAKS_BAR = 64, MAKS_NADA = 32;
  const jepit = (x, a, b) => Math.min(b, Math.max(a, x)), sisa = (x, n) => ((x % n) + n) % n;
  const salinan = x => JSON.parse(JSON.stringify(x));

  // ---- pemutar. Web Audio, bukan <audio>, supaya ulangannya menyambung tanpa jeda
  let ctx = null, buf = null, sumber = null, awal = 0, di = 0, jalan = false, ulang = false, puncak = [], muatan = 0, suasana = '', berkas = [], sekali = null, bingkai = 0;
  function konteks() {
    ctx = ctx || new AudioContext();
    if (ctx.state === 'suspended') ctx.resume();
    return ctx;
  }
  function posisi() {
    if (!jalan || !buf) return di;
    const t = di + ctx.currentTime - awal;
    return ulang ? t % buf.duration : Math.min(t, buf.duration);
  }
  /// satu sumber dengan pudar singkat, supaya mulai dan berhenti di tengah tidak berbunyi klik
  function nyalakan(b, dari, loop) {
    const c = konteks(), s = c.createBufferSource(), g = c.createGain(), t = c.currentTime;
    s.buffer = b; s.loop = loop;
    g.gain.setValueAtTime(dari > 0 ? 0 : 1, t); g.gain.linearRampToValueAtTime(1, t + 0.006);
    s.connect(g).connect(c.destination); s.start(t, dari);
    return { s, padam() { s.onended = null; const t = c.currentTime; g.gain.cancelScheduledValues(t); g.gain.setTargetAtTime(0, t, 0.004); s.stop(t + 0.04); } };
  }
  function putar(dari) {
    if (!buf) return;
    if (sumber) sumber.padam();
    di = dari >= buf.duration ? 0 : dari;
    sumber = nyalakan(buf, di, ulang); awal = ctx.currentTime;
    const ini = sumber;
    ini.s.onended = () => { if (sumber === ini) { sumber = null; jalan = false; di = 0; tombol(); gambar(); } };
    jalan = true; bingkai = bingkai || requestAnimationFrame(tik);
    tombol();
  }
  function jeda() {
    if (!jalan) return;
    di = posisi(); jalan = false; sumber.padam(); sumber = null;
    tombol(); gambar();
  }
  function tik() { bingkai = jalan ? requestAnimationFrame(tik) : 0; gambar(); }
  function aturUlang(ya) {
    if (jalan) { di = posisi(); awal = ctx.currentTime; sumber.s.loop = ya; }
    ulang = ya; $('ulangSuara').setAttribute('aria-pressed', ya);
  }
  function tombol() { $('putarSuara').replaceChildren(ikon(jalan ? 'jeda' : 'putar')); $('putarSuara').setAttribute('aria-label', jalan ? 'Jeda' : 'Putar'); }
  const bongkar = async data => new OfflineAudioContext(1, 1, 44100).decodeAudioData(data);
  const hitungPuncak = (b, n) => {
    const d = b.getChannelData(0);
    return Array.from({ length: n }, (_, i) => { let m = 0; for (let j = Math.floor(i * d.length / n); j < (i + 1) * d.length / n; j++) m = Math.max(m, Math.abs(d[j] || 0)); return m; });
  };
  /// muat hasil terbaru; kalau sedang berputar, lanjut dari tempat yang sama
  async function muat() {
    const no = ++muatan, nama = doc.name;
    const b = await bongkar(await (await fetch(`/file/${nama}${suasana}.wav?v=${Date.now()}`)).arrayBuffer());
    if (no !== muatan) return false;
    // kalau tempo atau jumlah bar berubah, ketukannya yang dipertahankan, bukan detiknya
    const bagian = buf && doc.kind === 'song' ? posisi() / buf.duration : 0;
    buf = b; puncak = hitungPuncak(b, 220);
    di = bagian * b.duration;
    if (jalan) putar(di);
    gambar();
    return true;
  }
  function suasanaLagu() {
    const ada = Object.keys(SUASANA).filter(k => berkas.includes(`${doc.name}${k}.wav`));
    if (!ada.includes(suasana)) suasana = '';
    $('stem').replaceChildren(...(ada.length > 1 ? ada : []).map(k => el('button', { className: 'pil', tekan: k === suasana, textContent: SUASANA[k], onclick: () => { suasana = k; suasanaLagu(); muat().catch(gagal); } })));
  }
  const gagal = e => pakai.simpanan('Gagal', e.message);

  /// contoh bunyi saat not ditaruh; mirip suara mesin, tapi langsung terdengar
  function cicip(jenis, hz) {
    const c = konteks(), t = c.currentTime, g = c.createGain();
    g.connect(c.destination);
    const nada = (bentuk, f, keras, lama, ke) => {
      const o = c.createOscillator(), a = c.createGain();
      o.type = bentuk; o.frequency.setValueAtTime(f, t); if (ke) o.frequency.exponentialRampToValueAtTime(ke, t + lama / 2);
      a.gain.setValueAtTime(0, t); a.gain.linearRampToValueAtTime(keras, t + 0.006); a.gain.exponentialRampToValueAtTime(0.001, t + lama);
      o.connect(a).connect(g); o.start(t); o.stop(t + lama);
    };
    if (jenis === 'k') nada('sine', 220, 0.5, 0.22, 45);
    else if (jenis === 's' || jenis === 'h') {
      const lama = jenis === 's' ? 0.15 : 0.04, b = c.createBuffer(1, Math.ceil(c.sampleRate * lama), c.sampleRate), d = b.getChannelData(0), s = c.createBufferSource();
      for (let i = 0; i < d.length; i++) d[i] = (Math.random() * 2 - 1) * Math.exp(-5 * i / d.length);
      s.buffer = b; g.gain.value = jenis === 's' ? 0.2 : 0.1; s.connect(g); s.start(t);
    } else for (const f of [].concat(hz)) nada(jenis === 'bass' ? 'sine' : 'triangle', f, 0.22 / Math.sqrt([].concat(hz).length), 0.45);
  }

  // ---- dokumen, undo, dan simpan
  let doc = null, versi = null, kotor = false, urutan = 0, menyimpan = null, konflik = false, tunda = 0, tundaPeriksa = 0;
  let urung = [], mundur = [], gerak = null, otomatis = true, mintaPutar = false;
  function mulaiUbah() { if (!gerak) { gerak = doc; doc = salinan(doc); } }
  function selesaiUbah(segarkan = true) {
    if (!gerak) return;
    const lama = gerak;
    gerak = null;
    if (JSON.stringify(lama) === JSON.stringify(doc)) { doc = lama; return; }
    urung.push(lama); mundur = []; if (urung.length > 200) urung.shift();
    berubah(); if (segarkan) susun();
  }
  function ubah(kerja) { selesaiUbah(false); mulaiUbah(); kerja(doc); selesaiUbah(); }
  function berubah() {
    kotor = true; urutan++;
    pakai.simpanan('Belum tersimpan');
    clearTimeout(tunda); clearTimeout(tundaPeriksa);
    if (!konflik) tunda = setTimeout(simpan, 450);
  }
  function langkah(dari, ke) {
    if (!doc || gerak || !dari.length) return;
    ke.push(doc); doc = dari.pop();
    berubah(); susun();
  }
  const undo = () => langkah(urung, mundur), redo = () => langkah(mundur, urung);

  const isian = d => ({ ...d, version: versi });
  async function simpan() {
    clearTimeout(tunda);
    if (menyimpan) await menyimpan;
    if (!doc || !kotor || konflik) return !konflik;
    if (gerak) { tunda = setTimeout(simpan, 300); return false; }
    const d = doc, u = urutan;
    menyimpan = (async () => {
      pakai.simpanan('Menyimpan');
      try {
        const r = await pakai.api('/api/sound', isian(d));
        versi = r.version;
        if (u === urutan) { kotor = false; pakai.simpanan('Tersimpan'); } else tunda = setTimeout(simpan, 300);
        pakai.tersimpan(r);
        if (doc && doc.name === d.name) {
          berkas = r.files; suasanaLagu();
          const putarSesudah = mintaPutar && otomatis && doc.kind === 'sfx';
          mintaPutar = false;
          muat().then(ya => { if (ya && putarSesudah) putar(0); }).catch(gagal);
          jadwalPeriksa();
        }
        return true;
      } catch (e) {
        if (e.status === 409) bentrok(); else pakai.simpanan('Gagal menyimpan', e.message);
        return false;
      }
    })();
    const ok = await menyimpan;
    menyimpan = null;
    return ok;
  }
  async function ambil(nama) {
    const { version, recipe, ...j } = await pakai.api('/api/sound?name=' + encodeURIComponent(nama));
    return { version, d: { ...j, name: nama, source: recipe, ...(j.chords ? { barMap: j.chords.map((_, i) => i) } : {}) } };
  }
  function pasang({ version, d }, a) {
    versi = version; doc = d; gerak = null; kotor = false; konflik = false; rentang = []; calon = null;
    clearTimeout(tunda);
    berkas = a.files; pita(); pakai.simpanan('Tersimpan');
    suasanaLagu(); susun(); jadwalPeriksa();
  }
  async function buka(a) {
    const b = await ambil(a.name);
    henti(); buf = null; puncak = []; suasana = ''; urung = []; mundur = [];
    aturUlang(b.d.kind === 'song');
    pasang(b, a);
    $('dengar').scrollTop = 0;
    await muat();
  }
  /// muat ulang dari disk; keadaan sekarang masih bisa dikembalikan dengan undo
  async function muatUlang(a) {
    const nama = doc.name;
    a = a || await pakai.api('/api/asset?name=' + encodeURIComponent(nama));
    if (!a.ok) throw new Error(a.error);
    const b = await ambil(nama);
    if (!doc || doc.name !== nama) return;
    urung.push(gerak || doc); mundur = [];
    pasang(b, a);
    pakai.tersimpan({ recipe: a.recipe, warnings: a.warnings, files: a.files });
    await muat();
  }
  let salahLuar = null;
  setInterval(async () => {
    if (!doc || document.hidden || menyimpan || konflik || gerak || !pakai.terlihat()) return;
    const nama = doc.name, v = versi;
    try {
      const kini = await pakai.api('/api/version?name=' + encodeURIComponent(nama));
      if (kini === versi || v !== versi || kini === salahLuar || menyimpan || !doc || doc.name !== nama) return;
      if (kotor || gerak) return bentrok();
      try { await muatUlang(); } catch (e) {
        // resep dari luar sedang salah: sebut sekali, lalu tunggu perubahan berikutnya
        salahLuar = kini;
        return pita('Resepnya diubah di luar editor, tapi belum bisa dibuat: ' + e.message, ['Tutup', () => pita()]);
      }
      pita('Aset ini baru diubah di luar editor.', ['Urungkan perubahan itu', () => { pita(); undo(); }], ['Tutup', () => pita()]);
    } catch { /* studio mati: coba lagi nanti */ }
  }, 1500);
  function bentrok() {
    konflik = true; clearTimeout(tunda);
    pakai.simpanan('Menunggu pilihan');
    const jalankan = kerja => async () => { try { await kerja(); } catch (e) { gagal(e); } };
    pita('Aset ini diubah di luar editor sementara ada perubahan yang belum tersimpan.',
      ['Pakai punya saya', jalankan(async () => {
        versi = await pakai.api('/api/version?name=' + encodeURIComponent(doc.name));
        konflik = false; pita(); berubah();
      })],
      ['Pakai yang baru', jalankan(() => muatUlang())]);
  }
  function pita(teks, ...tombol) {
    const p = $('pita');
    p.hidden = !teks;
    p.replaceChildren(el('span', { textContent: teks || '' }), ...tombol.map(([t, k]) => el('button', { className: 'btn', textContent: t, onclick: k })));
  }

  // ---- pemeriksaan
  let temuan = [], sorot = null;
  function jadwalPeriksa() { clearTimeout(tundaPeriksa); tundaPeriksa = setTimeout(periksa, 500); }
  async function periksa() {
    const d = doc, v = versi;
    if (!d) return;
    let isi;
    try {
      temuan = await pakai.api('/api/critique?name=' + encodeURIComponent(d.name));
      if (!doc || doc.name !== d.name || versi !== v || kotor) return;
      const tingkat = { high: 'Perlu diperbaiki', medium: 'Sebaiknya diperbaiki', low: 'Saran' };
      isi = temuan.length ? temuan.map(t => el('li', { className: t.severity }, el('button', { type: 'button', onclick: () => tunjuk(t) },
        el('small', { textContent: tingkat[t.severity] + (t.x ? `, bar ${t.x}` : '') }), t.message, el('em', { textContent: t.fix }))))
        : [el('li', { className: 'redup', textContent: 'Tidak ada masalah yang terukur. Telinga Anda tetap penilai terakhir.' })];
    } catch (e) { isi = [el('li', { className: 'redup', textContent: 'Belum bisa diperiksa: ' + e.message })]; }
    const u = $('temuanSuara');
    if (u) u.replaceChildren(...isi);
  }
  function tunjuk(t) {
    if (t.layer === 'tone') { const k = $('susunan').querySelectorAll('.nada')[t.y - 1]; if (k) { k.scrollIntoView({ block: 'nearest' }); k.querySelector('select').focus(); } return; }
    const bagian = { melodi: 'melody', akor: 'melody' }[t.layer] || t.layer, k = kisi.find(k => k.bagian === bagian);
    if (!k) return;
    sorot = { bagian, kolom: bagian === 'melody' ? Math.max(0, t.x - 1) * 8 + Math.max(0, t.y - 1) : Math.max(0, t.y - 1) };
    k.kanvas.scrollIntoView({ block: 'nearest' }); k.ke(sorot.kolom); k.kanvas.focus({ preventScroll: true });
    setTimeout(() => { sorot = null; gambar(); }, 2500);
  }

  // ---- teori kecil, sama dengan rumus di mesin
  const setengah = (d, s = doc.scale) => SKALA[s][sisa(d - 1, 7)] + 12 * Math.floor((d - 1) / 7);
  const midi = (d, oktaf) => 60 + NADA.indexOf(doc.key) + setengah(d) + 12 * oktaf;
  const hz = (d, oktaf) => 440 * 2 ** ((midi(d, oktaf) - 69) / 12);
  const namaNada = d => NADA[midi(d, 0) % 12] + (Math.floor(midi(d, 0) / 12) - 1);
  function namaAkor(a) {
    const [d, t, k] = [a, a + 2, a + 4].map(x => setengah(x));
    return NADA[sisa(midi(a, 0), 12)] + (t - d === 3 ? (k - d === 6 ? 'dim' : 'm') : '');
  }
  const nadaAkor = (d, a) => [0, 2, 4].includes(sisa(d - a, 7));

  // ---- kisi: satu kanvas yang bisa diklik, ditarik, dan dipakai dengan keyboard
  let kisi = [];
  function Kisi({ bagian, label, kolom, perBar, baris, lebarMin, tinggi, terang, daftar, mulai, geser, lepas, ulur, hapus, sebut }) {
    const c = el('canvas', { tabIndex: 0, className: 'not' });
    c.setAttribute('role', 'application'); c.setAttribute('aria-label', label + '. Panah untuk bergerak, Enter untuk menaruh atau menghapus' + (ulur ? ', Shift dan panah untuk menahan' : '') + '.');
    let kursor = { c: 0, r: baris.findIndex(b => b.utama) }, fokus = false, tekan = null, tunjuk = null;
    kursor.r = Math.max(0, kursor.r);
    const sel = e => { const k = c.getBoundingClientRect(); return { c: jepit(Math.floor((e.clientX - k.left) / k.width * kolom), 0, kolom - 1), r: jepit(Math.floor((e.clientY - k.top) / k.height * baris.length), 0, baris.length - 1) }; };
    const bunyikanSebut = () => { $('bacaSuara').textContent = sebut(kursor.c, kursor.r); };
    c.onpointerdown = e => {
      if (e.button) return;
      c.setPointerCapture(e.pointerId); tekan = sel(e); kursor = { ...tekan };
      mulaiUbah(); mulai(tekan.c, tekan.r); gambar();
    };
    c.onpointermove = e => {
      const s = sel(e);
      if (!tekan) { if (!tunjuk || tunjuk.c !== s.c || tunjuk.r !== s.r) { tunjuk = s; gambar(); } return; }
      // gerakan cepat melompati petak: isi semua petak di antaranya
      const n = Math.max(Math.abs(s.c - tekan.c), Math.abs(s.r - tekan.r)), a = tekan;
      for (let i = 1; i <= n; i++) geser(Math.round(a.c + (s.c - a.c) * i / n), Math.round(a.r + (s.r - a.r) * i / n));
      if (n) { tekan = s; kursor = { ...s }; gambar(); }
    };
    c.onpointerleave = () => { tunjuk = null; gambar(); };
    c.onpointerup = () => { if (tekan) { tekan = null; lepas(); selesaiUbah(); } };
    // sentuhan yang ternyata menggulir halaman: batalkan, jangan tinggalkan not
    c.onpointercancel = () => { if (tekan) { tekan = null; doc = gerak || doc; gerak = null; susun(); } };
    c.onfocus = () => { fokus = c.matches(':focus-visible'); gambar(); };
    c.onblur = () => { fokus = false; gambar(); };
    c.onkeydown = e => {
      if (e.ctrlKey || e.metaKey || e.altKey || tekan) return;
      const [x, y] = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key] || [0, 0];
      const jalankan = k => { mulaiUbah(); k(); selesaiUbah(); };
      fokus = true;
      if (e.shiftKey && x && ulur) jalankan(() => ulur(kursor.c, x));
      else if (x || y) { kursor = { c: jepit(kursor.c + x, 0, kolom - 1), r: jepit(kursor.r + y, 0, baris.length - 1) }; ke(kursor.c); }
      else if (e.key === 'Home' || e.key === 'End') { kursor.c = e.key === 'Home' ? 0 : kolom - 1; ke(kursor.c); }
      else if (e.key === 'Enter' || e.key === ' ') jalankan(() => { mulai(kursor.c, kursor.r); lepas(); });
      else if (e.key === 'Delete' || e.key === 'Backspace') jalankan(() => hapus(kursor.c, kursor.r));
      else return;
      e.preventDefault(); e.stopPropagation(); bunyikanSebut(); gambar();
    };
    const ke = k => { const g = c.closest('.gulir'), lebar = g.clientWidth - 52, x = (k + 0.5) / kolom * c.clientWidth; if (x < g.scrollLeft + 10 || x > g.scrollLeft + lebar - 10) g.scrollLeft = x - lebar / 2; };
    function lukis(gaya, kini) {
      const w = c.clientWidth, h = baris.length * tinggi, d = devicePixelRatio || 1;
      if (!w) return;
      if (c.width !== Math.round(w * d) || c.height !== Math.round(h * d)) { c.width = Math.round(w * d); c.height = Math.round(h * d); }
      const x = c.getContext('2d'), lk = w / kolom, warna = n => gaya.getPropertyValue(n);
      x.setTransform(d, 0, 0, d, 0, 0);
      x.fillStyle = warna('--naik'); x.fillRect(0, 0, w, h);
      // nada yang cocok dengan akornya sedikit lebih terang: petunjuk tempat yang aman
      x.fillStyle = warna('--naik2');
      for (let b = 0; b < kolom; b += perBar) for (let r = 0; r < baris.length; r++) if (terang(b, r)) x.fillRect(b * lk, r * tinggi, perBar * lk, tinggi);
      x.fillStyle = warna('--meja');
      for (let r = 1; r < baris.length; r++) x.fillRect(0, r * tinggi - 0.5, w, 1);
      for (let k = 1; k < kolom; k++) { const tebal = k % perBar === 0 ? 3 : k % 4 === 0 ? 2 : 1; x.fillRect(k * lk - tebal / 2, 0, tebal, h); }
      if (sorot && sorot.bagian === bagian) { x.fillStyle = warna('--teks'); x.globalAlpha = 0.14; x.fillRect(sorot.kolom * lk, 0, lk, h); x.globalAlpha = 1; }
      if (tunjuk && !tekan) { x.fillStyle = warna('--teks'); x.globalAlpha = 0.12; x.fillRect(tunjuk.c * lk, tunjuk.r * tinggi, lk, tinggi); x.globalAlpha = 1; }
      for (const n of daftar()) {
        x.fillStyle = warna(kini !== null && kini >= n.c && kini < n.c + n.l ? '--aksen' : '--teks');
        x.beginPath(); x.roundRect(n.c * lk + 1.5, n.r * tinggi + 2, n.l * lk - 3, tinggi - 4, 3); x.fill();
      }
      if (kini !== null) { x.fillStyle = warna('--aksen'); x.fillRect(kini * lk - 1, 0, 2, h); }
      if (fokus) { x.strokeStyle = warna('--teks'); x.lineWidth = 2; x.strokeRect(kursor.c * lk + 1, kursor.r * tinggi + 1, lk - 2, tinggi - 2); }
    }
    const label2 = el('div', { className: 'nadaKiri' }, ...baris.map(b => { const s = el('span', { className: b.utama ? 'utama' : '', textContent: b.teks }); s.style.height = tinggi + 'px'; return s; }));
    c.style.height = baris.length * tinggi + 'px'; c.style.minWidth = kolom * lebarMin + 'px';
    return { bagian, kanvas: c, label: label2, kolom, lukis, ke, kursor: k => { if (k) { kursor = { c: jepit(k.c, 0, kolom - 1), r: jepit(k.r, 0, baris.length - 1) }; } return kursor; }, menekan: () => !!tekan };
  }

  // not melodi disimpan seperti di resep: angka, '-' untuk ditahan, null untuk diam
  const kepala = (s, i) => { while (i >= 0 && s[i] === '-') i--; return i >= 0 && typeof s[i] === 'number' ? i : -1; };
  const putusEkor = (s, i) => { for (; i < s.length && s[i] === '-'; i++) s[i] = null; };
  function taruh(s, i, d) { if (s[i] === '-') putusEkor(s, i); s[i] = d; putusEkor(s, i + 1); }
  function tahan(s, h, sampai) { for (let k = h + 1; k <= sampai; k++) s[k] = '-'; putusEkor(s, Math.max(h, sampai) + 1); }
  function buangNot(s, h) { s[h] = null; putusEkor(s, h + 1); }

  let rentang = [];
  function kisiMelodi(no) {
    const s = () => doc.tracks[no].steps, n = s().filter(x => typeof x === 'number');
    let [lo, hi] = rentang[no] || [Math.min(0, ...n.map(x => x - 1)), Math.max(10, ...n.map(x => x + 1))];
    if (n.some(x => x <= lo)) lo -= 3;
    if (n.some(x => x >= hi)) hi += 3;
    lo = Math.max(-14, lo); hi = Math.min(21, hi); rentang[no] = [lo, hi];
    const der = r => hi - r, baris = Array.from({ length: hi - lo + 1 }, (_, r) => ({ teks: namaNada(der(r)), utama: sisa(der(r) - 1, 7) === 0 }));
    let g = null;
    const bunyi = d => cicip('melody', hz(d, 0));
    const k = Kisi({
      bagian: 'melody', label: 'Melodi', kolom: doc.chords.length * 8, perBar: 8, baris, lebarMin: 20, tinggi: 18,
      terang: (c, r) => nadaAkor(der(r), doc.chords[Math.floor(c / 8)]),
      daftar: () => { const o = []; s().forEach((x, i) => { if (typeof x === 'number') { let l = 1; while (s()[i + l] === '-') l++; o.push({ c: i, r: hi - x, l }); } }); return o; },
      mulai(c, r) {
        const h = kepala(s(), c);
        if (h >= 0 && s()[h] === der(r)) g = { ada: true, h, d: der(r), c, dasar: [...s()] };
        else { taruh(s(), c, der(r)); g = { h: c, d: der(r), c, dasar: [...s()] }; bunyi(der(r)); }
      },
      geser(c, r) {
        if (!g) return;
        const d = der(r), isi = doc.tracks[no];
        g.gerak = true;
        if (d !== g.d) {
          bunyi(d);
          // not yang sudah ada digeser tingginya; saat menggambar, kolom baru berarti not baru
          if (g.ada || c <= g.h) { g.dasar[g.h] = d; g.d = d; } else { g.dasar = [...s()]; taruh(g.dasar, c, d); g = { ...g, h: c, d }; }
        }
        isi.steps = [...g.dasar];
        if (!g.ada || c !== g.c || g.ulur) { g.ulur = true; tahan(isi.steps, g.h, Math.max(g.h, c)); }
      },
      lepas() { if (g && g.ada && !g.gerak) buangNot(s(), g.h); g = null; },
      ulur(c, arah) { const h = kepala(s(), c); if (h < 0) return; let l = 1; while (s()[h + l] === '-') l++; tahan(s(), h, jepit(h + l - 1 + arah, h, s().length - 1)); },
      hapus(c) { const h = kepala(s(), c); if (h >= 0) buangNot(s(), h); },
      sebut(c, r) { const h = kepala(s(), c); return `Bar ${Math.floor(c / 8) + 1} langkah ${c % 8 + 1}, ${namaNada(der(r))}, ${h >= 0 && s()[h] === der(r) ? 'terisi' : 'kosong'}`; },
    });
    k.atas = hi;
    return k;
  }
  function kisiPola(no) {
    const t = doc.tracks[no], jenis = t.part, s = () => doc.tracks[no].steps, pad = jenis === 'pad';
    const maks = Math.max(8, ...s().filter(x => x !== null)), nilai = pad ? [1] : Array.from({ length: maks + (s().includes(0) ? 1 : 0) }, (_, i) => maks - i);
    const kata = { 8: '8 oktaf', 1: '1 dasar' };
    let gambarNot = true;
    const isi = (c, r) => { if (pad ? s()[c] === null : s()[c] !== nilai[r]) { s()[c] = nilai[r]; return true; } return false; };
    const bunyi = r => { const a = doc.chords[0]; cicip(jenis, pad ? [0, 2, 4].map(k => hz(a + k, -1)) : hz(a + nilai[r] - 1, jenis === 'bass' ? -2 : 0)); };
    const ada = (c, r) => pad ? s()[c] !== null : s()[c] === nilai[r];
    return Kisi({
      bagian: jenis, label: BAGIAN[jenis], kolom: 16, perBar: 16, lebarMin: 15, tinggi: pad ? 24 : 16,
      baris: nilai.map(n => ({ teks: pad ? 'akor' : kata[n] || String(n), utama: n === 1 })),
      terang: (c, r) => !pad && nadaAkor(nilai[r], 1),
      daftar: () => s().flatMap((x, c) => x === null ? [] : [{ c, r: pad ? 0 : nilai.indexOf(x), l: 1 }]),
      mulai(c, r) { gambarNot = !ada(c, r); if (gambarNot) { isi(c, r); bunyi(r); } else s()[c] = null; },
      geser(c, r) { if (gambarNot) { if (isi(c, r)) bunyi(r); } else if (ada(c, r)) s()[c] = null; },
      lepas() {}, hapus(c) { s()[c] = null; },
      sebut: (c, r) => `Langkah ${c + 1}, ${pad ? 'akor' : 'nada ' + nilai[r]}, ${ada(c, r) ? 'terisi' : 'kosong'}`,
    });
  }
  function kisiDrum() {
    // dari atas: hi-hat, snare, kick. Di dokumen urutannya kick, snare, hi-hat
    const nama = ['Hi-hat', 'Snare', 'Kick'], k = r => 2 - r, huruf = r => 'ksh'[k(r)];
    let nyala = true;
    const atur = (c, r) => { const d = doc.drum[k(r)]; if (d[c] !== nyala) { d[c] = nyala; if (nyala) cicip(huruf(r)); } };
    return Kisi({
      bagian: 'drum', label: 'Drum', kolom: 16, perBar: 16, lebarMin: 15, tinggi: 24,
      baris: nama.map(teks => ({ teks })), terang: () => false,
      daftar: () => doc.drum.flatMap((d, i) => d.flatMap((x, c) => x ? [{ c, r: 2 - i, l: 1 }] : [])),
      mulai(c, r) { nyala = !doc.drum[k(r)][c]; atur(c, r); }, geser: atur, lepas() {},
      hapus(c, r) { doc.drum[k(r)][c] = false; },
      sebut: (c, r) => `Langkah ${c + 1}, ${nama[r]}, ${doc.drum[k(r)][c] ? 'terisi' : 'kosong'}`,
    });
  }

  // ---- bar dan akor
  function ubahBar(kerja) { ubah(d => { kerja(d, d.tracks.filter(t => t.part === 'melody')); rentang = []; }); }
  const tambahBar = () => ubahBar((d, m) => { d.chords.push(d.chords[sisa(d.chords.length, 4)] || 1); d.barMap.push(null); for (const t of m) t.steps.push(...Array(8).fill(null)); });
  const gandakanBar = i => ubahBar((d, m) => {
    d.chords.splice(i, 0, d.chords[i]); d.barMap.splice(i, 0, d.barMap[i]);
    for (const t of m) { const b = t.steps.slice(i * 8, i * 8 + 8); putusEkor(b, 0); t.steps.splice(i * 8 + 8, 0, ...b); }
  });
  const hapusBar = i => ubahBar((d, m) => { d.chords.splice(i, 1); d.barMap.splice(i, 1); for (const t of m) { t.steps.splice(i * 8, 8); putusEkor(t.steps, i * 8); } });
  function menuBar(t, i) {
    const m = $('menu'), r = t.getBoundingClientRect(), isi = (i, t, k) => el('button', { role: 'menuitem', onclick: () => { m.hidePopover(); k(); } }, ikon(i), t);
    m.replaceChildren(...[
      doc.chords.length < MAKS_BAR && isi('salin', 'Gandakan bar', () => gandakanBar(i)),
      isi('hapus', 'Kosongkan melodi', () => ubah(d => { for (const t of d.tracks) if (t.part === 'melody') { t.steps.fill(null, i * 8, i * 8 + 8); putusEkor(t.steps, i * 8 + 8); } })),
      doc.chords.length > 1 && isi('buang', 'Hapus bar', () => hapusBar(i)),
    ].filter(Boolean));
    m.showPopover();
    m.style.left = Math.min(r.left, innerWidth - m.offsetWidth - 12) + 'px'; m.style.top = r.bottom + 4 + 'px';
    m.querySelector('button').focus();
  }
  const barisAkor = () => el('div', { className: 'akor' }, ...doc.chords.map((a, i) => el('div', {},
    el('select', { label: `Akor bar ${i + 1}`, onchange: e => { const a = Number(e.target.value); ubah(d => { d.chords[i] = a; }); cicip('pad', [0, 2, 4].map(k => hz(a + k, -1))); } },
      ...[1, 2, 3, 4, 5, 6, 7].map(n => el('option', { value: n, selected: n === a, textContent: namaAkor(n) }))),
    el('button', { type: 'button', className: 'ik', label: `Menu bar ${i + 1}`, onclick: e => menuBar(e.currentTarget, i) }, ikon('menu')))));

  // ---- susunan di layar
  function jalur(judul, cerita, k, alat, atas) {
    return el('section', { className: 'jalur' },
      el('div', { className: 'judul' }, el('h2', { textContent: judul, title: cerita }), el('div', {}, ...alat)),
      el('div', { className: 'gulir' }, atas, el('div', { className: 'kisi' }, k.label, k.kanvas)));
  }
  function susunLagu() {
    const no = (p, i) => { const l = doc.tracks.filter(t => t.part === p); return BAGIAN[p] + (l.length > 1 ? ` ${l.indexOf(doc.tracks[i]) + 1}` : ''); };
    const buangJalur = i => tombolIkon('buang', `Hapus ${no(doc.tracks[i].part, i)}`, () => ubah(d => { d.tracks.splice(i, 1); rentang = []; }));
    const melodi = doc.tracks.map((t, i) => t.part === 'melody' ? i : -1).filter(i => i >= 0), pola = doc.tracks.map((t, i) => t.part !== 'melody' ? i : -1).filter(i => i >= 0);
    const urut = ['pluck', 'bass', 'pad'];
    pola.sort((a, b) => urut.indexOf(doc.tracks[a].part) - urut.indexOf(doc.tracks[b].part) || a - b);
    kisi = [];
    const buat = k => { kisi.push(k); return k; };
    const isi = melodi.map((i, ke) => jalur(no('melody', i), CERITA.melody, buat(kisiMelodi(i)),
      [ke === 0 && doc.chords.length < MAKS_BAR && el('button', { type: 'button', className: 'btn', textContent: 'Tambah bar', onclick: tambahBar }), buangJalur(i)].filter(Boolean), ke === 0 && barisAkor()));
    if (!melodi.length) isi.push(el('section', { className: 'jalur' }, el('div', { className: 'judul' }, el('h2', { textContent: 'Akor' }), el('div', {}, el('button', { type: 'button', className: 'btn', textContent: 'Tambah bar', onclick: tambahBar }))),
      el('div', { className: 'gulir' }, barisAkor())));
    const kosong = ['melody', 'pluck', 'bass', 'pad'].filter(p => !doc.tracks.some(t => t.part === p));
    if (kosong.length) isi.push(el('div', { className: 'tambah' }, ...kosong.map(p => el('button', { type: 'button', className: 'btn', title: CERITA[p], onclick: () => ubah(d => {
      const s = Array(p === 'melody' ? d.chords.length * 8 : 16).fill(null);
      if (p === 'pad') s[0] = 1; if (p === 'bass') s[0] = s[8] = 1; if (p === 'pluck') [1, 3, 5, 3].forEach((n, i) => { s[i * 4] = n; });
      d.tracks.push({ line: null, part: p, steps: s }); rentang = [];
    }) }, 'Tambah ' + BAGIAN[p].toLowerCase()))));
    isi.push(el('p', { className: 'catat', textContent: 'Pola di bawah ini satu bar panjangnya, diulang di tiap bar, dan mengikuti akornya.' }));
    isi.push(el('div', { className: 'pola' }, ...pola.map(i => jalur(no(doc.tracks[i].part, i), CERITA[doc.tracks[i].part], buat(kisiPola(i)), [buangJalur(i)])),
      jalur('Drum', CERITA.drum, buat(kisiDrum()), [tombolIkon('buang', 'Kosongkan drum', () => ubah(d => { d.drum = d.drum.map(b => b.map(() => false)); }))])));
    return isi;
  }

  /// penggeser berlabel; satu tarikan menjadi satu langkah undo
  function penggeser({ label, min, max, nilai, kurva, bulat, tampil, ubah }) {
    const ke = { log: t => min * (max / min) ** t, kuadrat: t => min + (max - min) * t * t, lurus: t => min + (max - min) * t }[kurva || 'lurus'];
    const dari = { log: v => Math.log(v / min) / Math.log(max / min), kuadrat: v => Math.sqrt((v - min) / (max - min)), lurus: v => (v - min) / (max - min) }[kurva || 'lurus'];
    const o = el('output', { textContent: tampil(nilai) }), i = el('input', { type: 'range', min: 0, max: 1000, step: 5, label });
    i.value = Math.round(dari(jepit(nilai, min, max)) * 1000); i.setAttribute('aria-valuetext', tampil(nilai));
    i.oninput = () => {
      const v = jepit(Number(ke(i.value / 1000).toFixed(bulat)), min, max);
      mintaPutar = true; mulaiUbah(); ubah(v); o.textContent = tampil(v); i.setAttribute('aria-valuetext', tampil(v)); gambar();
    };
    // pointerup dan blur juga: tarikan yang kembali ke nilai semula tidak memicu change
    i.onchange = i.onpointerup = i.onblur = () => selesaiUbah(false);
    return el('label', { className: 'atur' }, el('span', { textContent: label }), i, o);
  }
  const angka = (v, n = 2) => String(Number(v.toFixed(n))).replace('.', ','), detik = v => v < 0.1 ? `${Math.round(v * 1000)} md` : `${angka(v)} dtk`, persen = v => `${Math.round(v * 100)}%`;

  // ---- efek suara
  let calon = null, benihVariasi = 1, kanvasNada = [];
  function susunEfek() {
    const ubahPutar = kerja => { mintaPutar = true; ubah(kerja); };
    const isi = [];
    if (doc.mode === 'kind') {
      isi.push(el('section', { className: 'jalur' }, el('div', { className: 'judul' }, el('h2', { textContent: 'Jenis' })),
        el('div', { className: 'pilihan', role: 'group', ariaLabel: 'Jenis suara' }, ...Object.entries(JADI).map(([k, n]) => el('button', { type: 'button', className: 'pil', tekan: doc.type === k, textContent: n, onclick: () => ubahPutar(d => { d.type = k; }) }))),
        el('div', { className: 'aturan' },
          penggeser({ label: 'Tinggi nada', min: 0.25, max: 4, kurva: 'log', bulat: 2, nilai: doc.pitch, tampil: v => `${angka(v)} x`, ubah: v => { doc.pitch = v; } }),
          penggeser({ label: 'Panjang', min: 0.05, max: 3, kurva: 'log', bulat: 2, nilai: doc.duration, tampil: detik, ubah: v => { doc.duration = v; } }))));
    } else {
      kanvasNada = [];
      isi.push(...doc.tones.map((t, i) => nada(t, i, ubahPutar)));
      isi.push(el('div', { className: 'tambah' }, el('button', { type: 'button', className: 'btn', textContent: 'Tambah nada', disabled: doc.tones.length >= MAKS_NADA, onclick: () => ubahPutar(d => {
        const akhir = Math.max(...d.tones.map(t => t.start + t.time));
        d.tones.push({ line: null, wave: 'square', freq: [660], time: 0.15, vol: 0.5, start: Number(Math.min(3, akhir).toFixed(3)), decay: 4 });
      }) })));
    }
    isi.push(el('section', { className: 'jalur' }, el('div', { className: 'judul' }, el('h2', { textContent: 'Variasi' }), el('div', {}, el('button', { type: 'button', className: 'btn', textContent: calon ? 'Variasi lain' : 'Buat variasi', onclick: e => buatVariasi(e.currentTarget) }))),
      calon ? el('ul', { className: 'calon' }, ...calon.map(kartuCalon)) : el('p', { className: 'catat', textContent: 'Dengarkan enam suara yang mirip dengan suara ini, lalu pakai yang paling cocok.' })));
    return isi;
  }
  function nada(t, i, ubahPutar) {
    const k = el('canvas', { className: 'sampulNada', label: `Bentuk nada ${i + 1}: keras dan tingginya sepanjang waktu` }), ini = () => doc.tones[i];
    k.setAttribute('role', 'img'); kanvasNada.push(k);
    const n = t.freq.length, namaFrek = j => n === 1 ? 'Tinggi nada' : j === 0 ? 'Nada awal' : j === n - 1 ? 'Nada akhir' : `Nada tengah ${n > 3 ? j : ''}`.trim();
    return el('section', { className: 'jalur nada' },
      el('div', { className: 'judul' }, el('h2', { textContent: `Nada ${i + 1}` }), el('div', {},
        tombolIkon('salin', 'Gandakan nada', () => ubahPutar(d => { if (d.tones.length < MAKS_NADA) d.tones.push({ ...salinan(d.tones[i]), line: null }); })),
        doc.tones.length > 1 && tombolIkon('buang', 'Hapus nada', () => ubahPutar(d => { d.tones.splice(i, 1); })))),
      k,
      el('div', { className: 'aturan' },
        el('label', { className: 'atur' }, el('span', { textContent: 'Warna suara' }), el('select', { onchange: e => { const w = e.target.value; ubahPutar(d => { d.tones[i].wave = w; }); } }, ...Object.entries(GELOMBANG).map(([v, n]) => el('option', { value: v, textContent: n, selected: v === t.wave })))),
        ...t.freq.map((f, j) => penggeser({ label: namaFrek(j), min: 20, max: 12000, kurva: 'log', bulat: 0, nilai: f, tampil: v => `${Math.round(v)} Hz`, ubah: v => { ini().freq[j] = v; } })),
        penggeser({ label: 'Lama', min: 0.01, max: 3, kurva: 'log', bulat: 3, nilai: t.time, tampil: detik, ubah: v => { ini().time = v; } }),
        penggeser({ label: 'Keras', min: 0, max: 1, bulat: 2, nilai: t.vol, tampil: persen, ubah: v => { ini().vol = v; } }),
        penggeser({ label: 'Mulai', min: 0, max: 3, kurva: 'kuadrat', bulat: 3, nilai: t.start, tampil: detik, ubah: v => { ini().start = v; } }),
        penggeser({ label: 'Cepat meredup', min: 0, max: 30, kurva: 'kuadrat', bulat: 1, nilai: t.decay, tampil: v => v ? angka(v, 1) : 'tidak', ubah: v => { ini().decay = v; } })),
      el('div', { className: 'tambah' },
        n < 8 && el('button', { type: 'button', className: 'btn', textContent: n === 1 ? 'Buat nadanya meluncur' : 'Tambah belokan nada', onclick: () => ubahPutar(d => { const f = d.tones[i].freq; f.push(Math.round(jepit(f[f.length - 1] * (n === 1 ? 2 : 0.5), 20, 12000))); }) }),
        n > 1 && el('button', { type: 'button', className: 'btn', textContent: n === 2 ? 'Nada tetap' : 'Buang belokan terakhir', onclick: () => ubahPutar(d => { d.tones[i].freq.pop(); }) })));
  }
  /// selubung keras (isian) dan jalannya tinggi nada (garis), di garis waktu yang sama untuk semua nada
  function gambarNada(gaya) {
    const total = Math.max(...doc.tones.map(t => t.start + t.time));
    kanvasNada.forEach((k, i) => {
      const t = doc.tones[i], w = k.clientWidth, h = k.clientHeight, d = devicePixelRatio || 1, x = k.getContext('2d');
      if (!t || !w) return;
      k.width = w * d; k.height = h * d; x.setTransform(d, 0, 0, d, 0, 0);
      const a = t.start / total * w, l = Math.max(2, t.time / total * w), n = Math.max(2, Math.min(200, Math.round(l)));
      x.beginPath(); x.moveTo(a, h);
      for (let j = 0; j <= n; j++) { const u = j / n, naik = Math.min(1, u * t.time / 0.002), turun = jepit((1 - u) * t.time / 0.01, 0, 1); x.lineTo(a + u * l, h - 2 - t.vol * naik * turun * Math.exp(-t.decay * u) * (h - 6)); }
      x.lineTo(a + l, h); x.fillStyle = gaya.getPropertyValue('--naik2'); x.fill();
      x.beginPath();
      t.freq.forEach((f, j) => { const y = h - 5 - Math.log(f / 20) / Math.log(600) * (h - 10); if (t.freq.length === 1) { x.moveTo(a, y); x.lineTo(a + l, y); } else x[j ? 'lineTo' : 'moveTo'](a + j / (t.freq.length - 1) * l, y); });
      x.strokeStyle = gaya.getPropertyValue('--teks'); x.lineWidth = 2; x.stroke();
      if (jalan) { x.fillStyle = gaya.getPropertyValue('--aksen'); x.fillRect(posisi() / total * w, 0, 2, h); }
    });
  }
  async function buatVariasi(t) {
    t.disabled = true;
    const d = doc;
    try {
      const r = await pakai.api('/api/compose', { ...isian(d), action: 'variations', seed: benihVariasi++ });
      const l = await Promise.all(r.variations.map(async ({ wav, ...v }) => { const b = await bongkar(Uint8Array.from(atob(wav), c => c.charCodeAt(0)).buffer); return { v, b, p: hitungPuncak(b, 48) }; }));
      if (doc && doc.name === d.name) { calon = l; susun(); const k = $('susunan').querySelector('.calon button'); if (k) k.focus(); }
    } catch (e) { pakai.kabar('Variasi gagal dibuat: ' + e.message); t.disabled = false; }
  }
  function kartuCalon({ v, b, p }, i) {
    const isi = d => { const { tones, ...lain } = v; Object.assign(d, lain); if (tones) d.tones = tones.map((t, j) => ({ ...t, line: d.tones[j] ? d.tones[j].line : null })); };
    const coba = salinan(doc);
    const cocok = coba.mode === v.mode && (isi(coba), JSON.stringify(coba) === JSON.stringify(doc));
    const g = el('span', { className: 'mini' }, ...p.map(x => { const e = el('i'); e.style.height = Math.max(4, x * 100) + '%'; return e; }));
    const rinci = v.mode === 'kind' ? `${angka(v.pitch)} x, ${detik(v.duration)}` : `${Math.round(v.tones[0].freq[0])} Hz, ${detik(b.duration)}`;
    return el('li', { className: cocok ? 'dipakai' : '' },
      el('button', { type: 'button', className: 'dengarkan', label: `Dengarkan variasi ${i + 1}`, onclick: () => { if (sekali) sekali.padam(); jeda(); sekali = nyalakan(b, 0, false); } }, ikon('putar'), g),
      el('span', { textContent: rinci }),
      el('button', { type: 'button', className: 'btn', label: `Pakai variasi ${i + 1}`, disabled: cocok, textContent: cocok ? 'Dipakai' : 'Pakai', onclick: () => ubah(isi) }));
  }
  function gantiCara(mode) {
    if (doc.mode === mode) return;
    mintaPutar = true; calon = null;
    ubah(d => {
      d.mode = mode;
      if (mode === 'kind') Object.assign(d, { type: d.type || 'pickup', pitch: d.pitch || 1, duration: d.duration || 0.35, seed: d.seed || 1337 });
      else d.tones = d.tones || [{ line: null, wave: 'square', freq: [520, 880], time: 0.15, vol: 0.5, start: 0, decay: 4 }];
    });
  }

  // ---- panel kanan
  const benih = {};
  async function usul(aksi, t) {
    t.disabled = true;
    const d = doc, suasana = $('suasanaAkor').value;
    benih[aksi] = (benih[aksi] || 0) + 1;
    try {
      const r = await pakai.api('/api/compose', { ...isian(d), action: aksi, mood: suasana, seed: benih[aksi] });
      // dokumen yang berubah selama menunggu tidak ditimpa
      if (doc !== d) { if (doc && doc.name === d.name) pakai.kabar('Lagunya berubah selama usul dibuat. Coba lagi.'); return; }
      ubah(d => {
        if (aksi === 'chords') { d.chords = r.chords; d.scale = r.scale; }
        else { const m = d.tracks.find(t => t.part === 'melody'); if (m) m.steps = r.steps; else d.tracks.unshift({ line: null, part: 'melody', steps: r.steps }); rentang = []; }
      });
      if (!jalan) { di = 0; gambar(); }
      if (aksi === 'chords' && doc.tracks.some(t => t.part === 'melody')) pakai.kabar('Akor berganti, melodinya masih yang lama.', 'Usulkan melodi', () => { const t = document.querySelector('[data-usul=melody]'); if (t) t.click(); });
    } catch (e) { pakai.kabar('Usul gagal dibuat: ' + e.message); }
    finally { t.disabled = false; }
  }
  let moodAkor = null;
  function panel() {
    const pilih = (label, isi, kini, kerja) => el('label', { className: 'atur' }, el('span', { textContent: label }), el('select', { onchange: e => kerja(e.target.value) }, ...isi.map(([v, n]) => el('option', { value: v, textContent: n, selected: v === kini }))));
    const o = [];
    if (doc.kind === 'song') {
      const tempo = el('input', { type: 'number', min: 40, max: 300, step: 1, value: doc.bpm, label: 'Tempo dalam ketukan per menit', onchange: e => { const v = Number(e.target.value); if (v >= 40 && v <= 300) ubah(d => { d.bpm = v; }); else { e.target.value = doc.bpm; pakai.kabar('Tempo harus 40 sampai 300'); } } });
      o.push(el('section', {}, el('h2', { textContent: 'Lagu' }),
        el('label', { className: 'atur' }, el('span', { textContent: 'Tempo' }), tempo, el('output', { textContent: 'bpm' })),
        pilih('Nada dasar', NADA.map(n => [n, n]), doc.key, v => ubah(d => { d.key = v; })),
        pilih('Skala', [['major', 'Mayor, cerah'], ['minor', 'Minor, sendu']], doc.scale, v => ubah(d => { d.scale = v; })),
        penggeser({ label: 'Rasa manusia', min: 0, max: 1, bulat: 2, nilai: doc.humanize, tampil: v => v ? persen(v) : 'tidak', ubah: v => { doc.humanize = v; } }),
        el('label', { className: 'centang' }, el('input', { type: 'checkbox', checked: doc.stems, onchange: e => { const v = e.target.checked; ubah(d => { d.stems = v; }); } }), 'Buat juga versi tenang, tegang, dan bos')));
      moodAkor = moodAkor || (doc.scale === 'minor' ? 'sedih' : 'ceria');
      o.push(el('section', {}, el('h2', { textContent: 'Usulkan' }),
        el('label', { className: 'atur' }, el('span', { textContent: 'Suasana' }), el('select', { id: 'suasanaAkor', onchange: e => { moodAkor = e.target.value; } }, ...['ceria', 'tenang', 'megah', 'sedih', 'tegang'].map(s => el('option', { value: s, textContent: s[0].toUpperCase() + s.slice(1), selected: s === moodAkor })))),
        el('div', { className: 'tambah' }, ...[['chords', 'Usulkan akor'], ['melody', 'Usulkan melodi']].map(([a, n]) => el('button', { type: 'button', className: 'btn', textContent: n, data: { usul: a }, onclick: e => usul(a, e.currentTarget) }))),
        el('p', { className: 'catat', textContent: 'Melodi mengikuti akor yang ada. Tekan lagi untuk usul lain; Urungkan mengembalikan yang lama.' })));
    } else {
      o.push(el('section', {}, el('h2', { textContent: 'Cara membuat' }),
        el('div', { className: 'pilihan', role: 'group', ariaLabel: 'Cara membuat' }, ...[['kind', 'Suara jadi'], ['tones', 'Susun sendiri']].map(([m, n]) => el('button', { type: 'button', className: 'pil', tekan: doc.mode === m, textContent: n, onclick: () => gantiCara(m) }))),
        el('p', { className: 'catat', textContent: doc.mode === 'kind' ? 'Pilih jenisnya, lalu atur tinggi dan panjangnya.' : 'Susun suara dari beberapa nada yang bisa meluncur naik atau turun.' }),
        el('label', { className: 'centang' }, el('input', { type: 'checkbox', checked: otomatis, onchange: e => { otomatis = e.target.checked; } }), 'Putar setiap kali diubah')));
    }
    const u = $('temuanSuara');
    o.push(el('section', {}, el('h2', { textContent: 'Pemeriksaan' }), u || el('ul', { id: 'temuanSuara' }, el('li', { className: 'redup', textContent: 'Memeriksa' }))));
    $('panelSuara').replaceChildren(...o);
  }
  /// bangun ulang layar dari dokumen; fokus, gulungan, dan kursor kisi dipertahankan
  function susun() {
    const ruang = [$('susunan'), $('panelSuara')], bisa = r => [...r.querySelectorAll('button,select,input,canvas[tabindex]')];
    const r = ruang.find(r => r.contains(document.activeElement)), no = r ? bisa(r).indexOf(document.activeElement) : -1;
    const gulir = [...$('susunan').querySelectorAll('.gulir')].map(g => g.scrollLeft), kursor = kisi.map(k => [k.bagian, k.kursor(), k.atas]);
    kanvasNada = []; kisi = [];
    $('susunan').replaceChildren(...(doc.kind === 'song' ? susunLagu() : susunEfek()));
    panel();
    $('susunan').querySelectorAll('.gulir').forEach((g, i) => { g.scrollLeft = gulir[i] || 0; });
    kisi.forEach((k, i) => { if (kursor[i] && kursor[i][0] === k.bagian) k.kursor({ c: kursor[i][1].c, r: kursor[i][1].r + (k.atas - kursor[i][2] || 0) }); });
    if (no >= 0) { const e = bisa(r)[no]; if (e) e.focus({ preventScroll: true }); }
    gambar();
  }

  // ---- gambar
  function gambar() {
    const k = $('ombak'), r = devicePixelRatio || 1, w = k.clientWidth * r, h = k.clientHeight * r;
    if (!doc || !w) return;
    const gaya = getComputedStyle(document.documentElement), lama = buf ? buf.duration : 0, kini = lama ? posisi() / lama : 0, tampak = jalan || di > 0;
    if (k.width !== Math.round(w) || k.height !== Math.round(h)) { k.width = w; k.height = h; }
    const x = k.getContext('2d'), l = w / (puncak.length || 1);
    x.clearRect(0, 0, w, h);
    puncak.forEach((p, i) => { x.fillStyle = gaya.getPropertyValue(i / puncak.length < kini ? '--aksen' : '--redup'); const t = Math.max(2 * r, p * h); x.fillRect(i * l, (h - t) / 2, Math.max(1, l - 2 * r), t); });
    const m = v => doc.kind === 'sfx' ? angka(v) : `${Math.floor(v / 60)}:${String(Math.floor(v % 60)).padStart(2, '0')}`;
    $('waktuSuara').textContent = lama ? `${m(kini * lama)} / ${m(lama)}${doc.kind === 'sfx' ? ' dtk' : ''}` : '';
    if (doc.kind === 'song') for (const q of kisi) {
      const p = tampak ? (q.bagian === 'melody' ? kini * doc.chords.length * 8 : kini * doc.chords.length * 16 % 16) : null;
      if (p !== null && jalan && q.bagian === 'melody' && !kisi.some(k => k.menekan())) q.ke(p);
      q.lukis(gaya, p);
    } else if (doc.mode === 'tones') gambarNada(gaya);
  }
  new ResizeObserver(() => gambar()).observe($('dengar'));

  $('putarSuara').onclick = () => { jalan ? jeda() : putar(di); };
  $('ulangSuara').onclick = () => aturUlang(!ulang);
  $('ombak').onclick = e => { if (!buf) return; const r = e.currentTarget.getBoundingClientRect(), t = jepit((e.clientX - r.left) / r.width, 0, 0.999) * buf.duration; if (jalan) putar(t); else { di = t; gambar(); } };
  addEventListener('keydown', e => {
    if (!doc || !pakai.terlihat() || document.querySelector('dialog[open]') || e.target.closest('input:not([type=range],[type=checkbox]),textarea')) return;
    const k = e.key.toLowerCase();
    if (e.ctrlKey || e.metaKey) {
      if (k === 'z') e.shiftKey ? redo() : undo(); else if (k === 'y') redo(); else if (k === 's') simpan(); else return;
    } else if (k === ' ' && !e.target.closest('button,select,input,canvas,a')) $('putarSuara').click();
    else return;
    e.preventDefault();
  });
  addEventListener('beforeunload', e => { if (kotor) e.preventDefault(); });
  tombol();

  function henti() { jeda(); di = 0; if (sekali) { sekali.padam(); sekali = null; } }
  return {
    buka, muatUlang, undo, redo, simpan, gambar, henti,
    nama: () => doc && doc.name,
    tutup() { if (!doc) return; henti(); pita(); clearTimeout(tunda); clearTimeout(tundaPeriksa); muatan++; doc = null; gerak = null; kotor = false; konflik = false; kisi = []; buf = null; $('susunan').replaceChildren(); $('panelSuara').replaceChildren(); },
  };
}
