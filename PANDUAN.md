Satu perintah per baris: `perintah nama [bahan] kunci=nilai`. Meter, sumbu y ke atas. `# ` = komentar. Kata kunci Indonesia juga diterima.
BENDA
mat nama #rrggbb roughness=0..1 metallic=0..1
lathe nama bahan p=r,y;r,y (smooth=2 melengkung, thickness=kulit, arc=derajat, seg)
band nama bahan follow=nama_lathe y=daftar width= : gelang
box nama bahan size=x,y,z bevel=
arch nama bahan radius= length= thickness= seg= : setengah silinder
cut nama size=x,y,z at=x,y,z : potong kotak dari bagian itu
tree nama kulit leaves=bahan seed= trunk= crown=x,y,z center=x,y,z clumps= leaf_radius= triangles=
extrude nama bahan p=x,y;x,y;x,y depth= : garis luar (tidak bersilangan) ditebalkan sepanjang z. Untuk atap pelana, pedang, papan
pipe nama bahan path=x,y,z;x,y,z radius=r atau r_awal,r_ujung smooth=4 seg= : pipa, tali, ekor, tanduk
blob nama bahan pieces=x,y,z,r;x,y,z,r,x,y,z,r blend= bumps= triangles= : bola (4 angka) dan kerucut (8 angka) yang melebur. Untuk hewan, batu, awan. Jari-jari minimal 0.03
rotate=x,y,z : putar atau miringkan bentuk (derajat) sebelum dipindah
Taruh dan salin: at=x,y,z x=daftar y=daftar n=jumlah melingkar
hinge nama at=x,y,z axis=x|y|z parts=daftar
anim nama hinge=nama detik:derajat detik:derajat ...
sprite nama_anim frames= size= camera=putar,tunduk colors=
KARAKTER (file sendiri)
character nama head= jaw= nose= eyes= brows= shoulders= weight= legs= (0.5..2, bawaan 1) hair=messy|buzz|bob|curly|bald
color skin= hair= shirt= pants= shoes= eyes=
motion idle walk wave
sprite walk frames=8 size=96
MUSIK (file sendiri)
song bpm= key=D scale=major|minor
chords 1 5 6 4 (satu per bar)
melody 8 langkah per bar (- tahan, . diam, | hiasan)
pluck, bass, pad 16 langkah: angka = nada akor, . = diam
drum 16 langkah: k s h .
