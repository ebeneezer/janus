# SPDX-License-Identifier: GPL-3.0-or-later
import time
from pathlib import Path
from checks import monitor
from urllib.error import HTTPError

def control(api,save,arm):
    save('d')
    task=next(t for t in api('definitions') if t['id']=='d'*32)
    api('runs',task)
    try:
        api('runs',task)
    except HTTPError as e:
        assert e.code==409
    else:
        raise AssertionError("Task armed twice")
    for _ in range(200):
        if 'one:'+task['id'] in api('runs'):
            api('stop',task)
            break
        time.sleep(.03)
    else:
        raise AssertionError("Did not see running task")
    monitor(api,1,'stopped',minimum=0)
    assert not Path('d/probe').exists()
    Path('e').mkdir()
    Path('e/probe').write_text('previous')
    save('e',True)
    arm()
    for _ in range(150):
        row=next(t for t in api('definitions') if t['id']=='e'*32)
        r=row['run']
        if r['state']=='waiting' and r.get('files'):
            assert r['due']>time.time()*1000+30000
            paths=list(Path('e').glob('probe'))
            assert len(paths)==1 and paths[0].read_bytes()==Path('probe').read_bytes()
            print("Double start rejected, stop and repeat OK")
            return
        time.sleep(.1)
    raise AssertionError(row)
