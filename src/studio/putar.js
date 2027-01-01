'use strict';
// Putar dan skala pixel art tanpa kabur, sama persis dengan src/putar.rs; ubah keduanya bersamaan.
/// u: { dari: [x, y], ke: [x, y], derajat, skala: [x, y] }; titiknya dalam setengah piksel
function ubahPiksel(px, sw, sh, u, w, h) {
  const S = 65536, o = new Uint8Array(w * h * 4), r = ((u.derajat % 360) + 360) % 360, [kx, ky] = u.skala;
  if (!kx || !ky) return o;
  const [sin, cos] = r === 0 ? [0, 1] : r === 90 ? [1, 0] : r === 180 ? [0, -1] : r === 270 ? [-1, 0] : [Math.sin(r * (Math.PI / 180)), Math.cos(r * (Math.PI / 180))];
  const bulat = x => Math.floor(x * S + 0.5), ax = bulat(cos / kx), ay = bulat(sin / kx), bx = bulat(-sin / ky), by = bulat(cos / ky);
  // warna sebagai satu bilangan; semua piksel bening dianggap sama
  const s = new Uint32Array(sw * sh), d = new DataView(px.buffer, px.byteOffset, px.byteLength);
  for (let i = 0; i < s.length; i++) s[i] = px[i * 4 + 3] ? d.getUint32(i * 4, true) : 0;
  const besar = (x, y, t) => {
    if (!t) return x < 0 || y < 0 || x >= sw || y >= sh ? 0 : s[y * sw + x];
    const X = x >> 1, Y = y >> 1, p = besar(X, Y, --t), dx = x & 1 ? 1 : -1, dy = y & 1 ? 1 : -1, a = besar(X, Y + dy, t), b = besar(X + dx, Y, t);
    if (a !== b || a === p) return p;
    return a !== besar(X - dx, Y, t) && b !== besar(X, Y - dy, t) ? a : p;
  };
  const tulis = new DataView(o.buffer);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const dx = 2 * x + 1 - u.ke[0], dy = 2 * y + 1 - u.ke[1];
    const p = besar(Math.floor(((dx * ax + dy * ay) * 4 + u.dari[0] * 4 * S) / S), Math.floor(((dx * bx + dy * by) * 4 + u.dari[1] * 4 * S) / S), 3);
    if (p) tulis.setUint32((y * w + x) * 4, p, true);
  }
  return o;
}
if (typeof module !== 'undefined') module.exports = { ubahPiksel };
