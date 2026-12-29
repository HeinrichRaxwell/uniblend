import trimesh,sys,numpy as np
for p in sys.argv[1:]:
    s=trimesh.load(p); V=[];F=[];k=0
    for n in s.graph.nodes_geometry:
        M,g=s.graph[n]; m=s.geometry[g].copy(); m.apply_transform(M); V.append(m.vertices);F.append(m.faces+k);k+=len(m.vertices)
    V=np.vstack(V);F=np.vstack(F); _,ix=np.unique(np.round(V,5),axis=0,return_inverse=True);f=ix.reshape(-1)[F]
    bad=(f[:,0]==f[:,1])|(f[:,1]==f[:,2])|(f[:,0]==f[:,2]); f=f[~bad]
    e=np.sort(np.vstack([f[:,[0,1]],f[:,[1,2]],f[:,[2,0]]]),axis=1); _,c=np.unique(e,axis=0,return_counts=True)
    print(p,len(f),'degenerat',bad.sum(),'buka',(c==1).sum(),'>2',(c>2).sum())
