# SPDX-License-Identifier: GPL-3.0-or-later
"""Parallel restores with real Borg, isolated state, mTLS and local writes."""
import contextlib, tempfile, os, sys, json, subprocess, time
from pathlib import Path
from lab import setup, run, port
from instances import start
from concurrent_runs import exercise

binary, root = map(os.path.abspath,sys.argv[1:])
fixture=Path(__file__).with_name('fixture.sql').absolute()
with tempfile.TemporaryDirectory() as path,contextlib.ExitStack() as stack:
    setup(path,stack)
    os.environ.update(BORG_BASE_DIR=path+'/borg',BORG_CACHE_DIR=path+'/cache',
                      BORG_SECURITY_DIR=path+'/security',JANUSD_RESTORE='1')
    Path('probe').write_bytes(os.urandom(16*1024**2))
    run('borg','init','--encryption=none','./repo')
    run('borg','create','-C','none','./repo::trial','probe')
    info=json.loads(subprocess.check_output(['borg','list','--json','./repo']))
    archive=info['archives'][0]['id']
    run('psql','-v','ON_ERROR_STOP=1','-d','one','-v','hash='+archive,'-f',fixture)
    peers={'one':port(),'two':port()}
    start(stack,binary,root,'one',peers,restore=True)
    time.sleep(.7)
    url=start(stack,binary,root,'alice',peers,'one')
    exercise(url,path,archive)
