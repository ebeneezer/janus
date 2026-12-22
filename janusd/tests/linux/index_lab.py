# SPDX-License-Identifier: GPL-3.0-or-later
"""Exercise the same SQL projection and writer grants as a new server."""
from pathlib import Path
from subprocess import check_output, Popen
from lab import setup, run, port
import json, os, time, urllib.request

def sql(stmt):
    return check_output(['psql','-XAtq','-d','one','-c',stmt],text=True).strip()

def init(root,stack):
    ddl=Path('sql').absolute()
    setup(root,stack)
    os.environ['PGOPTIONS']='-c jit=off'
    files=[*sorted((ddl/'catalog').glob('*.sql')),*sorted((ddl/'browse').glob('*.sql')),*[ddl/'indexer'/f for f in ('lookup.sql','projection.sql','clocks.sql','grants.sql')]]
    sql('CREATE ROLE janusd_indexer LOGIN;CREATE ROLE janusd_reader')
    run('psql','-Xq','-v','ON_ERROR_STOP=1','-d','one',*[v for f in files for v in ('-f',f)])
    os.environ.update(CREDENTIALS_DIRECTORY=root,JANUSD_CONFIG=root+'/server.toml',
        BORG_BASE_DIR=root+'/borg',BORG_UNKNOWN_UNENCRYPTED_REPO_ACCESS_IS_OK='yes')
    Path('indexer').write_text(f'host={root} dbname=one user=janusd_indexer')
    Path('server.toml').write_text(f"""name="lab"
borg_version="1"
[repositories]
sample="{root}/repo"
[indexer]
enabled=true
interval_seconds=1
""")
    run('borg','init','--encryption=none',root+'/repo')

def observe(addr):
    with urllib.request.urlopen(f'http://{addr}/api/server',timeout=2) as f:
        return json.load(f)['indexer']['repositories'].get('sample',{})

def wait(addr,check):
    row={}
    for i in range(400):
        time.sleep(.15)
        try:
            row=observe(addr)
        except OSError:
            continue
        if check(row):
            return row
    raise AssertionError((row,Path('lab.log').read_text()[-1000:]))

def check_clock(seconds):
    rows=sql("SELECT latest_ns FROM janus_browse.totals").splitlines()
    assert rows==[str(seconds*10**9)]*3,rows
