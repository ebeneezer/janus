# SPDX-License-Identifier: GPL-3.0-or-later
from borg.logger import setup_logging
setup_logging(level="warning")
from borg.repository import Repository
from borg.helpers import Manifest,open_item
from borg.archive import Archive
import json, stat, sys, tarfile
from pathlib import Path

def export(repo, archive, rows, tar):
    manifest, key = Manifest.load(repo,(Manifest.Operation.READ,))
    info = next(a for a in manifest.archives.list() if a.id.hex()==archive)
    src = Archive(repo,key,manifest,info.name,consider_part_files=True)
    todo = dict(rows)
    for ordinal,item in enumerate(src.iter_items()):
        if ordinal not in todo:
            continue
        if item.path.replace(chr(92),chr(92)*2)!=todo.pop(ordinal):
            raise ValueError('different archive path')
        entry = tarfile.TarInfo(item.path)
        entry.mtime = item.mtime // 1000000000
        entry.mode = item.mode & 0o777
        if stat.S_ISLNK(item.mode):
            entry.type = tarfile.SYMTYPE
            entry.linkname = item.source
            entry.pax_headers = {'JANUS.mtime_ns':str(item.mtime)}
            tar.addfile(entry)
        elif stat.S_ISDIR(item.mode):
            entry.type = tarfile.DIRTYPE
            tar.addfile(entry)
        elif stat.S_ISREG(item.mode) and 'chunks' in item:
            entry.size = item.get_size()
            tar.addfile(entry,open_item(src,item))
        else:
            raise ValueError('unsupported type')
        if not todo:
            return
    raise ValueError('missing items')

with tarfile.open(fileobj=sys.stdout.buffer,mode='w|',bufsize=131072) as tar:
    for path,archive,rows in json.load(sys.stdin):
        if Path(path,'lock.exclusive').exists():
            raise RuntimeError('repository busy')
        with Repository(path,lock=False) as repo:
            export(repo,archive,rows,tar)
        if Path(path,'lock.exclusive').exists():
            raise RuntimeError('repository changed')
