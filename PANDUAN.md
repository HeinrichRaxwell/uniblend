Satu perintah per baris: `perintah nama [bahan] kunci=nilai`. Meter, sumbu y ke atas. `# ` = komentar. Kata kunci Indonesia/Inggris diterima.
Gaya global proyek: buat `game.dna` (`palette wall=#... accent=#... wear=0.3`), lalu pakai `$wall`, `$accent`, `$wear` di resep mana pun.

BENDA & MAP 3D
mat nama #rrggbb roughness=0..1 metallic=0..1 emissive=#rrggbb tex=concrete|metal|wood|brick|stone wear=0..1
box nama bahan size=x,y,z bevel=
lathe nama bahan p=r,y;r,y (smooth=2, thickness=, arc=, seg=)
band nama bahan follow=nama_lathe y=daftar width=
arch nama bahan radius= length= thickness= seg=
loft nama bahan p=rx,rz,y[,zc];... seg= thick= jagged= teeth= : jubah/tudung berongga & tepi sobek
sculpt nama bahan p=x,y,z,r;ax,ay,az,bx,by,bz,r1,r2 [cut=...] [shell=] [blend=] [triangles=] : SDF organik menyatu
cut nama size=x,y,z at=x,y,z rot=rx,ry,rz : potong bagian dengan kotak/busur miring
tree nama kulit leaves=bahan seed= trunk= crown=x,y,z center=x,y,z clumps= leaf_radius= triangles=
Posisi & Modifikasi: at=x,y,z rot=rx,ry,rz on=bagian.top|bottom|left|right|front|back symmetry=x|z|xz fracture=2..24 seed= collider=mesh|box
hinge nama at=x,y,z axis=x|y|z parts=daftar [parent=engsel_induk]
anim nama hinge=nama [ease=linear|in|out|inout|snap] detik:derajat detik:derajat ...
sprite nama_anim frames= size= camera=putar,tunduk colors= : ekspor PNG + _normal.png (Dead Cells 2D lighting) + JSON

KARAKTER (file sendiri)
character nama head= jaw= nose= eyes= brows= shoulders= weight= legs= (0.5..2) hair=messy|buzz|bob|curly|bald
color skin= hair= shirt= pants= shoes= eyes=
motion idle walk wave
sprite walk frames=8 size=96

VFX FLIPBOOK 2D (file sendiri)
vfx nama style=burst|fire|slash|aura color=#rrggbb core=#rrggbb frames=8 size=64 seed=1

CEL2D SPRITE & ANIMASI 2D (file sendiri)
cel2d nama size=128 frames=8 fps=12 outline=#090b12 thickness=3.5
oval|capsule|poly|slash nama #rrggbb ... shade=#rrggbb bob=a,ph sway=a,ph wave=a,ph vis=f0,f1

MUSIK & SFX (file sendiri)
song bpm= key=D scale=major|minor humanize=0..1 stems=yes|no
chords 1 5 6 4 (satu per bar)
melody 8 langkah per bar (- tahan, . diam, | hiasan)
pluck, bass, pad 16 langkah: angka = nada akor, . = diam
drum 16 langkah: k s h .
sfx nama kind=slash|hit|shatter|pickup|dash|explosion pitch=0.25..4 duration=0.05..3 seed=1
