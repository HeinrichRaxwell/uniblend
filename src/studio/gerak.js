'use strict';
// Gerak layer, sama persis dengan src/gerak.rs: peta bilangan bulat "piksel hasil dari piksel asal
// mana". Ubah keduanya bersamaan, lalu jalankan `node tests/gerak.mjs`.

// urutannya juga urutan penerapan: bagian kecil dulu, perpindahan seluruh badan terakhir
const GERAK = [
  { en: 'blink', id: 'kedip', nama: 'Kedip', kuat: 1, maks: 4, satuan: 'Lama tertutup' },
  { en: 'swing', id: 'ayun', nama: 'Ayun, seperti lengan dan kaki', kuat: 3, maks: 12, tumpu: true },
  { en: 'sway', id: 'lambai', nama: 'Lambai, seperti rumput', kuat: 2, maks: 8, tumpu: true },
  { en: 'wave', id: 'kibar', nama: 'Kibar, seperti bendera', kuat: 2, maks: 8, tumpu: true },
  { en: 'breathe', id: 'napas', nama: 'Napas', kuat: 1, maks: 4 },
  { en: 'hop', id: 'lompat', nama: 'Lompat', kuat: 5, maks: 32 },
  { en: 'bob', id: 'langkah', nama: 'Naik-turun langkah', kuat: 1, maks: 4 },
  { en: 'float', id: 'apung', nama: 'Melayang', kuat: 2, maks: 12 },
  { en: 'shake', id: 'getar', nama: 'Getar, seperti terpukul', kuat: 2, maks: 8 },
];
/// `jenis,kuat,tunda@tag;...` menjadi daftar berurutan
function bacaGerak(s) {
  return (s || '').split(';').filter(Boolean).map(t => {
    const i = t.indexOf('@'), [jenis, kuat, tunda] = (i < 0 ? t : t.slice(0, i)).split(',');
    const ke = GERAK.findIndex(g => g.en === jenis || g.id === jenis);
    return { ke, kuat: kuat === undefined ? GERAK[ke].kuat : Number(kuat), tunda: Number(tunda || 0), tag: i < 0 ? null : t.slice(i + 1) };
  }).sort((a, b) => a.ke - b.ke);
}
const tulisGerak = l => l.map(g => GERAK[g.ke].en + ',' + g.kuat + (g.tunda ? ',' + g.tunda : '') + (g.tag ? '@' + g.tag : '')).join(';') || null;
/// gerak satu layer dengan rentang framenya, hanya yang lebih dari satu frame
function gerakAktif(d, l) {
  if (!l.move) return [];
  return bacaGerak(l.move).map(g => {
    const t = g.tag ? d.tags.find(t => t.name === g.tag) : { from: 0, to: d.ms.length - 1 };
    return t && { jenis: GERAK[g.ke].en, kuat: g.kuat, tunda: g.tunda, dari: t.from, sampai: t.to };
  }).filter(g => g && g.sampai > g.dari);
}
const celKosong = c => !c || !c.some(v => v);
/// frame tempat lukisan yang tampil di frame f disimpan: lukisan yang bergerak cukup dilukis sekali
function sumberCel(aktif, cels, f) {
  const g = aktif.find(g => f >= g.dari && f <= g.sampai);
  if (!g) return f;
  for (let i = f; i >= g.dari; i--) if (!celKosong(cels[i])) return i;
  for (let i = f + 1; i <= g.sampai; i++) if (!celKosong(cels[i])) return i;
  return f;
}

// ---- bilangan bulat; semua hasil antara jauh di bawah 2^53
const bagiBulat = (a, b) => (a < 0 ? -1 : 1) * Math.floor((2 * Math.abs(a) + b) / (2 * b));
const sisa = (a, b) => ((a % b) + b) % b;
const separuh = a => Math.floor(a / 2);
function sinusBulat(a, b) {
  let p = 2 * sisa(a, b), tanda = 1;
  if (p >= b) { p -= b; tanda = -1; }
  const k = p * (b - p);
  return tanda * bagiBulat(16 * 1024 * k, 5 * b * b - 4 * k);
}
function naikBulat(kuat, t, n) {
  const [a, b] = kuat === 1 && n >= 3 ? [2 * t + 1, 2 * n] : [t, n];
  return bagiBulat(kuat * (1024 - sinusBulat(4 * a + b, 4 * b)), 2048);
}

/// semua layer yang geraknya sama persis adalah satu badan
function badan(cels, w, h) {
  const px = cels.map(c => new Uint32Array(c.buffer, c.byteOffset, w * h));
  const beda = (k, a, b) => px[k][a] !== px[k][b] && (cels[k][a * 4 + 3] || cels[k][b * 4 + 3]) ? 1 : 0;
  return {
    kotak() {
      let x0 = w, y0 = h, x1 = -1, y1 = -1;
      for (const c of cels) for (let y = 0, i = 3; y < h; y++) for (let x = 0; x < w; x++, i += 4) if (c[i]) {
        if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y;
      }
      return x1 < 0 ? null : [x0, y0, x1, y1];
    },
    hargaBaris(y, ke) {
      let o = 0;
      const z = y + ke;
      for (let k = 0; k < cels.length; k++) for (let x = 0; x < w; x++) {
        if (z >= 0 && z < h) o += beda(k, y * w + x, z * w + x);
        if (x + 1 < w) o += 3 * beda(k, y * w + x, y * w + x + 1);
      }
      return o;
    },
    hargaKolom(x, ke) {
      let o = 0;
      const z = x + ke;
      for (let k = 0; k < cels.length; k++) for (let y = 0; y < h; y++) {
        if (z >= 0 && z < w) o += beda(k, y * w + x, y * w + z);
        if (y + 1 < h) o += 3 * beda(k, y * w + x, (y + 1) * w + x);
      }
      return o;
    },
  };
}
function jahitan(m, k, harga) {
  const o = [];
  k = Math.max(0, Math.min(k, m));
  for (let j = 0; j < k; j++) {
    const a = Math.floor(j * m / k), b = Math.floor((j + 1) * m / k);
    let baik = null;
    for (let r = a; r < b; r++) {
      const n = [harga(r), Math.abs(2 * r - a - b + 1)];
      if (!baik || n[0] < baik[0] || (n[0] === baik[0] && n[1] < baik[1])) baik = [...n, r];
    }
    if (baik) o.push(baik[2]);
  }
  return o;
}
const geserSumbu = (n, d) => Int32Array.from({ length: n }, (_, i) => i - d >= 0 && i - d < n ? i - d : -1);
function susunSumbu(s, mulai, ke, salin) {
  const n = s.length;
  for (let i = mulai; i >= 0 && i < n; i += ke) s[i] = -1;
  let tuju = mulai;
  for (let asal = mulai; asal >= 0 && asal < n; asal += ke) {
    for (let i = salin(asal); i > 0; i--) { if (tuju >= 0 && tuju < n) s[tuju] = asal; tuju += ke; }
  }
}
function lentur(n, tumpu, sisi, geser) {
  const o = new Int32Array(n);
  [-1, 1].forEach((ke, j) => {
    if (!sisi[j]) return;
    for (let lalu = 0, i = tumpu + ke; i >= 0 && i < n; i += ke) {
      lalu = Math.max(lalu - 1, Math.min(lalu + 1, geser(i - tumpu)));
      o[i] = lalu;
    }
  });
  return o;
}

/// { sx, sy, dx, dy }: kolom dan baris asal, lalu geseran tiap baris (dx) atau tiap kolom (dy)
function langkahGerak(g, tumpu, b, w, h, f) {
  const n = g.sampai - g.dari + 1, t = sisa(f - g.dari - g.tunda, n), a = g.kuat, k = b.kotak();
  if (!k) return null;
  const [x0, y0, x1, y1] = k, jepit = (v, m) => Math.min(m - 1, Math.max(0, v));
  if (tumpu) tumpu = [jepit(tumpu[0], w), jepit(tumpu[1], h)];
  const pindah = (x, y) => ({ sx: geserSumbu(w, x), sy: geserSumbu(h, y) });
  switch (g.jenis) {
    case 'float': return pindah(0, -naikBulat(a, t, n));
    case 'bob': {
      const u = n >= 4 ? 2 * t : t;
      return pindah(0, a - (a === 1 && n >= 6 ? bagiBulat(1024 - sinusBulat(4 * (u + 1) + n, 4 * n), 2048)
        : bagiBulat(a * (1024 - sinusBulat(4 * u + n, 4 * n)), 2048)));
    }
    case 'shake': {
      const d = bagiBulat(a * (n - 1 - t), n - 1);
      return pindah(t % 2 ? -d : d, 0);
    }
    case 'breathe': {
      const dada = naikBulat(a, t, n), kepala = naikBulat(a, sisa(t - Math.max(1, Math.floor(n / 6)), n), n);
      const m = y1 - y0 - 1, mAtas = Math.trunc(m / 2);
      const bawah = jahitan(m - mAtas, a, i => b.hargaBaris(y1 - 1 - i, 1)).map(i => y1 - 1 - i);
      const atas = jahitan(mAtas, a, i => b.hargaBaris(y0 + 1 + i, 1)).map(i => y0 + 1 + i);
      const beda = kepala - dada, di = (l, k, r) => l.slice(0, Math.max(0, k)).includes(r) ? 1 : 0;
      const o = pindah(0, 0);
      susunSumbu(o.sy, y1, -1, r => 1 + di(bawah, dada, r) + di(atas, beda, r) - di(atas, -beda, r));
      return o;
    }
    case 'hop': {
      const tinggi = y1 - y0 + 1, lebar = x1 - x0 + 1, tengah = x0 + x1;
      const q = Math.min(Math.max(1, Math.floor((a + 1) / 3)), Math.max(1, Math.floor((tinggi + 3) / 7)));
      let tanah = Math.max(1, bagiBulat(n, 4));
      tanah += (n - tanah + 1) % 2;
      const udara = n - tanah;
      let naik = 0, regang = 0;
      if (t === 0) regang = tanah === 1 ? -q : -separuh(q + 1);
      else if (t <= udara) {
        const m = udara + 1;
        naik = bagiBulat(4 * a * t * (m - t), m * m); regang = bagiBulat(q * Math.abs(2 * t - m), m);
      } else if (t === udara + 1) regang = -q;
      else if (t === udara + 2) regang = -separuh(q);
      const baris = jahitan(Math.max(0, y1 - y0 - 1), Math.abs(regang), i => b.hargaBaris(y0 + 1 + i, 1));
      const pasang = bagiBulat(lebar * baris.length, 2 * tinggi), kiri = separuh(tengah - 1), kanan = separuh(tengah) + 1;
      const kolom = jahitan(Math.max(0, Math.min(kiri - x0, x1 - kanan)), pasang, i => b.hargaKolom(kiri - i, -1) + b.hargaKolom(kanan + i, 1));
      const arah = Math.sign(regang), ada = (l, i) => l.includes(i) ? arah : 0, o = pindah(0, 0), tegak = geserSumbu(h, 0);
      susunSumbu(tegak, y1, -1, r => 1 + ada(baris, r - y0 - 1));
      o.sy.fill(-1);
      tegak.forEach((v, i) => { if (v >= 0 && i - naik >= 0) o.sy[i - naik] = v; });
      susunSumbu(o.sx, kiri, -1, r => 1 - ada(kolom, kiri - r));
      susunSumbu(o.sx, kanan, 1, r => 1 - ada(kolom, r - kanan));
      return o;
    }
    case 'sway': {
      const ty = tumpu ? tumpu[1] : y1;
      let p = Math.max(ty - y0, y1 - ty, 1);
      p -= Math.floor(p / 4);
      return { ...pindah(0, 0), dx: lentur(h, ty, [true, !!tumpu], k => {
        k = Math.min(Math.abs(k), p);
        return bagiBulat(a * k * (k + p) * sinusBulat(6 * t * p - n * k, 6 * n * p), 2048 * p * p);
      }) };
    }
    case 'wave': {
      const tx = tumpu ? tumpu[0] : x0;
      let p = Math.max(tx - x0, x1 - tx, 1);
      p -= Math.floor(p / 6);
      return { ...pindah(0, 0), dy: lentur(w, tx, [!!tumpu, true], k => {
        k = Math.min(Math.abs(k), p);
        return -bagiBulat(a * Math.min(p, 2 * k) * sinusBulat(4 * t * p - 3 * n * k, 4 * n * p), 1024 * p);
      }) };
    }
    case 'swing': {
      const [tx, ty] = tumpu || [separuh(x0 + x1), y0], tegak = Math.max(ty - y0, y1 - ty), datar = Math.max(tx - x0, x1 - tx);
      const s = sinusBulat(t, n), miring = datar > tegak, pusat = miring ? tx : ty, batas = miring ? w : h;
      const p = Math.max(1, miring ? datar : tegak), ujung = bagiBulat(a * s, 1024);
      const pendek = Math.min(Math.floor(ujung * ujung / (4 * p)), Math.floor(p / 4)), [lo, hi] = miring ? [x0, x1] : [y0, y1];
      const o = pindah(0, 0), sumbu = miring ? o.sx : o.sy;
      for (const ke of [-1, 1]) {
        const panjang = ke < 0 ? pusat - lo : hi - pusat;
        const buang = jahitan(panjang - 1, Math.floor(pendek * Math.max(0, panjang) / p), i => {
          const r = pusat + ke * (i + 1);
          return miring ? b.hargaKolom(r, ke) : b.hargaBaris(r, ke);
        });
        susunSumbu(sumbu, pusat + ke, ke, r => buang.includes((r - pusat) * ke - 1) ? 0 : 1);
      }
      o[miring ? 'dy' : 'dx'] = lentur(batas, pusat, [true, true], k => bagiBulat(a * s * k, 1024 * (p - pendek)));
      return o;
    }
  }
  return null;
}

function kedipkan(g, c, w, h, f, peta) {
  const n = g.sampai - g.dari + 1, t = sisa(f - g.dari - g.tunda, n), tutup = Math.min(g.kuat, n - 1);
  const rapat = t >= n - tutup, setengah = n >= 6 && t === n - tutup - 1;
  if (!rapat && !setengah) return;
  const sudah = new Uint8Array(w * h), garis = [], hapus = [];
  const gelap = i => 299 * c[i * 4] + 587 * c[i * 4 + 1] + 114 * c[i * 4 + 2];
  for (let mulai = 0; mulai < w * h; mulai++) {
    if (!c[mulai * 4 + 3] || sudah[mulai]) continue;
    sudah[mulai] = 1;
    const gumpal = [mulai];
    let x0 = w, x1 = 0, y0 = h, y1 = 0;
    for (let ke = 0; ke < gumpal.length; ke++) {
      const x = gumpal[ke] % w, y = Math.floor(gumpal[ke] / w);
      x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y);
      for (let ny = Math.max(0, y - 1); ny <= Math.min(h - 1, y + 1); ny++) for (let nx = Math.max(0, x - 1); nx <= Math.min(w - 1, x + 1); nx++) {
        const j = ny * w + nx;
        if (c[j * 4 + 3] && !sudah[j]) { sudah[j] = 1; gumpal.push(j); }
      }
    }
    const l = x1 - x0 + 1, p = y1 - y0 + 1;
    if (p < 2 || 3 * p < 2 * l || 3 * p > h || (!rapat && p < 4)) continue;
    const baris = y0 + Math.floor(rapat ? 2 * p / 3 : p / 2), pilih = new Map();
    for (const i of gumpal) {
      if (rapat || Math.floor(i / w) < baris) hapus.push(i);
      const lama = pilih.get(i % w);
      if (lama === undefined || gelap(i) < gelap(lama) || (gelap(i) === gelap(lama) && i < lama)) pilih.set(i % w, i);
    }
    for (const [x, i] of pilih) garis.push([baris * w + x, i]);
  }
  for (const i of hapus) peta[i] = -1;
  for (const [ke, dari] of garis) peta[ke] = dari;
}

/// Cel yang tampil di frame f untuk tiap layer. `diam`: pose asli, tanpa gerak.
function celTampil(d, f, diam) {
  const { width: w, height: h } = d, aktif = d.layers.map(l => gerakAktif(d, l));
  const asal = d.layers.map((l, i) => l.cels[l.hand ? sumberCel(rentangCel(d, l), l.cels, f) : f] || null);
  if (diam) return asal;
  const kunci = (g, l) => [g.jenis, g.kuat, g.tunda, g.dari, g.sampai, GERAK.find(x => x.en === g.jenis).tumpu ? l.anchor : null].join();
  const jadi = new Map();
  return berpose(d, f, asal, asal.map((c, i) => {
    const l = d.layers[i], kini = aktif[i].filter(g => f >= g.dari && f <= g.sampai);
    if (!c || !kini.length) return c;
    let peta = Int32Array.from({ length: w * h }, (_, i) => i);
    for (const g of kini) {
      if (g.jenis === 'blink') { kedipkan(g, c, w, h, f, peta); continue; }
      const k = kunci(g, l);
      if (!jadi.has(k)) {
        const cels = asal.filter((c, j) => c && aktif[j].some(x => kunci(x, d.layers[j]) === k));
        jadi.set(k, langkahGerak(g, GERAK.find(x => x.en === g.jenis).tumpu ? l.anchor : null, badan(cels, w, h), w, h, f));
      }
      const s = jadi.get(k);
      if (!s) continue;
      const baru = new Int32Array(w * h).fill(-1);
      for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
        const ax = s.sx[x], ay = s.sy[y];
        if (ax < 0 || ay < 0) continue;
        const X = s.dx ? x - s.dx[y] : ax, Y = s.dy ? y - s.dy[x] : ay;
        if (X >= 0 && Y >= 0 && X < w && Y < h) baru[y * w + x] = peta[Y * w + X];
      }
      peta = baru;
    }
    const dari = new Uint32Array(c.buffer, c.byteOffset, w * h), o = new Uint8Array(w * h * 4), ke = new Uint32Array(o.buffer);
    for (let i = 0; i < w * h; i++) if (peta[i] >= 0) ke[i] = dari[peta[i]];
    return o;
  }));
}
