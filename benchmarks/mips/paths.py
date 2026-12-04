"""Where a run lives. MIPS_ROOT moves data, results and reports away from the committed ones."""

import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = Path(os.environ.get("MIPS_ROOT", HERE)).resolve()
DATA = ROOT / "data"
RESULTS = ROOT / "results"
SCRATCH = ROOT / "scratch"
