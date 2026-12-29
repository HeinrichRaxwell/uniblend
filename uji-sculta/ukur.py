# ukur GLB dengan cara yang sama untuk kedua mesin: gabung titik sejajar posisi, lalu hitung rusuk
import trimesh,sys,numpy as np
for f in sys.argv[1:]:
    s=trimesh.load(f); T=[]
    for n in s.graph.nodes_geometry:
        M,g=s.graph[n]; m=s.geometry[g].copy(); m.apply_transform(M); T.append(m)
    tot=dict(tri=0,buka=0,nm=0,arah=0,gepeng=0,titik=0,rongsok=0); V=0
    for m in T:
        tot['titik']+=len(m.vertices); tot['tri']+=len(m.faces)
        q=np.round(m.vertices/1e-5).astype(np.int64); _,inv=np.unique(q,axis=0,return_inverse=True); F=inv.reshape(-1)[m.faces]
        bad=(F[:,0]==F[:,1])|(F[:,1]==F[:,2])|(F[:,0]==F[:,2]); tot['rongsok']+=int(bad.sum()); F=F[~bad]
        E=np.concatenate([F[:,[0,1]],F[:,[1,2]],F[:,[2,0]]]); k=np.sort(E,1); u,i,c=np.unique(k,axis=0,return_inverse=True,return_counts=True); i=i.reshape(-1); sg=np.zeros(len(u),int); np.add.at(sg,i,np.where(E[:,0]<E[:,1],1,-1))
        tot['buka']+=int((c==1).sum()); tot['nm']+=int((c>2).sum()); tot['arah']+=int(((c==2)&(sg!=0)).sum())
        p=m.vertices[m.faces]; a=np.linalg.norm(np.cross(p[:,1]-p[:,0],p[:,2]-p[:,0]),axis=1); l=np.max([np.linalg.norm(p[:,i]-p[:,(i+1)%3],axis=1) for i in range(3)],0); tot['gepeng']+=int((a/np.maximum(l*l,1e-12)<.0175).sum()); V+=m.volume
    b=np.array([[m.bounds[0] for m in T],[m.bounds[1] for m in T]]); d=b[1].max(0)-b[0].min(0)
    print(f.split('/')[-2],f.split('/')[-1],tot,'ukuran',np.round(d,2),'vol',round(V,3))
