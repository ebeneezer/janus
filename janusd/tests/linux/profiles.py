# SPDX-License-Identifier: GPL-3.0-or-later

import contextlib, http.client, json, os, socket, subprocess, sys, tempfile, time

binary, root = map(os.path.abspath, sys.argv[1:])
with tempfile.TemporaryDirectory() as data, contextlib.ExitStack() as stack:
    def launch(mode):
        with socket.socket() as sock:
            sock.bind(('127.0.0.1',0))
            port = sock.getsockname()[1]
        args = [binary,'--bind',f'127.0.0.1:{port}']
        if mode=='client':
            args+=['--client','--config-db',data+'/client.db']
        process = subprocess.Popen(args, env=dict(os.environ,JANUSD_WEB_ROOT=root))
        stack.callback(process.wait, timeout=3)
        stack.callback(process.terminate)
        def get(path,status=200):
            with contextlib.closing(http.client.HTTPConnection('127.0.0.1',port,timeout=5)) as c:
                c.request('GET',path)
                r=c.getresponse()
                assert r.status==status,(path,r.status)
                return r.read()
        for attempt in range(100):
            try:
                assert json.loads(get('/api/health'))['status']=='ok'
                return get
            except ConnectionRefusedError:
                time.sleep(0.1)
        raise RuntimeError(mode)
    server,client=launch('server'),launch('client')
    server('/',404)
    server('/api/cfg',404)
    server('/api/repos',404)
    server('/api/client',404)
    server("/api/client/definitions",404)
    assert json.loads(client("/api/client/definitions"))==[]
    client('/api/server',404)
    assert json.loads(client('/api/client'))['profile']=='client'
    info=json.loads(server('/api/server'))
    assert info['profile']=='server'
    assert client('/')==open(root+'/index.html','rb').read()
    for get,profile in [(server,"server"), (client,"client")]:
        stats=json.loads(get("/api/telemetry"))
        assert stats["profile"] == profile
        assert bool(stats["stages"]["borg_probe"]) == (profile=="server")
    print('Profiles OK', info)
