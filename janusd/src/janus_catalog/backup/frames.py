# SPDX-License-Identifier: GPL-3.0-or-later
import os, stat, struct, sys
from borg.logger import setup_logging
setup_logging(level="warning")
from borg.archive import Archive, ChunksProcessor, Item, get_chunker, CHUNKER_PARAMS
from borg.repository import Repository
from borg.cache import Cache
from borg.helpers import Manifest

stream = sys.stdin.buffer


def require(ok):
    if not ok:
        raise ValueError("Invalid backup stream or repository")


def exact(n):
    part = stream.read(n)
    require(len(part) == n)
    return part


class Payload:
    def __init__(self, n):
        self.left = n

    def read(self, n):
        n = min(n, self.left)
        self.left -= n
        return exact(n)


def receive(archive, cp, cache, chunker):
    magic, count, limit = struct.unpack(">4sQQ", exact(20))
    require(magic == b"JNB1" and count)
    total = 0
    for _ in range(count):
        n, mode, uid, gid, ns, size = struct.unpack(">IIIIqQ", exact(32))
        total += size
        require(0 < n <= 8192 and total <= limit)
        raw = exact(n)
        require(b"\0" not in raw and not set(raw.split(b"/")).intersection((b"", b".", b"..")))
        item = Item(path=os.fsdecode(raw), mode=mode, uid=uid, gid=gid, mtime=ns)
        if stat.S_ISLNK(mode):
            length, = struct.unpack(">I", exact(4))
            require(not size and 0 < length <= 8192)
            item.source = os.fsdecode(exact(length))
        elif stat.S_ISREG(mode):
            fd = Payload(size)
            cp.process_file_chunks(item, cache, archive.stats, False, chunker.chunkify(fd))
            require(not fd.left and item.get_size(memorize=True) == size)
            archive.stats.nfiles += 1
        else:
            require(stat.S_ISDIR(mode) and not size)
        archive.add_item(item)
    require(total == limit and exact(6) == b"DONEOK" and not stream.read(1))
    return total
