'use strict';
// Hitungan murni untuk pilihan, transformasi, kanvas, dan keluarga warna. Tidak menyentuh halaman,
// jadi diuji langsung oleh `tests/kanvas.mjs`.
//
// Pilihan = { x, y, w, h, topeng, frame }: kotak pembatas dan topeng 0/1 seluas kotak itu. topeng
// null berarti seluruh kotak. `frame` (boleh tidak ada) berisi topeng lain untuk frame tertentu.

const topengDi = (p, f) => (p.frame && p.frame[f]) || p.topeng;
function diPilihan(p, x, y, f) {
  if (x < p.x || y < p.y || x >= p.x + p.w || y >= p.y + p.h) return false;
  const t = topengDi(p, f);
  return !t || !!t[(y - p.y) * p.w + x - p.x];
}
/// topeng seluas kanvas
function bentangPilihan(p, W, H, f) {
  const o = new Uint8Array(W * H);
  if (!p) return o;
  const t = topengDi(p, f);
  for (let y = Math.max(0, p.y); y < Math.min(H, p.y + p.h); y++) for (let x = Math.max(0, p.x); x < Math.min(W, p.x + p.w); x++) {
    if (!t || t[(y - p.y) * p.w + x - p.x]) o[y * W + x] = 1;
  }
  return o;
}
/// kebalikannya: pilihan sekecil mungkin dari satu topeng, atau satu topeng per frame. Kosong: null
function rapatkanPilihan(topeng, W, H, semua) {
  let x0 = W, y0 = H, x1 = -1, y1 = -1;
  for (const m of semua || [topeng]) for (let y = 0, i = 0; y < H; y++) for (let x = 0; x < W; x++, i++) if (m[i]) {
    if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y;
  }
  if (x1 < 0) return null;
  const w = x1 - x0 + 1, h = y1 - y0 + 1;
  const ambil = m => { const o = new Uint8Array(w * h); for (let y = 0; y < h; y++) o.set(m.subarray((y + y0) * W + x0, (y + y0) * W + x0 + w), y * w); return o; };
  if (semua) return { x: x0, y: y0, w, h, topeng: new Uint8Array(w * h), frame: semua.map(ambil) };
  const t = ambil(topeng);
  return { x: x0, y: y0, w, h, topeng: t.every(v => v) ? null : t };
}
/// cara: 'ganti', 'tambah', atau 'kurang'
function gabungPilihan(lama, baru, cara, W, H, f) {
  if (cara === 'ganti' || (!lama && cara === 'tambah')) return baru && rapatkanPilihan(bentangPilihan(baru, W, H, f), W, H);
  const a = bentangPilihan(lama, W, H, f), b = bentangPilihan(baru, W, H, f);
  for (let i = 0; i < a.length; i++) a[i] = cara === 'tambah' ? a[i] | b[i] : a[i] & ~b[i] & 1;
  return rapatkanPilihan(a, W, H);
}
/// tumbuh (n > 0) atau susut (n < 0); di luar kanvas dianggap tidak terpilih
function tumbuhkanTopeng(m, W, H, n) {
  for (let k = Math.abs(n); k > 0; k--) {
    const o = m.slice(), cari = n > 0 ? 1 : 0;
    for (let y = 0, i = 0; y < H; y++) for (let x = 0; x < W; x++, i++) {
      if (m[i] === cari) continue;
      const kiri = x ? m[i - 1] : 0, kanan = x < W - 1 ? m[i + 1] : 0, atas = y ? m[i - W] : 0, bawah = y < H - 1 ? m[i + W] : 0;
      if (kiri === cari || kanan === cari || atas === cari || bawah === cari) o[i] = cari;
    }
    m = o;
  }
  return m;
}
/// laso: piksel di dalam garis, ditambah piksel yang dilewati garisnya
function lasoTopeng(titik, W, H) {
  const o = new Uint8Array(W * H), n = titik.length;
  const taruh = (x, y) => { if (x >= 0 && y >= 0 && x < W && y < H) o[y * W + x] = 1; };
  for (let i = 0; i < n; i++) {
    let [x0, y0] = titik[i]; const [x1, y1] = titik[(i + 1) % n];
    const m = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1);
    for (let k = 0; k <= m; k++) taruh(Math.round(x0 + (x1 - x0) * k / m), Math.round(y0 + (y1 - y0) * k / m));
  }
  for (let y = 0; y < H; y++) {
    const potong = [];
    for (let i = 0; i < n; i++) {
      const [ax, ay] = titik[i], [bx, by] = titik[(i + 1) % n];
      // baris diukur sedikit di bawah pusatnya supaya tidak pernah tepat mengenai sudut
      const q = y + 1e-4;
      if ((ay > q) !== (by > q)) potong.push(ax + (q - ay) * (bx - ax) / (by - ay));
    }
    potong.sort((a, b) => a - b);
    for (let i = 0; i + 1 < potong.length; i += 2) for (let x = Math.max(0, Math.ceil(potong[i])); x <= Math.min(W - 1, Math.floor(potong[i + 1])); x++) o[y * W + x] = 1;
  }
  return o;
}

const piksel32 = c => new Uint32Array(c.buffer, c.byteOffset, c.length / 4);
/// Penguji kemiripan dengan satu warna: jarak OKLab, ditambah beda opacity. Bening hanya mirip bening.
function miripWarna(px, i, batas) {
  const a = px[i * 4 + 3], lab = oklab([px[i * 4], px[i * 4 + 1], px[i * 4 + 2]]), ingat = new Map(), p = piksel32(px);
  return j => {
    const k = p[j];
    let v = ingat.get(k);
    if (v === undefined) {
      const b = px[j * 4 + 3];
      if (!a || !b) v = !a && !b;
      else {
        const l = oklab([px[j * 4], px[j * 4 + 1], px[j * 4 + 2]]);
        v = Math.hypot(l[0] - lab[0], l[1] - lab[1], l[2] - lab[2]) + Math.abs(a - b) / 255 <= batas + 1e-9;
      }
      ingat.set(k, v);
    }
    return v;
  };
}
/// Banjir dari beberapa titik. `boleh(i)` menentukan piksel yang dilewati; delapan = juga menyilang
function banjiri(W, H, mulai, boleh, delapan, o = new Uint8Array(W * H)) {
  const antre = new Int32Array(W * H);
  let n = 0;
  for (const i of mulai) if (!o[i] && boleh(i)) { o[i] = 1; antre[n++] = i; }
  while (n) {
    const i = antre[--n], x = i % W, y = (i - x) / W;
    for (let dy = -1; dy < 2; dy++) for (let dx = -1; dx < 2; dx++) {
      if ((!dx && !dy) || (!delapan && dx && dy) || x + dx < 0 || y + dy < 0 || x + dx >= W || y + dy >= H) continue;
      const j = i + dy * W + dx;
      if (!o[j] && boleh(j)) { o[j] = 1; antre[n++] = j; }
    }
  }
  return o;
}
function tongkatTopeng(px, W, H, x, y, batas, sambung) {
  const cocok = miripWarna(px, y * W + x, batas);
  if (sambung) return banjiri(W, H, [y * W + x], cocok, false);
  return Uint8Array.from({ length: W * H }, (_, i) => cocok(i) ? 1 : 0);
}
const tepiKanvas = (W, H) => { const o = []; for (let x = 0; x < W; x++) o.push(x, (H - 1) * W + x); for (let y = 0; y < H; y++) o.push(y * W, y * W + W - 1); return o; };
/// Seluruh benda di bawah penunjuk: semua piksel berisi yang tersambung, bagian dalamnya, dan celah
/// garis tepi sampai dua piksel. Di gambar yang penuh, latarnya dikenali dari tepi kanvas.
function objekTopeng(px, W, H, x, y) {
  const n = W * H, pusat = y * W + x, tepi = tepiKanvas(W, H);
  let isi = new Uint8Array(n);
  for (let i = 0; i < n; i++) isi[i] = px[i * 4 + 3] ? 1 : 0;
  const penuh = tepi.filter(i => isi[i]).length;
  if (isi[pusat] && penuh > tepi.length * 0.6) {
    // latar: daerah mirip warna tepi yang paling banyak, dibanjiri dari tepi kanvas
    const p = piksel32(px), hitung = new Map();
    for (const i of tepi) if (isi[i]) hitung.set(p[i], (hitung.get(p[i]) || 0) + 1);
    let latar = new Uint8Array(n);
    for (const [w, k] of hitung) if (k >= tepi.length * 0.08) {
      const asal = tepi.filter(i => p[i] === w), sama = miripWarna(px, asal[0], 0.035);
      banjiri(W, H, asal, sama, false, latar);
    }
    if (latar[pusat]) return latar;
    isi = isi.map((v, i) => v && !latar[i] ? 1 : 0);
  }
  if (!isi[pusat]) return null;
  const benda = banjiri(W, H, [pusat], i => isi[i], true);
  // bagian dalam: daerah yang tidak tercapai dari luar, juga kalau garisnya berlubang kecil
  const pad = (m) => { const o = new Uint8Array((W + 4) * (H + 4)); for (let j = 0; j < H; j++) o.set(m.subarray(j * W, j * W + W), (j + 2) * (W + 4) + 2); return o; };
  const P = W + 4, Q = H + 4, B = pad(benda), tebal = tumbuhkanTopeng(B, P, Q, 1);
  const luar = m => banjiri(P, Q, [0], i => !m[i], false);
  const ketat = luar(B), longgar = luar(tebal), dalam = new Uint8Array(P * Q), inti = [];
  for (let i = 0; i < P * Q; i++) {
    if (B[i] || !ketat[i]) dalam[i] = 1;
    else if (!tebal[i] && !longgar[i]) inti.push(i);
  }
  // rongga = bagian dalam yang cukup lega; ditebalkan satu piksel ke segala arah sampai menyentuh garisnya
  const besar = new Uint8Array(P * Q);
  for (const i of inti) for (const d of [-P - 1, -P, -P + 1, -1, 0, 1, P - 1, P, P + 1]) besar[i + d] = 1;
  const o = new Uint8Array(n);
  for (let j = 0; j < H; j++) for (let i = 0; i < W; i++) { const k = (j + 2) * P + i + 2; o[j * W + i] = dalam[k] || (besar[k] && !B[k]) ? 1 : 0; }
  return o;
}
/// garis batas topeng sebagai ruas lurus sepanjang mungkin: [x0, y0, x1, y1, ...] relatif ke pilihan
function tepiPilihan(p, f) {
  const t = topengDi(p, f), { w, h } = p, o = [];
  if (!t) return [0, 0, w, 0, w, 0, w, h, w, h, 0, h, 0, h, 0, 0];
  const ada = (x, y) => x >= 0 && y >= 0 && x < w && y < h ? t[y * w + x] : 0;
  for (let y = 0; y <= h; y++) for (let x = 0, a = -1, arah = 0; x <= w; x++) {
    const v = x < w ? ada(x, y) - ada(x, y - 1) : 0;
    if (v !== arah) { if (arah) arah > 0 ? o.push(a, y, x, y) : o.push(x, y, a, y); a = x; arah = v; }
  }
  for (let x = 0; x <= w; x++) for (let y = 0, a = -1, arah = 0; y <= h; y++) {
    const v = y < h ? ada(x, y) - ada(x - 1, y) : 0;
    if (v !== arah) { if (arah) arah > 0 ? o.push(x, y, x, a) : o.push(x, a, x, y); a = y; arah = v; }
  }
  return o;
}

// ---- transformasi. Keadaannya { derajat, skala: [x, y], pusat: [x, y], ke: [x, y] }: titik `pusat`
// di sumber (piksel, boleh pecahan) jatuh di `ke` pada kanvas. Gambarnya selalu dihitung dari sumber asli.
function matriksUbah(t) {
  const r = t.derajat * Math.PI / 180, tegak = ((t.derajat % 360) + 360) % 360;
  const [s, c] = tegak === 0 ? [0, 1] : tegak === 90 ? [1, 0] : tegak === 180 ? [0, -1] : tegak === 270 ? [-1, 0] : [Math.sin(r), Math.cos(r)];
  const [kx, ky] = t.skala;
  return {
    s, c, tegak: !(s && c),
    maju: (x, y) => { x = (x - t.pusat[0]) * kx; y = (y - t.pusat[1]) * ky; return [c * x - s * y + t.ke[0], s * x + c * y + t.ke[1]]; },
    balik: (x, y) => { x -= t.ke[0]; y -= t.ke[1]; return [(c * x + s * y) / kx + t.pusat[0], (c * y - s * x) / ky + t.pusat[1]]; },
  };
}
/// Kotak hasil di kanvas dan titik acuan untuk ubahPiksel. Putaran tegak lurus dikunci ke kisi piksel.
function letakUbah(w, h, t) {
  let m = matriksUbah(t), dari, ke;
  if (m.tegak) {
    const a = m.maju(0, 0), b = a.map(v => Math.floor(v + 0.5 + 1e-6));
    m = matriksUbah({ ...t, ke: [t.ke[0] + b[0] - a[0], t.ke[1] + b[1] - a[1]] });
    dari = [0, 0]; ke = b;
  } else {
    dari = t.pusat.map(v => Math.round(v * 2) / 2);
    const a = m.maju(...dari), b = a.map(v => Math.round(v * 2) / 2);
    m = matriksUbah({ ...t, ke: [t.ke[0] + b[0] - a[0], t.ke[1] + b[1] - a[1]] });
    ke = b;
  }
  const s = [m.maju(0, 0), m.maju(w, 0), m.maju(w, h), m.maju(0, h)], X = s.map(p => p[0]), Y = s.map(p => p[1]);
  const x = Math.floor(Math.min(...X) + 1e-6), y = Math.floor(Math.min(...Y) + 1e-6);
  return { x, y, w: Math.max(1, Math.ceil(Math.max(...X) - 1e-6) - x), h: Math.max(1, Math.ceil(Math.max(...Y) - 1e-6) - y), m, dari, ke, sudut: s };
}
const ubahDiam = t => t.derajat % 360 === 0 && t.skala[0] === 1 && t.skala[1] === 1;
/// Piksel dan topeng hasil, dipotong ke kotak `batas` = [x0, y0, x1, y1]. `cepat`: cuplikan kasar untuk
/// pratinjau seleksi besar selagi ditarik; hasil akhirnya selalu lewat ubahPiksel.
function terapkanUbah(data, topeng, w, h, t, batas, cepat) {
  const l = letakUbah(w, h, t), x0 = Math.max(l.x, batas[0]), y0 = Math.max(l.y, batas[1]), x1 = Math.min(l.x + l.w, batas[2]), y1 = Math.min(l.y + l.h, batas[3]);
  if (x1 <= x0 || y1 <= y0) return { x: Math.min(Math.max(l.x, batas[0]), batas[2] - 1), y: Math.min(Math.max(l.y, batas[1]), batas[3] - 1), w: 1, h: 1, data: new Uint8Array(4), topeng: new Uint8Array(1) };
  const W = x1 - x0, H = y1 - y0, tb = new Uint8Array(W * H), diam = ubahDiam(t);
  let o = null;
  if (!diam && !cepat) o = ubahPiksel(data, w, h, { dari: l.dari.map(v => Math.round(v * 2)), ke: [Math.round((l.ke[0] - x0) * 2), Math.round((l.ke[1] - y0) * 2)], derajat: t.derajat, skala: t.skala }, W, H);
  const hasil = o || new Uint8Array(W * H * 4), asal = piksel32(data), tuju = piksel32(hasil);
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const i = y * W + x;
    let sx, sy;
    if (diam) { sx = x + x0 - l.x; sy = y + y0 - l.y; } else { const p = l.m.balik(x + x0 + 0.5, y + y0 + 0.5); sx = Math.floor(p[0] + 1e-9); sy = Math.floor(p[1] + 1e-9); }
    const ada = sx >= 0 && sy >= 0 && sx < w && sy < h, j = sy * w + sx;
    if (ada && !o && data[j * 4 + 3]) tuju[i] = asal[j];
    if ((ada && (!topeng || topeng[j])) || hasil[i * 4 + 3]) tb[i] = 1;
  }
  return { x: x0, y: y0, w: W, h: H, data: hasil, topeng: tb.every(v => v) ? null : tb };
}
/// skala yang enak dilihat: bulat atau kelipatan setengah kalau sudah dekat, selain itu pas di piksel
function rapikanSkala(v, sisi) {
  const tanda = v < 0 ? -1 : 1, a = Math.abs(v), setengah = Math.round(a * 2) / 2;
  if (setengah && Math.abs(a - setengah) * sisi < Math.max(0.75, sisi * 0.07)) return tanda * setengah;
  return tanda * Math.max(1, Math.round(a * sisi)) / sisi;
}

// ---- kanvas
/// satu cel dipindah ke kanvas berukuran lain; isi lama jatuh di (dx, dy)
function geserCel(c, w, h, W, H, dx, dy) {
  if (!c) return null;
  const o = new Uint8Array(W * H * 4), x0 = Math.max(0, -dx), x1 = Math.min(w, W - dx);
  if (x0 < x1) for (let y = Math.max(0, -dy); y < Math.min(h, H - dy); y++) o.set(c.subarray((y * w + x0) * 4, (y * w + x1) * 4), ((y + dy) * W + x0 + dx) * 4);
  return o;
}
function kotakPiksel(cels, w, h) {
  let x0 = w, y0 = h, x1 = -1, y1 = -1;
  for (const c of cels) if (c) for (let y = 0, i = 3; y < h; y++) for (let x = 0; x < w; x++, i += 4) if (c[i]) {
    if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y;
  }
  return x1 < 0 ? null : [x0, y0, x1 + 1, y1 + 1];
}
/// bingkai [x, y, w, h] yang memuat kotak isi dengan pinggir m, dalam batas 4..512
function bingkaiPas([x0, y0, x1, y1], m) {
  const s = (a, b) => { const n = b - a, sisi = Math.min(512, Math.max(4, n + 2 * m, n)); return [a - Math.floor((sisi - n) / 2), sisi]; };
  const [x, w] = s(x0, x1), [y, h] = s(y0, y1);
  return [x, y, w, h];
}

// ---- warna
/// ganti warna persis di satu cel; null kalau tidak ada yang kena. peta: Map(#lama -> #baru)
function warnaiCel(c, peta) {
  if (!c) return null;
  const cari = new Map([...peta].map(([a, b]) => { const [r, g, n] = keRgb(a), [R, G, B] = keRgb(b); return [r | g << 8 | n << 16, R | G << 8 | B << 16]; }));
  let o = null;
  const p = piksel32(c);
  let q = null;
  for (let i = 0; i < p.length; i++) {
    const v = p[i], k = v >>> 24 ? cari.get(v & 0xffffff) : undefined;
    if (k === undefined) continue;
    if (!o) { o = c.slice(); q = piksel32(o); }
    q[i] = (v & 0xff000000 | k) >>> 0;
  }
  return o;
}
const bedaSudut = (a, b) => Math.abs(Math.atan2(Math.sin(a - b), Math.cos(a - b)));
/// Warna-warna palet yang satu keluarga dengan `hex`: gelap terangnya satu benda. Ditelusuri dari satu
/// warna ke tetangga terdekatnya, karena bayangan yang baik bergeser ronanya sedikit demi sedikit.
function keluargaWarna(hex, palet) {
  const lab = new Map([...new Set([hex, ...palet])].map(h => { const [L, a, b] = oklab(keRgb(h)); return [h, { L, C: Math.hypot(a, b), H: Math.atan2(b, a) }]; }));
  const pusat = lab.get(hex), ikut = new Set([hex]);
  const serasi = (p, q) => {
    if (p.C < 0.03 || q.C < 0.03) return Math.abs(p.C - q.C) < 0.03 && Math.abs(p.L - q.L) < 0.35;
    return bedaSudut(p.H, q.H) < 0.45 && Math.abs(p.L - q.L) < 0.3 && Math.max(p.C, q.C) / Math.min(p.C, q.C) < 2.4;
  };
  for (const arah of [-1, 1]) {
    let kini = pusat;
    for (;;) {
      let baik = null, nilai = Infinity;
      for (const [h, q] of lab) {
        const d = (q.L - kini.L) * arah;
        if (ikut.has(h) || d <= 0.005 || !serasi(kini, q) || (pusat.C >= 0.03 && q.C >= 0.03 && bedaSudut(pusat.H, q.H) > 1)) continue;
        const n = d + 0.25 * (q.C < 0.03 || kini.C < 0.03 ? 0 : bedaSudut(kini.H, q.H));
        if (n < nilai) { nilai = n; baik = h; }
      }
      if (!baik) break;
      ikut.add(baik); kini = lab.get(baik);
    }
  }
  return [...ikut].sort((a, b) => lab.get(a).L - lab.get(b).L);
}
/// Peta warna satu keluarga saat `dari` diganti `ke`: beda terang, jenuh, dan rona antarwarna dipertahankan.
/// Kalau terangnya mentok, jaraknya dirapatkan bersama-sama, bukan dipotong, jadi urutannya tetap.
function petaRamp(dari, ke, anggota) {
  const lch = h => { const [L, a, b] = oklab(keRgb(h)); return { L, C: Math.hypot(a, b), H: Math.atan2(b, a) }; };
  const a = lch(dari), b = lch(ke), lain = anggota.filter(h => h !== dari), o = new Map([[dari, ke]]);
  const beda = lain.map(h => lch(h).L - a.L), naik = Math.max(0, ...beda), turun = Math.max(0, ...beda.map(v => -v));
  const kn = naik ? Math.min(1, Math.max(0.02, 0.985 - b.L) / naik) : 1, kt = turun ? Math.min(1, Math.max(0.02, b.L - 0.06) / turun) : 1;
  const abuA = a.C < 0.02, abuB = b.C < 0.02;
  lain.forEach((h, i) => {
    const c = lch(h), L = b.L + beda[i] * (beda[i] > 0 ? kn : kt);
    const C = abuB ? Math.min(c.C, 0.02) * (abuA ? 1 : 0.5) : abuA ? b.C * 0.9 : b.C * c.C / a.C;
    const H = abuA || c.C < 0.02 ? b.H : b.H + Math.atan2(Math.sin(c.H - a.H), Math.cos(c.H - a.H));
    let baru = keHex(dariOklch(Math.min(0.99, Math.max(0.03, L)), Math.min(C, 0.37), H));
    // mentok di hitam atau putih: dibedakan ke arah yang masih ada tempatnya
    const arah = L < 0.08 ? 1 : L > 0.97 ? -1 : Math.sign(beda[i]);
    for (let k = 1; [...o.values()].includes(baru) && k < 24; k++) baru = keHex(dariOklch(Math.min(1, Math.max(0, L + arah * k * 0.01)), Math.min(C, 0.37), H));
    o.set(h, baru);
  });
  return o;
}
