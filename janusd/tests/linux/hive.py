# SPDX-License-Identifier: GPL-3.0-or-later
import os, json, contextlib, sys, tempfile, time, urllib.request as http
from lab import setup, port
from instances import start
from schedules import schedules

def call(url,body=None):
    req=http.Request(url,None if body is None else json.dumps(body).encode(),
        {'Content-Type':'application/json'},method='GET' if body is None else 'PUT')
    with http.urlopen(req,timeout=7) as r:
        return json.loads(r.read() or b'null')

def wait(client,want):
    for _ in range(48):
        if call(client+'client/workspace')==want:
            return
        time.sleep(.5)
    raise RuntimeError('replication timeout')

bin,root=map(os.path.abspath,sys.argv[1:])
with tempfile.TemporaryDirectory() as path, contextlib.ExitStack() as stack:
    setup(path,stack)
    peers={'one':port(),'two':port()}
    for name in peers:
        start(stack,bin,root,name,peers)
    time.sleep(1)
    a,b,c=[start(stack,bin,root,user,peers,server)
        for user,server in [('alice','one'),('alice','two'),('bob','one')]]
    assert call(a+'client/workspace') is None
    layout=dict(schema_version=1,theme='dark',left=300,mid=365)
    call(a+'cfg/janus-workspace',layout)
    wait(b,layout)
    assert call(c+'client/workspace') is None
    print('A -> B, defaults and identity isolation OK',flush=True)
    layout['theme']='light'
    call(b+'cfg/janus-workspace',layout)
    wait(a,layout)
    draft=dict(schema_version=1,server='one',marks=[],forms=[])
    call(a+'client/draft?server=one',draft)
    assert call(a+'client/draft?server=one')==draft
    assert call(c+'client/draft?server=one') is None
    assert call(b+'client/draft?server=two') is None
    print('B -> A, draft ownership OK')
    clear=http.Request(a+'client/draft?server=one',b'null',{'Content-Type':'application/json'},method='PUT')
    assert http.urlopen(clear).status==204
    assert call(a+'client/draft?server=one') is None
    schedules(call, a)
