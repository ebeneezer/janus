# SPDX-License-Identifier: GPL-3.0-or-later
"""Sign the executable with its embedded UI and the corresponding web sources."""
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
from tempfile import TemporaryDirectory
from subprocess import check_output
import sys
from packet import PREFIX, number

root, binary, key, dest = map(Path, sys.argv[1:])
version = check_output([binary, '--help']).decode().splitlines()[0].split()[1]
with TemporaryDirectory() as d:
    d = Path(d)
    with ZipFile(d/'body', 'w', ZIP_DEFLATED) as z:
        z.write(binary, 'janusd')
        base = root/'web'
        for name in ['index.html','package.json','package-lock.json','tsconfig.json','vite.config.ts']:
            z.write(base/name, 'sources/'+name)
        for path in sorted((base/'src').rglob('*')):
            if path.is_file() and not path.is_symlink():
                z.write(path, 'sources/'+str(path.relative_to(base)))
    payload = PREFIX + number(version).to_bytes(8,'big') + (d/'body').read_bytes()
    (d/'payload').write_bytes(payload)
    signature = check_output(['openssl','pkeyutl','-sign','-rawin','-inkey',key,'-in',d/'payload'])
    assert len(signature)==64
    dest.with_suffix('.next').write_bytes(signature+payload)
    dest.with_suffix('.next').replace(dest)
    print('Signed',version,dest.name)
