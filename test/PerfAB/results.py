"""Summary of a PerfAB run folder: per profile, mean fps, frame-time median,
p95, p99 and the 1% low (1000 / p99). Only measures named run_* count."""
import re, sys, statistics as st
from pathlib import Path
from collections import defaultdict

def latest():
    runs = sorted((Path(__file__).parent / 'runs').glob('*'))
    if not runs: raise SystemExit('no runs yet')
    return runs[-1]

root = Path(sys.argv[1]) if len(sys.argv) > 1 else latest()
rows = defaultdict(lambda: {'frames': 0, 'ms': 0.0, 'p50': [], 'p95': [], 'p99': [], 'max': [], 'runs': 0, 'lighting': []})
for log in sorted(root.glob('*.log')):
    profile = log.stem.split('.r')[0]
    text = log.read_text(errors='replace')
    r = rows[profile]
    found = False
    for name, frames, ms in re.findall(r'scene: measure (run_\d+): (\d+) frames in (\d+) ms', text):
        r['frames'] += int(frames); r['ms'] += float(ms); found = True
    for name, *v in re.findall(r'trial (run_\d+) ms median=([\d.]+) p95=([\d.]+) p99=([\d.]+) max=([\d.]+)', text):
        for k, x in zip(('p50', 'p95', 'p99', 'max'), v): r[k].append(float(x))
    for m in re.findall(r'two-part lighting: \d+ pairs, A=([\d.]+) B=([\d.]+) blocked=([\d.]+) overlap_min=([\d.]+) span=([\d.]+) ms', text):
        r['lighting'].append(tuple(map(float, m)))
    if found: r['runs'] += 1
    else: print(f'warning: {log.name} has no run_* measures (crash or early exit?)')

print(f'{root}\n')
print(f"{'profile':<14}{'runs':>5}{'fps':>9}{'p50 ms':>9}{'p95 ms':>9}{'p99 ms':>9}{'1% low':>9}{'max ms':>9}")
order = sorted(rows, key=lambda p: (p != 'stock', p))
base = None
for p in order:
    r = rows[p]
    if not r['frames']: continue
    fps = r['frames'] * 1000 / r['ms']
    med = lambda k: st.median(r[k]) if r[k] else float('nan')
    low = 1000 / med('p99') if r['p99'] else float('nan')
    base = base or (fps, low)
    print(f"{p:<14}{r['runs']:>5}{fps:>9.2f}{med('p50'):>9.2f}{med('p95'):>9.2f}{med('p99'):>9.2f}{low:>9.1f}{med('max'):>9.2f}"
          f"   fps {100*(fps/base[0]-1):+.1f}%  1%low {100*(low/base[1]-1):+.1f}%")
    if r['lighting']:
        a, b, bl, ov, sp = (st.mean(x) for x in zip(*r['lighting']))
        print(f"{'':<14}lighting A={a:.2f} B={b:.2f} blocked={bl:.2f} overlap={ov:.2f} span={sp:.2f} ms")
print('\nDifferences under ~2% are within run-to-run noise unless they repeat across rounds.')
