# SPDX-License-Identifier: GPL-3.0-or-later
"""Check directory metadata and profile isolation on loopback."""
from lab import port
from pathlib import Path
import os, sys, tempfile, subprocess, time, json, http.client

def exercise(client, temp):
    addr=port()
    base=Path(temp).resolve()
    folder=base/'part 1'
    if client:
        folder.mkdir()
        (folder/'hello').touch()
        (folder/'link').symlink_to('/')
    cmd=[sys.argv[1],'--bind',addr]+(['--client'] if client else [])
    env=dict(os.environ,JANUSD_WEB_ROOT=sys.argv[2],JANUSD_BACKUP_ROOTS=temp,JANUSD_RESTORE_ROOTS=temp)
    cfg=base/'lab.toml'
    cfg.write_text('' if client else 'name="test"')
    env['JANUSD_CONFIG']=str(cfg)
    proc=subprocess.Popen(cmd,env=env)
    def ask(path,backup,status=200):
        c=http.client.HTTPConnection(addr,timeout=4)
        data=json.dumps(dict(path=str(path),backup=backup))
        c.request('POST','/api/client/paths',data,{'Content-Type':'application/json'})
        r=c.getresponse()
        assert r.status==status,r.status
        body=r.read()
        c.close()
        return json.loads(body) if status==200 else None
    try:
        for attempt in range(100):
            try:
                ask('',True,200 if client else 404)
                break
            except ConnectionRefusedError:
                time.sleep(.1)
        else:
            raise RuntimeError('startup')
        if client:
            assert ask(base,False)['writable']
            assert ask(folder,False)['rows']==[]
            assert ask(folder,True)['rows']==[dict(name=n,available=True,file=True) for n in ('hello','link')]
            for path in [base.parent,folder/'link',folder/'hello']:
                ask(path,True,403)
    finally:
        proc.terminate()
        proc.wait(timeout=5)

with tempfile.TemporaryDirectory() as tmp:
    exercise(False,tmp)
    exercise(True,tmp)
print('Local picker OK')
