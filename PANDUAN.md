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
motion idle walk run jump punch wave
sprite walk frames=8 size=96
GERAK BENDA DAN HEWAN: badan dan kaki sebagai bagian terpisah, satu hinge per kaki, lalu beberapa baris anim bernama sama jadi satu klip
anim jalan hinge=kaki_depan 0:-25 .5:25 1:-25
anim jalan hinge=badan type=move 0:0 .25:.03 .5:0   (nilai = meter sepanjang axis)
GAMBAR 2D (file sendiri): ikon, tombol, tile. Piksel, (0,0) kiri atas
art nama size=64 atau size=lebar,tinggi frames=1 outline=#rrggbb smooth=0|1
rect color= at=x,y size=w,h radius=    circle color= at=x,y radius=r atau rx,ry
poly color= p=x,y;x,y;x,y    line color= p=x,y;x,y width=    noise color= density=0..1 seed=
color=none menghapus. frames=1,2 di sebuah bentuk = hanya tampil di frame itu
pixel color= p=x,y;x,y : titik satu per satu     fill color= at=x,y : ember cat di layer itu
dither color= color2= at= size=w,h density=0..1 pattern=bayer|random seed=
layer nama opacity=0..1 blend=normal|multiply|screen|add visible=0|1 : bentuk sesudahnya masuk layer ini
palette colors=#rrggbb,#rrggbb strict=0|1 : strict menolak warna di luar palet
tag nama frames=dari,sampai direction=forward|reverse|pingpong ms=   art ms=100 = lama frame, atau satu angka per frame: ms=100,80,200
layer nama file=aset.tangan.aseprite : lukisan tangan user dari studio. Jangan hapus atau isi bentuk; taruh bentuk di layer lain
Hasil: .png (lembar mendatar), .aseprite (layer, palet, tag; bisa dibuka di Aseprite), .json
TILESET (file sendiri): tile yang otomatis bersambung. Hasil .png, .json (index per tetangga), .tres (terrain Godot 4), _peta.png
tileset nama size=8..64 tiles=47|16 variations=1..8 seed= (16 = jalan/pagar selebar satu petak)
terrain nama color=#rrggbb texture=flat|grass|dirt|sand|stone|brick|water detail=0..1 edge=grass|stone|soft|straight depth= rim= shade= round=
base nama color= texture= : di bawah terrain, opsional   cap nama color= depth= : tudung di sisi atas, untuk platformer. Ganti color/texture dengan from=nama_art (ukuran sama, mend=1 menjahit pinggir)
EFEK SUARA (file sendiri)
sfx nama
tone wave=square|sine|saw|triangle|noise freq=300,900 (meluncur) time= vol=0..1 start= decay=
MUSIK (file sendiri)
song bpm= key=D scale=major|minor
chords 1 5 6 4 (satu per bar)
melody 8 langkah per bar (- tahan, . diam, | hiasan)
pluck, bass, pad 16 langkah: angka = nada akor, . = diam
drum 16 langkah: k s h .
