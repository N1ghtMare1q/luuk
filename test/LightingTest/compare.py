from pathlib import Path
import re,statistics as st
for p in sorted(Path(__file__).parent.glob('*.log')):
    samples=[]
    last=[]
    for line in p.open(errors='replace'):
        m=re.search(r'render::frames: ([\d.]+) fps, ([\d.]+) ms a frame',line)
        if m: samples.append(float(m[2]))
        m=re.search(r'last done: lighting (\d+) %',line)
        if m: last.append(int(m[1]))
    if len(samples)>3:
        ms=samples[3:]
        print(p.stem,len(ms),'reports after warmup. Median ms:',round(st.median(ms),2),'median base FPS:',round(1000/st.median(ms),1) if st.median(ms)>0 else '-','lighting last % (reports naming lighting):',round(st.mean(last),1) if last else '-')
