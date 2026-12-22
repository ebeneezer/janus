# SPDX-License-Identifier: GPL-3.0-or-later
"""Mixed new and shared blocks, with a foreground catalog reader."""
from index_lab import *
from contextlib import ExitStack
from tempfile import TemporaryDirectory
import sys

with TemporaryDirectory() as root, ExitStack() as stack:
    init(root,stack)
    src=Path('data')
    src.mkdir()
    target=src/'00000'
    n=15000
    for i in range(n):
        (src/f'{i:05}').write_bytes(b'1')
    run('borg','create',root+'/repo::first','data')
    addr=port()
    proc=Popen([sys.argv[1],'--bind',addr])
    stack.callback(proc.wait)
    stack.callback(proc.terminate)
    def total():
        return sql("SELECT files,bytes FROM janus_browse.totals WHERE path=''")
    print('initial',wait(addr,lambda row:row.get('stage')=='ready')['last_change'])
    assert total()==f'{n}|{n}'
    target.write_bytes(b'abc')
    (src/'10000').unlink()
    (src/'new').write_bytes(b'0')
    run('borg','create',root+'/repo::second','data')
    start=time.monotonic()
    samples=[]
    while time.monotonic()-start<45:
        t=time.monotonic()
        value=total()
        samples.append(time.monotonic()-t)
        if value==f'{n+1}|{n+3}':
            break
        assert value==f'{n}|{n}',value
        time.sleep(.05)
    else:
        raise AssertionError(observe(addr))
    result=wait(addr,lambda row:row.get('stage')=='ready')['last_change']
    print('update',result,'reads',len(samples),'max_ms',int(max(samples)*1000))
    assert 0<result['decoded']<n
    sql('ANALYZE catalog.member; ANALYZE catalog.file_version; ANALYZE janus_browse.tip')
    assert sql('SELECT count(*) FROM janus_browse.node WHERE generations=2')==str(n)
    assert sql('SELECT count(*) FROM janus_browse.latest')==str(n+2)
