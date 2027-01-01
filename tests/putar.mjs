// Mencetak sidik pemutar piksel JavaScript, untuk dicocokkan dengan EMAS di src/putar.rs.
// node tests/putar.mjs
import { createRequire } from 'node:module';
const { ubahPiksel } = createRequire(import.meta.url)('../src/studio/putar.js');
const acak = (w, h, n) => { const o = []; for (let i = 0; i < w * h; i++) { n = (Math.imul(n, 1664525) + 1013904223) >>> 0; o.push(...[[200, 40, 40, 255], [40, 90, 200, 255], [240, 230, 120, 255], [0, 0, 0, 0]][n >>> 30]); } return new Uint8Array(o); };
console.log([0, 7, 33.3, 90, 151, 299.9].map((derajat, i) => ubahPiksel(acak(18, 23, i + 1), 18, 23, { dari: [11, 30], ke: [25, 21], derajat, skala: [1 + i * 0.25, 1.5 - i * 0.15] }, 26, 24).reduce((h, b) => Math.imul(h ^ b, 16777619) >>> 0, 2166136261)).join(', '));
