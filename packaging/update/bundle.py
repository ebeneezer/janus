# SPDX-License-Identifier: GPL-3.0-or-later
"""Produce one dependency-free updater. No package extraction or bytecode cache."""
from pathlib import Path
import sys
base=Path(__file__).parent
lines=[]
for name in ['packet','network','install','update']:
    for line in (base/(name+'.py')).read_text().splitlines():
        if line.startswith(('from network ','from install ','from packet ')):continue
        if lines and line.startswith('# SPDX'):continue
        lines.append(line)
    lines.append('')
script='\n'.join(lines)
compile(script,'janus-update','exec')
Path(sys.argv[1]).write_text(script)
