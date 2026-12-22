# SPDX-License-Identifier: GPL-3.0-or-later
"""Remove middle, oldest and final archives from a live local Borg repository."""
from index_lab import *
from contextlib import ExitStack
from tempfile import TemporaryDirectory
import sys

with TemporaryDirectory() as root, ExitStack() as stack:
    init(root,stack)
    repo=root+'/repo::'
    for name,n in [('old',2),('mid',3),('last',1)]:
        d=Path('src')/name/'nested'
        d.mkdir(parents=True)
        f=d/'file'
        f.write_bytes(b'x'*n)
        os.utime(f,(2000000000+n,)*2)
        Path('shared').write_bytes(b'1234')
        run('borg','create',repo+name,'shared',str(d.parent))
    addr=port()
    child=Popen([sys.argv[1],'--bind',addr])
    stack.callback(child.wait)
    stack.callback(child.terminate)
    for name,n,size,stamp in [('',3,10,3),('mid',2,7,2),('old',1,5,1),('last',0,0,None)]:
        if name:
            run('borg','delete',repo+name)
        wait(addr,lambda row: row.get('stage')=='ready' and
             sql('SELECT count(*) FROM janus_browse.published')==str(n))
        t='janus_browse.totals'
        fields=sql(f"SELECT files,folders,bytes,latest_ns FROM {t} WHERE path=''")
        when=str((2000000000+stamp)*10**9) if stamp else ''
        assert fields==f'{n+1 if n else 0}|{2*n+1 if n else 0}|{size}|{when}',fields
        if name:
            assert sql(f"SELECT count(*) FROM {t} WHERE path LIKE 'src/{name}%'")=='0'
        assert sql(f'SELECT count(*) FROM {t}')==str(2*n+2 if n else 1)
        print('Remaining archives',n,'root',fields,flush=True)
