'use strict';
// Editor animasi 3D: pilih bagian, putar dengan cincin, posenya tersimpan sebagai kunci di timeline.
// Rumus kurva dan urutan putarannya sama dengan src/rangka.rs; ubah keduanya bersamaan.
const LENGKUNG = {
  linear: u => u, in: u => u ** 3, out: u => 1 - (1 - u) ** 3,
  inout: u => u < 0.5 ? 4 * u ** 3 : 1 - (2 - 2 * u) ** 3 / 2,
  snap: u => u < 0.15 ? u * 0.2 : 1 - (1 - (u - 0.15) / 0.85) ** 4,
};
function nilaiJalur(j, t) {
  const k = j.keys;
  let i = 0;
  while (i < k.length - 2 && t > k[i + 1][0] + 1e-9) i++;
  const [p, q] = [k[i], k[i + 1]], u = Math.min(1, Math.max(0, (t - p[0]) / (q[0] - p[0])));
  return p[1] + (q[1] - p[1]) * LENGKUNG[j.ease](u);
}
const kaliQ = ([a, b, c, d], [x, y, z, w]) => [d * x + a * w + b * z - c * y, d * y - a * z + b * w + c * x, d * z + a * y - b * x + c * w, d * w - a * x - b * y - c * z];
const SB = ['x', 'y', 'z'];
const sumbuQ = (s, derajat) => { const r = derajat * Math.PI / 360, q = [0, 0, 0, Math.cos(r)]; q[SB.indexOf(s)] = Math.sin(r); return q; };
/// x dulu, lalu y, lalu z
const sudutQ = v => kaliQ(sumbuQ('z', v.z), kaliQ(sumbuQ('y', v.y), sumbuQ('x', v.x)));
function nilaiSasaran(jalur, nama, t) {
  const r = { x: 0, y: 0, z: 0 }, g = { x: 0, y: 0, z: 0 };
  for (const j of jalur) if (j.target === nama) (j.move ? g : r)[j.axis] = nilaiJalur(j, t);
  return { r, g };
}

function Rangka(pakai, penampil) {
  const $ = id => document.getElementById(id), bulat = (v, n = 1000) => Math.round(v * n) / n;
  const WARNA = { x: '#e2574c', y: '#67b346', z: '#4b8fe0' };
  let doc = null, versi = null, klip = -1, t = 0, main = 0, pilihan = null, bagian = [], alat = 'putar', kunci = null, tautan = true;
  let urung = [], ulang = [], kotor = false, menyimpan = null, tunda = 0, konflik = false, urutan = 0, tarik = null, papan = null, salahLuar = null, muatUrl = null;
  const orang = () => doc.kind === 'character';
  const tulangGlb = ['Hips', 'Spine', 'Chest', 'Neck', 'Head', 'LeftShoulder', 'LeftUpperArm', 'LeftLowerArm', 'LeftHand', 'RightShoulder', 'RightUpperArm', 'RightLowerArm', 'RightHand', 'LeftUpperLeg', 'LeftLowerLeg', 'LeftFoot', 'RightUpperLeg', 'RightLowerLeg', 'RightFoot'];
  const keSimpul = n => orang() ? tulangGlb[doc.targets.findIndex(s => s.name === n)] : n;
  const dariSimpul = n => orang() ? (doc.targets[tulangGlb.indexOf(n)] || {}).name : n;
  const sasaran = n => doc.targets.find(s => s.name === n);

  // klip buatan sendiri dulu, lalu gerakan jadi karakter (hanya dilihat sampai diubah jadi milik sendiri)
  const semuaKlip = () => [...doc.clips, ...doc.motions.map(m => ({ name: m, tracks: doc.presets[m] || doc.presets[{ diam: 'idle', jalan: 'walk', lari: 'run', lompat: 'jump', pukul: 'punch', lambai: 'wave' }[m]] || [], jadi: true }))];
  const kini = () => semuaKlip()[klip] || null;
  const lama = k => k && k.tracks.length ? Math.max(...k.tracks.map(j => j.keys[j.keys.length - 1][0])) : (k && k.lama) || 1;

  // ---- dokumen, undo, simpan
  const potret = () => ({ doc, klip, t, pilihan });
  function ubah(baru, catat = true) {
    if (catat) { urung.push(potret()); ulang = []; if (urung.length > 200) urung.shift(); }
    doc = { ...doc, ...baru };
    berubah(); tampil();
  }
  function ubahKlip(f, catat) { const i = klip, k = f(doc.clips[i]); ubah({ clips: doc.clips.map((x, j) => j === i ? k : x) }, catat); }
  function berubah() { kotor = true; urutan++; pakai.simpanan('Belum tersimpan'); clearTimeout(tunda); if (!konflik) tunda = setTimeout(simpan, 800); }
  function langkah(dari, ke) {
    if (!dari.length || tarik) return;
    ke.push(potret()); ({ doc, klip, t, pilihan } = dari.pop()); kunci = null; bagian = [];
    berubah(); tampil();
  }
  const undo = () => langkah(urung, ulang), redo = () => langkah(ulang, urung);
  const bentukEngsel = d => JSON.stringify(d.targets);
  async function simpan() {
    clearTimeout(tunda);
    if (menyimpan) await menyimpan;
    if (!doc || !kotor || konflik) return !konflik;
    if (tarik) { tunda = setTimeout(simpan, 300); return false; }
    const d = doc, u = urutan;
    menyimpan = (async () => {
      pakai.simpanan('Menyimpan');
      try {
        // klip tanpa gerak belum punya baris di resep
        const r = await pakai.api('/api/rig', { name: d.name, version: versi, source: d.source, targets: d.targets, motions: d.motions, clips: d.clips.filter(k => k.tracks.length).map(({ name, tracks }) => ({ name, tracks })) });
        versi = r.version;
        if (u === urutan) { kotor = false; pakai.simpanan('Tersimpan'); } else tunda = setTimeout(simpan, 300);
        pakai.tersimpan(r);
        if (doc && doc.name === d.name && muatUrl !== bentukEngsel(d)) { muatUrl = bentukEngsel(d); await penampil.muat(`/file/${d.name}.glb?v=${Date.now()}`, true); }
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
  async function ambil(nama) { const { version, recipe, ...j } = await pakai.api('/api/rig?name=' + encodeURIComponent(nama)); return { version, d: { ...j, name: nama, source: recipe } }; }
  function pasang({ version, d }) {
    const nama = doc && kini() && kini().name;
    versi = version; doc = d; kotor = false; konflik = false; kunci = null; bagian = []; muatUrl = bentukEngsel(d); clearTimeout(tunda);
    klip = Math.max(0, semuaKlip().findIndex(k => k.name === nama)); if (!semuaKlip().length) klip = -1;
    if (pilihan && !sasaran(pilihan)) pilihan = null;
    t = Math.min(t, lama(kini())); pita(); pakai.simpanan('Tersimpan');
    penampil.atur(poseKini, gambarTuas); penampil.kaitkan(turun); tampil();
  }
  async function buka(nama) { const b = await ambil(nama); henti(); urung = []; ulang = []; doc = null; pilihan = null; klip = 0; t = 0; pasang(b); if (kini()) putar(); }
  async function muatUlang() {
    const b = await ambil(doc.name);
    urung.push(potret()); ulang = []; pasang(b);
    await penampil.muat(`/file/${doc.name}.glb?v=${Date.now()}`, true);
  }
  setInterval(async () => {
    if (!doc || document.hidden || menyimpan || konflik || tarik || !pakai.terlihat()) return;
    const nama = doc.name, v = versi;
    try {
      const k = await pakai.api('/api/version?name=' + encodeURIComponent(nama));
      if (k === versi || v !== versi || k === salahLuar || menyimpan || !doc || doc.name !== nama) return;
      if (kotor) return bentrok();
      try { await pakai.api('/api/asset?name=' + encodeURIComponent(nama)); await muatUlang(); } catch (e) { salahLuar = k; return pita('Resepnya diubah di luar editor, tapi belum bisa dibuat: ' + e.message, ['Tutup', () => pita()]); }
      pita('Aset ini baru diubah di luar editor.', ['Urungkan perubahan itu', () => { pita(); undo(); }], ['Tutup', () => pita()]);
    } catch { /* studio mati: coba lagi nanti */ }
  }, 1500);
  function bentrok() {
    konflik = true; clearTimeout(tunda); pakai.simpanan('Menunggu pilihan');
    const jalankan = f => async () => { try { await f(); } catch (e) { pakai.kabar(e.message); } };
    pita('Aset ini diubah di luar editor sementara ada gerakan yang belum tersimpan.',
      ['Pakai punya saya', jalankan(async () => { versi = await pakai.api('/api/version?name=' + encodeURIComponent(doc.name)); konflik = false; pita(); berubah(); })],
      ['Pakai yang baru', jalankan(muatUlang)]);
  }
  function pita(teks, ...tombol) { const p = $('pita'); p.hidden = !teks; p.replaceChildren(el('span', { textContent: teks || '' }), ...tombol.map(([n, f]) => el('button', { className: 'btn', textContent: n, onclick: f }))); }

  // ---- kunci
  /// klip yang boleh diubah; gerakan jadi dan model tanpa animasi ditawari langkah pertamanya
  function bolehUbah() {
    const k = kini();
    if (!k) { klipBaru(); return true; }
    if (!k.jadi) return true;
    pita(`"${k.name}" gerakan bawaan.`, ['Ubah jadi milik saya', () => { pita(); milikku(); }], ['Buat gerakan baru', () => { pita(); klipBaru(); }]);
    return false;
  }
  function milikku() {
    const k = kini();
    ubah({ clips: [...doc.clips, { name: k.name, tracks: k.tracks.map(j => ({ ...j, line: null })) }], motions: doc.motions.filter(m => m !== k.name) });
    klip = doc.clips.length - 1; tampil();
  }
  const namaBebas = n => { const b = (n.trim().toLowerCase().replace(/[^a-z0-9_]+/g, '_').slice(0, 40)) || 'gerakan'; let h = b; for (let i = 2; semuaKlip().some(k => k.name === h); i++) h = `${b}_${i}`; return h; };
  function klipBaru(salinan) {
    // karakter mulai dengan tangan di samping badan, bukan terentang
    const diam = orang() ? doc.presets.idle.filter(j => !j.move && Math.abs(j.keys[0][1]) > 2).map(j => ({ ...j, line: null, ease: 'linear', keys: [[0, j.keys[0][1]], [1, j.keys[0][1]]] })) : [];
    ubah({ clips: [...doc.clips, salinan || { name: namaBebas('gerakan'), tracks: diam, lama: 1 }] });
    klip = doc.clips.length - 1; t = 0; henti(); tampil();
  }
  const dekat = (a, b) => Math.abs(a - b) < 0.012;
  function letak(j, w, v, D) {
    const keys = j.keys.filter(k => !dekat(k[0], w));
    keys.push([w, v]);
    // gerakan berulang: ujung awal dan akhir selalu sama
    if (tautan && (dekat(w, 0) || dekat(w, D))) for (const u of [0, D]) { const i = keys.findIndex(k => dekat(k[0], u)); if (i >= 0) keys[i] = [u, v]; else keys.push([u, v]); }
    return { ...j, keys: keys.sort((a, b) => a[0] - b[0]) };
  }
  /// beri nilai pada sumbu-sumbu satu sasaran di waktu sekarang
  function setel(k, nama, nilai) {
    const D = lama(k), w = bulat(t);
    let tracks = k.tracks;
    for (const [s, geser, v] of nilai) {
      const ada = tracks.find(j => j.target === nama && j.axis === s && j.move === geser);
      const x = bulat(v, geser ? 1000 : 10);
      if (!ada && !x) continue;
      const dasar = ada || { target: nama, axis: s, move: geser, ease: (tracks.find(j => j.target === nama) || { ease: 'inout' }).ease, line: null, keys: [[0, 0], [D, 0]] };
      const j = letak(dasar, w, x, D);
      tracks = ada ? tracks.map(y => y === ada ? j : y) : [...tracks, j];
    }
    return { ...k, tracks };
  }
  function tambahKunci() {
    if (!pilihan || !bolehUbah()) return;
    const { r, g } = nilaiSasaran(kini().tracks, pilihan, t), ada = kini().tracks.filter(j => j.target === pilihan);
    const s = ada.length ? ada.map(j => [j.axis, j.move, (j.move ? g : r)[j.axis]]) : [[sasaran(pilihan).axis, false, 0.1]];
    ubahKlip(k => setel(k, pilihan, s)); kunci = { target: pilihan, t: bulat(t) }; tampil();
  }
  function hapusKunci() {
    if (!kunci || !bolehUbah()) return;
    const D = lama(kini()), { target, t: w } = kunci;
    if (dekat(w, 0) || dekat(w, D)) return pakai.kabar('Kunci pertama dan terakhir menentukan lama gerakan, jadi tidak bisa dihapus.');
    ubahKlip(k => ({ ...k, tracks: k.tracks.map(j => j.target === target ? { ...j, keys: j.keys.filter(x => !dekat(x[0], w)) } : j) })); kunci = null; tampil();
  }
  const waktuKunci = (k, nama) => [...new Set(k.tracks.filter(j => j.target === nama).flatMap(j => j.keys.map(x => x[0])))].sort((a, b) => a - b).filter((x, i, l) => !i || !dekat(x, l[i - 1]));
  function aturLama(D) {
    D = Math.min(60, Math.max(0.1, bulat(D) || 1));
    const f = D / lama(kini());
    t = Math.min(D, t * f); kunci = null;
    ubahKlip(k => ({ ...k, lama: D, tracks: k.tracks.map(j => ({ ...j, keys: j.keys.map(([a, v]) => [bulat(a * f), v]) })) }));
  }
  const PASANGAN = [[/_l$/, '_r'], [/_r$/, '_l'], [/kiri/, 'kanan'], [/kanan/, 'kiri'], [/left/, 'right'], [/right/, 'left'], [/^(.*)ki$/, '$1ka'], [/^(.*)ka$/, '$1ki']];
  const seberang = n => { for (const [a, b] of PASANGAN) if (a.test(n)) { const m = n.replace(a, b); if (sasaran(m)) return m; } return null; };
  /// salin gerak ke sisi lain: sumbu y dan z dibalik, dan boleh terlambat setengah putaran
  function cerminkan(bergantian) {
    const lawan = seberang(pilihan), D = lama(kini());
    ubahKlip(k => ({ ...k, tracks: [...k.tracks.filter(j => j.target !== lawan), ...k.tracks.filter(j => j.target === pilihan).map(j => {
      const tanda = j.move ? (j.axis === 'x' ? -1 : 1) : (j.axis === 'x' ? 1 : -1);
      let keys = j.keys.map(([a, v]) => [a, bulat(v * tanda)]);
      if (bergantian) {
        const di = a => nilaiJalur({ ...j, keys }, a), w = [...new Set([0, D, ...keys.map(x => bulat((x[0] + D / 2) % D))])].sort((a, b) => a - b).filter((x, i, l) => !i || !dekat(x, l[i - 1]));
        keys = w.map(a => [a, bulat(di((a + D / 2) % D), j.move ? 1000 : 10)]);
      }
      return { ...j, target: lawan, line: (k.tracks.find(x => x.target === lawan && x.axis === j.axis && x.move === j.move) || { line: null }).line, keys };
    })] }));
  }
  /// pola siap pakai untuk bagian terpilih, di sumbu engselnya
  const POLA = {
    Ayun: D => [false, 'inout', [[0, -25], [D / 2, 25], [D, -25]]], Angguk: D => [false, 'inout', [[0, 0], [D / 4, 14], [D / 2, 0], [D * 3 / 4, 14], [D, 0]]],
    'Putar terus': D => [false, 'linear', [[0, 0], [D, 360]]], 'Buka dan tutup': D => [false, 'inout', [[0, 0], [D * 0.35, -95], [D * 0.65, -95], [D, 0]]],
    'Naik turun': D => [true, 'inout', [[0, 0], [D / 2, 0.06], [D, 0]]],
  };
  function pola(nama) {
    if (!bolehUbah()) return;
    const [geser, ease, keys] = POLA[nama](lama(kini())), axis = geser ? 'y' : sasaran(pilihan).axis;
    ubahKlip(k => { const ada = k.tracks.find(j => j.target === pilihan && j.axis === axis && j.move === geser), j = { target: pilihan, axis, move: geser, line: null, ...ada, ease, keys: keys.map(([a, v]) => [bulat(a), v]) }; return { ...k, tracks: ada ? k.tracks.map(x => x === ada ? j : x) : [...k.tracks, j] }; });
    putar();
  }

  // ---- engsel baru untuk bagian yang masih menyatu
  function jadikanEngsel() {
    const kotak = l => [0, 1, 2].map(i => [Math.min(...l.map(p => p.min[i])), Math.max(...l.map(p => p.max[i]))]), tengah = l => kotak(l).map(([a, c]) => (a + c) / 2);
    const inti = kotak(doc.parts.filter(p => bagian.includes(p.name)));
    // hiasan kecil yang menempel, misalnya mata di kepala, ikut bergerak
    const ikut = doc.parts.filter(p => !p.hinge && !bagian.includes(p.name) && tengah([p]).every((v, i) => { const l = (inti[i][1] - inti[i][0]) * 0.05; return v >= inti[i][0] - l && v <= inti[i][1] + l; }) && p.max.every((v, i) => v - p.min[i] < (inti[i][1] - inti[i][0]) * 1.1)).map(p => p.name);
    if (ikut.length) { pakai.kabar(`${ikut.join(', ')} ikut bergerak`); bagian = [...bagian, ...ikut]; }
    const b = doc.parts.filter(p => bagian.includes(p.name)), sisa = doc.parts.filter(p => !bagian.includes(p.name)), k = inti, m = tengah(sisa.length ? sisa : b), at = tengah(b), ukuran = k.map(([a, c]) => c - a);
    // anggota badan yang panjang berputar di pangkalnya; yang gempal di sisi yang menghadap badan
    const urut = [0, 1, 2].sort((a, c) => ukuran[c] - ukuran[a]), tebal = Math.max(...ukuran) || 1;
    const panjang = ukuran[urut[0]] > ukuran[urut[1]] * 1.6 ? urut[0] : [0, 1, 2].sort((a, c) => Math.abs(m[c] - at[c]) - Math.abs(m[a] - at[a]))[0], [lo, hi] = k[panjang];
    at[panjang] = panjang === 1 && ukuran[1] >= tebal * 0.99 ? (lo >= m[1] ? lo : hi) : Math.abs(lo - m[panjang]) < Math.abs(hi - m[panjang]) ? lo : hi;
    let nama = bagian[0].toLowerCase().replace(/[^a-z0-9_]+/g, '_') + '_engsel';
    for (let i = 2, d = nama; sasaran(nama); i++) nama = `${d}_${i}`;
    ubah({ targets: [...doc.targets, { name: nama, label: nama, at: at.map(v => bulat(v)), axis: panjang === 0 ? 'z' : 'x', parent: null, parts: [...bagian] }], parts: doc.parts.map(p => bagian.includes(p.name) ? { ...p, hinge: nama } : p) });
    pilihan = nama; bagian = []; tampil(); simpan();
  }
  const ubahEngsel = b => ubah({ targets: doc.targets.map(s => s.name === pilihan ? { ...s, ...b } : s) });

  // ---- pose dan pemutaran
  function poseKini(simpul) {
    const k = doc && kini(), n = k && dariSimpul(simpul);
    if (!n || !k.tracks.some(j => j.target === n)) return null;
    const { r, g } = nilaiSasaran(k.tracks, n, t);
    return { q: sudutQ(r), t: [g.x, g.y, g.z] };
  }
  function putar() {
    if (!kini()) return;
    henti(); let dulu = performance.now();
    const tik = s => { if (!doc) return; const D = lama(kini()); t = (t + (s - dulu) / 1000) % D; dulu = s; jarum(); main = requestAnimationFrame(tik); };
    main = requestAnimationFrame(tik); tombolPutar();
  }
  function henti() { cancelAnimationFrame(main); if (main) { main = 0; t = bulat(t); if (doc) { tombolPutar(); panel(); } } }
  const keWaktu = w => { henti(); t = bulat(Math.min(lama(kini()), Math.max(0, w))); jarum(); panel(); };

  // ---- tuas di atas model
  const kaliM = (m, [x, y, z]) => [m[0] * x + m[4] * y + m[8] * z, m[1] * x + m[5] * y + m[9] * z, m[2] * x + m[6] * y + m[10] * z];
  const silang = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], satuan = a => { const l = Math.hypot(...a); return a.map(v => v / l); };
  const putarV = (q, v) => { const r = kaliQ(kaliQ(q, [...v, 0]), [-q[0], -q[1], -q[2], q[3]]); return r.slice(0, 3); };
  function tuas() {
    const s = pilihan && !main && penampil.siap() && penampil.simpul(keSimpul(pilihan));
    if (!s || !kini()) return null;
    const pusat = [s.m[12], s.m[13], s.m[14]], { r } = nilaiSasaran(kini().tracks, pilihan, t), { jari, jauh } = penampil.ukuran(), R = jari * 0.3 * jauh;
    const qz = sumbuQ('z', r.z), arah = { z: [0, 0, 1], y: putarV(qz, [0, 1, 0]), x: putarV(kaliQ(qz, sumbuQ('y', r.y)), [1, 0, 0]) };
    const o = [];
    for (const n of SB) {
      if (alat === 'putar') {
        const a = satuan(kaliM(s.induk, arah[n])), u = satuan(silang(a, Math.abs(a[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0])), v = silang(a, u);
        const di = w => penampil.layar(pusat.map((p, i) => p + R * (u[i] * Math.cos(w) + v[i] * Math.sin(w))));
        o.push({ n, di, titik: Array.from({ length: 65 }, (_, i) => di(i / 64 * Math.PI * 2)) });
      } else {
        const a = satuan(kaliM(s.induk, [n === 'x', n === 'y', n === 'z'].map(Number))), di = w => penampil.layar(pusat.map((p, i) => p + a[i] * w));
        o.push({ n, di, R, titik: [di(0), di(R * 1.1)] });
      }
    }
    return { pusat: penampil.layar(pusat), garis: o };
  }
  function kenaTuas(x, y) {
    const g = tuas(); let baik = null;
    if (g) for (const l of g.garis) for (let i = 1; i < l.titik.length; i++) {
      const [a, b] = [l.titik[i - 1], l.titik[i]], dx = b[0] - a[0], dy = b[1] - a[1], u = Math.min(1, Math.max(0, ((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy || 1)));
      const j = Math.hypot(x - a[0] - u * dx, y - a[1] - u * dy) + (a[2] > g.pusat[2] ? 2 : 0);
      if (j < 11 && (!baik || j < baik.j)) baik = { j, l, w: alat === 'putar' ? (i - 1 + u) / 64 * Math.PI * 2 : u * l.R * 1.1 };
    }
    return baik;
  }
  let arahTikus = null;
  function gambarTuas() {
    const k = $('tuas'), r = devicePixelRatio || 1, w = k.clientWidth, h = k.clientHeight;
    if (!w) return;
    if (k.width !== Math.round(w * r) || k.height !== Math.round(h * r)) { k.width = Math.round(w * r); k.height = Math.round(h * r); }
    const x = k.getContext('2d');
    x.setTransform(r, 0, 0, r, 0, 0); x.clearRect(0, 0, w, h);
    if (!doc) return;
    for (const p of doc.parts.filter(p => bagian.includes(p.name))) {
      const s = i => penampil.layar([i & 1 ? p.max[0] : p.min[0], i & 2 ? p.max[1] : p.min[1], i & 4 ? p.max[2] : p.min[2]]);
      x.strokeStyle = '#f2a33c'; x.lineWidth = 1.5; x.beginPath();
      for (let i = 0; i < 8; i++) for (const b of [1, 2, 4]) if (!(i & b)) { const [a, c] = [s(i), s(i | b)]; x.moveTo(a[0], a[1]); x.lineTo(c[0], c[1]); }
      x.stroke();
    }
    const g = tuas(); if (!g) return;
    const aktif = tarik ? tarik.n : arahTikus;
    for (const l of g.garis) {
      for (const depan of [false, true]) {
        x.strokeStyle = WARNA[l.n]; x.lineWidth = l.n === aktif ? 5 : 3; x.globalAlpha = tarik && l.n !== aktif ? 0.15 : depan ? 1 : 0.25; x.beginPath();
        for (let i = 1; i < l.titik.length; i++) { const [a, b] = [l.titik[i - 1], l.titik[i]]; if ((alat === 'geser') === depan || (a[2] <= g.pusat[2]) === depan) { if (alat === 'geser' && !depan) continue; x.moveTo(a[0], a[1]); x.lineTo(b[0], b[1]); } }
        x.stroke();
      }
      if (alat === 'geser') { const b = l.titik[1]; x.fillStyle = WARNA[l.n]; x.beginPath(); x.arc(b[0], b[1], 6, 0, 7); x.fill(); }
    }
    x.globalAlpha = 1; x.fillStyle = '#fff'; x.strokeStyle = '#000'; x.lineWidth = 1; x.beginPath(); x.arc(g.pusat[0], g.pusat[1], 3.5, 0, 7); x.fill(); x.stroke();
    if (tarik) { x.font = '600 13px "Segoe UI", sans-serif'; x.lineWidth = 3; x.strokeStyle = '#000a'; const s = alat === 'putar' ? `${bulat(tarik.nilai, 10)}°` : `${bulat(tarik.nilai, 1000)} m`; x.strokeText(s, tarik.x + 16, tarik.y - 12); x.fillText(s, tarik.x + 16, tarik.y - 12); }
  }
  const gl = $('gl'), tempat = e => { const r = gl.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
  /// true berarti penunjuk dipakai editor, bukan untuk memutar pandangan
  function turun(e) {
    if (!doc || !pakai.terlihat() || e.button) return false;
    const [x, y] = tempat(e), k = kenaTuas(x, y);
    if (k && bolehUbah()) {
      const n = k.l.n, { r, g } = nilaiSasaran(kini().tracks, pilihan, t), e0 = alat === 'putar' ? 0.02 : k.l.R * 0.02, a = k.l.di(k.w - e0), b = k.l.di(k.w + e0);
      tarik = { n, x, y, x0: x, y0: y, v: [(b[0] - a[0]) / (2 * e0), (b[1] - a[1]) / (2 * e0)], awal: (alat === 'putar' ? r : g)[n], nilai: (alat === 'putar' ? r : g)[n], sebelum: potret() };
      gl.setPointerCapture(e.pointerId); return true;
    }
    if (k) return true;
    klikAwal = { x, y };
    return false;
  }
  let klikAwal = null;
  gl.addEventListener('pointermove', e => {
    if (!doc || !pakai.terlihat()) return;
    const [x, y] = tempat(e);
    if (!tarik) { const k = e.buttons ? null : kenaTuas(x, y); arahTikus = k ? k.l.n : null; gl.style.cursor = k ? 'pointer' : ''; return; }
    const l = Math.max(400, tarik.v[0] ** 2 + tarik.v[1] ** 2), d = ((x - tarik.x0) * tarik.v[0] + (y - tarik.y0) * tarik.v[1]) / l;
    let v = tarik.awal + (alat === 'putar' ? d * 180 / Math.PI : d);
    if (e.shiftKey) { const s = alat === 'putar' ? 15 : 0.05; v = Math.round(v / s) * s; }
    Object.assign(tarik, { nilai: v, x, y });
    const i = klip, kl = setel(tarik.sebelum.doc.clips[i], pilihan, [[tarik.n, alat === 'geser', v]]);
    doc = { ...tarik.sebelum.doc, clips: tarik.sebelum.doc.clips.map((c, j) => j === i ? kl : c) };
    angkaPanel();
  });
  const lepas = e => {
    if (tarik) {
      const s = tarik; tarik = null;
      if (doc !== s.sebelum.doc) { urung.push(s.sebelum); ulang = []; kunci = { target: pilihan, t: bulat(t) }; berubah(); }
      klikAwal = null; return tampil();
    }
    if (!klikAwal || !doc || !pakai.terlihat()) return;
    const [x, y] = tempat(e), a = klikAwal; klikAwal = null;
    if (Math.hypot(x - a.x, y - a.y) > 4) return;
    const k = penampil.kena(x, y);
    if (!k) { pilihan = null; bagian = []; return tampil(); }
    const n = dariSimpul(k.nama);
    if (sasaran(n)) { pilihan = n; bagian = []; } else {
      // bagian yang belum bisa bergerak: kotak terkecil yang memuat titik yang diklik
      const isi = p => (p.max[0] - p.min[0]) * (p.max[1] - p.min[1]) * (p.max[2] - p.min[2]), di = doc.parts.filter(p => !p.hinge && k.titik.every((v, i) => v >= p.min[i] - 0.004 && v <= p.max[i] + 0.004)).sort((a, b) => isi(a) - isi(b))[0];
      pilihan = null;
      if (di) bagian = e.shiftKey ? (bagian.includes(di.name) ? bagian.filter(x => x !== di.name) : [...bagian, di.name]) : [di.name]; else if (!e.shiftKey) bagian = [];
    }
    henti(); tampil();
  };
  gl.addEventListener('pointerup', lepas); gl.addEventListener('pointercancel', () => { if (tarik) { ({ doc } = tarik.sebelum); tarik = null; tampil(); } klikAwal = null; });

  // ---- tampilan
  function tampil() { if (!doc) return; penampil.sorot(pilihan && keSimpul(pilihan)); garis(); panel(); alatan(); }
  function alatan() {
    const geser = pilihan && (!orang() || pilihan === 'hips');
    if (!geser && alat === 'geser') alat = 'putar';
    const b = (id, i, tip, mati) => tombolIkon(i, tip, () => { alat = id; tampil(); }, { tekan: alat === id, disabled: !!mati });
    $('alat3d').replaceChildren(b('putar', 'rotasi', 'Putar (R)\nTarik salah satu cincin. Shift mengunci tiap 15 derajat'), b('geser', 'geser', orang() ? 'Geser (G)\nUntuk karakter, hanya pinggul yang bisa digeser' : 'Geser (G)\nTarik salah satu panah', !geser));
  }
  const tombolPutar = () => { const b = $('putar3d'); if (b) { b.replaceChildren(ikon(main ? 'jeda' : 'putar')); b.setAttribute('aria-label', main ? 'Jeda' : 'Putar'); } };
  function jarum() {
    const k = kini(); if (!k) return;
    const D = lama(k), j = $('garis').querySelector('.jarum'), p = $('garis').querySelector('.penggaris');
    if (j && p) j.style.left = p.offsetLeft + p.offsetWidth * Math.min(1, t / D) + 'px';
    const d = $('garis').querySelector('.detik'); if (d) d.textContent = `${t.toFixed(2)} dtk`;
  }
  function garis() {
    const k = kini(), l = semuaKlip(), D = lama(k), gulir = ($('garis').querySelector('.lajur') || {}).scrollTop || 0;
    const waktuDi = (e, j) => { const r = j.getBoundingClientRect(); return Math.round(Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)) * D * 20) / 20; };
    const gosok = j => { j.onpointerdown = e => { if (e.target !== j) return; j.setPointerCapture(e.pointerId); keWaktu(waktuDi(e, j)); j.onpointermove = e => keWaktu(waktuDi(e, j)); }; j.onpointerup = j.onpointercancel = () => { j.onpointermove = null; }; };
    const atas = el('div', { className: 'atas' }, el('button', { id: 'putar3d', className: 'ik besar', disabled: !k, onclick: () => main ? henti() : putar() }),
      el('div', { className: 'klip', role: 'group', ariaLabel: 'Gerakan' }, ...l.map((x, i) => el('button', { className: 'pil', tekan: i === klip, onclick: () => { klip = i; t = 0; kunci = null; pita(); tampil(); putar(); } }, x.name, x.jadi ? el('small', { textContent: 'bawaan' }) : null)), tombolIkon('tambah', 'Gerakan baru', () => klipBaru())),
      k && el('div', { className: 'kanan3' }, el('span', { className: 'detik' }), el('label', {}, 'Lama ', el('input', { type: 'number', min: 0.1, max: 60, step: 0.1, value: bulat(D), disabled: !!k.jadi, label: 'Lama gerakan dalam detik', onchange: e => aturLama(Number(e.target.value)) }), ' dtk'),
        tombolIkon('ulang', 'Berulang mulus\nPose awal dan akhir selalu dibuat sama', () => { tautan = !tautan; garis(); }, { tekan: tautan }), tombolIkon('kunci', 'Simpan pose ini sebagai kunci (K)', tambahKunci, { disabled: !pilihan || !!k.jadi }), tombolIkon('buang', 'Hapus kunci terpilih (Delete)', hapusKunci, { disabled: !kunci || !!k.jadi })));
    const isi = [atas];
    if (k) {
      const nama = doc.targets.filter(s => s.name === pilihan || k.tracks.some(j => j.target === s.name)), langkah = [0.05, 0.1, 0.25, 0.5, 1, 2, 5, 10].find(x => D / x <= 12) || 15;
      const pg = el('div', { className: 'jalur3 penggaris' }, ...Array.from({ length: Math.floor(D / langkah + 1e-6) + 1 }, (_, i) => { const s = el('span', { textContent: bulat(i * langkah, 100) }); s.style.left = i * langkah / D * 100 + '%'; return s; }));
      gosok(pg);
      const baris = nama.map(s => {
        const j = el('div', { className: 'jalur3' }); gosok(j);
        for (const w of waktuKunci(k, s.name)) {
          const b = el('button', { className: 'kunci3' + (kunci && kunci.target === s.name && dekat(kunci.t, w) ? ' on' : ''), label: `Kunci ${s.label} di ${w} detik` });
          b.style.left = w / D * 100 + '%';
          b.onpointerdown = e => {
            e.stopPropagation(); pilihan = s.name; bagian = []; kunci = { target: s.name, t: w }; const sebelum = potret(), ujung = dekat(w, 0) || dekat(w, D); keWaktu(w);
            let ke = w; b.setPointerCapture(e.pointerId);
            b.onpointermove = e => { if (ujung || k.jadi) return; ke = Math.min(bulat(D - 0.05), Math.max(0.05, waktuDi(e, j))); b.style.left = ke / D * 100 + '%'; t = ke; jarum(); };
            b.onpointerup = () => {
              if (ke !== w && !k.tracks.some(x => x.target === s.name && x.keys.some(y => dekat(y[0], ke) && !dekat(y[0], w)))) {
                urung.push(sebelum); ulang = []; kunci = { target: s.name, t: ke };
                ubahKlip(c => ({ ...c, tracks: c.tracks.map(x => x.target === s.name ? { ...x, keys: x.keys.map(y => dekat(y[0], w) ? [ke, y[1]] : y).sort((a, b) => a[0] - b[0]) } : x) }), false);
              } else tampil();
            };
          };
          j.append(b);
        }
        return el('div', { className: 'baris3' + (s.name === pilihan ? ' on' : '') }, el('button', { textContent: s.label, onclick: () => { pilihan = s.name; bagian = []; tampil(); } }), j);
      });
      isi.push(el('div', { className: 'lajur' }, el('div', { className: 'baris3' }, el('span'), pg), ...baris, el('div', { className: 'jarum' })));
    } else isi.push(el('p', { className: 'kosong3', textContent: 'Belum ada gerakan. Klik bagian model, lalu putar. Gerakan pertama dibuat otomatis.' }));
    $('garis').replaceChildren(...isi);
    const j = $('garis').querySelector('.lajur'); if (j) j.scrollTop = gulir;
    tombolPutar(); jarum();
  }
  function angkaPanel() {
    const k = kini(); if (!k || !pilihan) return;
    const v = nilaiSasaran(k.tracks, pilihan, t);
    $('panelRangka').querySelectorAll('[data-sb]').forEach(i => { if (i !== document.activeElement || tarik) i.value = bulat(v[i.dataset.jenis][i.dataset.sb], i.dataset.jenis === 'r' ? 10 : 1000); });
  }
  function panel() {
    if (!doc) return;
    const p = $('panelRangka'), k = kini(), o = [];
    if (p.contains(document.activeElement) && document.activeElement.matches('input[type=range]') && p.dataset.untuk === String(pilihan)) return angkaPanel();
    p.dataset.untuk = String(pilihan);
    if (pilihan) {
      const s = sasaran(pilihan), ubahNilai = (sb, g, v, catat) => { if (Number.isFinite(v) && bolehUbah()) ubahKlip(c => setel(c, pilihan, [[sb, g, v]]), catat); else panel(); };
      const baris = (jenis, sb, batas, langkah) => {
        let mulai = true;
        const d = { sb, jenis }, r = el('input', { type: 'range', min: -batas, max: batas, step: langkah, data: d, label: `${jenis === 'r' ? 'Putar' : 'Geser'} ${sb}`, oninput: () => { henti(); ubahNilai(sb, jenis === 'g', Number(r.value), mulai); mulai = false; }, onchange: () => { mulai = true; r.blur(); tampil(); } });
        const n = el('input', { type: 'number', step: langkah, data: d, label: `Nilai ${jenis === 'r' ? 'putar' : 'geser'} ${sb}`, onchange: () => { henti(); ubahNilai(sb, jenis === 'g', Number(n.value), true); } });
        const t = el('b'); t.style.background = WARNA[sb];
        return [el('label', {}, t, `${jenis === 'r' ? 'Putar' : 'Geser'} ${sb.toUpperCase()}`), r, n];
      };
      const milik = k ? k.tracks.filter(j => j.target === pilihan) : [], lawan = seberang(pilihan);
      o.push(el('section', {}, el('h2', { textContent: s.label }), el('div', { className: 'sumbu' }, ...SB.flatMap(x => baris('r', x, 180, 1)), ...(!orang() || pilihan === 'hips' ? SB.flatMap(x => baris('g', x, orang() ? 0.5 : 1, 0.01)) : [])),
        milik.length && !k.jadi ? el('div', { className: 'baris' }, el('label', { htmlFor: 'kurva3' }, 'Rasa gerak'), (() => { const q = el('select', { id: 'kurva3', onchange: () => ubahKlip(c => ({ ...c, tracks: c.tracks.map(j => j.target === pilihan ? { ...j, ease: q.value } : j) })) }, ...[['inout', 'Halus'], ['linear', 'Rata'], ['in', 'Makin cepat'], ['out', 'Makin pelan'], ['snap', 'Menghentak']].map(([v, n]) => el('option', { value: v, textContent: n }))); q.value = milik[0].ease; return q; })()) : null,
        milik.length && !k.jadi ? el('div', { className: 'deret' }, lawan ? el('button', { className: 'btn', textContent: 'Salin ke seberang', onclick: () => cerminkan(false) }) : null, lawan ? el('button', { className: 'btn', textContent: 'Seberang, bergantian', onclick: () => cerminkan(true) }) : null, el('button', { className: 'btn', textContent: 'Hapus geraknya', onclick: () => { kunci = null; ubahKlip(c => ({ ...c, tracks: c.tracks.filter(j => j.target !== pilihan) })); } })) : null));
      if (!k || !k.jadi) o.push(el('section', {}, el('h2', { textContent: 'Gerak cepat' }), el('div', { className: 'deret' }, ...Object.keys(POLA).filter(n => !(orang() && (n === 'Putar terus' || n === 'Buka dan tutup' || (n === 'Naik turun' && pilihan !== 'hips')))).map(n => el('button', { className: 'btn', textContent: n, onclick: () => pola(n) })))));
      if (!orang()) {
        const ps = doc.parts.filter(x => s.parts.includes(x.name));
        o.push(el('section', {}, el('h2', { textContent: 'Titik putar' }), el('p', { textContent: 'Bagian: ' + (s.parts.join(', ') || 'tidak ada') }), el('div', { className: 'baris' }, 'Letak', el('div', { className: 'tiga' }, ...SB.map((x, i) => el('input', { type: 'number', step: 0.05, value: bulat(s.at[i]), label: `Titik putar ${x}`, onchange: e => { const v = Number(e.target.value); if (Number.isFinite(v)) ubahEngsel({ at: s.at.map((y, j) => j === i ? v : y) }); } })))),
          ps.length ? el('div', { className: 'deret' }, ...[['Atas', 1], ['Tengah', 0.5], ['Bawah', 0]].map(([n, f]) => el('button', { className: 'btn', textContent: n, onclick: () => { const lo = Math.min(...ps.map(x => x.min[1])), hi = Math.max(...ps.map(x => x.max[1])); ubahEngsel({ at: [s.at[0], bulat(lo + (hi - lo) * f), s.at[2]] }); } }))) : null));
      }
    } else if (bagian.length) {
      o.push(el('section', {}, el('h2', { textContent: bagian.join(', ') }), el('p', { textContent: 'Bagian ini masih menyatu dengan badan. Beri titik putar supaya bisa digerakkan. Shift+klik untuk memilih beberapa bagian sekaligus.' }), el('div', { className: 'deret' }, el('button', { className: 'btn utama', textContent: 'Jadikan bisa digerakkan', onclick: jadikanEngsel }))));
    } else o.push(el('section', {}, el('h2', { textContent: 'Animasi' }), el('p', { textContent: orang() ? 'Klik bagian tubuh, lalu tarik cincinnya. Posenya tersimpan di waktu yang sedang ditunjuk timeline.' : 'Klik bagian model, lalu tarik cincinnya. Posenya tersimpan di waktu yang sedang ditunjuk timeline.' })));
    if (k && !k.jadi) o.push(el('section', {}, el('h2', { textContent: 'Gerakan' }), el('div', { className: 'baris' }, el('label', { htmlFor: 'namaKlip' }, 'Nama'), el('input', { id: 'namaKlip', value: k.name, maxLength: 40, onchange: e => { const n = e.target.value === k.name ? k.name : namaBebas(e.target.value); ubahKlip(c => ({ ...c, name: n })); } })),
      el('div', { className: 'deret' }, el('button', { className: 'btn', textContent: 'Gandakan', onclick: () => klipBaru({ ...k, name: namaBebas(k.name), tracks: k.tracks.map(j => ({ ...j, line: null })) }) }), el('button', { className: 'btn', textContent: 'Hapus gerakan', onclick: () => { henti(); const i = klip; kunci = null; ubah({ clips: doc.clips.filter((_, j) => j !== i) }); klip = Math.min(klip, semuaKlip().length - 1); t = 0; tampil(); } }))));
    else if (k) o.push(el('section', {}, el('h2', { textContent: 'Gerakan' }), el('p', { textContent: `"${k.name}" gerakan bawaan. Ubah jadi milik Anda untuk memolesnya.` }), el('div', { className: 'deret' }, el('button', { className: 'btn utama', textContent: 'Ubah jadi milik saya', onclick: milikku }))));
    p.replaceChildren(...o);
    angkaPanel();
  }

  addEventListener('keydown', e => {
    if (!doc || !pakai.terlihat() || document.querySelector('dialog[open]') || e.target.closest('input:not([type=range]),textarea,select')) return;
    const k = e.key.toLowerCase(), D = lama(kini());
    if (e.ctrlKey || e.metaKey) {
      if (k === 'z') e.shiftKey ? redo() : undo(); else if (k === 'y') redo(); else if (k === 's') simpan();
      else if (k === 'c' && kini()) { papan = doc.targets.map(s => [s.name, nilaiSasaran(kini().tracks, s.name, t)]); pakai.kabar('Pose disalin'); }
      else if (k === 'v' && papan) { if (bolehUbah()) ubahKlip(c => papan.reduce((a, [n, v]) => sasaran(n) ? setel(a, n, [...SB.map(s => [s, false, v.r[s]]), ...(!orang() || n === 'hips' ? SB.map(s => [s, true, v.g[s]]) : [])]) : a, c)); }
      else return;
    } else if (k === ' ' && !e.target.closest('button')) main ? henti() : putar();
    else if (k === 'r') { alat = 'putar'; tampil(); } else if (k === 'g') { alat = 'geser'; tampil(); } else if (k === 'k') tambahKunci();
    else if (k === 'delete' || k === 'backspace') hapusKunci(); else if (k === 'escape') { pilihan = null; bagian = []; tampil(); }
    else if (k === 'arrowleft' || k === 'arrowright') keWaktu(t + (k === 'arrowleft' ? -0.05 : 0.05));
    else if ((k === ',' || k === '.') && kini()) { const w = [...new Set(kini().tracks.flatMap(j => j.keys.map(x => x[0])))].sort((a, b) => a - b), n = k === '.' ? w.find(x => x > t + 0.012) : w.reverse().find(x => x < t - 0.012); keWaktu(n ?? (k === '.' ? 0 : D)); }
    else return;
    e.preventDefault();
  });
  addEventListener('beforeunload', e => { if (kotor) e.preventDefault(); });
  new ResizeObserver(() => { if (doc) jarum(); }).observe($('garis'));

  return {
    buka, muatUlang, undo, redo, simpan, henti,
    nama: () => doc && doc.name,
    tutup() { if (!doc) return; henti(); pita(); clearTimeout(tunda); doc = null; kotor = false; konflik = false; tarik = null; penampil.atur(null, null); penampil.kaitkan(null); penampil.sorot(null); $('garis').replaceChildren(); $('panelRangka').replaceChildren(); $('alat3d').replaceChildren(); const k = $('tuas'); k.width = k.width; },
    /// selisih terbesar antara pose editor dan klip di file GLB, untuk uji
    beda(nama, waktu) {
      const i = semuaKlip().findIndex(k => k.name === nama), simpan = [klip, t]; let b = 0;
      for (const w of waktu) { klip = i; t = w; const a = penampil.poseLuar(), f = penampil.poseFile(penampil.klip().indexOf(nama), w); a.forEach(([, m], j) => m.forEach((v, n) => { b = Math.max(b, Math.abs(v - f[j][1][n])); })); }
      [klip, t] = simpan; return b;
    },
  };
}
