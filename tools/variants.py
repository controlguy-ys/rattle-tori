import os, shutil, subprocess, re, sys
base=open('src/shade.rs',encoding='utf-8').read()
V={'base':lambda s:s,
'noground':lambda s:s.replace("        let t = &self.themes[it.theme as usize % 5];\n","        if fine < 9.0 { return self.themes[0][0]; }\n        let t = &self.themes[it.theme as usize % 5];\n",1),
'nonoise':lambda s:s.replace("        let (qx, qy) = ((x * 256.0)","        if x < 1e9 { return [0.5, 0.4, 0.6, 0.3]; }\n        let (qx, qy) = ((x * 256.0)",1),
'nosun':lambda s:s.replace("        let slope = 1.0 - sat(n.dot(SUN));","        if p.x < 1e9 { return 1.0; }\n        let slope = 1.0 - sat(n.dot(SUN));",1),
'nolamps':lambda s:s.replace("        let mut sum = ZERO;\n        let k = self.f.mood.lamp;","        if spread < 9.0 { return ZERO; }\n        let mut sum = ZERO;\n        let k = self.f.mood.lamp;",1),
}
for n,f in V.items():
    d='out/v_'+n; shutil.rmtree(d,ignore_errors=True); shutil.copytree('src',d); s=f(base); assert n=='base' or s!=base,n; open(d+'/shade.rs','w',encoding='utf-8').write(s)
