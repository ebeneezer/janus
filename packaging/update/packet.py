# SPDX-License-Identifier: GPL-3.0-or-later
from pathlib import Path
from tempfile import TemporaryDirectory
from subprocess import run, DEVNULL
import platform, os, stat

PREFIX=b'janusd/linux-x86_64/v1'+bytes(1)
LIMIT=32*1024*1024
CONFIG=Path('/etc/janusd')
HOME=Path('/opt/janusd')
STATE=Path('/var/lib/janus-update')

def number(version):
    a,b,c=map(int,version.split('.'))
    if not all(0<=i<1048576 for i in (a,b,c)):
        raise ValueError('bad release number')
    return (a<<40)+(b<<20)+c

def check(data,key=CONFIG/'release.der'):
    msg=data[64:]
    if platform.machine()!='x86_64' or len(data)>LIMIT or not msg.startswith(PREFIX):
        raise ValueError('bad release target')
    with TemporaryDirectory() as d:
        sig=Path(d)/'signature'
        body=Path(d)/'payload'
        sig.write_bytes(data[:64])
        body.write_bytes(msg)
        run(['openssl','pkeyutl','-verify','-rawin','-pubin','-keyform','DER',
            '-inkey',key,'-sigfile',sig,'-in',body],check=True,stdout=DEVNULL)
    return int.from_bytes(msg[len(PREFIX):len(PREFIX)+8],'big')

def read(path):
    with os.fdopen(os.open(path,os.O_RDONLY|os.O_NONBLOCK|os.O_NOFOLLOW),'rb') as f:
        if not stat.S_ISREG(os.fstat(f.fileno()).st_mode):
            raise ValueError('not a package')
        return f.read(LIMIT+1)

def replace(target,data):
    stage=target.with_suffix('.new')
    stage.write_bytes(data)
    stage.replace(target)
