'use strict';
// Pilihan pintar, ubah bentuk dengan pegangan, dan ukuran kanvas. Hitungannya ada di pilihan.js; di sini
// hanya keadaan, penunjuk, dan gambar penandanya. `ed` adalah pintu ke keadaan editor di lukis.js.

const CARA_PILIH = [
  ['kotak', 'pilih', 'Kotak (M)\nTarik untuk memilih daerah persegi.'],
  ['laso', 'laso', 'Laso bebas (Q)\nGambar garis mengelilingi bagian yang mau dipilih.'],
  ['tongkat', 'tongkat', 'Warna mirip (W)\nKlik satu warna; yang mirip ikut terpilih.'],
  ['objek', 'objek', 'Pilih objek (F)\nSatu klik memilih seluruh benda, termasuk bagian dalamnya.'],
];
const TAMBAH_KURANG = 'Shift menambah, Alt mengurangi.';
const JANGKAR = ['kiri atas', 'atas', 'kanan atas', 'kiri', 'tengah', 'kanan', 'kiri bawah', 'bawah', 'kanan bawah'];
/// arah delapan pegangan: kiri atas, atas, ... searah jarum jam
const ARAH_PEGANGAN = [[-1, -1], [0, -1], [1, -1], [1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0]];

function RuangKanvas(ed) {
  const $ = id => document.getElementById(id), buat = el, kanvas = ed.kanvas;
  const lapisan = buat('canvas', { id: 'semut' }), sx = lapisan.getContext('2d');
  lapisan.setAttribute('aria-hidden', 'true'); kanvas.after(lapisan);
  let cara = 'kotak', toleransi = 5, sambung = true, lintas = false, rentang = 'ini', papan = null;
  let bingkai = null, jangkar = 4, pinggir = 0, tawaran = true, ditawarkan = null, perlu = false, sibuk = false;
  let jalur = null, fase = 0, detak = 0, dekat = null;
  const W = () => ed.doc.width, H = () => ed.doc.height;
  const diam = matchMedia('(prefers-reduced-motion: reduce)');

  // ---- frame yang dikerjakan: frame ini, semua, atau satu animasi
  function daftarFrame() {
    const n = ed.doc.ms.length;
    if (rentang === 'semua') return Array.from({ length: n }, (_, i) => i);
    const t = rentang !== 'ini' && ed.doc.tags.find(t => 'tag:' + t.name === rentang);
    return t ? Array.from({ length: t.to - t.from + 1 }, (_, i) => t.from + i) : [ed.f];
  }
  /// [frame, nomor cel] tanpa cel yang sama dua kali; frame yang tampil selalu pertama
  function celKerja() {
    const o = new Map(), l = daftarFrame();
    for (const fr of l.includes(ed.f) ? [ed.f, ...l] : l) { const ke = ed.frameCel(ed.layer(), fr); if (!o.has(ke)) o.set(ke, fr); }
    return [...o].map(([ke, fr]) => [fr, ke]);
  }
  const potret = () => ({ ...ed.potret(), pilih: ed.pilih, apung: ed.apung });
  function taruh(ganti) {
    const id = ed.layer().id;
    ed.doc = { ...ed.doc, layers: ed.doc.layers.map(l => l.id === id ? { ...l, cels: l.cels.map((c, i) => ganti.has(i) ? ganti.get(i) : c) } : l) };
  }
  const celKosongBaru = () => new Uint8Array(W() * H() * 4);
  function selesai(sebelum) { ed.catat(sebelum); ed.berubah(); ed.mini(daftarFrame()); ed.opsi(); }

  // ---- melayang: piksel asli disimpan sampai pilihan ganti, jadi berapa kali pun diubah tidak rusak
  function sah(a = ed.apung) {
    if (!a || a.pilih !== ed.pilih || a.lapis !== ed.layer().id) return false;
    const k = celKerja(), c = ed.layer().cels;
    return k.length === a.bagian.length && k.every(([, ke], i) => a.bagian[i].ke === ke && c[ke] === a.bagian[i].hasil);
  }
  function angkat() {
    if (sah()) return ed.apung;
    const p = ed.pilih, cels = ed.layer().cels, bagian = celKerja().map(([fr, ke]) => {
      const asal = cels[ke], dasar = asal ? asal.slice() : celKosongBaru(), data = new Uint8Array(p.w * p.h * 4), t = topengDi(p, fr);
      const dari = piksel32(dasar), tuju = piksel32(data);
      for (let y = 0; y < p.h; y++) for (let x = 0; x < p.w; x++) {
        const X = p.x + x, Y = p.y + y, j = y * p.w + x;
        if (X < 0 || Y < 0 || X >= W() || Y >= H() || (t && !t[j])) continue;
        tuju[j] = dari[Y * W() + X]; dari[Y * W() + X] = 0;
      }
      return { fr, ke, dasar, data, topeng: t, hasil: asal };
    });
    ed.apung = { pilih: p, lapis: ed.layer().id, w: p.w, h: p.h, perFrame: !!p.frame, bagian, t: { derajat: 0, skala: [1, 1], pusat: [p.w / 2, p.h / 2], ke: [p.x + p.w / 2, p.y + p.h / 2] } };
    return ed.apung;
  }
  /// gambar ulang isi yang melayang dari piksel aslinya. `cepat`: hanya frame yang tampil
  function terapkan(t, cepat) {
    if (cepat) return terapkanCepat(t);
    const a = ed.apung, batas = [0, 0, W(), H()], ganti = new Map();
    const hasil = a.bagian.map(b => {
      const r = terapkanUbah(b.data, b.topeng, a.w, a.h, t, batas), cel = b.dasar.slice();
      cap(cel, r, W());
      ganti.set(b.ke, cel);
      return { r, cel };
    });
    taruh(ganti);
    const { r } = hasil[0];
    const pilih = { x: r.x, y: r.y, w: r.w, h: r.h, topeng: r.topeng };
    if (a.perFrame) pilih.frame = Object.assign([], ...hasil.map((h, i) => ({ [a.bagian[i].fr]: h.r.topeng || new Uint8Array(r.w * r.h).fill(1) })));
    ed.pilih = pilih;
    ed.apung = { ...a, pilih, t, bagian: a.bagian.map((b, i) => ({ ...b, hasil: hasil[i].cel })) };
  }
  function cap(cel, r, lebar) {
    const ke = piksel32(cel), dari = piksel32(r.data);
    for (let y = 0; y < r.h; y++) for (let x = 0, j = y * r.w, i = (r.y + y) * lebar + r.x; x < r.w; x++, i++, j++) if (dari[j] > 0xffffff) ke[i] = dari[j];
  }
  /// Selagi ditarik hanya frame yang tampil, dan hanya kotak yang berubah, yang dihitung ulang
  function terapkanCepat(t) {
    const a = ed.apung, b = a.bagian[0], g = ed.goresan, w = W(), kasar = a.w * a.h * Math.abs(t.skala[0] * t.skala[1]) > 24000;
    const r = terapkanUbah(b.data, b.topeng, a.w, a.h, t, [0, 0, w, H()], kasar), lama = g.kotakLama || ed.pilih;
    if (!g.cel) {
      g.cel = b.hasil ? b.hasil.slice() : b.dasar.slice();
      ed.tetapSama(() => taruh(new Map([[b.ke, g.cel]])));
    }
    const x0 = Math.max(0, lama.x), x1 = Math.min(w, lama.x + lama.w);
    for (let y = Math.max(0, lama.y); y < Math.min(H(), lama.y + lama.h); y++) g.cel.set(b.dasar.subarray((y * w + x0) * 4, (y * w + x1) * 4), (y * w + x0) * 4);
    cap(g.cel, r, w);
    ed.rata(ed.f, [Math.min(x0, r.x), Math.min(Math.max(0, lama.y), r.y), Math.max(x1, r.x + r.w), Math.max(lama.y + lama.h, r.y + r.h)]);
    g.kotakLama = ed.pilih = { x: r.x, y: r.y, w: r.w, h: r.h, topeng: r.topeng };
    ed.apung = { ...a, pilih: ed.pilih, t, bagian: a.bagian.map((q, i) => i ? q : { ...q, hasil: g.cel }) };
  }
  /// satu perubahan bentuk sebagai satu langkah undo. Tanpa pilihan: seluruh layer
  function ubahBentuk(buatT) {
    if (!ed.bolehLukis() || !celKerja().some(([, ke]) => ed.layer().cels[ke])) return;
    const s = potret(), semula = ed.pilih;
    if (!ed.pilih) { ed.pilih = { x: 0, y: 0, w: W(), h: H(), topeng: null }; ed.apung = null; }
    const a = angkat();
    terapkan(buatT({ ...a.t, kotak: letakUbah(a.w, a.h, a.t) }));
    if (!semula) { ed.pilih = null; ed.apung = null; }
    selesai(s); if (semula) tawarkanApung();
  }
  const pindah = (dx, dy) => ubahBentuk(({ kotak, ...t }) => ({ ...t, ke: [t.ke[0] + dx, t.ke[1] + dy] }));
  const balik = tegak => ubahBentuk(({ kotak: k, ...t }) => ({
    ...t, derajat: (360 - t.derajat) % 360, skala: tegak ? [t.skala[0], -t.skala[1]] : [-t.skala[0], t.skala[1]],
    ke: tegak ? [t.ke[0], 2 * k.y + k.h - t.ke[1]] : [2 * k.x + k.w - t.ke[0], t.ke[1]],
  }));
  const putarKe = d => ubahBentuk(({ kotak, ...t }) => ({ ...t, derajat: ((d(t.derajat) % 360) + 360) % 360 }));
  const skalaKe = k => ubahBentuk(({ kotak, ...t }) => ({ ...t, skala: t.skala.map(v => (v < 0 ? -1 : 1) * k) }));

  function salin() {
    const a = ed.layer().cels[ed.frameCel(ed.layer(), ed.f)];
    if (!a) return false;
    const p = ed.pilih || { x: 0, y: 0, w: W(), h: H(), topeng: null }, data = new Uint8Array(p.w * p.h * 4), t = topengDi(p, ed.f);
    for (let y = 0; y < p.h; y++) for (let x = 0; x < p.w; x++) if ((!t || t[y * p.w + x]) && p.x + x < W() && p.y + y < H()) {
      const i = ((p.y + y) * W() + p.x + x) * 4; data.set(a.subarray(i, i + 4), (y * p.w + x) * 4);
    }
    papan = { x: p.x, y: p.y, w: p.w, h: p.h, data, topeng: t };
    return true;
  }
  function tempel() {
    if (!papan || !ed.bolehLukis()) return;
    const s = potret(), q = papan;
    ed.aturAlat('pilih');
    // dari kanvas lain bisa jatuh di luar; kalau tidak tampil sama sekali, taruh di tengah
    const luar = q.x >= W() || q.y >= H() || q.x + q.w <= 0 || q.y + q.h <= 0;
    const x = luar ? Math.round((W() - q.w) / 2) : q.x, y = luar ? Math.round((H() - q.h) / 2) : q.y;
    ed.pilih = { x, y, w: q.w, h: q.h, topeng: q.topeng };
    ed.apung = {
      pilih: ed.pilih, lapis: ed.layer().id, w: q.w, h: q.h, t: { derajat: 0, skala: [1, 1], pusat: [q.w / 2, q.h / 2], ke: [x + q.w / 2, y + q.h / 2] },
      bagian: celKerja().map(([fr, ke]) => ({ fr, ke, dasar: (ed.layer().cels[ke] || celKosongBaru()).slice(), data: q.data, topeng: q.topeng, hasil: null })),
    };
    terapkan(ed.apung.t); selesai(s); tawarkanApung();
  }
  function hapusIsi() {
    if (!ed.bolehLukis()) return;
    const ganti = new Map(), p = ed.pilih;
    for (const [fr, ke] of celKerja()) {
      const asal = ed.layer().cels[ke];
      if (!asal) continue;
      const c = asal.slice(), q = piksel32(c), m = p && bentangPilihan(p, W(), H(), fr);
      for (let i = 0; i < q.length; i++) if (!m || m[i]) q[i] = 0;
      ganti.set(ke, c);
    }
    if (!ganti.size) return;
    const s = potret(); taruh(ganti); selesai(s);
  }

  // ---- membuat pilihan
  function aturPilihan(p) { tutupTawaran(); ed.pilih = p; ed.apung = null; ed.opsi(); ed.segar(); }
  const caraGabung = e => e.shiftKey ? 'tambah' : e.altKey ? 'kurang' : 'ganti';
  const gabungkan = (lama, baru, c) => gabungPilihan(lama, baru && baru.length !== undefined ? rapatkanPilihan(baru, W(), H()) : baru, c, W(), H(), ed.f);
  /// layer aktif kalau ada isinya di titik itu; kalau tidak, layer teratas yang terlihat di sana
  function celDiTitik(x, y, pindahLayer) {
    const d = ed.doc, cels = celTampil(d, ed.f, true), i = (y * W() + x) * 4 + 3, ini = d.layers.indexOf(ed.layer());
    if (cels[ini] && cels[ini][i]) return cels[ini];
    if (pindahLayer) for (let j = d.layers.length - 1; j >= 0; j--) if (d.layers[j].visible && cels[j] && cels[j][i]) { ed.pilihLapis(d.layers[j].id); return cels[j]; }
    return pindahLayer ? null : cels[ini] || celKosongBaru();
  }
  function klikPintar(x, y, e, lama) {
    if (x < 0 || y < 0 || x >= W() || y >= H()) { if (caraGabung(e) === 'ganti') aturPilihan(null); return; }
    const c = caraGabung(e);
    if (cara === 'objek') {
      const cel = celDiTitik(x, y, c === 'ganti');
      const m = cel && cel[(y * W() + x) * 4 + 3] ? objekTopeng(cel, W(), H(), x, y) : null;
      return aturPilihan(m ? gabungkan(lama, m, c) : c === 'ganti' ? null : lama);
    }
    const cel = celDiTitik(x, y, false);
    if (!lintas || ed.doc.ms.length < 2) return aturPilihan(gabungkan(lama, tongkatTopeng(cel, W(), H(), x, y, toleransi / 100, sambung), c));
    // warna yang sama di semua frame: tiap frame punya topengnya sendiri
    const contoh = cel.slice((y * W() + x) * 4, (y * W() + x) * 4 + 4);
    const semua = ed.doc.ms.map((_, fr) => {
      const a = ed.layer().cels[ed.frameCel(ed.layer(), fr)];
      if (!a) return new Uint8Array(W() * H());
      const b = new Uint8Array(a.length + 4); b.set(a); b.set(contoh, a.length);
      const cocok = miripWarna(b, a.length / 4, toleransi / 100);
      return Uint8Array.from({ length: W() * H() }, (_, i) => cocok(i) ? 1 : 0);
    });
    rentang = 'semua';
    aturPilihan(rapatkanPilihan(null, W(), H(), semua));
  }
  function ubahTopeng(kerja) {
    const p = ed.pilih;
    if (!p) return;
    const satu = fr => kerja(bentangPilihan(p, W(), H(), fr));
    const baru = p.frame ? rapatkanPilihan(null, W(), H(), ed.doc.ms.map((_, fr) => satu(fr))) : rapatkanPilihan(satu(ed.f), W(), H());
    if (baru) aturPilihan(baru); else ed.kabar('Pilihannya sudah terlalu kecil.');
  }
  const tumbuh = n => ubahTopeng(m => tumbuhkanTopeng(m, W(), H(), n));
  const kebalikan = () => ed.pilih ? ubahTopeng(m => m.map(v => 1 - v)) : semuaPiksel();
  function semuaPiksel() { ed.aturAlat('pilih'); aturPilihan({ x: 0, y: 0, w: W(), h: H(), topeng: null }); }
  /// pegangan langsung di sekeliling isi layer
  function pilihIsi() {
    const k = kotakPiksel(celKerja().map(([, ke]) => ed.layer().cels[ke]), W(), H());
    ed.aturAlat('pilih');
    if (!k) return ed.kabar('Layer ini masih kosong.');
    aturPilihan({ x: k[0], y: k[1], w: k[2] - k[0], h: k[3] - k[1], topeng: null });
  }

  // ---- pegangan
  const keLayar = (x, y) => [ed.ox + x * ed.z, ed.oy + y * ed.z];
  const bisaDiubah = () => ed.pilih && ed.alat === 'pilih' && ed.layer().hand && !ed.putar;
  function susunanPegangan() {
    const p = ed.pilih, a = sah() ? ed.apung : null, w = a ? a.w : p.w, h = a ? a.h : p.h;
    const t = a ? a.t : { derajat: 0, skala: [1, 1], pusat: [w / 2, h / 2], ke: [p.x + w / 2, p.y + h / 2] };
    const l = letakUbah(w, h, t), T = ed.tirus, jarak = 7 * T;
    const pusatLayar = keLayar(...l.m.maju(w / 2, h / 2)), pegangan = [];
    const titik = (ax, ay) => keLayar(...l.m.maju((ax + 1) * w / 2, (ay + 1) * h / 2));
    const luar = ([x, y], n) => { const d = Math.hypot(x - pusatLayar[0], y - pusatLayar[1]) || 1; return [x + (x - pusatLayar[0]) / d * n, y + (y - pusatLayar[1]) / d * n]; };
    for (const [ax, ay] of ARAH_PEGANGAN) {
      const sisi = ax ? h * Math.abs(t.skala[1]) : w * Math.abs(t.skala[0]);
      if ((!ax || !ay) && sisi * ed.z < 30 * T) continue;
      pegangan.push({ jenis: 'skala', ax, ay, di: luar(titik(ax, ay), ax && ay ? jarak * 1.3 : jarak) });
    }
    // tombol putar di atas, atau di bawah kalau atasnya tertutup bilah
    const atas = [0, -1], bawah = [0, 1], a0 = luar(titik(...atas), 30 * T), b0 = luar(titik(...bawah), 30 * T);
    const naik = a0[1] < b0[1] ? a0 : b0, turun = naik === a0 ? b0 : a0, pakai = naik[1] > 104 * T ? naik : turun;
    pegangan.push({ jenis: 'putar', di: pakai, dari: pakai === a0 ? titik(...atas) : titik(...bawah) });
    pegangan.push({ jenis: 'pusat', di: keLayar(...l.m.maju(...t.pusat)) });
    return { l, t, w, h, pegangan, sudut: l.sudut.map(s => keLayar(...s)) };
  }
  function kenaPegangan(X, Y, sentuh) {
    if (!bisaDiubah()) return null;
    const s = susunanPegangan(), r = (sentuh ? 20 : 12) * ed.tirus;
    let baik = null, jauh = r;
    for (const p of s.pegangan) {
      // titik tumpu kecil di tengah tidak boleh menutupi tarikan untuk memindah
      const d = Math.hypot(p.di[0] - X, p.di[1] - Y) * (p.jenis === 'pusat' ? 1.5 : 1);
      if (d < jauh) { jauh = d; baik = p; }
    }
    return baik && { ...baik, s };
  }
  const bacaan = t => { $('posisi').textContent = t; };
  const rapi = v => String(Math.round(v * 100) / 100);
  function gerakPegangan(g, X, Y, e) {
    const t0 = g.t, { w, h } = ed.apung, m = matriksUbah(t0), p = [(X - ed.ox) / ed.z, (Y - ed.oy) / ed.z];
    let t;
    if (g.jenis === 'pusat') {
      // menempel di tengah, sudut, dan sisi kalau dekat; selain itu setengah piksel
      let q = p.map(v => Math.round(v * 2) / 2), dekatnya = 8 * ed.tirus / ed.z;
      for (const ay of [0, 0.5, 1]) for (const ax of [0, 0.5, 1]) { const c = m.maju(ax * w, ay * h), d = Math.hypot(c[0] - p[0], c[1] - p[1]); if (d < dekatnya) { dekatnya = d; q = c; } }
      ed.apung = { ...ed.apung, t: { ...t0, pusat: m.balik(...q), ke: q } };
      return ed.segar();
    }
    if (g.jenis === 'pindah') {
      const d = [Math.round(p[0] - g.mulai[0]), Math.round(p[1] - g.mulai[1])];
      if (e.shiftKey) d[Math.abs(d[0]) > Math.abs(d[1]) ? 1 : 0] = 0;
      if (!g.jalan && !d[0] && !d[1]) return;
      t = { ...t0, ke: [t0.ke[0] + d[0], t0.ke[1] + d[1]] };
      bacaan(`${d[0] >= 0 ? '+' : ''}${d[0]}, ${d[1] >= 0 ? '+' : ''}${d[1]}`);
    } else if (g.jenis === 'putar') {
      const sudut = q => Math.atan2(q[1] - t0.ke[1], q[0] - t0.ke[0]) * 180 / Math.PI;
      let r = t0.derajat + sudut(p) - sudut(g.mulai);
      r = e.shiftKey ? Math.round(r / 15) * 15 : Math.abs(r - Math.round(r / 90) * 90) < 2.5 ? Math.round(r / 90) * 90 : Math.round(r * 2) / 2;
      t = { ...t0, derajat: ((r % 360) + 360) % 360 };
      bacaan(rapi(t.derajat) + '\u00b0');
    } else {
      // sudut seberangnya diam; Alt: titik tumpu yang diam
      const F = e.altKey ? t0.pusat : [(1 - g.ax) * w / 2, (1 - g.ay) * h / 2], G = [(g.ax + 1) * w / 2, (g.ay + 1) * h / 2], Fk = m.maju(...F), G0 = m.maju(...G);
      const v = [p[0] - g.mulai[0] + G0[0] - Fk[0], p[1] - g.mulai[1] + G0[1] - Fk[1]];
      const lokal = [m.c * v[0] + m.s * v[1], m.c * v[1] - m.s * v[0]], beda = [G[0] - F[0], G[1] - F[1]], sisi = [w, h];
      let k = [0, 1].map(i => (i ? g.ay : g.ax) && Math.abs(beda[i]) > 0.01 ? lokal[i] / beda[i] : null);
      if (e.shiftKey) {
        const banding = Math.max(...k.map((v, i) => v === null ? 0 : Math.abs(v / t0.skala[i]))), i = w >= h ? 0 : 1;
        const n = Math.abs(rapikanSkala(Math.abs(t0.skala[i]) * banding, sisi[i]) / t0.skala[i]);
        k = t0.skala.map(v => v * n);
      } else k = k.map((v, i) => v === null ? t0.skala[i] : rapikanSkala(v, sisi[i]));
      k = k.map(v => Math.sign(v) * Math.min(32, Math.abs(v)));
      const x = (t0.pusat[0] - F[0]) * k[0], y = (t0.pusat[1] - F[1]) * k[1];
      t = { ...t0, skala: k, ke: [Fk[0] + m.c * x - m.s * y, Fk[1] + m.s * x + m.c * y] };
      bacaan(`${rapi(Math.abs(k[0]) * 100)}% x ${rapi(Math.abs(k[1]) * 100)}%`);
    }
    g.jalan = true; g.baru = t; perlu = true; ed.segar();
  }
  /// dihitung paling banyak sekali per gambar layar, berapa pun banyaknya gerakan penunjuk
  function sebelumGambar() {
    const g = ed.goresan;
    if (perlu && g && g.baru) terapkan(g.baru, true);
    perlu = false;
  }

  // ---- bingkai kanvas
  const penuh = () => [0, 0, W(), H()], jepit = v => Math.min(512, Math.max(4, Math.round(v) || 4));
  function aturBingkai(b, gambarUlang = true) { bingkai = b; if (gambarUlang) ed.opsi(); else tandaiBingkai(); ed.segar(); }
  const tandaiBingkai = () => { if ($('kanvasTerapkan')) $('kanvasTerapkan').disabled = sudahPas(bingkai); };
  function ukurDariJangkar(w, h) {
    const geser = (lama, baru, k) => -Math.floor((baru - lama) * k / 2);
    aturBingkai([geser(W(), w, jangkar % 3), geser(H(), h, Math.floor(jangkar / 3)), w, h], false);
  }
  /// kotak isi semua frame dan semua layer, yang diam maupun yang bergerak
  function kotakSemua() {
    const d = ed.doc, cels = new Set(d.layers.flatMap(l => l.cels));
    if (d.layers.some(l => l.move)) d.ms.forEach((_, fr) => celTampil(d, fr, false).forEach(c => cels.add(c)));
    for (const t of [d.outlineCels, d.outlineStill]) if (d.smooth && t) t.forEach(c => cels.add(c));
    const k = kotakPiksel(cels, d.width, d.height);
    if (k && d.outline && !d.smooth) return [Math.max(0, k[0] - 1), Math.max(0, k[1] - 1), Math.min(d.width, k[2] + 1), Math.min(d.height, k[3] + 1)];
    return k;
  }
  function pasKeIsi() {
    const k = kotakSemua();
    if (!k) return ed.kabar('Gambarnya masih kosong.');
    aturBingkai(bingkaiPas(k, pinggir));
  }
  const sudahPas = b => !b || (b[0] === 0 && b[1] === 0 && b[2] === W() && b[3] === H());
  function kenaBingkai(X, Y, sentuh) {
    const [x, y, w, h] = bingkai, r = (sentuh ? 22 : 10) * ed.tirus, [x0, y0] = keLayar(x, y), [x1, y1] = keLayar(x + w, y + h);
    if (X < x0 - r || X > x1 + r || Y < y0 - r || Y > y1 + r) return null;
    const ax = Math.abs(X - x0) < r ? -1 : Math.abs(X - x1) < r ? 1 : 0, ay = Math.abs(Y - y0) < r ? -1 : Math.abs(Y - y1) < r ? 1 : 0;
    return { ax, ay };
  }
  function gerakBingkai(g, X, Y, e) {
    const d = [Math.round((X - g.X) / ed.z), Math.round((Y - g.Y) / ed.z)], b = [...g.b];
    if (!g.ax && !g.ay) { b[0] -= d[0]; b[1] -= d[1]; } else [g.ax, g.ay].forEach((a, i) => {
      if (!a) return;
      const n = jepit(g.b[i + 2] + a * d[i] * (e.altKey ? 2 : 1)), beda = n - g.b[i + 2];
      b[i + 2] = n; b[i] = e.altKey ? g.b[i] - Math.floor(beda / 2) : a < 0 ? g.b[i] - beda : g.b[i];
    });
    bingkai = b;
    for (const [id, v] of [['kanvasLebar', b[2]], ['kanvasTinggi', b[3]]]) if ($(id)) $(id).value = v;
    bacaan(`${b[2]} x ${b[3]}`); tandaiBingkai(); ed.segar();
  }

  /// Dokumen baru dilengkapi mesin: resepnya ikut berubah dan layer bentuk digambar ulang di sana,
  /// jadi yang tampil di editor sama persis dengan yang nanti disimpan.
  async function lengkapi(d, baru, kiriman) {
    if (sibuk || ed.goresan) return null;
    sibuk = true; ed.goresan = { alat: 'tunggu' };
    try {
      const r = await ed.pakai.api('/api/canvas', { ...await ed.bungkus(baru), exact: undefined, ...kiriman });
      const buka = l => l && Promise.all(l.map(bongkar)), bentuk = new Map();
      for (const l of r.layers) bentuk.set(l.name, { cels: await buka(l.cels), render: l.render || null });
      if (ed.doc !== d) return null;
      return { ...baru, source: r.source, layers: baru.layers.map(l => l.hand ? l : { ...l, ...bentuk.get(l.name) }),
        ...(baru.smooth ? { outlineCels: await buka(r.outlineCels), outlineStill: await buka(r.outlineStill) } : {}) };
    } catch (e) { ed.pita('Belum bisa: ' + e.message, ['Tutup', () => ed.pita()]); return null; } finally { sibuk = false; ed.goresan = null; }
  }
  /// bingkai [x, y, w, h] dalam koordinat kanvas sekarang. `tambahan(cels, dx, dy, w, h)` mengisi yang tadinya di luar
  async function ubahUkuran([x, y, w, h], tambahan) {
    const d = ed.doc, dx = -x, dy = -y, sebelum = potret(), a = ed.pilih && sah() ? ed.apung : null, sudah = new Map(), aktif = ed.layer().id;
    const pindahkan = c => { if (!c) return null; if (!sudah.has(c)) sudah.set(c, geserCel(c, d.width, d.height, w, h, dx, dy)); return sudah.get(c); };
    const geserTitik = p => p && [p[0] + dx, p[1] + dy];
    let baru = { ...d, width: w, height: h, layers: d.layers.map(l => ({ ...l, anchor: geserTitik(l.anchor), joint: geserTitik(l.joint), tip: geserTitik(l.tip), cels: l.cels.map(pindahkan) })) };
    for (const k of ['outlineCels', 'outlineStill']) if (d[k]) baru[k] = d[k].map(pindahkan);
    // isi yang masih melayang dihitung ulang dari aslinya, jadi bagian yang tadi terpotong kembali
    let apung = null, pilih = ed.pilih && { ...ed.pilih, x: ed.pilih.x + dx, y: ed.pilih.y + dy };
    if (a) {
      const t = { ...a.t, ke: [a.t.ke[0] + dx, a.t.ke[1] + dy] };
      const bagian = a.bagian.map(b => {
        const dasar = geserCel(b.dasar, d.width, d.height, w, h, dx, dy), r = terapkanUbah(b.data, b.topeng, a.w, a.h, t, [0, 0, w, h]), cel = dasar.slice();
        cap(cel, r, w);
        return { ...b, dasar, hasil: cel, r };
      });
      const r = bagian[0].r;
      pilih = { x: r.x, y: r.y, w: r.w, h: r.h, topeng: r.topeng };
      if (a.perFrame) pilih.frame = Object.assign([], ...bagian.map(b => ({ [b.fr]: b.r.topeng || new Uint8Array(b.r.w * b.r.h).fill(1) })));
      apung = { ...a, pilih, t, bagian: bagian.map(({ r, ...b }) => b) };
      baru.layers = baru.layers.map(l => l.id !== a.lapis ? l : { ...l, cels: l.cels.map((c, i) => { const b = bagian.find(b => b.ke === i); return b ? b.hasil : c; }) });
    } else if (pilih) {
      const semua = pilih.frame && d.ms.map((_, fr) => bentangPilihan(pilih, w, h, fr));
      pilih = rapatkanPilihan(semua ? null : bentangPilihan(pilih, w, h, ed.f), w, h, semua);
    }
    if (tambahan) baru.layers = baru.layers.map(l => l.id === aktif ? { ...l, cels: tambahan(l.cels, dx, dy, w, h) } : l);
    const jadi = await lengkapi(d, baru, { resize: [dx, dy], before: [d.width, d.height] });
    if (!jadi) return false;
    ed.catat(sebelum); ed.geserTampilan(x, y);
    ed.pilih = pilih; ed.apung = apung; bingkai = null;
    ed.pakaiDoc(jadi);
    return true;
  }
  async function terapkanBingkai() {
    if (sudahPas(bingkai)) return ed.aturAlat('pensil');
    if (await ubahUkuran(bingkai)) ed.aturAlat('kanvas');
  }

  // ---- tawaran memperbesar kanvas
  /// pita yang sudah diganti pesan lain (misalnya bentrok simpanan) tidak ikut ditutup
  function tutupTawaran() { const teks = ditawarkan, p = $('pita').children[0]; ditawarkan = null; if (teks && p && p.textContent === teks) ed.pita(); }
  function tawarkan([x0, y0, x1, y1], tambahan) {
    const b = [Math.min(0, Math.floor(x0)), Math.min(0, Math.floor(y0))], w = Math.max(W(), Math.ceil(x1)) - b[0], h = Math.max(H(), Math.ceil(y1)) - b[1];
    if (!tawaran || sudahPas([...b, w, h]) || w > 512 || h > 512) return;
    const d = ed.doc;
    const teks = `Sebagian gambar jatuh di luar kanvas. Perbesar menjadi ${w} x ${h}?`;
    ed.pita(teks,
      ['Perbesar kanvas', () => { tutupTawaran(); if (ed.doc === d) ubahUkuran([...b, w, h], tambahan); }],
      ['Biarkan', tutupTawaran], ['Jangan tawarkan lagi', () => { tawaran = false; tutupTawaran(); }]);
    ditawarkan = teks;
  }
  function tawarkanApung() {
    const a = ed.apung;
    if (!a || !sah()) return;
    const k = kotakPiksel(a.bagian.map(b => b.data), a.w, a.h);
    if (!k) return;
    const { m } = letakUbah(a.w, a.h, a.t), s = [[0, 1], [2, 1], [2, 3], [0, 3]].map(([i, j]) => m.maju(k[i], k[j])), X = s.map(p => p[0]), Y = s.map(p => p[1]), q = v => Math.round(v * 1e6) / 1e6;
    tawarkan([Math.min(...X), Math.min(...Y), Math.max(...X), Math.max(...Y)].map(q));
  }
  /// sesudah satu goresan: `luar` berisi piksel yang tidak muat, kunci "x,y"
  function sesudahGoresan(g) {
    if (!g.luar || g.luar.size < 3) return;
    const titik = [...g.luar.values()], X = titik.map(p => p[0]), Y = titik.map(p => p[1]), ke = ed.frameCel(ed.layer(), ed.f);
    tawarkan([Math.min(...X), Math.min(...Y), Math.max(...X) + 1, Math.max(...Y) + 1], (cels, dx, dy, w, h) => {
      const c = cels[ke].slice();
      for (const [x, y] of titik) if (x + dx >= 0 && y + dy >= 0 && x + dx < w && y + dy < h) c.set(g.warna, ((y + dy) * w + x + dx) * 4);
      return cels.map((v, i) => i === ke ? c : v);
    });
  }

  // ---- penunjuk. Mengembalikan true kalau sudah ditangani
  function turun(e, x, y, X, Y) {
    tutupTawaran();
    const sentuh = e.pointerType === 'touch';
    if (ed.alat === 'kanvas') {
      if (e.button) return true;
      if (!bingkai) bingkai = penuh();
      const k = kenaBingkai(X, Y, sentuh);
      if (k) ed.goresan = { alat: 'bingkai', ...k, X, Y, b: bingkai };
      return true;
    }
    if (ed.alat !== 'pilih' || e.button) return ed.alat === 'pilih';
    const ganti = caraGabung(e), p = [(X - ed.ox) / ed.z, (Y - ed.oy) / ed.z], k = kenaPegangan(X, Y, sentuh);
    const di = ed.pilih && diPilihan(ed.pilih, x, y, ed.f);
    if (k || (di && ganti === 'ganti')) {
      if (!ed.bolehLukis()) return true;
      const sebelum = potret(), a = angkat();
      ed.goresan = { alat: 'pegang', jenis: k ? k.jenis : 'pindah', ax: k && k.ax, ay: k && k.ay, mulai: p, t: a.t, sebelum, x, y, e: { shiftKey: false, altKey: false } };
      return true;
    }
    ed.goresan = { alat: 'pilihan', cara: ganti, lama: ed.pilih, x0: x, y0: y, garis: [[x, y]], sebelum: potret(), e: { shiftKey: e.shiftKey, altKey: e.altKey } };
    if (ganti === 'ganti') { ed.pilih = null; ed.apung = null; }
    ed.segar();
    return true;
  }
  function gerak(e, x, y, X, Y) {
    const g = ed.goresan;
    if (!g) { kursor(e, x, y, X, Y); return false; }
    if (g.alat === 'tunggu') return true;
    if (g.alat === 'bingkai') { gerakBingkai(g, X, Y, e); return true; }
    if (g.alat === 'pegang') { gerakPegangan(g, X, Y, e); return true; }
    if (g.alat !== 'pilihan') return false;
    if (x === g.x0 && y === g.y0 && !g.jalan) return true;
    const j = (v, m) => Math.min(m - 1, Math.max(0, v));
    if (cara === 'laso') {
      for (const t of ed.titikAntara(e)) { const l = g.garis[g.garis.length - 1]; if (t[0] !== l[0] || t[1] !== l[1]) g.garis.push([t[0], t[1]]); }
      g.jalan = true;
    } else {
      // di alat klik (warna, objek), menarik tetap memilih kotak
      g.jalan = true;
      const a = [j(g.x0, W()), j(g.y0, H())];
      let b = [j(x, W()), j(y, H())];
      if (e.shiftKey && g.cara !== 'tambah') { const m = Math.max(Math.abs(b[0] - a[0]), Math.abs(b[1] - a[1])); b = [j(a[0] + (Math.sign(x - g.x0) || 1) * m, W()), j(a[1] + (Math.sign(y - g.y0) || 1) * m, H())]; }
      g.kotak = { x: Math.min(a[0], b[0]), y: Math.min(a[1], b[1]), w: Math.abs(a[0] - b[0]) + 1, h: Math.abs(a[1] - b[1]) + 1, topeng: null };
      bacaan(`${g.kotak.w} x ${g.kotak.h}`);
    }
    ed.segar();
    return true;
  }
  function lepas() {
    const g = ed.goresan;
    if (!g || g.alat === 'tunggu') return !!g;
    if (g.alat === 'bingkai') { ed.goresan = null; ed.opsi(); ed.segar(); return true; }
    if (g.alat === 'pegang') {
      perlu = false; ed.goresan = null;
      if (g.baru) { terapkan(g.baru); selesai(g.sebelum); tawarkanApung(); }
      // klik tanpa menarik di dalam pilihan: alat klik memilih ulang dari titik itu
      else if (g.jenis === 'pindah' && (cara === 'objek' || cara === 'tongkat')) klikPintar(g.x, g.y, g.e, null);
      else if (g.jenis === 'pindah' && !g.jalan) aturPilihan(null);
      ed.segar(); return true;
    }
    if (g.alat !== 'pilihan') return false;
    ed.goresan = null;
    if (!g.jalan) { if (cara === 'objek' || cara === 'tongkat') klikPintar(g.x0, g.y0, g.e, g.lama); else if (g.cara !== 'ganti') aturPilihan(g.lama); else aturPilihan(null); return true; }
    aturPilihan(gabungkan(g.lama, g.kotak || lasoTopeng(g.garis, W(), H()), g.cara));
    return true;
  }
  /// batalkan tarikan yang sedang berjalan, misalnya karena jari kedua menyentuh
  function batal() {
    const g = ed.goresan;
    if (!g || g.alat === 'tunggu') return;
    perlu = false; ed.goresan = null;
    if (g.alat === 'bingkai') { bingkai = g.b; ed.opsi(); } else if (g.sebelum) { ed.doc = g.sebelum.doc; if ('pilih' in g.sebelum) { ed.pilih = g.sebelum.pilih; ed.apung = g.sebelum.apung; } }
    ed.segar();
  }
  const KURSOR = ['ew-resize', 'nwse-resize', 'ns-resize', 'nesw-resize'];
  function kursor(e, x, y, X, Y) {
    let c = '', baru = null;
    if (ed.alat === 'kanvas' && ed.doc) {
      const k = kenaBingkaiAman(X, Y);
      c = !k ? 'default' : k.ax && k.ay ? (k.ax === k.ay ? 'nwse-resize' : 'nesw-resize') : k.ax ? 'ew-resize' : k.ay ? 'ns-resize' : 'move';
    } else if (ed.alat === 'pilih' && ed.pilih) {
      const k = kenaPegangan(X, Y, false);
      if (k) {
        baru = k.jenis + (k.ax || 0) + (k.ay || 0);
        const s = k.s.sudut, pusat = [(s[0][0] + s[2][0]) / 2, (s[0][1] + s[2][1]) / 2];
        c = k.jenis === 'putar' ? 'grab' : k.jenis === 'pusat' ? 'pointer' : KURSOR[((Math.round(Math.atan2(k.di[1] - pusat[1], k.di[0] - pusat[0]) / (Math.PI / 4)) % 4) + 4) % 4];
      } else if (diPilihan(ed.pilih, x, y, ed.f)) c = 'move';
    }
    if (kanvas.style.cursor !== c) kanvas.style.cursor = c;
    if (baru !== dekat) { dekat = baru; gambar(); }
  }
  const kenaBingkaiAman = (X, Y) => { if (!bingkai) bingkai = penuh(); return kenaBingkai(X, Y, false); };

  // ---- penanda, di kanvas sendiri supaya semut berjalan tidak menggambar ulang seluruh gambar
  const warnaTema = n => getComputedStyle(document.documentElement).getPropertyValue(n).trim();
  function jalurPilihan(p, f) {
    const t = topengDi(p, f);
    if (!jalur || jalur.p !== p || jalur.t !== t) {
      const r = tepiPilihan(p, f), q = new Path2D();
      for (let i = 0; i < r.length; i += 4) { q.moveTo(r[i], r[i + 1]); q.lineTo(r[i + 2], r[i + 3]); }
      jalur = { p, t, q, banyak: r.length / 4 };
    }
    return jalur;
  }
  function gambar() {
    const T = ed.tirus, z = ed.z;
    if (lapisan.width !== kanvas.width || lapisan.height !== kanvas.height) { lapisan.width = kanvas.width; lapisan.height = kanvas.height; }
    sx.setTransform(1, 0, 0, 1, 0, 0); sx.clearRect(0, 0, lapisan.width, lapisan.height);
    if (!ed.doc || ed.putar) return henti();
    const g = ed.goresan;
    if (ed.alat === 'kanvas') { gambarBingkai(); return henti(); }
    const p = g && g.kotak ? g.kotak : ed.pilih;
    if (g && g.alat === 'pilihan' && cara === 'laso' && g.jalan) {
      sx.beginPath(); g.garis.forEach(([x, y], i) => sx[i ? 'lineTo' : 'moveTo'](...keLayar(x + 0.5, y + 0.5)));
      for (const [c, l] of [['#000', 3], ['#fff', 1.5]]) { sx.strokeStyle = c; sx.lineWidth = l * T; sx.stroke(); }
    }
    if (!p) return henti();
    const { q, banyak } = jalurPilihan(p, ed.f);
    sx.setTransform(z, 0, 0, z, ed.ox + p.x * z, ed.oy + p.y * z);
    sx.lineWidth = T / z; const ruas = 4 * T / z;
    for (const [c, o] of [['#000', 0], ['#fff', ruas]]) { sx.strokeStyle = c; sx.setLineDash([ruas, ruas]); sx.lineDashOffset = o - fase * ruas / 4; sx.stroke(q); }
    sx.setLineDash([]); sx.setTransform(1, 0, 0, 1, 0, 0);
    if (bisaDiubah() && !(g && g.alat === 'pilihan')) gambarPegangan(g);
    // garis yang sangat rumit dibiarkan diam supaya tetap ringan
    if (banyak > 3000 || diam.matches || document.hidden) return henti();
    if (!detak) detak = setInterval(() => { fase = (fase + 1) % 8; gambar(); }, 120);
  }
  function henti() { clearInterval(detak); detak = 0; }
  function pegang(x, y, nyala, bulat) {
    const T = ed.tirus, r = (nyala ? 5.5 : 4.5) * T;
    sx.beginPath(); if (bulat) sx.arc(x, y, r, 0, 7); else sx.rect(x - r, y - r, 2 * r, 2 * r);
    sx.fillStyle = nyala ? warnaTema('--aksen') : '#fff'; sx.fill(); sx.strokeStyle = '#000'; sx.lineWidth = 1.5 * T; sx.stroke();
  }
  function gambarPegangan(g) {
    const s = susunanPegangan(), T = ed.tirus, tarik = g && g.alat === 'pegang' ? g.jenis + (g.ax || 0) + (g.ay || 0) : dekat;
    if (s.t.derajat % 90) {
      sx.beginPath(); s.sudut.forEach((p, i) => sx[i ? 'lineTo' : 'moveTo'](...p)); sx.closePath();
      sx.strokeStyle = '#0008'; sx.lineWidth = 3 * T; sx.stroke(); sx.strokeStyle = '#fff'; sx.lineWidth = T; sx.stroke();
    }
    for (const p of s.pegangan) {
      const nyala = tarik === p.jenis + (p.ax || 0) + (p.ay || 0);
      if (p.jenis === 'pusat') {
        const [x, y] = p.di, r = 5 * T;
        sx.beginPath(); sx.arc(x, y, r, 0, 7); sx.moveTo(x - r * 1.7, y); sx.lineTo(x + r * 1.7, y); sx.moveTo(x, y - r * 1.7); sx.lineTo(x, y + r * 1.7);
        for (const [c, l] of [['#000', 3], [nyala ? warnaTema('--aksen') : '#fff', 1.5]]) { sx.strokeStyle = c; sx.lineWidth = l * T; sx.stroke(); }
        continue;
      }
      if (p.jenis === 'putar') { sx.beginPath(); sx.moveTo(...p.dari); sx.lineTo(...p.di); for (const [c, l] of [['#000', 3], ['#fff', 1]]) { sx.strokeStyle = c; sx.lineWidth = l * T; sx.stroke(); } }
      pegang(...p.di, nyala, p.jenis === 'putar');
    }
  }
  function gambarBingkai() {
    if (!bingkai) bingkai = penuh();
    const [x, y, w, h] = bingkai, [x0, y0] = keLayar(x, y), lw = w * ed.z, lh = h * ed.z, T = ed.tirus;
    sx.beginPath(); sx.rect(0, 0, lapisan.width, lapisan.height); sx.rect(x0, y0, lw, lh);
    sx.fillStyle = 'rgba(0,0,0,.45)'; sx.fill('evenodd');
    sx.strokeStyle = '#000'; sx.lineWidth = 4 * T; sx.strokeRect(x0, y0, lw, lh);
    sx.strokeStyle = warnaTema('--aksen'); sx.lineWidth = 2 * T; sx.strokeRect(x0, y0, lw, lh);
    for (const [ax, ay] of ARAH_PEGANGAN) pegang(x0 + (ax + 1) * lw / 2, y0 + (ay + 1) * lh / 2, false, false);
  }

  // ---- bilah pilihan di atas kanvas
  const angka = (id, label, v, atur, lebih) => {
    const i = buat('input', { type: 'number', id, label, value: v, ...lebih });
    i.onchange = () => {
      const n = Number(i.value), fokus = document.activeElement === i;
      if (i.value !== '' && Number.isFinite(n)) atur(n); else ed.opsi();
      // bilahnya digambar ulang; fokus dikembalikan supaya tombol panah bisa ditekan berkali-kali
      if (fokus && $(id)) $(id).focus();
    };
    i.onkeydown = e => { if (e.key === 'Enter' || e.key === 'Escape') i.blur(); };
    return i;
  };
  const saklar = (i, tip, nyala, klik) => tombolIkon(i, tip, klik, { tekan: nyala });
  function opsiKanvas() {
    if (!bingkai) bingkai = penuh();
    const [, , w, h] = bingkai, batas = { min: 4, max: 512 };
    const ganti = () => ukurDariJangkar(jepit($('kanvasLebar').value), jepit($('kanvasTinggi').value));
    const lebar = buat('input', { type: 'number', id: 'kanvasLebar', label: 'Lebar kanvas', value: w, oninput: ganti, ...batas });
    const tinggi = buat('input', { type: 'number', id: 'kanvasTinggi', label: 'Tinggi kanvas', value: h, oninput: ganti, ...batas });
    for (const i of [lebar, tinggi]) i.onkeydown = e => { if (e.key === 'Enter') { e.preventDefault(); terapkanBingkai(); } if (e.key === 'Escape') ed.aturAlat('pensil'); };
    const kisi = buat('span', { className: 'jangkar', role: 'radiogroup', label: 'Letak gambar lama', data: { tip: 'Letak gambar lama di kanvas baru' } }, ...JANGKAR.map((n, i) => buat('button', {
      type: 'button', role: 'radio', ariaChecked: String(i === jangkar), label: n, tabIndex: i === jangkar ? 0 : -1,
      onclick: () => { jangkar = i; ukurDariJangkar(bingkai[2], bingkai[3]); ed.opsi(); },
      onkeydown: e => {
        const d = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -3, ArrowDown: 3 }[e.key];
        if (!d || i + d < 0 || i + d > 8 || (Math.abs(d) === 1 && Math.floor(i / 3) !== Math.floor((i + d) / 3))) return;
        e.preventDefault(); e.stopPropagation(); jangkar = i + d; ukurDariJangkar(bingkai[2], bingkai[3]); ed.opsi(); document.querySelectorAll('.jangkar button')[jangkar].focus();
      },
    })));
    const p = angka('kanvasPinggir', 'Pinggir kosong', pinggir, n => { pinggir = Math.min(64, Math.max(0, Math.round(n))); pasKeIsi(); }, { min: 0, max: 64 });
    return [buat('label', {}, 'Lebar', lebar), buat('label', {}, 'Tinggi', tinggi), kisi, buat('i'),
      buat('button', { className: 'btn', textContent: 'Pas ke isi', data: { tip: 'Buang pinggir kosong di semua frame' }, onclick: pasKeIsi }), buat('label', { data: { tip: 'Piksel kosong yang disisakan di tiap sisi' } }, 'Pinggir', p), buat('i'),
      buat('button', { className: 'btn utama', id: 'kanvasTerapkan', textContent: 'Terapkan', disabled: sudahPas(bingkai), data: { tip: 'Terapkan (Enter). Ctrl+Z mengembalikan semuanya' }, onclick: terapkanBingkai }),
      buat('button', { className: 'btn', textContent: 'Batal', onclick: () => ed.aturAlat('pensil') })];
  }
  function opsiPilih() {
    const o = CARA_PILIH.map(([id, gambarnya, tip]) => saklar(gambarnya, `${tip}\n${TAMBAH_KURANG}`, id === cara, () => aturCara(id))), p = ed.pilih, n = ed.doc.ms.length;
    o.push(buat('i'));
    if (cara === 'tongkat') {
      const s = buat('input', { type: 'range', min: 0, max: 40, value: toleransi, id: 'toleransi', oninput: () => { toleransi = Number(s.value); s.nextSibling.textContent = toleransi; } });
      o.push(buat('label', { data: { tip: 'Seberapa beda warna yang masih dianggap sama\n0 berarti persis sama' } }, 'Kemiripan', s, buat('output', { textContent: toleransi })),
        saklar('sambung', 'Hanya yang tersambung', sambung && !lintas, () => { sambung = !sambung; if (sambung) lintas = false; ed.opsi(); }),
        n > 1 ? saklar('bawang', 'Warna ini di semua frame\nTiap frame dipilih menurut isinya sendiri', lintas, () => { lintas = !lintas; ed.opsi(); }) : null, buat('i'));
    }
    if (!p) o.push(buat('span', { className: 'catat', textContent: { kotak: 'Tarik di gambar', laso: 'Gambar garis mengelilingi', tongkat: 'Klik satu warna', objek: 'Klik satu benda' }[cara] }),
      tombolIkon('ubahBentuk', 'Ubah isi layer (T)\nMunculkan pegangan untuk memindah, memutar, dan membesarkan', pilihIsi));
    else {
      const t = sah() ? ed.apung.t : { derajat: 0, skala: [1, 1] };
      o.push(buat('span', { className: 'catat', textContent: `${p.w} x ${p.h}` }),
        tombolIkon('kurang', 'Susutkan pilihan 1 piksel ({)', () => tumbuh(-1)), tombolIkon('tambah', 'Lebarkan pilihan 1 piksel (})', () => tumbuh(1)), tombolIkon('kebalikan', 'Balik pilihan (Ctrl+I)\nYang tadinya tidak terpilih jadi terpilih', kebalikan), buat('i'),
        buat('label', { data: { tip: 'Putar sekian derajat\nAtau tarik tombol bulat; Shift mengunci tiap 15 derajat' } }, tandaIkon('rotasi'), angka('pilihDerajat', 'Putaran dalam derajat', rapi(t.derajat), d => putarKe(() => d), { step: 15 })),
        buat('label', { data: { tip: 'Besar dalam persen\nAtau tarik pegangan kotak; Shift menjaga perbandingan' } }, tandaIkon('ubahBentuk'), angka('pilihSkala', 'Besar dalam persen', rapi(Math.abs(t.skala[0]) * 100), k => k > 0 && skalaKe(Math.min(32, k / 100)), { min: 10, max: 3200, step: 50 })));
    }
    if (n > 1) {
      const s = buat('select', { id: 'rentangPilih', label: 'Frame yang diubah', onchange: () => { rentang = s.value; ed.opsi(); ed.segar(); } }, buat('option', { value: 'ini', textContent: 'Frame ini' }), buat('option', { value: 'semua', textContent: 'Semua frame' }),
        ...ed.doc.tags.map(t => buat('option', { value: 'tag:' + t.name, textContent: t.name })));
      s.value = rentang; if (s.value !== rentang) s.value = rentang = 'ini';
      o.push(s);
    }
    o.push(buat('i'), tombolIkon('cerminX', 'Balik kiri-kanan (Shift+H)', () => balik(false)), tombolIkon('cerminY', 'Balik atas-bawah (Shift+V)', () => balik(true)),
      tombolIkon('rotasi', 'Putar 90 derajat (Shift+R)', () => putarKe(d => d + 90)), buat('i'),
      tombolIkon('salin', 'Salin (Ctrl+C)', () => { if (salin()) ed.opsi(); }), tombolIkon('impor', 'Tempel (Ctrl+V)', tempel, { disabled: !papan }), tombolIkon('buang', 'Hapus isi (Delete)', hapusIsi));
    return o;
  }
  const tandaIkon = n => ikon(n);
  function aturCara(c) { cara = c; ed.aturAlat('pilih'); }

  // ---- keyboard. true: tombolnya sudah dipakai
  function tombol(e, k) {
    const ctrl = e.ctrlKey || e.metaKey;
    if (ed.goresan) {
      // selagi menarik, hanya Esc yang berlaku: membatalkan tarikan itu
      if (!['tunggu', 'bingkai', 'pegang', 'pilihan'].includes(ed.goresan.alat)) return false;
      if (k === 'escape') batal();
      return true;
    }
    if (ctrl) {
      if (k === 'c') salin(); else if (k === 'x') { if (salin()) hapusIsi(); } else if (k === 'v') tempel();
      else if (k === 'a') semuaPiksel(); else if (k === 'd') aturPilihan(null); else if (k === 'i' && !e.shiftKey) kebalikan(); else return false;
      return true;
    }
    if (e.altKey) return false;
    if (ed.alat === 'kanvas') {
      if (k === 'enter' && !e.target.closest('button')) { terapkanBingkai(); return true; }
      if (k === 'escape') { ed.aturAlat('pensil'); return true; }
      if (k.startsWith('arrow')) {
        if (!bingkai) bingkai = penuh();
        const i = k === 'arrowleft' || k === 'arrowright' ? 0 : 1, d = (k === 'arrowright' || k === 'arrowdown' ? 1 : -1) * (e.shiftKey ? 8 : 1), u = [bingkai[2], bingkai[3]];
        u[i] = jepit(u[i] + d); ukurDariJangkar(...u); ed.opsi(); return true;
      }
    }
    if (k === 'delete' || k === 'backspace') { hapusIsi(); return true; }
    if (k.startsWith('arrow') && ed.pilih) { const n = e.shiftKey ? 8 : 1; pindah(k === 'arrowleft' ? -n : k === 'arrowright' ? n : 0, k === 'arrowup' ? -n : k === 'arrowdown' ? n : 0); return true; }
    if (e.shiftKey && (k === 'h' || k === 'v')) { balik(k === 'v'); return true; }
    if (e.shiftKey && k === 'r') { putarKe(d => d + 90); return true; }
    if (k === '{' || k === '}') { tumbuh(k === '}' ? 1 : -1); return true; }
    if (e.shiftKey) return false;
    if (k === 'enter' && ed.pilih && ed.alat === 'pilih' && !e.target.closest('button')) { aturPilihan(null); return true; }
    if (k === 't') { pilihIsi(); return true; }
    const c = { m: 'kotak', q: 'laso', w: 'tongkat', f: 'objek' }[k];
    if (c) aturCara(c);
    return !!c;
  }

  document.addEventListener('visibilitychange', () => gambar());
  return {
    turun, gerak, lepas, batal, tombol, gambar, sebelumGambar, sesudahGoresan, lengkapi, ubahUkuran, tutupTawaran, aturCara,
    opsi: () => ed.alat === 'kanvas' ? opsiKanvas() : opsiPilih(),
    alatBaru(a) { if (a === 'kanvas') { bingkai = null; tutupTawaran(); } kanvas.style.cursor = ''; dekat = null; },
    ulang(asetBaru) { if (asetBaru) rentang = 'ini'; bingkai = null; jalur = null; ditawarkan = null; if (rentang.startsWith('tag:')) rentang = 'ini'; henti(); },
  };
}
