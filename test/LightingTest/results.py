from pathlib import Path
import re,statistics as st
logs=sorted((Path(__file__).parent/'runs').glob('*/LightingWorker.log'),reverse=True)
for path in logs:
 text=path.read_text(errors='replace')
 if 'lighting trial switched' in text: break
else: raise SystemExit('No trial yet')
print(path)
for mode in ('stock','priority','worker'):
 rows=re.findall(r'scene: measure '+mode+r'_(\d+): (\d+) frames in (\d+) ms',text)
 pct=re.findall(r'trial '+mode+r'_\d+ ms median=([\d.]+) p95=([\d.]+) p99=([\d.]+) max=([\d.]+)',text)
 if not rows: continue
 frames=sum(int(f) for _,f,_ in rows)
 ms=sum(int(t) for _,_,t in rows)
 print(mode,'samples',len(rows),'fps',round(frames*1000/ms,2),'mean ms',round(ms/frames,2),'each fps',[round(int(f)*1000/int(t),2) for _,f,t in rows],'median of interval p50/p95/p99/max',[round(st.median(map(float,x)),2) for x in zip(*pct)])
