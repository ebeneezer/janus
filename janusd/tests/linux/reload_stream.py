# SPDX-License-Identifier: GPL-3.0-or-later
"""Hold both local restore requests open across replacement of the mTLS router."""
from pathlib import Path
from subprocess import Popen,PIPE
from index_lab import sql
from urllib.request import urlopen,Request
import json,os,time

def crossing(url,arm,api):
    assert Path(os.environ['PGHOST'])==Path.cwd()
    lock=Popen(['psql','-XAtq','-v','ON_ERROR_STOP=1','-d','one'],stdin=PIPE,stdout=PIPE,text=True)
    try:
        lock.stdin.write("BEGIN;LOCK janus_browse.node;SELECT 'locked';\n")
        lock.stdin.flush()
        assert lock.stdout.readline().strip()=='locked'
        arm()
        for i in range(120):
            if sql("""SELECT count(*) FROM pg_stat_activity
              WHERE application_name='janusd-reader' AND wait_event_type='Lock'""")=='2':
                break
            time.sleep(.1)
        else: raise AssertionError('No parallel restores')
        cfg=next(Path('.').glob('one*/server.toml'))
        cfg.write_text(cfg.read_text()+f'extra="{Path.cwd()}/repo"\n')
        data=json.dumps(dict(server='one',view='repositories')).encode()
        for i in range(60):
            time.sleep(.1)
            with urlopen(Request(url+'catalog/read',data,{'Content-Type':'application/json'}),timeout=3) as r:
                if 'extra' in json.load(r)['repositories']:break
        else: raise AssertionError('New inventory unavailable')
        assert len(api('runs'))==2
        print('Updated mTLS router during two active restores')
    finally:
        lock.communicate('ROLLBACK;\n',timeout=5)
