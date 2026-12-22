# SPDX-License-Identifier: GPL-3.0-or-later
"""Exercise host settings through both daemon profiles, including stale edits."""
from contextlib import ExitStack
from pathlib import Path
from tempfile import TemporaryDirectory
import os,sys,time,json,urllib.request as http
from instances import start
from lab import setup,port

binary,web=map(os.path.abspath,sys.argv[1:])
with TemporaryDirectory() as root, ExitStack() as stack:
    setup(root,stack)
    peers={'one':port(),'two':port()}
    start(stack,binary,web,'one',peers,restore=True)
    time.sleep(.5)
    client=start(stack,binary,web,'alice',peers,'one')
    def call(row=None):
        r=http.Request(client+'client/hosts/one',None if not row else json.dumps(row).encode(),
            {'Content-Type':'application/json'},method='PUT' if row else 'GET')
        return json.load(http.urlopen(r,timeout=10))
    f=next(Path().glob('one*/server.toml'))
    text=f.read_text()
    old=call()
    assert 'repositories' not in old['host']
    data=call()
    host=data['host']
    host['loglevel']=9
    assert 'error' in call(data) and f.read_text()==text
    host['loglevel']=2
    host['indexer']['interval_seconds']=23
    changed=call(data)
    assert 'error' not in changed,changed
    assert "[indexer]" in f.read_text()
    assert changed['host']==host and call()==changed
    assert 'error' in call(old) and call()==changed
    assert 'sample="'+root+'/repo"' in f.read_text()
    changed['host']['indexer']['enabled']=True
    assert 'error' in call(changed)
    assert call()['host']['indexer']['enabled']==False
    print('Host settings, client TLS, validation, active readback and stale save OK')
