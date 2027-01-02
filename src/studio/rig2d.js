'use strict';
// Rig 2D. Bagian pertama menghitung pose, sama persis dengan src/rig2d.rs: ubah keduanya
// bersamaan, lalu jalankan `node tests/rig2d.mjs`. Bagian kedua adalah alat Rig di editor.
// Satuan: sendi dalam setengah piksel, sudut dalam derajat bulat searah jarum jam.
const RIG_KURVA = ['linear', 'in', 'out', 'inout', 'snap'], RIG_SEMUA = ['semua', 'all'], RIG_HALUS = 64, RIG_PENUH = 4096, RIG_SATU = 65536;
const bagiRig = (a, b) => Math.floor((2 * a + b) / (2 * b));
const sisaRig = (a, b) => ((a % b) + b) % b;
function sinCosRig(d) {
  const r = sisaRig(d, 360);
  if (r % 90 === 0) return [[0, RIG_SATU], [RIG_SATU, 0], [0, -RIG_SATU], [-RIG_SATU, 0]][r / 90];
  const a = r * (Math.PI / 180), b = x => Math.floor(x * RIG_SATU + 0.5);
  return [b(Math.sin(a)), b(Math.cos(a))];
}
function putarTitik(d, x, y, kali = 1) {
  const [s, c] = sinCosRig(d);
  return [bagiRig((x * c - y * s) * kali, RIG_SATU), bagiRig((x * s + y * c) * kali, RIG_SATU)];
}
const lipatSudut = d => { const r = sisaRig(d, 360); return r > 180 ? r - 360 : r; };
const utuhRig = (a, b) => [a[0] + 2 * bagiRig(b[0] - a[0], 2), a[1] + 2 * bagiRig(b[1] - a[1], 2)];
const jarak2Rig = (a, b) => (a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2;
const jepitRig = (v, a, b) => Math.min(b, Math.max(a, v));
function lengkungRig(k, u) {
  const m = RIG_PENUH, kubik = u => Math.floor(u * u * u / (m * m));
  if (k === 1) return kubik(u);
  if (k === 2) return m - kubik(m - u);
  if (k === 3) return 2 * u < m ? 4 * kubik(u) : m - 4 * kubik(m - u);
  if (k === 4) {
    if (20 * u < 3 * m) return Math.floor(u / 5);
    const s = m - Math.floor((20 * u - 3 * m) / 17);
    return m - Math.floor(Math.floor(s * s * s / (m * m)) * s / m);
  }
  return u;
}
const kelipatanRig = j => j <= 64 ? 15 : j <= 256 ? 9 : j <= 900 ? 5 : j <= 3136 ? 3 : 1;
function jari2Rig(c, w, s) {
  let o = 0;
  if (c) for (let i = 0; i * 4 < c.length; i++) if (c[i * 4 + 3]) o = Math.max(o, jarak2Rig([2 * (i % w) + 1, 2 * Math.floor(i / w) + 1], s));
  return o;
}
function nilaiKunci(j, f) {
  const t = f - j.dari + 1, k = j.keys;
  let i = k.length - 1;
  while (i > 0 && k[i].f > t) i--;
  const a = k[i], b = k[i + 1], v = a.v.map(x => x * RIG_HALUS), z = j.reach ? 2 : 3;
  if (b && t > a.f) {
    const u = lengkungRig(RIG_KURVA.indexOf(j.ease), Math.floor((t - a.f) * RIG_PENUH / (b.f - a.f)));
    for (let n = 0; n < 4; n++) v[n] = a.v[n] * RIG_HALUS + bagiRig((b.v[n] - a.v[n]) * RIG_HALUS * u, RIG_PENUH);
  }
  v[z] = a.v[z] * RIG_HALUS;
  return { v, swap: a.swap };
}

// ---- dokumen: induk, sasaran anim, dan gambar pengganti disimpan sebagai id layer, jadi tahan ganti nama
const adaRig = d => !!(d.anims && d.anims.length) || d.layers.some(l => l.joint || l.parent);
const ikutRig = (d, l) => !!(l.joint || l.parent || (d.anims && d.anims.some(a => a.layer === l.id)));
const rentangTag = (d, n) => { const t = d.tags.find(t => t.name === n); return t ? [t.from, t.to] : RIG_SEMUA.includes(n) ? [0, d.ms.length - 1] : null; };
/// gerak yang rentang framenya sudah pasti
function jalurRig(d) {
  return (d.anims || []).map(a => { const r = rentangTag(d, a.tag), i = d.layers.findIndex(l => l.id === a.layer); return r && i >= 0 && a.keys.length ? { ...a, i, dari: r[0], sampai: r[1] } : null; }).filter(Boolean);
}
function kerangka(d) {
  const ke = id => { const i = d.layers.findIndex(l => l.id === id); return i < 0 ? null : i; }, dua = t => t ? [Math.round(t[0] * 2), Math.round(t[1] * 2)] : null;
  const L = d.layers.map(l => ({ sendi: dua(l.joint), ujung: dua(l.tip), induk: l.parent ? ke(l.parent) : null, tekuk: l.bend === 'right' ? 1 : l.bend ? -1 : 0, telapak: l.sole || 0, ikut: ikutRig(d, l) }));
  const urut = [], sisa = L.map((_, i) => i);
  for (; ;) {
    const j = sisa.findIndex(i => L[i].induk === null || urut.includes(L[i].induk));
    if (j < 0) { if (!sisa.length) break; L[sisa[0]].induk = null; continue; }
    urut.push(...sisa.splice(j, 1));
  }
  const sendi = i => L[i].sendi || (L[i].induk !== null ? sendi(L[i].induk) : [d.width, d.height]);
  return { L, urut, sendi, jalur: jalurRig(d) };
}

// ---- letak tiap layer di satu frame
function menghadapRig(lengan, arah, langkah) {
  let baik = null;
  for (let i = 0; i < 360 / langkah; i++) {
    const t = lipatSudut(i * langkah), r = putarTitik(t, lengan[0], lengan[1], 16), n = [-(r[0] * arah[0] + r[1] * arah[1]), Math.abs(t), t];
    if (!baik || kurangRig(n, baik)) baik = n;
  }
  return baik[2];
}
const kurangRig = (a, b) => a[0] !== b[0] ? a[0] < b[0] : a[1] !== b[1] ? a[1] < b[1] : a[2] < b[2];
function lututRig(k, ke, s, bawah, ujung, t, langkah) {
  const lutut = k.sendi(bawah), a = [lutut[0] - s[0], lutut[1] - s[1]], b = jarak2Rig(ujung, lutut) * 256, d = [16 * (t[0] - ke[0]), 16 * (t[1] - ke[1])];
  let baik = null;
  for (let i = 0; i < 360 / langkah; i++) {
    const r = lipatSudut(i * langkah), p = putarTitik(r, a[0], a[1], 16);
    if ((d[0] * p[1] - d[1] * p[0]) * k.L[bawah].tekuk > 0) continue;
    const n = [Math.abs(jarak2Rig(p, d) - b), Math.abs(r), r];
    if (!baik || kurangRig(n, baik)) baik = n;
  }
  return baik ? baik[2] : 0;
}
/// `diam`: gambar tiap layer sebelum bergerak, sejajar dengan d.layers
function poseLayer(d, f, diam, k = kerangka(d)) {
  const { L } = k, w = d.width, nilai = L.map((_, i) => { const j = k.jalur.find(j => j.i === i && f >= j.dari && f <= j.sampai); return j ? { reach: j.reach, ...nilaiKunci(j, f) } : null; });
  const kendali = L.map(() => null), telapak = L.map(() => null);
  L.forEach((l, i) => {
    const n = nilai[i];
    if (!n || !n.reach) return;
    const tulang = l.ujung ? i : l.induk;
    if (tulang === null) return;
    let ujung = l.ujung || k.sendi(i), ke = [ujung[0] + 2 * bagiRig(n.v[0], RIG_HALUS), ujung[1] + 2 * bagiRig(n.v[1], RIG_HALUS)];
    if (tulang === i && l.telapak > 0) {
      const y = Math.floor(ujung[1] / 2) + 1 - l.telapak, a = bagiRig(n.v[3], RIG_HALUS * 15) * 15;
      telapak[i] = { baris: y, putar: sisaRig(a, 360), dari: ujung, ke };
      const r = putarTitik(a, 0, 2 * y - ujung[1]);
      ke = utuhRig([ujung[0], 2 * y], [ke[0] + r[0], ke[1] + r[1]]); ujung = [ujung[0], 2 * y];
    }
    const dua = L[tulang].tekuk !== 0 ? L[tulang].induk : null;
    if (dua !== null) kendali[dua] = { atas: tulang, ujung, ke };
    kendali[tulang] = { ujung, ke, jauh: dua !== null ? 2 : 4 };
    if (tulang !== i) kendali[i] = { telapak: ke };
  });
  const o = L.map((_, i) => ({ putar: 0, dari: k.sendi(i), ke: k.sendi(i), urutan: 0, gambar: i, telapak: null })), mentah = L.map(() => 0);
  for (const i of k.urut) {
    const l = L[i], n = nilai[i];
    if (!l.ikut) continue;
    const v = !n ? [0, 0, 0, 0] : n.reach ? [n.v[3], 0, 0, n.v[2]] : n.v, s = k.sendi(i), p = l.induk !== null ? o[l.induk] : null;
    const langkah = kelipatanRig(jari2Rig(diam[i], w, s)), bulatkan = m => bagiRig(m, RIG_HALUS * langkah) * langkah;
    let ke = [...s], sudut;
    if (p) { const r = putarTitik(p.putar, s[0] - p.dari[0], s[1] - p.dari[1]); ke = utuhRig(s, [p.ke[0] + r[0], p.ke[1] + r[1]]); }
    ke[0] += 2 * bagiRig(v[1], RIG_HALUS); ke[1] += 2 * bagiRig(v[2], RIG_HALUS);
    const c = kendali[i];
    if (c && c.atas !== undefined) { sudut = lututRig(k, ke, s, c.atas, c.ujung, c.ke, langkah); mentah[i] = sudut * RIG_HALUS; }
    else if (c && c.ujung) {
      const lengan = [c.ujung[0] - s[0], c.ujung[1] - s[1]];
      sudut = menghadapRig(lengan, [c.ke[0] - ke[0], c.ke[1] - ke[1]], langkah); mentah[i] = sudut * RIG_HALUS;
      const r = putarTitik(sudut, lengan[0], lengan[1]), mau = utuhRig(s, [c.ke[0] - r[0], c.ke[1] - r[1]]);
      ke = ke.map((x, j) => x + jepitRig(mau[j] - x, -c.jauh, c.jauh));
    } else if (c) {
      mentah[i] = v[0]; sudut = bulatkan(v[0]);
      if (Math.abs(c.telapak[0] - ke[0]) <= 2 && Math.abs(c.telapak[1] - ke[1]) <= 2) ke = c.telapak;
    } else {
      mentah[i] = (p ? mentah[l.induk] : 0) + v[0];
      sudut = v[0] === 0 ? (p ? p.putar : 0) : bulatkan(mentah[i]);
    }
    const ganti = n && n.swap ? d.layers.findIndex(x => x.id === n.swap) : -1;
    o[i] = { putar: sisaRig(sudut, 360), dari: s, ke, urutan: bagiRig(v[3], RIG_HALUS) + (p ? p.urutan : 0), gambar: ganti >= 0 ? ganti : i, telapak: telapak[i], mentah: mentah[i] };
  }
  return o;
}

// ---- menaruh piksel
const DEKAT_RIG = [[0, -1], [-1, 0], [1, 0], [0, 1], [-1, -1], [1, -1], [-1, 1], [1, 1]], SISI_RIG = DEKAT_RIG.slice(0, 4);
const adaPx = (c, w, h, x, y) => x >= 0 && y >= 0 && x < w && y < h && c[(y * w + x) * 4 + 3] > 0;
const majuRig = (t, x, y) => { const r = putarTitik(t.putar, x - t.dari[0], y - t.dari[1]); return [Math.floor((t.ke[0] + r[0]) / 2), Math.floor((t.ke[1] + r[1]) / 2)]; };
function ciriRig(c, w, h, x, y) {
  if (x < 0 || y < 0 || x >= w || y >= h) return 0;
  const sisi = (x, y) => { let n = 0; for (const [a, b] of SISI_RIG) n += adaPx(c, w, h, x + a, y + b); return n; }, n = sisi(x, y);
  if (!adaPx(c, w, h, x, y)) return n > 2 ? 2 : 0;
  return n === 1 && SISI_RIG.some(([a, b]) => adaPx(c, w, h, x + a, y + b) && sisi(x + a, y + b) > 2) ? 1 : 0;
}
function gumpalRig(c, w, h) {
  const label = new Int32Array(w * h).fill(-1), banyak = [];
  for (let m = 0; m < w * h; m++) {
    if (!c[m * 4 + 3] || label[m] >= 0) continue;
    const n = banyak.length, antre = [m]; label[m] = n;
    for (let q = 0; q < antre.length; q++) {
      const x = antre[q] % w, y = Math.floor(antre[q] / w);
      for (let b = Math.max(0, y - 1); b <= Math.min(h - 1, y + 1); b++) for (let a = Math.max(0, x - 1); a <= Math.min(w - 1, x + 1); a++) {
        const j = b * w + a;
        if (c[j * 4 + 3] && label[j] < 0) { label[j] = n; antre.push(j); }
      }
    }
    banyak.push(antre.length);
  }
  return [label, banyak];
}
function taruhRig(asal, w, h, t) {
  const o = new Uint8Array(w * h * 4);
  let x0 = w, y0 = h, x1 = -1, y1 = -1;
  for (let i = 0; i < w * h; i++) if (asal[i * 4 + 3]) { const x = i % w, y = Math.floor(i / w); x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y); }
  if (x1 < 0) return o;
  if (!t.putar) {
    const dx = (t.ke[0] - t.dari[0]) / 2, dy = (t.ke[1] - t.dari[1]) / 2;
    for (let y = Math.max(y0, -dy); y <= Math.min(y1, h - 1 - dy); y++) for (let x = Math.max(x0, -dx); x <= Math.min(x1, w - 1 - dx); x++) {
      const a = (y * w + x) * 4; o.set(asal.subarray(a, a + 4), ((y + dy) * w + x + dx) * 4);
    }
    return o;
  }
  const sudut = [[2 * x0, 2 * y0], [2 * x1 + 2, 2 * y0], [2 * x0, 2 * y1 + 2], [2 * x1 + 2, 2 * y1 + 2]].map(p => majuRig(t, p[0], p[1]));
  const tepi = (v, n) => [jepitRig(Math.min(...v) - 2, 0, n), jepitRig(Math.max(...v) + 3, 0, n)], [kx0, kx1] = tepi(sudut.map(p => p[0]), w), [ky0, ky1] = tepi(sudut.map(p => p[1]), h);
  const lebar = x1 - x0 + 1, tinggi = y1 - y0 + 1, px = new Uint8Array(lebar * tinggi * 4), bw = kx1 - kx0;
  for (let y = y0; y <= y1; y++) px.set(asal.subarray((y * w + x0) * 4, (y * w + x0 + lebar) * 4), (y - y0) * lebar * 4);
  const r = ubahPiksel(px, lebar, tinggi, { dari: [t.dari[0] - 2 * x0, t.dari[1] - 2 * y0], ke: [t.ke[0] - 2 * kx0, t.ke[1] - 2 * ky0], derajat: t.putar, skala: [1, 1] }, bw, ky1 - ky0);
  for (let y = ky0; y < ky1; y++) o.set(r.subarray((y - ky0) * bw * 4, (y - ky0 + 1) * bw * 4), (y * w + kx0) * 4);
  rapikanPx(asal, o, w, h, t); sambungPx(asal, o, w, h, t);
  return o;
}
function rapikanPx(asal, o, w, h, t) {
  const lama = o.slice(), balik = { putar: -t.putar, dari: t.ke, ke: t.dari };
  for (let i = 0; i < w * h; i++) {
    const x = i % w, y = Math.floor(i / w), jenis = ciriRig(lama, w, h, x, y);
    if (!jenis) continue;
    const [a, b] = majuRig(balik, 2 * x + 1, 2 * y + 1);
    let asli = false;
    for (let q = -1; q < 2; q++) for (let p = -1; p < 2; p++) asli = asli || ciriRig(asal, w, h, a + p, b + q) === jenis;
    if (asli) continue;
    if (jenis === 1) { o.fill(0, i * 4, i * 4 + 4); continue; }
    const s = SISI_RIG.find(s => adaPx(lama, w, h, x + s[0], y + s[1])), j = ((y + s[1]) * w + x + s[0]) * 4;
    o.set(lama.subarray(j, j + 4), i * 4);
  }
}
function sambungPx(asal, o, w, h, t) {
  const semula = gumpalRig(asal, w, h)[1];
  if (gumpalRig(o, w, h)[1].length <= semula.length) return;
  const isi = (x, y) => adaPx(asal, w, h, x, y), di = p => p[0] >= 0 && p[1] >= 0 && p[0] < w && p[1] < h;
  for (let i = 0; i < w * h; i++) {
    const x = i % w, y = Math.floor(i / w);
    if (!isi(x, y) || [[0, 0], [-1, 0], [0, -1], [-1, -1]].some(([a, b]) => isi(x + a, y + b) && isi(x + a + 1, y + b) && isi(x + a, y + b + 1) && isi(x + a + 1, y + b + 1))) continue;
    const p = majuRig(t, 2 * x + 1, 2 * y + 1), j = (p[1] * w + p[0]) * 4;
    if (di(p) && !o[j + 3]) o.set(asal.subarray(i * 4, i * 4 + 4), j);
  }
  const [label, gabung] = gumpalRig(o, w, h), wakil = gabung.map((_, i) => i), akar = i => { while (wakil[i] !== i) i = wakil[i]; return i; };
  for (let i = 0; i < w * h; i++) {
    const x = i % w, y = Math.floor(i / w);
    if (!isi(x, y)) continue;
    for (const [dx, dy] of [[1, 0], [-1, 1], [0, 1], [1, 1]]) {
      if (!isi(x + dx, y + dy)) continue;
      const p = majuRig(t, 2 * x + 1, 2 * y + 1), q = majuRig(t, 2 * (x + dx) + 1, 2 * (y + dy) + 1);
      if (!di(p) || !di(q)) continue;
      let a = label[p[1] * w + p[0]], b = label[q[1] * w + q[0]];
      if (a < 0 || b < 0) continue;
      a = akar(a); b = akar(b);
      if (a === b) continue;
      wakil[Math.max(a, b)] = Math.min(a, b);
      const n = Math.max(Math.abs(q[0] - p[0]), Math.abs(q[1] - p[1]));
      for (let s = 1; s < n; s++) {
        const j = (p[1] + bagiRig((q[1] - p[1]) * s, n)) * w + p[0] + bagiRig((q[0] - p[0]) * s, n);
        if (label[j] < 0) { label[j] = Math.min(a, b); o.set(asal.subarray(i * 4, i * 4 + 4), j * 4); }
      }
    }
  }
  if (semula.includes(1)) return;
  const [l, banyak] = gumpalRig(o, w, h);
  if (banyak.length > semula.length) l.forEach((n, i) => { if (n >= 0 && banyak[n] === 1) o.fill(0, i * 4, i * 4 + 4); });
}
function lebarSendi(c, w, h, s) {
  const isi = (x, y) => adaPx(c, w, h, x, y), a = Math.floor(s[0] / 2), b = Math.floor(s[1] / 2), p = [[a, b], [a - 1, b], [a, b - 1], [a - 1, b - 1]].find(p => isi(p[0], p[1]));
  if (!p) return 3;
  const runtun = (dx, dy) => { let n = 1; for (const k of [1, -1]) for (let i = 1; i < 13 && isi(p[0] + k * i * dx, p[1] + k * i * dy); i++) n++; return n; };
  return Math.min(runtun(1, 0), runtun(0, 1), Math.floor(Math.min(runtun(1, 1), runtun(1, -1)) * 7 / 5), 12);
}
/// tutup celah di antara anak dan induknya dengan warna anaknya; daftar [piksel, asalnya di anak]
function tambalRig(anak, induk, w, h, s, lebar) {
  const o = [], r = lebar + 1, x0 = Math.floor(s[0] / 2), y0 = Math.floor(s[1] / 2), A = (x, y) => adaPx(anak, w, h, x, y), I = (x, y) => adaPx(induk, w, h, x, y);
  for (let y = Math.max(0, y0 - r); y <= Math.min(h - 1, y0 + r); y++) for (let x = Math.max(0, x0 - r); x <= Math.min(w - 1, x0 + r); x++) {
    if (jarak2Rig([2 * x + 1, 2 * y + 1], s) > r * r || A(x, y) || I(x, y)) continue;
    const d = DEKAT_RIG.find(d => A(x + d[0], y + d[1]));
    if (!d || !DEKAT_RIG.some(d => I(x + d[0], y + d[1])) || SISI_RIG.filter(([a, b]) => A(x + a, y + b) || I(x + a, y + b)).length < 2) continue;
    o.push([y * w + x, (y + d[1]) * w + x + d[0]]);
  }
  return o.map(([ke, dari]) => [ke, anak.slice(dari * 4, dari * 4 + 4)]);
}
/// Gambar semua layer di frame f sesudah berpose. `cels.urutan` berisi geseran urutan layer.
function berpose(d, f, diam, cels) {
  if (!adaRig(d)) return cels;
  const k = kerangka(d), pose = poseLayer(d, f, diam, k), { width: w, height: h } = d, sama = (a, b) => a[0] === b[0] && a[1] === b[1];
  if (pose.every((l, i) => !l.putar && sama(l.dari, l.ke) && !l.urutan && l.gambar === i && (!l.telapak || (!l.telapak.putar && sama(l.telapak.dari, l.telapak.ke))))) return cels;
  const isi = cels.map(c => c || new Uint8Array(w * h * 4));
  const jadi = pose.map((l, i) => {
    const asal = isi[l.gambar], s = k.L[l.gambar].sendi, dari = l.gambar !== i && s ? s : l.dari, ke = l.ke.map((v, j) => v - sisaRig(v - dari[j], 2)), t = { putar: l.putar, dari, ke };
    if (!l.telapak) return t.putar || !sama(dari, ke) ? taruhRig(asal, w, h, t) : asal;
    const p = l.telapak, atas = asal.slice(), bawah = asal.slice(), batas = jepitRig(p.baris, 0, h) * w * 4;
    atas.fill(0, batas); bawah.fill(0, 0, batas);
    const c = taruhRig(atas, w, h, t), b = taruhRig(bawah, w, h, p), r = putarTitik(p.putar, 0, 2 * p.baris - p.dari[1]);
    for (const [j, v] of tambalRig(c, b, w, h, [p.ke[0] + r[0], p.ke[1] + r[1]], lebarSendi(atas, w, h, [p.dari[0], 2 * p.baris - 1]))) c.set(v, j * 4);
    for (let j = 0; j < b.length; j += 4) if (b[j + 3]) c.set(b.subarray(j, j + 4), j);
    return c;
  });
  pose.forEach((a, i) => {
    const p = k.L[i].induk;
    if (p === null || !k.L[i].sendi) return;
    const b = pose[p], r = putarTitik(b.putar, a.dari[0] - b.dari[0], a.dari[1] - b.dari[1]);
    if (a.putar === b.putar && sama(a.ke, utuhRig(a.dari, [b.ke[0] + r[0], b.ke[1] + r[1]]))) return;
    const t = tambalRig(jadi[i], jadi[p], w, h, a.ke, lebarSendi(isi[a.gambar], w, h, a.dari));
    if (t.length && jadi[i] === isi[a.gambar]) jadi[i] = jadi[i].slice();
    for (const [j, v] of t) jadi[i].set(v, j * 4);
  });
  const o = jadi.map((c, i) => c === isi[i] ? cels[i] : c);
  o.urutan = pose.map(l => l.urutan);
  return o;
}
/// urutan menggambar dari belakang ke depan, aturannya sama dengan z-index di Aseprite
function urutRig(l, z) {
  if (!z || z.every(v => !v)) return l;
  const u = z.map((v, i) => { v = jepitRig(v, -i, 64); return [i + v, v, i]; });
  return u.sort((a, b) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2]).map(t => l[t[2]]);
}

// ---- perubahan pada kunci; semuanya mengembalikan daftar baru, jadi undo cukup menyimpan rujukan
const panjangTag = (d, n) => { const r = rentangTag(d, n); return r ? r[1] - r[0] + 1 : 0; };
const nilaiBulat = (j, t) => { const n = nilaiKunci({ ...j, dari: 0 }, t - 1); return { f: t, v: n.v.map(v => bagiRig(v, RIG_HALUS)), swap: n.swap || null }; };
/// taruh satu kunci; gerak berulang memakai nilai yang sama di awal dan di awal putaran berikutnya
function taruhKunci(a, k, n, sambung) {
  const keys = a.keys.filter(x => x.f !== k.f);
  keys.push(k);
  if (sambung && (k.f === 1 || k.f === n + 1)) for (const f of [1, n + 1]) { const i = keys.findIndex(x => x.f === f); if (i >= 0) keys[i] = { ...k, f }; else keys.push({ ...k, f }); }
  return { ...a, keys: keys.sort((x, y) => x.f - y.f) };
}
/// gerak yang sama, terlambat setengah putaran
function setengahPutaran(a, n) {
  const h = Math.floor(n / 2), f = new Set([1, n + 1]);
  for (const k of a.keys) if (k.f <= n) f.add((k.f - 1 + h) % n + 1);
  return { ...a, keys: [...f].sort((x, y) => x - y).map(f => ({ ...nilaiBulat(a, sisaRig(f - 1 - h, n) + 1), f })) };
}
/// Kunci mengikuti susunan frame baru. `asal[i]`: frame lama di tempat i, null untuk frame baru.
function geserAnims(d, tags, asal) {
  const baru = { ...d, tags, ms: asal };
  return (d.anims || []).map(a => {
    const r = rentangTag(d, a.tag), q = rentangTag(baru, a.tag);
    if (!r || !q) return a;
    const n = r[1] - r[0] + 1, m = q[1] - q[0] + 1;
    return { ...a, keys: a.keys.map(k => { const i = k.f > n ? m : asal.indexOf(r[0] + k.f - 1) - q[0]; return i < 0 || i > m ? null : { ...k, f: i + 1 }; }).filter(Boolean).sort((x, y) => x.f - y.f) };
  }).filter(a => a.keys.length);
}
/// buang gerak yang layer, tag, atau framenya sudah tidak ada
const rapikanAnims = d => (d.anims || []).map(a => ({ ...a, keys: a.keys.filter(k => k.f <= panjangTag(d, a.tag) + 1) })).filter(a => a.keys.length && d.layers.some(l => l.id === a.layer));
/// layer bersendi cukup dilukis sekali untuk semua frame; yang lain mengikuti rentang move=
const rentangCel = (d, l) => ikutRig(d, l) ? [{ dari: 0, sampai: d.ms.length - 1 }] : gerakAktif(d, l);
// di resep layer disebut dengan namanya
const namaLayer = (d, id) => { const l = d.layers.find(l => l.id === id); return l ? l.name : null; };
const kolomRig = (d, l) => ({ joint: l.joint || null, tip: l.tip || null, parent: l.parent ? namaLayer(d, l.parent) : null, bend: l.bend || null, sole: l.sole || 0 });
const kirimAnims = d => (d.anims || []).filter(a => namaLayer(d, a.layer) && rentangTag(d, a.tag)).map(a => ({ ...a, layer: namaLayer(d, a.layer), keys: a.keys.map(k => ({ f: k.f, v: k.v, swap: k.swap ? namaLayer(d, k.swap) : null })) }));
function terimaRig(layers, j, anims) {
  const id = n => { const l = layers.find(l => l.name === n); return l ? l.id : null; };
  return {
    layers: layers.map(l => { const x = j.find(x => x.name === l.name); return x ? { ...l, joint: x.joint || null, tip: x.tip || null, parent: x.parent ? id(x.parent) : null, bend: x.bend || null, sole: x.sole || 0 } : l; }),
    anims: (anims || []).map(a => ({ ...a, layer: id(a.layer), keys: a.keys.map(k => ({ ...k, swap: k.swap ? id(k.swap) : null })) })),
  };
}
const SEBERANG = [['kiri', 'kanan'], ['left', 'right'], ['belakang', 'depan'], ['back', 'front'], ['far', 'near'], ['jauh', 'dekat'], ['_l', '_r']];
function seberangLayer(d, l) {
  for (const [a, b] of SEBERANG) for (const [x, y] of [[a, b], [b, a]]) if (l.name.includes(x)) { const m = d.layers.find(k => k.name === l.name.replace(x, y)); if (m && m.id !== l.id) return m; }
  return null;
}

/// Alat Rig di editor gambar. `ruang` memberi akses ke dokumen, kanvas, dan undo milik editor.
function Rig2d(ruang) {
  const buat = el, { kanvas } = ruang, $ = id => document.getElementById(id);
  let atur = false, tarik = null, papanPose = null, sambung = true, sibukApi = false, kunciPilih = null;
  const doc = () => ruang.doc(), indeks = () => doc().layers.indexOf(ruang.layer());
  const diamKini = () => celTampil(doc(), ruang.f(), true);
  /// tag yang sedang dikerjakan: yang sudah menggerakkan layer ini, lalu yang memuat frame ini
  function tagKini(id) {
    const d = doc(), f = ruang.f(), a = jalurRig(d).find(j => j.layer === id && f >= j.dari && f <= j.sampai);
    if (a) return a.tag;
    const t = d.tags.find(t => f >= t.from && f <= t.to);
    return t ? t.name : 'all';
  }
  const gerakKini = id => { const t = tagKini(id); return (doc().anims || []).find(a => a.layer === id && a.tag === t) || null; };
  const frameTag = t => ruang.f() - rentangTag(doc(), t)[0] + 1;
  const kosong = { v: [0, 0, 0, 0], swap: null };
  const nilaiKini = id => { const a = gerakKini(id); return a ? nilaiBulat(a, frameTag(a.tag)) : kosong; };
  /// sumbu yang dipakai: letak telapak untuk kaki, sudut untuk yang lain
  const capai = l => { const a = gerakKini(l.id); return a ? a.reach : !!(l.sole && l.tip); };
  /// dokumen baru dengan satu kunci di frame ini
  function denganKunci(d, l, ubahan, reach = capai(l)) {
    const t = tagKini(l.id), n = panjangTag(d, t), f = frameTag(t), lama = (d.anims || []).find(a => a.layer === l.id && a.tag === t);
    let a = lama || { tag: t, layer: l.id, reach, ease: reach ? 'linear' : 'inout', keys: n > 1 ? [{ f: 1, ...kosong }, { f: n + 1, ...kosong }] : [] };
    const k = a.keys.length ? nilaiBulat(a, f) : { f, ...kosong }, u = ubahan(k.v.slice(), k);
    const v = u.v.map(x => jepitRig(Math.round(x), -720, 720));
    a = taruhKunci(a, { f, v, swap: u.swap === undefined ? k.swap : u.swap }, n, sambung && n > 1);
    return { ...d, anims: lama ? d.anims.map(x => x === lama ? a : x) : [...(d.anims || []), a] };
  }
  const setel = (l, f) => { ruang.berhenti(); ruang.ubah(ruang.rapikan(denganKunci(ruang.lebarkan(doc()), l, f))); kunciPilih = l.id; };
  const ubahGerak = f => { const l = ruang.layer(), a = gerakKini(l.id); if (a) ruang.ubah({ anims: doc().anims.map(x => x === a ? f(x) : x).filter(Boolean) }); };
  function ubahSendi(id, baru) {
    ruang.berhenti();
    const d = ruang.lebarkan(doc());
    ruang.ubah(ruang.rapikan({ ...d, layers: d.layers.map(l => l.id === id ? { ...l, ...baru } : l) }));
  }

  // ---- tebakan dan gerak jadi, dihitung mesin supaya sama dengan yang dipakai AI agent
  async function minta(aksi, ulang) {
    if (sibukApi) return;
    sibukApi = true; ruang.berhenti(); panel();
    try {
      let d = doc();
      const mulaiDari = d;
      if (ulang) d = { ...d, layers: d.layers.map(l => ({ ...l, joint: null, tip: null, parent: null, bend: null, sole: 0 })) };
      const r = await ruang.api('/api/rig2d', { ...await ruang.bungkus(d), action: aksi });
      if (doc() !== mulaiDari) return ruang.pita('Gambarnya berubah selagi geraknya dihitung. Coba sekali lagi.', ['Tutup', () => ruang.pita()]);
      d = ruang.lebarkan(d);
      const n = d.ms.length, tambah = r.ms.length - n, isi = (a, v) => a && [...a, ...Array(Math.max(0, tambah)).fill(v)];
      const layers = d.layers.map(l => { const x = r.layers.find(x => x.name === l.name); return { ...l, move: x ? x.move : l.move, anchor: x ? x.anchor : l.anchor, cels: isi(l.cels, l.cels[0]) }; });
      const baru = terimaRig(layers, r.layers, r.anims);
      ruang.ubah(ruang.rapikan({ ...d, ms: r.ms, tags: r.tags, frameMap: isi(d.frameMap, d.frameMap[0]), outlineCels: isi(d.outlineCels, null), outlineStill: isi(d.outlineStill, null), ...baru }));
      ruang.pita();
      const t = aksi !== 'tebak' && r.tags.find(t => t.name === aksi || t.name === r.tag);
      atur = aksi === 'tebak';
      if (t) ruang.mulai(t); else ruang.segar();
    } catch (e) { ruang.pita(e.message, ['Tutup', () => ruang.pita()]); } finally { sibukApi = false; if (doc()) { panel(); opsi(); } }
  }

  // ---- tuas di kanvas
  const ujungJauh = new WeakMap();
  /// titik terjauh gambar dari sendinya, untuk layer yang ujungnya tidak ditulis
  function ujungLayer(l, c) {
    if (l.tip) return [l.tip[0] * 2, l.tip[1] * 2];
    if (!c || !l.joint) return null;
    const s = [l.joint[0] * 2, l.joint[1] * 2], k = s.join(), simpan = ujungJauh.get(c);
    if (simpan && simpan.k === k) return simpan.p;
    let baik = -1, p = null;
    for (let i = 0; i * 4 < c.length; i++) if (c[i * 4 + 3]) { const q = [2 * (i % doc().width) + 1, 2 * Math.floor(i / doc().width) + 1], j = jarak2Rig(q, s); if (j > baik) { baik = j; p = q; } }
    ujungJauh.set(c, { k, p });
    return p;
  }
  /// letak sendi dan ujung tiap layer, dalam setengah piksel
  function tuas() {
    const d = doc(), diam = diamKini(), pose = atur ? null : poseLayer(d, ruang.f(), diam);
    return d.layers.map((l, i) => {
      if (!l.joint || !l.visible) return null;
      const u = ujungLayer(l, diam[i]), s = [l.joint[0] * 2, l.joint[1] * 2];
      if (!pose) return { l, i, s, u };
      const p = pose[i], r = u && putarTitik(p.putar, u[0] - s[0], u[1] - s[1]);
      return { l, i, s: p.ke, u: p.telapak ? p.telapak.ke : u && [p.ke[0] + r[0], p.ke[1] + r[1]], p };
    }).filter(Boolean);
  }
  const keLayar = p => { const { z, ox, oy } = ruang.tampilan(); return [ox + p[0] / 2 * z, oy + p[1] / 2 * z]; };
  const dariLayar = (x, y) => { const { z, ox, oy } = ruang.tampilan(); return [(x - ox) / z * 2, (y - oy) / z * 2]; };
  function gambar(ctx, aksen) {
    const d = doc(), T = ruang.tampilan().tirus, pilih = ruang.layer().id, t = tuas();
    const garis = (a, b, w, l) => { ctx.strokeStyle = w; ctx.lineWidth = l * T; ctx.beginPath(); ctx.moveTo(...a); ctx.lineTo(...b); ctx.stroke(); };
    const bulat = ([x, y], r, isi) => { ctx.beginPath(); ctx.arc(x, y, r * T, 0, 7); ctx.fillStyle = isi; ctx.fill(); ctx.strokeStyle = '#000'; ctx.lineWidth = 1.5 * T; ctx.stroke(); };
    ctx.save(); ctx.lineCap = 'round';
    for (const x of t) {
      const s = keLayar(x.s), on = x.l.id === pilih;
      if (x.u) { garis(s, keLayar(x.u), '#000a', on ? 5 : 4); garis(s, keLayar(x.u), on ? aksen : '#fffc', on ? 3 : 2); }
      const p = t.find(y => y.l.id === x.l.parent);
      // garis putus dari sendi ke induknya, supaya jelas menempel ke mana
      if (p && atur && !(p.u && jarak2Rig(p.u, x.s) < 9)) { ctx.setLineDash([3 * T, 4 * T]); garis(s, keLayar(p.s), '#fff8', 1); ctx.setLineDash([]); }
    }
    for (const x of t) {
      const on = x.l.id === pilih;
      if (x.u) { const [a, b] = keLayar(x.u), r = (on ? 5 : 4) * T; ctx.fillStyle = on ? aksen : '#fff'; ctx.strokeStyle = '#000'; ctx.lineWidth = 1.5 * T; ctx.beginPath(); ctx.rect(a - r, b - r, 2 * r, 2 * r); ctx.fill(); ctx.stroke(); }
      bulat(keLayar(x.s), on ? 5.5 : 4, on ? aksen : '#fff');
    }
    if (tarik && tarik.teks) { ctx.font = `600 ${13 * T}px "Segoe UI", sans-serif`; ctx.lineWidth = 3 * T; ctx.strokeStyle = '#000a'; ctx.fillStyle = '#fff'; ctx.strokeText(tarik.teks, tarik.x + 16 * T, tarik.y - 12 * T); ctx.fillText(tarik.teks, tarik.x + 16 * T, tarik.y - 12 * T); }
    ctx.restore();
    return d;
  }
  function kena(x, y) {
    const T = ruang.tampilan().tirus, pilih = ruang.layer().id;
    let baik = null;
    for (const t of tuas()) for (const [jenis, p] of [['ujung', t.u], ['sendi', t.s]]) {
      if (!p) continue;
      const [a, b] = keLayar(p), j = Math.hypot(a - x, b - y) - (t.l.id === pilih ? 3 * T : 0) - (jenis === 'ujung' ? T : 0);
      if (j < 11 * T && (!baik || j < baik.j)) baik = { j, t, jenis };
    }
    return baik;
  }
  /// layer paling depan yang pikselnya ditunjuk
  function layerDi(x, y) {
    const d = doc(), cels = celTampil(d, ruang.f(), atur), p = dariLayar(x, y).map(v => Math.floor(v / 2));
    const l = urutRig(d.layers.map((l, i) => ({ l, c: cels[i] })), cels.urutan).filter(t => t.l.visible && t.c && adaPx(t.c, d.width, d.height, p[0], p[1]));
    return l.length ? l[l.length - 1].l : null;
  }
  function turun(x, y, e) {
    if (e.button !== 0) return;
    if (!adaRig(doc())) return ruang.pita('Tokoh ini belum punya rig.', ['Pasang rig otomatis', () => minta('tebak')], ['Tutup', () => ruang.pita()]);
    const k = kena(x, y), l = k ? k.t.l : layerDi(x, y);
    if (!l) return;
    ruang.pilih(l.id);
    if (!ikutRig(doc(), l)) return panel();
    // layer tanpa sendi sendiri, misalnya mata, digerakkan lewat induknya
    let g = l;
    while (!g.joint && g.parent) g = doc().layers.find(q => q.id === g.parent) || { joint: true };
    const t = tuas().find(q => q.l.id === g.id);
    if (!t) return panel();
    tarik = { l: g, t, jenis: k ? k.jenis : 'badan', x0: x, y0: y, x, y, awal: ruang.potret(), jalan: false };
    panel(); ruang.segar();
  }
  const sudutKe = (a, b) => Math.atan2(b[1] - a[1], b[0] - a[0]) * 180 / Math.PI;
  /// sudut lokal supaya sudut dunianya menjadi `mau`, sedekat mungkin dengan kunci yang ada
  const lokal = (d, l, mau, pose, lama) => { const p = d.layers.findIndex(q => q.id === l.parent), v = mau - (p < 0 ? 0 : pose[p].mentah / RIG_HALUS); return Math.round(lama + lipatSudut(Math.round(v - lama))); };
  function gerak(x, y, e) {
    if (!tarik) return;
    const g = tarik, d = g.awal.doc, L = d.layers.find(l => l.id === g.l.id), i = d.layers.indexOf(L), { z, tirus } = ruang.tampilan();
    if (!g.jalan && Math.hypot(x - g.x0, y - g.y0) < 3 * tirus) return;
    g.jalan = true; g.x = x; g.y = y;
    const dx = (x - g.x0) / z, dy = (y - g.y0) / z, geser = [Math.round(dx), Math.round(dy)];
    if (atur) {
      const s = v => Math.round(v * 2) / 2, kunci = g.jenis === 'ujung' && L.tip ? 'tip' : 'joint', baru = [0, 1].map(n => jepitRig(s(L[kunci][n] + [dx, dy][n]), 0, [d.width, d.height][n]));
      g.teks = baru.join(', ');
      ruang.pasang({ ...d, layers: d.layers.map(l => l === L ? { ...l, [kunci]: baru } : l) });
      return ruang.segar();
    }
    const pose = poseLayer(d, ruang.f(), celTampil(d, ruang.f(), true)), pindah = (l, v) => { g.teks = `${v[0]}, ${v[1]}`; return v; };
    const induk = d.layers.find(l => l.id === L.parent), kaki = d.layers.find(l => l.parent === L.id && capai(l) && l.bend);
    let baru;
    if (capai(L) || (kaki && g.jenis !== 'sendi')) {
      // kaki yang menapak: yang diatur letak telapaknya
      baru = denganKunci(d, capai(L) ? L : kaki, v => { pindah(L, [v[0] + geser[0], v[1] + geser[1]]); return { v: [v[0] + geser[0], v[1] + geser[1], v[2], v[3]] }; }, true);
    } else if (!induk || e.shiftKey || (g.jenis === 'sendi' && !induk.parent)) {
      baru = denganKunci(d, L, v => { pindah(L, [v[1] + geser[0], v[2] + geser[1]]); return { v: [v[0], v[1] + geser[0], v[2] + geser[1], v[3]] }; });
    } else if (L.bend && induk.joint && L.tip && g.jenis !== 'sendi') {
      // dua tulang mengikuti tangan, sikunya ke arah bend=
      const k = kerangka(d), a = d.layers.indexOf(induk), ke = pose[a].ke, s = k.sendi(a), s2 = k.sendi(i), u = k.L[i].ujung, t = [g.t.u[0] + 2 * dx, g.t.u[1] + 2 * dy];
      const A = lututRig(k, ke, s, i, u, t, 1), r = putarTitik(A, s2[0] - s[0], s2[1] - s[1]), B = menghadapRig([u[0] - s2[0], u[1] - s2[1]], [t[0] - ke[0] - r[0], t[1] - ke[1] - r[1]], 1);
      baru = denganKunci(d, induk, v => ({ v: [lokal(d, induk, A, pose, v[0]), v[1], v[2], v[3]] }), false);
      baru = denganKunci(baru, L, v => ({ v: [Math.round(v[0] + lipatSudut(B - A - v[0])), v[1], v[2], v[3]] }), false);
      g.teks = `${lipatSudut(A)}°, ${lipatSudut(B - A)}°`;
    } else {
      // memutar: sendi yang ditarik memutar tulang di atasnya
      const M = g.jenis === 'sendi' ? induk : L, m = d.layers.indexOf(M), p = pose[m].ke, a = dariLayar(g.x0, g.y0), b = dariLayar(x, y);
      baru = denganKunci(d, M, v => { const s = v[0] + lipatSudut(Math.round(sudutKe(p, b) - sudutKe(p, a))); g.teks = `${s}°`; return { v: [s, v[1], v[2], v[3]] }; }, false);
    }
    ruang.pasang(baru); ruang.segar(); angka();
  }
  function lepas(batal) {
    if (!tarik) return;
    const g = tarik; tarik = null;
    if (!g.jalan || batal) { if (g.jalan) ruang.pasang(g.awal.doc); return ruang.segar(); }
    kunciPilih = g.l.id;
    // gambar yang sama cukup disimpan sekali begitu layernya ikut rig
    const d = ruang.rapikan(doc());
    ruang.pasang(d); ruang.catat(g.awal); ruang.berubah(); ruang.panel();
  }

  // ---- pose: salin, tempel, dan ke sisi lain
  function salinPose() {
    const d = doc();
    papanPose = d.layers.filter(l => gerakKini(l.id)).map(l => ({ id: l.id, reach: gerakKini(l.id).reach, ...nilaiKini(l.id) }));
    panel();
  }
  function tempelPose() {
    let d = doc();
    for (const p of papanPose) {
      const l = d.layers.find(l => l.id === p.id), a = l && gerakKini(l.id);
      if (l && (!a || a.reach === p.reach)) d = denganKunci(d, l, () => ({ v: p.v, swap: p.swap }), p.reach);
    }
    ruang.ubah({ anims: d.anims });
  }
  /// tokoh menghadap kamera: sisi kiri dan kanan bercermin, jadi sudutnya dibalik
  function bercermin(a, b) {
    if (a.bend && b.bend) return a.bend !== b.bend;
    const d = doc(), p = d.layers.findIndex(l => l.id === a.parent), c = p >= 0 && diamKini()[p];
    if (!c || !a.joint || !b.joint) return false;
    const k = badan([c], d.width, d.height).kotak(), t = (k[0] + k[2] + 1) / 2;
    return (a.joint[0] - t) * (b.joint[0] - t) < 0 && Math.abs(a.joint[0] - b.joint[0]) > 0.7 * (k[2] - k[0] + 1);
  }
  function keSeberang(bergantian) {
    const d = doc(), l = ruang.layer(), lawan = seberangLayer(d, l), a = gerakKini(l.id), n = panjangTag(d, a.tag), s = bercermin(l, lawan) ? -1 : 1;
    let b = { ...a, layer: lawan.id, keys: a.keys.map(k => ({ ...k, v: a.reach ? [s * k.v[0], k.v[1], k.v[2], s * k.v[3]] : [s * k.v[0], s * k.v[1], k.v[2], k.v[3]] })) };
    if (bergantian) b = setengahPutaran(b, n);
    ruang.ubah(ruang.rapikan({ ...d, anims: [...d.anims.filter(x => !(x.layer === lawan.id && x.tag === a.tag)), b] }));
  }
  function hapusKunci() {
    const l = ruang.layer(), a = gerakKini(l.id);
    if (!a) return;
    const f = frameTag(a.tag), n = panjangTag(doc(), a.tag);
    // kunci pertama berpasangan dengan awal putaran berikutnya
    ubahGerak(a => { const keys = a.keys.filter(k => k.f !== f && !(f === 1 && sambung && k.f === n + 1)); return keys.length ? { ...a, keys } : null; });
  }
  const punyaKunci = () => { const a = gerakKini(ruang.layer().id); return !!a && a.keys.some(k => k.f === frameTag(a.tag)); };

  // ---- bilah, panel, dan garis waktu
  function opsi() {
    const ada = adaRig(doc()), b = (t, on, tip, f) => buat('button', { className: 'pil', tekan: on, data: { tip }, onclick: f }, t);
    return ada ? [b('Pose', !atur, 'Tarik tangan, kaki, atau badan di frame ini', () => mode(false)), b('Sendi', atur, 'Betulkan letak titik putar di gambar aslinya', () => mode(true)), buat('i'),
      tombolIkon('kunci', 'Simpan pose layer ini sebagai kunci', () => setel(ruang.layer(), v => ({ v })), { disabled: atur || !ikutRig(doc(), ruang.layer()) }),
      tombolIkon('buang', 'Hapus kunci di frame ini (Delete)', hapusKunci, { disabled: atur || !punyaKunci() }),
      tombolIkon('ulang', 'Berulang mulus\nPose awal dan akhir selalu dibuat sama', () => { sambung = !sambung; ruang.opsi(); }, { tekan: sambung })]
      : [buat('button', { className: 'btn utama', textContent: 'Pasang rig otomatis', disabled: sibukApi, onclick: () => minta('tebak') })];
  }
  function mode(a) { ruang.berhenti(); atur = a; ruang.opsi(); panel(); ruang.segar(); }
  const baris = (nama, ...isi) => [buat('label', {}, nama), ...isi];
  function angkaMasuk(nama, nilai, ganti, min = -720, max = 720, step = 1) {
    return buat('input', { type: 'number', min, max, step, value: nilai, label: nama, data: { angka: nama }, onchange: e => { const v = Number(e.target.value); if (e.target.value !== '' && Number.isFinite(v)) ganti(jepitRig(v, min, max)); else panel(); } });
  }
  function pilihan(nama, daftar, nilai, ganti) {
    const s = buat('select', { label: nama, onchange: () => ganti(s.value) }, ...daftar.map(([v, t]) => buat('option', { value: v, textContent: t })));
    s.value = nilai; return s;
  }
  const GERAK_JADI = [['jalan', 'Buat jalan'], ['lari', 'Buat lari'], ['diam', 'Buat diam'], ['serang', 'Buat serang'], ['lompat', 'Buat lompat'], ['sakit', 'Buat terpukul']];
  /// selama ditarik hanya angkanya yang diperbarui
  function angka() {
    const l = ruang.layer(), n = nilaiKini(l.id).v, r = capai(l), isi = r ? { X: n[0], Y: n[1], Putar: n[3] } : { Putar: n[0], X: n[1], Y: n[2] };
    $('panelRig').querySelectorAll('[data-angka]').forEach(e => { if (isi[e.dataset.angka] !== undefined) e.value = isi[e.dataset.angka]; });
  }
  function panel() {
    const P = $('panelRig'), aktif = ruang.aktif();
    P.hidden = !aktif; $('kunciRig').hidden = !aktif || !adaRig(doc()) || doc().ms.length < 2;
    if (!aktif) return;
    const d = doc(), l = ruang.layer(), ada = adaRig(d), o = [buat('h2', { textContent: 'Rig' })];
    if (!ada) o.push(buat('p', { textContent: 'Sendi ditebak dari nama dan letak layer, misalnya badan, kepala, lengan_kiri, kaki_kanan. Gambarnya tidak berubah.' }), buat('button', { className: 'btn utama', textContent: 'Pasang rig otomatis', disabled: sibukApi, onclick: () => minta('tebak') }));
    else if (atur) panelSendi(o, d, l); else panelPose(o, d, l);
    o.push(buat('h3', { textContent: 'Gerak jadi' }), buat('div', { className: 'deret' }, ...GERAK_JADI.map(([a, t]) => buat('button', { className: 'btn', textContent: t, disabled: sibukApi, onclick: () => minta(a) }))),
      buat('p', { textContent: 'Kuncinya bisa diubah sesudahnya. Membuat lagi mengganti gerak bernama sama.' }));
    P.replaceChildren(...o);
    lajur();
  }
  function panelSendi(o, d, l) {
    const anak = id => { const k = []; for (const x of d.layers) if (x.parent === id) k.push(x.id, ...anak(x.id)); return k; };
    let turunan; try { turunan = anak(l.id); } catch { turunan = []; }
    const titik = (nama, kunci) => [buat('label', {}, nama), buat('div', { className: 'dua' }, ...[0, 1].map(n => angkaMasuk(`${nama} ${'XY'[n]}`, l[kunci][n], v => ubahSendi(l.id, { [kunci]: l[kunci].map((x, i) => i === n ? Math.round(v * 2) / 2 : x) }), 0, 512, 0.5)))];
    const tengah = () => { const c = diamKini()[indeks()]; if (!c || celKosong(c)) return [d.width / 2, d.height / 2]; const k = badan([c], d.width, d.height).kotak(); return [(k[0] + k[2] + 1) / 2, k[1] + 0.5]; };
    o.push(buat('div', { className: 'isi' }, ...baris('Layer', buat('b', { textContent: l.name })),
      ...baris('Menempel di', pilihan('Menempel di', [['', 'Tidak ada'], ...d.layers.filter(x => x !== l && !turunan.includes(x.id)).map(x => [x.id, x.name])], l.parent || '', v => ubahSendi(l.id, { parent: v ? Number(v) : null }))),
      ...(l.joint ? titik('Sendi', 'joint') : []), ...(l.joint && l.tip ? titik('Ujung', 'tip') : []),
      ...(l.joint && l.parent ? baris('Lutut atau siku', pilihan('Lutut atau siku', [['', 'Bukan'], ['right', 'Menekuk ke kanan'], ['left', 'Menekuk ke kiri']], l.bend || '', v => ubahSendi(l.id, { bend: v || null }))) : []),
      ...(l.tip ? baris('Telapak datar', angkaMasuk('Telapak datar', l.sole || 0, v => ubahSendi(l.id, { sole: Math.round(v) }), 0, 64)) : [])),
    buat('div', { className: 'deret' },
      l.joint ? buat('button', { className: 'btn', textContent: l.tip ? 'Tanpa ujung' : 'Beri ujung', onclick: () => ubahSendi(l.id, l.tip ? { tip: null, sole: 0 } : { tip: (ujungLayer(l, diamKini()[indeks()]) || [l.joint[0] * 2, l.joint[1] * 2]).map(v => v / 2) }) }) : buat('button', { className: 'btn', textContent: 'Beri sendi', onclick: () => ubahSendi(l.id, { joint: tengah() }) }),
      l.joint ? buat('button', { className: 'btn', textContent: 'Lepas sendi', onclick: () => ubahSendi(l.id, { joint: null, tip: null, bend: null, sole: 0 }) }) : null,
      buat('button', { className: 'btn', textContent: 'Tebak ulang semua', disabled: sibukApi, onclick: () => minta('tebak', true) })),
    buat('p', { textContent: 'Tarik bulatan untuk memindah sendi dan kotak untuk memindah ujungnya. Telapak datar: baris piksel sepatu yang tidak ikut miring.' }));
  }
  function panelPose(o, d, l) {
    if (!ikutRig(d, l)) return o.push(buat('p', { textContent: `Layer "${l.name}" belum ikut rig. Beri sendi atau tempat menempel lewat tombol Sendi.` }));
    const a = gerakKini(l.id), n = nilaiKini(l.id), r = capai(l), t = tagKini(l.id), lawan = seberangLayer(d, l);
    const ke = i => v => setel(l, x => { x[i] = v; return { v: x }; }), [iy, ix, ip, iz] = r ? [1, 0, 3, 2] : [2, 1, 0, 3];
    let mulaiGeser = true;
    const geser = buat('input', { type: 'range', min: -180, max: 180, value: lipatSudut(n.v[ip]), label: 'Geser putaran', oninput: () => {
      if (mulaiGeser) { ruang.berhenti(); ruang.catat(); mulaiGeser = false; }
      ruang.pasang(denganKunci(doc(), l, x => { x[ip] = Number(geser.value); return { v: x }; })); ruang.berubah(); angka();
    }, onchange: () => { mulaiGeser = true; ruang.panel(); } });
    o.push(buat('p', { textContent: `${l.name}, ${RIG_SEMUA.includes(t) ? 'semua frame' : t} frame ${frameTag(t)}` }),
      buat('div', { className: 'isi' }, ...baris('Putar', buat('div', { className: 'dua' }, geser, angkaMasuk('Putar', n.v[ip], ke(ip)))),
        ...baris(r ? 'Telapak' : 'Geser', buat('div', { className: 'dua' }, angkaMasuk('X', n.v[ix], ke(ix)), angkaMasuk('Y', n.v[iy], ke(iy)))),
        ...baris('Urutan layer', angkaMasuk('Urutan layer', n.v[iz], ke(iz), -16, 16)),
        ...baris('Gambar', pilihan('Gambar', [['', 'Gambar sendiri'], ...d.layers.filter(x => x !== l).map(x => [x.id, x.name])], n.swap || '', v => setel(l, x => ({ v: x, swap: v ? Number(v) : null })))),
        ...(a ? baris('Rasa gerak', pilihan('Rasa gerak', [['inout', 'Halus'], ['linear', 'Rata'], ['in', 'Makin cepat'], ['out', 'Makin pelan'], ['snap', 'Menyentak']], a.ease, v => ubahGerak(x => ({ ...x, ease: v })))) : [])),
      buat('div', { className: 'deret' }, buat('button', { className: 'btn', textContent: 'Salin pose', disabled: !(d.anims || []).length, onclick: salinPose }), buat('button', { className: 'btn', textContent: 'Tempel pose', disabled: !papanPose || !papanPose.length, onclick: tempelPose }),
        lawan && a ? buat('button', { className: 'btn', textContent: 'Salin ke seberang', onclick: () => keSeberang(false) }) : null, lawan && a && panjangTag(d, t) > 1 ? buat('button', { className: 'btn', textContent: 'Seberang, bergantian', onclick: () => keSeberang(true) }) : null,
        a ? buat('button', { className: 'btn', textContent: 'Hapus gerak layer ini', onclick: () => ubahGerak(() => null) }) : null),
      buat('p', { textContent: r ? 'Kaki ini menapak: telapaknya tetap di tempat walaupun badannya bergerak.' : 'Shift sambil menarik berarti menggeser, bukan memutar.' }));
  }
  /// satu baris per layer yang bergerak di tag ini, satu kolom per frame
  function lajur() {
    const K = $('kunciRig'), d = doc();
    if (K.hidden) return;
    const pilih = ruang.layer(), t = tagKini(pilih.id), [dari, sampai] = rentangTag(d, t), n = sampai - dari + 1, f = ruang.f() - dari + 1;
    const l = [...d.layers].reverse().filter(x => x === pilih && ikutRig(d, x) || (d.anims || []).some(a => a.layer === x.id && a.tag === t)), gulir = K.scrollTop;
    K.style.setProperty('--n', n);
    K.replaceChildren(...l.map(x => {
      const a = (d.anims || []).find(a => a.layer === x.id && a.tag === t);
      return buat('div', { className: 'barisRig' + (x === pilih ? ' on' : '') }, buat('button', { className: 'namaRig', textContent: x.name, onclick: () => { ruang.pilih(x.id); panel(); ruang.segar(); } }),
        ...Array.from({ length: n }, (_, i) => {
          const k = a && a.keys.find(k => k.f === i + 1);
          const b = buat('button', { className: 'selRig' + (i + 1 === f ? ' kini' : ''), label: `${x.name} frame ${i + 1}${k ? ', ada kunci' : ''}`, data: { f: i + 1 }, onclick: () => { kunciPilih = x.id; ruang.pilih(x.id); ruang.berhenti(); ruang.keFrame(dari + i); panel(); ruang.opsi(); } }, k ? buat('span', { className: 'kunciKecil' + (x.id === kunciPilih && i + 1 === f ? ' on' : '') }) : null);
          if (k) geserKunci(b, x, a, k, n);
          return b;
        }));
    }));
    K.scrollTop = gulir;
  }
  /// tarik belah ketupat ke kolom lain untuk memindah waktunya
  function geserKunci(b, l, a, k, n) {
    b.onpointerdown = e => {
      if (e.button) return;
      b.setPointerCapture(e.pointerId);
      let ke = k.f;
      const sel = [...b.parentElement.querySelectorAll('.selRig')];
      b.onpointermove = e => {
        const i = sel.findIndex(s => { const r = s.getBoundingClientRect(); return e.clientX >= r.left && e.clientX < r.right; });
        if (i >= 0) ke = i + 1;
        sel.forEach((s, j) => s.classList.toggle('tuju', j + 1 === ke && ke !== k.f));
      };
      b.onpointerup = b.onpointercancel = e => {
        b.onpointermove = b.onpointerup = b.onpointercancel = null;
        if (e.type === 'pointercancel' || ke === k.f) return;
        const sisa = { ...a, keys: a.keys.filter(x => x !== k && x.f !== ke) }, baru = taruhKunci(sisa, { ...k, f: ke }, n, sambung && ke === 1);
        ruang.pilih(l.id); ruang.ubah({ anims: doc().anims.map(x => x === a ? baru : x) }); ruang.keFrame(rentangTag(doc(), a.tag)[0] + ke - 1); panel();
      };
    };
  }
  function tombol(k) {
    if (k === 'delete' || k === 'backspace') { if (!atur && punyaKunci()) hapusKunci(); return true; }
    if (k === 'escape') { if (tarik) lepas(true); return true; }
    if (k.startsWith('arrow') && !atur && ikutRig(doc(), ruang.layer())) {
      const l = ruang.layer(), r = capai(l), x = k === 'arrowleft' ? -1 : k === 'arrowright' ? 1 : 0, y = k === 'arrowup' ? -1 : k === 'arrowdown' ? 1 : 0;
      setel(l, v => { v[r ? 0 : 1] += x; v[r ? 1 : 2] += y; return { v }; }); return true;
    }
    return false;
  }
  kanvas.addEventListener('pointercancel', () => lepas(true));
  return { opsi, panel, lajur, gambar, turun, gerak, lepas, tombol, menarik: () => !!tarik, mengatur: () => atur, tutup() { tarik = null; papanPose = null; atur = false; kunciPilih = null; } };
}
