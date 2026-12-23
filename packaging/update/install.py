# SPDX-License-Identifier: GPL-3.0-or-later
from subprocess import check_output,run
from pathlib import Path
from packet import HOME, PREFIX, STATE, number, replace
import io, os, time, tempfile, zipfile

BINARY=HOME/'janusd'

def build(path):
    return number(check_output([path,'--help'],timeout=5).decode().split()[1])

def extract(path,n,data):
    with zipfile.ZipFile(io.BytesIO(data[64+len(PREFIX)+8:])) as z:
        if z.namelist().count('janusd')!=1 or z.getinfo('janusd').file_size>100*1024*1024:
            raise ValueError('unexpected contents')
        path.write_bytes(z.read('janusd'))
        path.chmod(0o755)
    if build(path)!=n: raise ValueError('version mismatch')

def restart():
    run(['systemctl','restart','janusd.service'],check=True)

def activate(n,data):
    with tempfile.TemporaryDirectory(dir=HOME) as d:
        old,new=Path(d)/'before',Path(d)/'after'
        extract(new,n,data)
        os.link(BINARY,old)
        os.replace(new,BINARY)
        try:
            restart()
            time.sleep(5)
            pid=int(check_output(['systemctl','show','janusd','-p','MainPID','--value']))
            if pid<=1 or not BINARY.samefile(f'/proc/{pid}/exe'):
                raise RuntimeError('startup failed')
        except BaseException:
            os.replace(old,BINARY)
            (STATE/'failed').write_text(str(n))
            restart()
            raise
    print('Activated janusd',n,flush=True)
