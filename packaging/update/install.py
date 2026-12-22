# SPDX-License-Identifier: GPL-3.0-or-later
import io, os, time, tempfile, zipfile, shutil
from subprocess import check_output,run
from pathlib import Path
from packet import HOME, PREFIX, STATE, number, replace

FILES={'janusd','web/index.html','web/assets/janus-app-icon-256.png','web-sources.zip'}

def switch(path):
    tmp=HOME/'pending'
    tmp.unlink(missing_ok=True)
    tmp.symlink_to(path)
    os.replace(tmp, HOME/'current')
    run(['systemctl','restart','janusd.service'],check=True)

def activate(n,data):
    old=(HOME/'current').resolve(strict=True)
    folder=Path(tempfile.mkdtemp(dir=HOME,prefix=str(n)+'-'))
    folder.chmod(0o755)
    with zipfile.ZipFile(io.BytesIO(data[64+len(PREFIX)+8:])) as z:
        if set(z.namelist())!=FILES or sum(e.file_size for e in z.infolist())>100*1024*1024:
            raise ValueError('unexpected contents')
        for item in FILES:
            f=folder/item
            f.parent.mkdir(parents=True,exist_ok=True)
            f.write_bytes(z.read(item))
            f.chmod(0o755 if item=='janusd' else 0o644)
    ver=check_output([folder/'janusd','--help'],timeout=5).decode().split()[1]
    if number(ver)!=n:
        raise ValueError('version mismatch')
    (folder/'build').write_text(str(n))
    if (STATE/'relay').is_dir():
        tmp=STATE/'distribute'
        replace(tmp,data)
        tmp.chmod(0o644)
        tmp.replace(STATE/'relay/latest.janus')
    try:
        switch(folder)
        time.sleep(4)
        pid=int(check_output(['systemctl','show','janusd','-p','MainPID','--value']))
        if pid<=1 or Path(f'/proc/{pid}/exe').resolve()!=folder/'janusd':
            raise RuntimeError('startup failed')
    except BaseException:
        (STATE/'failed').write_text(str(n))
        switch(old)
        raise
    replace(STATE/'latest.janus',data)
    print('Activated janusd',ver,flush=True)
