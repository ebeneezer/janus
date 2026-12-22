# SPDX-License-Identifier: GPL-3.0-or-later
"""Binary COPY files in a private per-archive spool. No file contents."""
import json,struct,os,re,sys,itertools
from datetime import datetime, timezone
from pathlib import Path
import msgpack as mp
from borg import __version__
from borg.logger import setup_logging
setup_logging(level="warning")
from borg.repository import Repository
from borg.archive import Archive
from borg.helpers import Manifest

def enc(x):
    return x.encode('utf8','surrogateescape') if isinstance(x,str) else x

def num(x):
    return struct.pack("!i",x)

def big(x):
    if isinstance(x,bytes):
        x=int.from_bytes(x,"little",signed=True)
    if x is not None and -2**63<=x<2**63:
        return struct.pack('!q',x)

def flag(x):
    if x is not None:
        return struct.pack('!?',x)

def stamp(x):
    d=datetime.fromisoformat(x)
    if d.tzinfo:
        d=d.astimezone(timezone.utc).replace(tzinfo=None)
    t=d-datetime(2000,1,1)
    return big((t.days*86400+t.seconds)*1000000+t.microseconds)

def put(name,*args):
    f=files[name]
    f.write(struct.pack('!h',len(args)))
    for v in args:
        if v is None:
            f.write(num(-1))
        else:
            f.write(num(len(v)))
            f.write(v)

def allocate(name):
    ids[name]+=1
    return ids[name]

def begin():
    for name in "archive item_block archive_block member attributes xattr payload extent chunk file_path file_version".split():
        f=files[name]=open(name+'.bin','wb',131072)
        f.write(b'PGCOPY\n\xff\r\n\0'+bytes(8))

def finish():
    for f in files.values():
        f.write(b'\xff\xff')
        f.close()
    files.clear()
