# Exact dev-only duplicate removal used before native budget scan.
import numpy as np,json
from pathlib import Path
s=json.loads(Path('screen.json').read_text());p=np.fromfile('priorities_val.bin','<f4').reshape(-1,500,316)
p[[0,1,2,4,5,6,7]].tofile('priorities_val.bin')
s['selected'].pop(1);s['names'].pop(3);Path('screen.json').write_text(json.dumps(s,indent=2))
