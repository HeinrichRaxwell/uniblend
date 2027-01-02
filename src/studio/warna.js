'use strict';
// Palet: ganti satu warna atau satu keluarga gelap terang di seluruh gambar, dan urutkan dengan ditarik.
// Hitungannya di pilihan.js; resepnya diubah mesin lewat /api/canvas supaya baris lain tidak tersentuh.

function RuangWarna(ed, kanvasnya) {
  const $ = id => document.getElementById(id), buat = el;
  const tempat = buat('div', { id: 'gantiWarna', hidden: true });
  $('swatch').before(tempat);
  /// { dari, ke, ramp, anggota }: penggantian yang sedang dicoba; belum mengubah apa pun
  let g = null, pratinjau = null;

  const peta = () => {
    if (!g) return new Map();
    const m = g.ramp ? petaRamp(g.dari, g.ke, [...g.anggota]) : new Map([[g.dari, g.ke]]);
    return new Map([...m].filter(([a, b]) => a !== b));
  };
  function buka(dari) { g = { dari, ke: dari, ramp: false, anggota: new Set(keluargaWarna(dari, ed.doc.palette)) }; gambar(); }
  function tutup() { g = null; pratinjau = null; gambar(); ed.segar(); }

  /// dokumen dengan warna baru. `hanya`: cukup frame yang sedang tampil, untuk pratinjau
  function warnai(d, m, hanya) {
    const sudah = new Map(), ganti = c => { if (!c) return c; if (!sudah.has(c)) sudah.set(c, warnaiCel(c, m) || c); return sudah.get(c); };
    const w = h => h && (m.get(h.toLowerCase()) || h), cel = l => l && l.map((c, i) => hanya === undefined || i === hanya ? ganti(c) : c);
    return { ...d, palette: [...new Set(d.palette.map(w))], outline: w(d.outline),
      layers: d.layers.map(l => ({ ...l, cels: hanya === undefined || !l.hand ? cel(l.cels) : l.cels.map((c, i) => i === ed.frameCel(l, hanya) ? ganti(c) : c) })),
      ...(d.smooth ? { outlineCels: cel(d.outlineCels), outlineStill: cel(d.outlineStill) } : {}) };
  }
  async function terapkan() {
    const m = peta(), d = ed.doc;
    if (!m.size) return tutup();
    const sebelum = ed.potret(), jadi = await kanvasnya.lengkapi(d, warnai(d, m), { recolor: [...m] });
    if (!jadi) return;
    g = null; pratinjau = null;
    ed.catat(sebelum);
    if (m.has(ed.warna)) ed.warna = m.get(ed.warna);
    ed.pakaiDoc(jadi); gambar();
    ed.kabar(m.size > 1 ? `${m.size} warna diganti di semua frame dan layer` : 'Warna diganti di semua frame dan layer');
  }

  function gambar() {
    tempat.hidden = !g;
    $('swatch').classList.toggle('mengganti', !!g);
    if (!g) return tempat.replaceChildren();
    const kotak = h => { const s = buat('span', { className: 'contohWarna', title: h }); s.style.background = h; return s; };
    const hasil = buat('div', { className: 'keluarga' }), pilih = buat('input', { type: 'color', value: g.ke, label: 'Warna baru' }), kode = buat('input', { value: g.ke, maxLength: 7, spellcheck: false, label: 'Kode warna baru', className: 'kode' });
    const terap = buat('button', { className: 'btn utama', textContent: 'Ganti', onclick: terapkan });
    const segar = () => {
      const m = peta();
      terap.disabled = !m.size;
      hasil.hidden = !g.ramp;
      hasil.replaceChildren(...[...new Set([...keluargaWarna(g.dari, ed.doc.palette), ...g.anggota])].map(h => {
        const ikut = g.anggota.has(h), b = buat('button', { type: 'button', tekan: ikut, disabled: h === g.dari, label: `${h} ${ikut ? 'ikut berubah' : 'tetap'}`, data: { tip: ikut ? 'Klik supaya warna ini tetap' : 'Klik supaya warna ini ikut' },
          onclick: () => { ikut ? g.anggota.delete(h) : g.anggota.add(h); segar(); } }, kotak(h), kotak(m.get(h) || h));
        return b;
      }));
      // hanya dicoba di layar; dokumennya belum berubah
      pratinjau = m.size ? { doc: ed.doc, f: -1, m } : null;
      ed.segar();
    };
    pilih.oninput = () => { g.ke = kode.value = pilih.value; segar(); };
    kode.onchange = () => { const v = kode.value.trim().toLowerCase().replace(/^#?/, '#'); if (/^#[0-9a-f]{6}$/.test(v)) { g.ke = pilih.value = v; segar(); } kode.value = g.ke; };
    tempat.onkeydown = e => { if (e.key === 'Escape') tutup(); if (e.key === 'Enter' && e.target === kode) { kode.onchange(); terapkan(); } };
    const ramp = buat('input', { type: 'checkbox', checked: g.ramp, onchange: () => { g.ramp = ramp.checked; segar(); } });
    tempat.replaceChildren(buat('p', { textContent: 'Ganti warna ini di semua frame dan layer' }),
      buat('div', { className: 'baris' }, kotak(g.dari), ikon('kanan'), pilih, kode),
      buat('label', { className: 'centang', data: { tip: 'Bayangan dan cahayanya ikut berubah\ndengan jarak gelap terang yang sama' } }, ramp, ' Ganti seluruh ramp'), hasil,
      buat('div', { className: 'baris akhirWarna' }, buat('button', { className: 'btn', textContent: 'Batal', onclick: tutup }), terap));
    segar();
  }

  // ---- mengurutkan palet
  function pindahkan(dari, ke) {
    const p = [...ed.doc.palette];
    if (ke < 0 || ke >= p.length || dari === ke) return;
    p.splice(ke, 0, ...p.splice(dari, 1));
    ed.ubah({ palette: p, paletteFixed: true });
  }
  function pasang() {
    if (g && !ed.doc.palette.includes(g.dari)) { g = null; pratinjau = null; gambar(); }
    const s = $('swatch'), d = ed.doc;
    [...s.children].forEach((b, i) => {
      const h = d.palette[i];
      b.title = `${h}\nTarik untuk mengurutkan (Alt + panah)`;
      const klik = b.onclick;
      b.onclick = () => { if (b.dataset.ditarik) { delete b.dataset.ditarik; return; } if (g) { g.ke = h; gambar(); } else klik(); };
      b.onkeydown = e => {
        const n = e.altKey && { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -8, ArrowDown: 8 }[e.key];
        if (!n) return;
        e.preventDefault(); e.stopPropagation(); pindahkan(i, i + n);
        const baru = s.children[Math.min(d.palette.length - 1, Math.max(0, i + n))]; if (baru) baru.focus();
      };
      b.onpointerdown = e => {
        if (e.button) return;
        let tarik = false, ke = i;
        delete b.dataset.ditarik; b.setPointerCapture(e.pointerId);
        b.onpointermove = m => {
          if (!tarik && Math.hypot(m.clientX - e.clientX, m.clientY - e.clientY) < 5) return;
          tarik = true; b.classList.add('ditarik');
          // swatch terdekat dari penunjuk; susunannya langsung terlihat selagi ditarik
          const l = [...s.children], jarak = l.map(c => { const r = c.getBoundingClientRect(); return Math.hypot(r.left + r.width / 2 - m.clientX, r.top + r.height / 2 - m.clientY); });
          const t = jarak.indexOf(Math.min(...jarak));
          if (t !== ke) { ke = t; const lain = l.filter(c => c !== b); s.insertBefore(b, lain[t] || null); }
        };
        b.onpointerup = b.onpointercancel = u => {
          b.onpointermove = b.onpointerup = b.onpointercancel = null; b.classList.remove('ditarik');
          if (!tarik) return;
          b.dataset.ditarik = 1; setTimeout(() => delete b.dataset.ditarik);
          if (u.type === 'pointercancel' || ke === i) ed.palet(); else pindahkan(i, ke);
        };
      };
    });
    const ada = d.palette.includes(ed.warna);
    $('aksiWarna').prepend(tombolIkon('gantiWarna', 'Ganti warna ini di seluruh gambar\nBisa sekaligus dengan gelap terangnya', () => g ? tutup() : buka(ed.warna), { tekan: !!g, disabled: !ada }));
  }
  return {
    pasang,
    /// dokumen yang dilukis ke layar selama warna dicoba, atau null
    pratinjau() {
      if (!pratinjau) return null;
      if (pratinjau.doc !== ed.doc || pratinjau.f !== ed.f) { pratinjau.doc = ed.doc; pratinjau.f = ed.f; pratinjau.jadi = warnai(ed.doc, pratinjau.m, ed.f); }
      return pratinjau.jadi;
    },
    ulang() { if (g) { g = null; pratinjau = null; gambar(); } },
  };
}
