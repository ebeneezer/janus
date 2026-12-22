# SPDX-License-Identifier: GPL-3.0-or-later
from pathlib import Path
import json, urllib.request as http, time
from checks import monitor

def exercise(url,path,archive):
    def api(name,data=None,method=None):
        req=http.Request(url+'client/'+name,None if data is None else json.dumps(data).encode(),
                         {'Content-Type':'application/json'},method=method)
        with http.urlopen(req,timeout=12) as r:
            return json.loads(r.read() or b'null')
    item=dict(repo='sample',generation='1',origin=1,file=1,path='probe',folder=False,
              version=dict(ordinal=0,started='now',archive=archive))
    def save(name,repeat=False):
        action=dict(kind='restore',items=[item],target=path+'/'+name)
        data=dict(server='one',schema_version=1,action=action)
        if name=='b':
            action['items']=[dict(item,folder=True,file=None,version=None,path='')]
        if repeat:data["interval_minutes"]=1
        api('definitions/'+name*32,data,'PUT')
    def arm():
        for t in api('definitions'):
            if 'run' not in t:
                api('runs',t)
    for name in 'ab':save(name)
    from reload_stream import crossing
    crossing(url,arm,api)
    monitor(api,2,'complete')
    for name in 'ab':
        assert (Path(name)/'probe').read_bytes()==Path('probe').read_bytes()
    print('parallel byte comparison OK')
    save('c')
    Path('c').mkdir()
    Path('c/probe').write_text('untouched')
    arm()
    monitor(api,3,'complete',minimum=1)
    assert Path('c/probe').read_bytes()==Path('probe').read_bytes()
    print('atomic replacement OK')

    from control import control
    control(api,save,arm)
