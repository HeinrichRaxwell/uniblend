'use strict';
// Ikon studio, digambar untuk UniBlend di kisi 20 x 20. `f:` berarti diisi, selain itu garis.
const IKON = {
  rotasi: 'M15.5 7A6.5 6.5 0 1 0 16.5 10.5|M16.5 3.5V7.5H12.5', geser: 'M10 3v14|M3 10h14|M7.5 5.5L10 3l2.5 2.5|M7.5 14.5L10 17l2.5-2.5|M5.5 7.5L3 10l2.5 2.5|M14.5 7.5L17 10l-2.5 2.5', kunci: 'M10 4l6 6-6 6-6-6z',
  pensil: 'M4 16l1-4 8.5-8.5 3 3L8 15z|M11.5 5.5l3 3', hapus: 'M7.5 16.5L3 12l8-8 6 6-6.5 6.5z|M7 8l6 6|M7.5 16.5H17',
  ember: 'M8.5 3.5L15 10l-6 6-6-6 6-6|M3.4 10h11.4|M17 12.5v3.5', pipet: 'M10 6l4 4|M12 8l4.2-4.2|M11 7l-7 7v2.5h2.5l7-7',
  garis: 'M4 16L16 4', kotak: 'M3.5 4.5h13v11h-13z', oval: 'M10 4a7 6 0 1 0 0 12a7 6 0 1 0 0-12z',
  bayang: 'M10 3.5a6.5 6.5 0 1 0 0 13a6.5 6.5 0 1 0 0-13z|f:M10 3.5a6.5 6.5 0 0 1 0 13z',
  pilih: 'M3.5 6.5v-3h3|M8.5 3.5h3|M13.5 3.5h3v3|M16.5 8.5v3|M16.5 13.5v3h-3|M11.5 16.5h-3|M6.5 16.5h-3v-3|M3.5 11.5v-3',
  bahan: 'M4 16.5c0-3 1.5-4.5 3.5-4.5S10 13.5 10 15s-2 2.5-6 1.5z|M9 12L15.5 3.5 17 5 11 13.5|M13 15.5h4|M15 12.5h2', rapi: 'M3 14c3-9 5-9 7-4s4 5 7-4|f:M2 13h2v2H2z|f:M16 5h2v2h-2z',
  laso: 'M10 4c4 0 6.5 1.8 6.5 4s-2.5 4-6.5 4-6.5-1.8-6.5-4S6 4 10 4z|M6 11.2c-1.6.6-1.6 2.6 0 2.8s1.6 2-.5 2.8', tongkat: 'M3.5 16.5l8-8|M12.5 3v3|M12.5 10v3|M8 7.5h2.5|M15 7.5h2.5|M9.4 4.4l1.6 1.6|M15.6 4.4L14 6|M15.6 10.6L14 9',
  objek: 'M3.5 6.5v-3h3|M13.5 3.5h3v3|M16.5 13.5v3h-3|M6.5 16.5h-3v-3|f:M10 6.2a3.8 3.8 0 1 0 0 7.6a3.8 3.8 0 1 0 0-7.6z', sambung: 'M8 12l4-4|M9 6.5l1.8-1.8a3 3 0 0 1 4.4 4.4L13.5 11|M11 13.5l-1.8 1.8a3 3 0 0 1-4.4-4.4L6.5 9',
  kebalikan: 'M3.5 3.5h13v13h-13z|f:M3.5 3.5h13l-13 13z', ubahBentuk: 'M5 5h10v10H5z|f:M3.5 3.5h3v3h-3z|f:M13.5 3.5h3v3h-3z|f:M3.5 13.5h3v3h-3z|f:M13.5 13.5h3v3h-3z',
  kanvas: 'M6 2.5v11.5h11.5|M2.5 6H14v11.5', gantiWarna: 'M3.5 3.5h6v6h-6z|f:M10.5 10.5h6v6h-6z|M12.5 4.5h3v3|M7.5 15.5h-3v-3', tekanan: 'M5 15L14.5 5.5|M3.5 16.5L5 15|M12 16.5h4.5|M14.2 13.5h2.3',
  tampak: 'M2 10c2.5-4 5-5.5 8-5.5s5.5 1.5 8 5.5c-2.5 4-5 5.5-8 5.5S4.5 14 2 10z|M10 7.8a2.2 2.2 0 1 0 0 4.4a2.2 2.2 0 1 0 0-4.4z',
  sembunyi: 'M2.5 8.5c2.3 3 4.8 4.3 7.5 4.3s5.2-1.3 7.5-4.3|M5 11.5l-1.5 2.2|M10 13v2.7|M15 11.5l1.5 2.2',
  putar: 'f:M6 4l10 6-10 6z', jeda: 'f:M5.5 4.5h3v11h-3z|f:M11.5 4.5h3v11h-3z', tambah: 'M10 4v12|M4 10h12', kurang: 'M4 10h12',
  salin: 'M7 7h9.5v9.5H7z|M13 7V3.5H3.5V13H7', buang: 'M3.5 5.5h13|M8 5.5v-2h4v2|M5 5.5l.8 11h8.4l.8-11|M8.5 9v4.5|M11.5 9v4.5',
  naik: 'M10 16V4.5|M5 9l5-5 5 5', turun: 'M10 4v11.5|M5 11l5 5 5-5', kiri: 'M16 10H4.5|M9 5l-5 5 5 5', kanan: 'M4 10h11.5|M11 5l5 5-5 5',
  cerminX: 'M10 3v3|M10 8.5v3|M10 14v3|M7.5 5.5L3 14h4.5z|M12.5 5.5L17 14h-4.5z', cerminY: 'M3 10h3|M8.5 10h3|M14 10h3|M5.5 7.5L14 3v4.5z|M5.5 12.5L14 17v-4.5z',
  rig: 'M5.5 3a2 2 0 1 0 0 4a2 2 0 1 0 0-4z|M7.2 6.2l4.9 3.4|M13.8 8.7a2 2 0 1 0 0 4a2 2 0 1 0 0-4z|M12.6 12.4L8.7 17.3',
  isi: 'f:M3.5 4.5h13v11h-13z', kisi: 'M3.5 3.5h13v13h-13z|M7.8 3.5v13|M12.2 3.5v13|M3.5 7.8h13|M3.5 12.2h13',
  ubin: 'M3.5 3.5H9V9H3.5z|M11 3.5h5.5V9H11z|M3.5 11H9v5.5H3.5z|M11 11h5.5v5.5H11z', pas: 'M3.5 7.5v-4h4|M12.5 3.5h4v4|M16.5 12.5v4h-4|M7.5 16.5h-4v-4',
  bawang: 'M3.5 3.5h9v9h-9z|M7.5 15v1.5h9v-9H15', undo: 'M7.5 4L3.5 8l4 4|M3.5 8H12a4.2 4.2 0 0 1 0 8.4H8', redo: 'M12.5 4l4 4-4 4|M16.5 8H8a4.2 4.2 0 0 0 0 8.4h4',
  gerak: 'M12.5 3.8a2 2 0 1 0 0 .1z|M11.5 7.5L8.5 12l3 2v3.5|M8.5 12l-3 4.5|M11.5 7.5l3.5 3|M2.5 7h4|M2 10.5h3',
  kembali: 'M12 4l-6 6 6 6', cari: 'M9 3.5a5.5 5.5 0 1 0 0 11a5.5 5.5 0 1 0 0-11z|M13 13l4 4', menu: 'f:M4 9h2v2H4z|f:M9 9h2v2H9z|f:M14 9h2v2h-2z',
  tema: 'M16 11.8A6.5 6.5 0 1 1 8.2 4a5.2 5.2 0 0 0 7.8 7.8z', resep: 'M7 5.5L2.5 10 7 14.5|M13 5.5l4.5 4.5-4.5 4.5',
  ekspor: 'M10 12.5V3.5|M6 7l4-4 4 4|M3.5 12v4.5h13V12', impor: 'M10 3.5v9|M6 9l4 4 4-4|M3.5 12v4.5h13V12', centang: 'M4 10.5l4 4 8-9', ulang: 'M4 9V6h10.5|M12 3.5L14.5 6 12 8.5|M16 11v3H5.5|M8 16.5L5.5 14 8 11.5',
  object: 'M10 2.8l6.5 3.6v7.2L10 17.2l-6.5-3.6V6.4z|M3.5 6.4L10 10l6.5-3.6|M10 10v7.2',
  song: 'M7 14.5V5l9-1.8v9.3|M7 14.5a2.2 2 0 1 1-4.4 0a2.2 2 0 1 1 4.4 0z|M16 12.5a2.2 2 0 1 1-4.4 0a2.2 2 0 1 1 4.4 0z', sfx: 'M3 8v4|M6.5 5v10|M10 3v14|M13.5 6.5v7|M17 8.5v3',
  vfx: 'M10 2.5v4|M10 13.5v4|M2.5 10h4|M13.5 10h4|M4.7 4.7l2.6 2.6|M12.7 12.7l2.6 2.6|M15.3 4.7l-2.6 2.6|M7.3 12.7l-2.6 2.6', cel2d: 'M4.5 11.5C4.5 7 7 3.5 10.5 3.5S16 6.5 16 9.5s-2 3-2 5 1 2 1 2H6.5s-2-2-2-5z|M8.5 8.5v1.5|M12 8.5v1.5',
  tileset: 'M3 7l7-3.5L17 7l-7 3.5z|M3 10.2l7 3.5 7-3.5|M3 13.4l7 3.5 7-3.5',
  art: 'M3.5 4h13v12h-13z|M3.5 13l4-4 3.5 3.5 2-2 3.5 3.5',
};
function ikon(nama) {
  const ns = 'http://www.w3.org/2000/svg', s = document.createElementNS(ns, 'svg');
  s.setAttribute('viewBox', '0 0 20 20'); s.setAttribute('aria-hidden', 'true'); s.classList.add('ikon');
  for (const d of (IKON[nama] || IKON.object).split('|')) {
    const p = document.createElementNS(ns, 'path'), isi = d.startsWith('f:');
    p.setAttribute('d', isi ? d.slice(2) : d); if (isi) p.classList.add('isi');
    s.append(p);
  }
  return s;
}
/// buat elemen; anak boleh teks atau elemen
function el(tag, props, ...anak) {
  const { data, label, tekan, ...p } = props || {}, e = Object.assign(document.createElement(tag), p);
  Object.assign(e.dataset, data || {});
  if (label) e.setAttribute('aria-label', label);
  if (tekan !== undefined) e.setAttribute('aria-pressed', tekan);
  e.append(...anak.filter(a => a !== null && a !== undefined && a !== false));
  return e;
}
/// tombol bergambar; `tip` muncul saat ditunjuk dan dibaca pembaca layar
const tombolIkon = (i, tip, onclick, props) => el('button', { type: 'button', className: 'ik', data: { tip }, label: tip.split('\n')[0], onclick, ...props }, ikon(i));
document.querySelectorAll('[data-ikon]').forEach(e => e.prepend(ikon(e.dataset.ikon)));
