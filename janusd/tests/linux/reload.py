# SPDX-License-Identifier: GPL-3.0-or-later
from pathlib import Path
from tempfile import TemporaryDirectory
from subprocess import Popen
from lab import port
from urllib.request import urlopen
import sys,time,os,json,socket

def wait(addr,level):
    for i in range(50):
        time.sleep(.1)
        try:
            with urlopen('http://'+addr+'/api/server',timeout=1) as res:
                obj=json.load(res)
                if obj['loglevel']==level:return obj['indexer']['interval_seconds']
        except OSError:pass
    raise AssertionError(level)

with TemporaryDirectory() as root, socket.socket() as taken:
    p=Path(root)/'janusd.toml'
    def put(addr,level,seconds=60):
        buf=p.with_suffix('.new')
        buf.write_text(f'name="test"\nbind="{addr}"\nloglevel={level}\n[indexer]\ninterval_seconds={seconds}')
        buf.replace(p)
    taken.bind(('127.0.0.1',0))
    a,b=port(),port()
    put(a,3)
    proc=Popen([sys.argv[1]],env=dict(os.environ,JANUSD_CONFIG=str(p),JOURNAL_STREAM='1:1'),stdout=-1)
    try:
        assert wait(a,3)==60
        for n in [1,2,4]:
            put(a,n,30)
            assert wait(a,n)==30
        for addr,n in [(a,5),('127.0.0.1:'+str(taken.getsockname()[1]),3)]:
            put(addr,n)
            time.sleep(1.6)
            assert wait(a,4)==30
        p.unlink()
        time.sleep(1.6)
        assert wait(a,4)==30
        put(b,3,61)
        assert wait(b,3)==61
        assert proc.poll() is None
    finally:
        proc.terminate()
        logs=proc.communicate()[0]
    assert logs.count(b'configuration rejected')==3,logs
    assert b'<3>' in logs and b'<6>' in logs,logs
    print("All log levels, invalid updates, missing file and rebind OK")
