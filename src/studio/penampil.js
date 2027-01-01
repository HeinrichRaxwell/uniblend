// Penampil GLB kecil untuk file buatan UniBlend: hierarki, warna bahan, engsel, dan tulang.
'use strict';
function Penampil(canvas) {
  const gl = canvas.getContext('webgl2', { antialias: true });
  if (!gl) return null;
  const shader = (t, s) => { const o = gl.createShader(t); gl.shaderSource(o, s); gl.compileShader(o);
    if (!gl.getShaderParameter(o, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(o)); return o; };
  const prog = gl.createProgram();
  gl.attachShader(prog, shader(gl.VERTEX_SHADER, `#version 300 es
    layout(location=0) in vec3 p; layout(location=1) in vec3 n; layout(location=2) in vec4 j; layout(location=3) in vec4 w;
    layout(location=4) in vec2 uv; layout(location=5) in vec4 c; out vec3 pp; out vec2 tt; out vec3 cc;
    uniform mat4 vp, model, bone[20]; uniform bool skin; uniform int pilihan; out vec3 nn; out float so;
    void main() { mat4 m = model; if (skin) m = w.x*bone[int(j.x)] + w.y*bone[int(j.y)] + w.z*bone[int(j.z)] + w.w*bone[int(j.w)];
      nn = mat3(m) * n; vec4 q = m * vec4(p, 1.0); pp = q.xyz; tt = uv; cc = c.rgb; gl_Position = vp * q;
      so = !skin ? (pilihan == -2 ? 1.0 : 0.0) : dot(w, vec4(equal(ivec4(j), ivec4(pilihan)))); }`));
  gl.attachShader(prog, shader(gl.FRAGMENT_SHADER, `#version 300 es
    precision highp float; in vec3 nn, pp, cc; in vec2 tt; in float so; uniform vec3 color, nyala; uniform bool gambar; uniform sampler2D dasar, tonjol; out vec4 o;
    void main() { vec3 n = normalize(nn), color = color * cc; if (!gl_FrontFacing) n = -n;
      if (gambar) { color *= pow(texture(dasar, tt).rgb, vec3(2.2));
        // arah tekstur di permukaan dihitung dari turunan layar, jadi file tidak perlu membawa tangen
        vec3 dx = dFdx(pp), dy = dFdy(pp); vec2 ux = dFdx(tt), uy = dFdy(tt); vec3 a = cross(dy, n), b = cross(n, dx);
        vec3 T = a * ux.x + b * uy.x, B = a * ux.y + b * uy.y; float k = max(dot(T, T), dot(B, B));
        vec3 t = texture(tonjol, tt).xyz * 2.0 - 1.0; if (k > 0.0) n = normalize(T * inversesqrt(k) * t.x - B * inversesqrt(k) * t.y + n * t.z); }
      float l = 0.38 + 0.62*max(dot(n, normalize(vec3(-0.4,0.8,0.55))), 0.0) + 0.12*max(dot(n, vec3(0.8,0.1,-0.6)), 0.0);
      vec3 c = pow(min(color*l + nyala, 1.0), vec3(1.0/2.2)); o = vec4(mix(c, vec3(0.95, 0.64, 0.24) * (0.55 + 0.45 * l), 0.5 * so), 1.0); }`));
  gl.linkProgram(prog);
  const u = n => gl.getUniformLocation(prog, n);
  const U = { vp: u('vp'), model: u('model'), bone: u('bone'), skin: u('skin'), color: u('color'), nyala: u('nyala'), gambar: u('gambar'), dasar: u('dasar'), tonjol: u('tonjol'), pilihan: u('pilihan') };

  const mul = (a, b) => { const o = new Float32Array(16); for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++)
    o[c*4+r] = a[r]*b[c*4] + a[4+r]*b[c*4+1] + a[8+r]*b[c*4+2] + a[12+r]*b[c*4+3]; return o; };
  const trs = (t, q) => { const [x, y, z, w] = q; return new Float32Array([
    1-2*(y*y+z*z), 2*(x*y+z*w), 2*(x*z-y*w), 0,
    2*(x*y-z*w), 1-2*(x*x+z*z), 2*(y*z+x*w), 0,
    2*(x*z+y*w), 2*(y*z-x*w), 1-2*(x*x+y*y), 0,
    t[0], t[1], t[2], 1]); };

  let scene = null, clip = -1, mulai = 0, yaw = 0.6, pitch = 0.4, jauh = 1, pusat = [0, 0, 0], jari = 1, giliran = 0;
  // editor animasi: pose dari luar, simpul yang disorot, kait penunjuk, dan keadaan gambar terakhir
  let luar = null, disorot = null, kait = null, sesudah = null, VP = null, D = null;

  function parse(buf) {
    const d = new DataView(buf), jl = d.getUint32(12, true);
    const g = JSON.parse(new TextDecoder().decode(new Uint8Array(buf, 20, jl)));
    const bin = 28 + jl, lebar = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4, MAT4: 16 };
    const tipe = { 5121: Uint8Array, 5125: Uint32Array, 5126: Float32Array };
    const acc = i => { const a = g.accessors[i], v = g.bufferViews[a.bufferView], T = tipe[a.componentType];
      const n = a.count * lebar[a.type]; return new T(buf.slice(bin + v.byteOffset, bin + v.byteOffset + n * T.BYTES_PER_ELEMENT)); };
    const tekstur = (g.images || []).map(async i => { const v = g.bufferViews[i.bufferView];
      const b = await createImageBitmap(new Blob([new Uint8Array(buf, bin + v.byteOffset, v.byteLength)], { type: i.mimeType }), { premultiplyAlpha: 'none', colorSpaceConversion: 'none' });
      const t = gl.createTexture(); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, t); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, b);
      gl.generateMipmap(gl.TEXTURE_2D); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); return t; });
    return { g, acc, tekstur };
  }
  const attr = (loc, data, size, type) => { const b = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, b);
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW); gl.enableVertexAttribArray(loc);
    gl.vertexAttribPointer(loc, size, type, false, 0, 0); };

  // posisi tiap node pada waktu t
  function pose(t) {
    const g = scene.g, lokal = g.nodes.map(n => ({ t: (n.translation || [0,0,0]).slice(), q: (n.rotation || [0,0,0,1]).slice() }));
    const a = luar ? null : scene.anim[clip];
    if (luar) g.nodes.forEach((n, i) => { const p = luar(n.name); if (!p) return; if (p.q) lokal[i].q = p.q; if (p.t) lokal[i].t = lokal[i].t.map((v, k) => v + p.t[k]); });
    if (a) for (const c of a.channels) {
      const k = c.kunci, akhir = k[k.length - 1], w = a.akhir > 0 ? t % (a.akhir + (a.ulang ? 0 : 0.8)) : 0;
      let i = 0; while (i < k.length - 2 && w > k[i + 1]) i++;
      const f = Math.min(1, Math.max(0, (w - k[i]) / ((k[i + 1] ?? akhir) - k[i] || 1))), n = c.n;
      const v = c.nilai, p = i * n, q = Math.min(i + 1, k.length - 1) * n;
      let tanda = 1; if (n === 4 && v[p]*v[q] + v[p+1]*v[q+1] + v[p+2]*v[q+2] + v[p+3]*v[q+3] < 0) tanda = -1;
      const o = Array.from({ length: n }, (_, j) => v[p + j] * (1 - f) + v[q + j] * f * tanda);
      if (n === 4) { const l = Math.hypot(...o); lokal[c.node].q = o.map(x => x / l); } else lokal[c.node].t = o;
    }
    const dunia = new Array(g.nodes.length);
    const turun = (i, induk) => { const m = trs(lokal[i].t, lokal[i].q); dunia[i] = induk ? mul(induk, m) : m;
      (g.nodes[i].children || []).forEach(c => turun(c, dunia[i])); };
    g.scenes[0].nodes.forEach(i => turun(i));
    return dunia;
  }

  function gambar(now) {
    requestAnimationFrame(gambar);
    if (!canvas.clientWidth) return; // ruang 3D sedang tidak tampil
    const w = canvas.clientWidth * devicePixelRatio | 0, h = canvas.clientHeight * devicePixelRatio | 0;
    if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
    gl.viewport(0, 0, w, h); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    if (!scene || !h) return;
    gl.enable(gl.DEPTH_TEST); gl.useProgram(prog);
    const t = (now - mulai) / 1000;
    const r = 1.2 * jari / Math.sin(0.35) * jauh / Math.min(1, w / h), f = 1 / Math.tan(0.35);
    const dekat = Math.max(r - jari * 3, r / 200), batas = r + jari * 3;
    const proj = new Float32Array([f * h / w, 0, 0, 0, 0, f, 0, 0, 0, 0, (batas + dekat) / (dekat - batas), -1, 0, 0, 2 * batas * dekat / (dekat - batas), 0]);
    const cy = Math.cos(yaw), sy = Math.sin(yaw), cp = Math.cos(pitch), sp = Math.sin(pitch), [x, y, z] = pusat;
    const view = mul(new Float32Array([1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,-r,1]),
      mul(new Float32Array([1,0,0,0, 0,cp,sp,0, 0,-sp,cp,0, 0,0,0,1]),
      mul(new Float32Array([cy,0,sy,0, 0,1,0,0, -sy,0,cy,0, 0,0,0,1]), new Float32Array([1,0,0,0, 0,1,0,0, 0,0,1,0, -x,-y,-z,1]))));
    VP = mul(proj, view); gl.uniformMatrix4fv(U.vp, false, VP);
    const dunia = D = pose(t), pilih = disorot ? scene.g.nodes.findIndex(n => n.name === disorot) : -1;
    for (const o of scene.objek) {
      gl.uniform1i(U.skin, o.skin ? 1 : 0); gl.uniform1i(U.pilihan, pilih < 0 ? -1 : o.skin ? o.skin.joints.indexOf(pilih) : o.node === pilih ? -2 : -1);
      if (o.skin) { const b = new Float32Array(16 * o.skin.joints.length);
        o.skin.joints.forEach((j, i) => b.set(mul(dunia[j], o.skin.ibm.subarray(i * 16, i * 16 + 16)), i * 16));
        gl.uniformMatrix4fv(U.bone, false, b); }
      gl.uniformMatrix4fv(U.model, false, dunia[o.node]);
      gl.uniform3fv(U.color, o.warna); gl.uniform3fv(U.nyala, o.nyala); gl.uniform1i(U.gambar, o.tekstur ? 1 : 0);
      if (o.tekstur) o.tekstur.forEach((t, i) => { gl.activeTexture(gl.TEXTURE0 + i); gl.bindTexture(gl.TEXTURE_2D, t); });
      gl.uniform1i(U.dasar, 0); gl.uniform1i(U.tonjol, 1); gl.bindVertexArray(o.vao); gl.drawElements(gl.TRIANGLES, o.n, gl.UNSIGNED_INT, 0);
    }
    if (sesudah) sesudah();
  }
  // titik dunia ke piksel layar di atas kanvas; z untuk urutan jauh dekat
  function layar([x, y, z]) {
    const m = VP, w = m[3]*x + m[7]*y + m[11]*z + m[15];
    return [((m[0]*x + m[4]*y + m[8]*z + m[12]) / w + 1) / 2 * canvas.clientWidth, (1 - (m[1]*x + m[5]*y + m[9]*z + m[13]) / w) / 2 * canvas.clientHeight, (m[2]*x + m[6]*y + m[10]*z + m[14]) / w];
  }

  let geser = null;
  canvas.addEventListener('pointerdown', e => { if (kait && kait(e)) return; geser = [e.clientX, e.clientY]; canvas.setPointerCapture(e.pointerId); });
  canvas.addEventListener('pointerup', () => { geser = null; });
  canvas.addEventListener('pointermove', e => { if (!geser) return; yaw += (e.clientX - geser[0]) * 0.01;
    pitch = Math.max(-1.4, Math.min(1.5, pitch + (e.clientY - geser[1]) * 0.01)); geser = [e.clientX, e.clientY]; });
  canvas.addEventListener('wheel', e => { e.preventDefault(); jauh = Math.max(0.2, Math.min(5, jauh * Math.exp(e.deltaY * 0.001))); }, { passive: false });
  gl.vertexAttrib4f(5, 1, 1, 1, 1); // tanpa warna titik berarti putih
  requestAnimationFrame(gambar);

  return {
    kosong() { giliran++; scene = null; },
    atur(p, f) { luar = p; sesudah = f; }, kaitkan(f) { kait = f; }, sorot(n) { disorot = n; }, layar,
    ukuran: () => ({ jari, jauh }), siap: () => !!(scene && D && VP),
    /// matriks dunia satu simpul dan induknya
    simpul(nama) {
      const i = scene && D ? scene.g.nodes.findIndex(n => n.name === nama) : -1;
      if (i < 0) return null;
      const p = scene.g.nodes.findIndex(n => (n.children || []).includes(i));
      return { m: D[i], induk: p < 0 ? trs([0, 0, 0], [0, 0, 0, 1]) : D[p] };
    },
    /// simpul (atau tulang) di bawah penunjuk, dan titiknya di pose diam
    kena(x, y) {
      if (!scene || !D || !VP) return null;
      let baik = null;
      for (const o of scene.objek) {
        const { pos, ix, jo, we } = o.data, n = pos.length / 3, S = new Float32Array(n * 3);
        const B = o.skin && o.skin.joints.map((j, i) => mul(VP, mul(D[j], o.skin.ibm.subarray(i * 16, i * 16 + 16)))), M = mul(VP, D[o.node]);
        for (let v = 0; v < n; v++) {
          const a = pos[v*3], b = pos[v*3+1], c = pos[v*3+2], r = [0, 0, 0, 0];
          for (let k = 0; k < (B ? 4 : 1); k++) { const m = B ? B[jo[v*4+k]] : M, w = B ? we[v*4+k] : 1; if (w) for (let q = 0; q < 4; q++) r[q] += w * (m[q]*a + m[4+q]*b + m[8+q]*c + m[12+q]); }
          S[v*3] = (r[0] / r[3] + 1) / 2 * canvas.clientWidth; S[v*3+1] = (1 - r[1] / r[3]) / 2 * canvas.clientHeight; S[v*3+2] = r[2] / r[3];
        }
        for (let t = 0; t < ix.length; t += 3) {
          const [i, j, k] = [ix[t], ix[t+1], ix[t+2]], x1 = S[i*3], y1 = S[i*3+1], x2 = S[j*3], y2 = S[j*3+1], x3 = S[k*3], y3 = S[k*3+1];
          const d = (y2 - y3) * (x1 - x3) + (x3 - x2) * (y1 - y3); if (!d) continue;
          const u = ((y2 - y3) * (x - x3) + (x3 - x2) * (y - y3)) / d, v = ((y3 - y1) * (x - x3) + (x1 - x3) * (y - y3)) / d, w = 1 - u - v;
          if (u < 0 || v < 0 || w < 0) continue;
          const z = u * S[i*3+2] + v * S[j*3+2] + w * S[k*3+2];
          if (baik && baik.z <= z) continue;
          const besar = u > v && u > w ? i : v > w ? j : k, akar = o.diam;
          baik = { z, nama: scene.g.nodes[o.skin ? o.skin.joints[jo[besar*4]] : o.node].name,
            titik: [0, 1, 2].map(q => u * pos[i*3+q] + v * pos[j*3+q] + w * pos[k*3+q] + (akar ? akar[12+q] : 0)) };
        }
      }
      return baik;
    },
    /// pose klip di dalam file pada waktu t, untuk dibandingkan dengan editor
    poseFile(i, t) { const l = luar, c = clip; luar = null; clip = i; const r = pose(t); luar = l; clip = c; return scene.g.nodes.map((n, k) => [n.name, r[k]]); },
    klip: () => scene.anim.map(a => a.nama),
    poseLuar: () => scene.g.nodes.map((n, k) => [n.name, pose(0)[k]]),
    // mengembalikan daftar nama animasi
    async muat(url, tetapSudut) {
      const g_ = ++giliran;
      const buf = await (await fetch(url)).arrayBuffer();
      if (g_ !== giliran) return null;
      const { g, acc, tekstur: janji } = parse(buf), tekstur = await Promise.all(janji);
      if (g_ !== giliran) { tekstur.forEach(t => gl.deleteTexture(t)); return null; }
      if (scene) { scene.objek.forEach(o => gl.deleteVertexArray(o.vao)); scene.tekstur.forEach(t => gl.deleteTexture(t)); }
      const objek = [], lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9];
      const skins = (g.skins || []).map(s => ({ joints: s.joints, ibm: acc(s.inverseBindMatrices) }));
      scene = { g, objek, anim: [], tekstur };
      clip = -1;
      const pegang = luar; luar = null; const diam = pose(0); luar = pegang;
      g.nodes.forEach((n, i) => { if (n.mesh === undefined) return;
        const skin = n.skin === undefined ? null : skins[n.skin];
        for (const p of g.meshes[n.mesh].primitives) {
          const vao = gl.createVertexArray(); gl.bindVertexArray(vao);
          const pos = acc(p.attributes.POSITION);
          attr(0, pos, 3, gl.FLOAT); attr(1, acc(p.attributes.NORMAL), 3, gl.FLOAT);
          const jo = skin && acc(p.attributes.JOINTS_0), we = skin && acc(p.attributes.WEIGHTS_0);
          if (skin) { attr(2, jo, 4, gl.UNSIGNED_BYTE); attr(3, we, 4, gl.FLOAT); }
          const { TEXCOORD_0: uv, COLOR_0: wc } = p.attributes;
          if (uv !== undefined) attr(4, acc(uv), 2, gl.FLOAT);
          if (wc !== undefined) { const a = g.accessors[wc], d = acc(wc), k = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, k); gl.bufferData(gl.ARRAY_BUFFER, d, gl.STATIC_DRAW);
            gl.enableVertexAttribArray(5); gl.vertexAttribPointer(5, a.type === 'VEC3' ? 3 : 4, a.componentType, a.componentType !== gl.FLOAT, 0, 0); }
          const ix = acc(p.indices), eb = gl.createBuffer(); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, eb); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, ix, gl.STATIC_DRAW);
          const mat = g.materials[p.material], warna = mat.pbrMetallicRoughness.baseColorFactor.slice(0, 3), dasar = mat.pbrMetallicRoughness.baseColorTexture;
          const ambil = t => tekstur[g.textures[t.index].source];
          objek.push({ data: { pos, ix, jo, we }, diam: skin ? null : diam[i], vao, n: ix.length, node: i, skin, warna, nyala: mat.emissiveFactor || [0, 0, 0], tekstur: dasar && mat.normalTexture ? [ambil(dasar), ambil(mat.normalTexture)] : null });
          const m = skin ? null : diam[i];
          for (let k = 0; k < pos.length; k += 3) for (let a = 0; a < 3; a++) {
            const v = m ? m[a] * pos[k] + m[4+a] * pos[k+1] + m[8+a] * pos[k+2] + m[12+a] : pos[k+a];
            lo[a] = Math.min(lo[a], v); hi[a] = Math.max(hi[a], v); }
        }
      });
      gl.bindVertexArray(null);
      scene.anim = (g.animations || []).map(a => {
        const channels = a.channels.map(c => { const s = a.samplers[c.sampler], kunci = acc(s.input);
          return { node: c.target.node, n: c.target.path === 'rotation' ? 4 : 3, kunci, nilai: acc(s.output) }; });
        return { nama: a.name, channels, akhir: Math.max(...channels.map(c => c.kunci[c.kunci.length - 1])), ulang: !!skins.length };
      });
      pusat = lo.map((v, a) => (v + hi[a]) / 2);
      jari = Math.hypot(...hi.map((v, a) => v - lo[a])) / 2 || 1;
      if (!tetapSudut) { yaw = -0.6; pitch = 0.4; jauh = 1; }
      return scene.anim.map(a => a.nama);
    },
    putar(i) { clip = i; mulai = performance.now(); },
  };
}
