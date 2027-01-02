Satu perintah per baris: `perintah nama [bahan] kunci=nilai`. Meter, sumbu y ke atas. `# ` = komentar. Kata kunci Indonesia juga diterima.
Gaya bersama satu proyek: file `game.dna` di folder resep, isinya `nama=nilai` (`palette wall=#555d6b accent=#00e5ff wear=.3`). Pakai `$wall`, `$wear` di resep apa pun
BENDA
mat nama #rrggbb roughness=0..1 metallic=0..1 emissive=#rrggbb tex=concrete|metal|wood|brick|stone wear=0..1
box nama bahan size=x,y,z bevel=
lathe nama bahan p=r,y;r,y (smooth=2 melengkung, thickness=kulit, arc=derajat, seg)
band nama bahan follow=nama_lathe y=daftar width= : gelang
arch nama bahan radius= length= thickness= seg= : setengah silinder
extrude nama bahan p=x,y;x,y;x,y depth= : garis luar (tidak bersilangan) ditebalkan sepanjang z. Untuk atap pelana, pedang, papan
pipe nama bahan path=x,y,z;x,y,z radius=r atau r_awal,r_ujung smooth=4 seg= : pipa, tali, ekor, tanduk
loft nama bahan p=rx,rz,y;rx,rz,y seg= thick= jagged= teeth= : cincin lonjong dari bawah ke atas; thick = berongga, jagged = tepi sobek. Untuk jubah, tudung, rok
blob nama bahan pieces=x,y,z,r;x,y,z,r,x,y,z,r blend= bumps= triangles= : bola (4 angka) dan kerucut (8 angka) yang melebur. Untuk hewan, batu, awan. Jari-jari minimal 0.03
sculpt nama bahan p=x,y,z,r;ax,ay,az,bx,by,bz,r1,r2 cut=(sama) shell= blend= triangles= : seperti blob, tapi bisa berongga dan dicekungkan. Urutan 8 angkanya beda
tree nama kulit leaves=bahan seed= trunk= crown=x,y,z center=x,y,z clumps= leaf_radius= triangles=
cut nama size=x,y,z at=x,y,z rotate= : potong kotak dari bagian itu
Semua bentuk: rotate=x,y,z (derajat, sumbu x dulu lalu y lalu z; rot= urutannya z,y,x) at=x,y,z x=daftar y=daftar n=jumlah melingkar
Kecuali tree dan band: on=bagian.top|bottom|left|right|front|back (menempel, at= jadi geseran) symmetry=x|z|xz fracture=2..24 seed= (jadi nama_p0, nama_p1, ...; bagian yang dipecah tidak bisa di-cut) collider=mesh
hinge nama at=x,y,z axis=x|y|z parts=daftar parent=engsel_induk
anim nama hinge=nama axis=x|y|z (bawaan: sumbu engsel; boleh beberapa baris dengan sumbu beda) ease=linear|in|out|inout|snap detik:derajat detik:derajat ...
sprite nama_anim frames= size= camera=putar,tunduk colors= : lembar .png, _normal.png untuk cahaya 2D, .json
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
layer nama move=jenis,piksel,telat_frame anchor=x,y : layer diam jadi bergerak di semua frame, cukup digambar sekali; butuh frames=4..12. Jenis: breathe hop bob float shake sway (rumput) wave (kain) swing (kaki, lengan) blink (layer mata)
Gabung dengan ; dan batasi ke satu tag dengan @: move=breathe,1@diam;bob,1@jalan. Badan, kepala, mata memakai move= yang sama persis supaya bergerak sebagai satu badan
anchor = titik diam untuk sway, wave, swing. Kaki kiri dan kanan: swing,3 dan swing,3,4 (telat setengah dari 8 frame). Contoh: kesatria, slime_lompat
SHADING: warnai polos satu warna per bagian, lalu layer nama shade=auto (nada 3|4|5, kekuatan, lalu efek: cast = bayangan ke layer di bawah, rim, outline, flat, round, nocontact; contoh shade=4,1.2,cast). Jangan gambar bayangan sendiri. Arah cahaya: art light=x,y (-1..1, kiri atas = -.5,-.65)
texture kind=grass|leaves|fur|wood|stone|brick|metal|cloth|scales|water|sand : tanpa kunci lain mengisi bentuk yang sudah ada di layer. color= at= size=w,h, atau p=x,y;x,y width= untuk sapuan; angle= scale= seed=. Contoh: petualang, pulau
BENDA 3D JADI SPRITE: layer nama render=aset_3d clip=anim view=three|iso|top|front|side|back turn=4|8 (arah hadap, tiap arah jadi tag) shadow=1 (layer bayangan) part=bagian tones= line=none|inner|full : tetap tertaut, ikut berubah kalau bendanya berubah. Frame = turn x frame per arah. Poles di layer lain di atasnya. Contoh: peti_sprite, robot_arah
RIG: tokoh digambar sekali, tiap bagian di layer sendiri. Alat `rig` nama apa=jalan,diam,serang memasang joint= dan menulis anim; betulkan angkanya dengan ubah
layer betis joint=x,y parent=paha tip=x,y (ujung) bend=right|left (arah lutut/siku) sole=2 (baris sepatu yang tetap datar) : titik boleh kelipatan .5; layer bersendi cukup digambar di satu frame
anim nama_tag layer=nama ease=linear|in|out|inout|snap 1:0 3:-25,1,0,2@kepal 9:0 (frame:derajat searah jarum jam,geser x,y,urutan layer@layer pengganti gambar; frame terakhir+1 = awal putaran). type=reach 1:4,0 5:-4,0 = letak telapak x,y dari asalnya, lutut mengikuti
layer nama file=aset.tangan.aseprite : lukisan tangan user dari studio. Jangan hapus atau isi bentuk; taruh bentuk di layer lain
Ubah ukuran kanvas atau satu warna di seluruh art: alat ubah dengan kanvas= dan warna=, jangan hitung ulang koordinat sendiri. Ia bisa menambah origin=x,y (titik awal pola dither dan noise) dan within=x,y,w,h (batas aliran fill); biarkan
Hasil: .png (lembar mendatar), .aseprite (layer, palet, tag; bisa dibuka di Aseprite), .json
Setelah buat atau ubah art, panggil periksa: letak masalah (fFRAME x,y LxT [layer]) dan perbaikannya. lihat teks=true: `14 5:2a8b.` = baris 14 mulai kolom 5, dua a, delapan b, satu kosong
TILESET (file sendiri): tile yang otomatis bersambung. Hasil .png, .json (index per tetangga), .tres (terrain Godot 4), _peta.png
tileset nama size=8..64 tiles=47|16 variations=1..8 seed= (16 = jalan/pagar selebar satu petak)
terrain nama color=#rrggbb texture=flat|grass|dirt|sand|stone|brick|water detail=0..1 edge=grass|stone|soft|straight depth= rim= shade= round=
base nama color= texture= : di bawah terrain, opsional   cap nama color= depth= : tudung di sisi atas, untuk platformer. Ganti color/texture dengan from=nama_art (ukuran sama, mend=1 menjahit pinggir)
SPRITE HALUS BERGARIS TINTA (file sendiri): koordinat 0..100, (0,0) kiri atas
cel2d nama size=128 frames=8 fps=12 outline=#rrggbb thickness=2.6
oval nama #rrggbb at=x,y r=rx,ry rot=    capsule nama #rrggbb p=x1,y1,x2,y2 r=r1,r2
poly nama #rrggbb p=x,y;x,y;x,y wave=jarak,fase    slash nama #rrggbb at=x,y r=luar,dalam arc=dari,sampai core=#rrggbb
Semua bentuk: bob=jarak,fase (naik turun) sway=jarak,fase (kiri kanan) vis=dari,sampai (frame dari 0). Selain slash: shade=#rrggbb no_outline=1 glow=1
EFEK GAMBAR (file sendiri, satu baris)
vfx nama style=burst|fire|slash|aura color=#rrggbb core=#rrggbb frames=8 size=64 seed=
EFEK SUARA (file sendiri), pilih satu cara
sfx nama kind=slash|hit|shatter|pickup|dash|explosion pitch=.25..4 duration= seed=
atau `sfx nama` lalu baris: tone wave=square|sine|saw|triangle|noise freq=300,900 (meluncur) time= vol=0..1 start= decay=
MUSIK (file sendiri)
song bpm= key=D scale=major|minor humanize=0..1 stems=yes (tambahan _calm, _combat, _boss)
chords 1 5 6 4 (satu per bar)
melody 8 langkah per bar (- tahan, . diam, | hiasan)
pluck, bass, pad 16 langkah: angka = nada akor, . = diam
drum 16 langkah: k s h . Boleh beberapa baris drum supaya dua pukulan jatuh bersamaan
Setelah buat song atau sfx, panggil periksa. gubah: akor dan melodi yang selaras (song), atau 6 variasi (sfx)
EKSPOR GODOT: ekspor target=godot. Tag, anim, dan sprite berulang, kecuali namanya gerak sekali jalan (attack, jump, hit, die, open, serang, lompat, mati, buka)
