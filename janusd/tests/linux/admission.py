# SPDX-License-Identifier: GPL-3.0-or-later
import contextlib,os,sys,tempfile,time,json,subprocess
from urllib.request import urlopen,Request
from pathlib import Path
from lab import setup,port
from instances import start

binary,web=sys.argv[1:]
def call(url,body=None):
    req=Request(url,None if body is None else json.dumps(body).encode(),{'Content-Type':'application/json'})
    return json.loads(urlopen(req,timeout=16).read() or b'null')

def fresh(cfg):
    addr=port()
    p=subprocess.Popen([binary,"--client","--bind",addr],env=dict(os.environ,JANUSD_CONFIG=cfg))
    stack.callback(p.wait,timeout=4)
    stack.callback(p.terminate)
    time.sleep(.5)
    return 'http://'+addr+'/api/client/',p

with tempfile.TemporaryDirectory() as root,contextlib.ExitStack() as stack:
    setup(root,stack)
    peers={"one":port(),"two":port()}
    for n in peers:
        start(stack,binary,web,n,peers)
    alice=start(stack,binary,web,"alice",peers,"one")
    cfg=Path(root)/"new.toml"
    cfg.touch(mode=0o600)
    url,proc=fresh(cfg)
    assert call(url+'peers')==[] and call(url+'workspace') is None
    token=call(alice+'client/invite','one')
    call(url+'join',token)
    assert 'one' in call(url+'peers')
    print("Device admitted",flush=True)
    for i in range(50):
        if call(url+'peers')==['one','two']:break
        time.sleep(1)
    assert call(url+'peers')==['one','two']
    proc.terminate()
    proc.wait(4)
    url,proc=fresh(cfg)
    assert call(url+'peers')==['one','two'] and call(url+'workspace') is None
    other,p=fresh("empty.toml")
    try:
        call(other+'join',token)
        raise AssertionError('key reused')
    except OSError:
        assert not call(other+'peers')
    print("Discovery, reconnect and replay rejection OK")
