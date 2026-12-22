# SPDX-License-Identifier: GPL-3.0-or-later
from index_lab import *
from contextlib import ExitStack
from tempfile import TemporaryDirectory
import sys, index_pins
from index_safety import shared, fail, resume

with TemporaryDirectory() as root, ExitStack() as stack:
    init(root,stack)
    Path('src/sub').mkdir(parents=True)
    file=Path('src/sub/a')
    file.write_bytes(b'abc')
    os.utime(file,(2000000000,2000000000))
    os.setxattr(file,'user.test',b'fixture')
    run('borg','create',root+'/repo::a','src')
    addr=port()
    proc=Popen([sys.argv[1],'--bind',addr])
    try:
        def published(n):
            return wait(addr,lambda row:row.get('stage')=='ready' and
                sql('SELECT count(*) FROM janus_browse.published')==str(n))
        published(1)
        def totals():
            return sql("SELECT files,folders,bytes FROM janus_browse.totals WHERE path=''")
        assert totals()=='1|2|3',totals()
        assert sql("SELECT count(*) FROM janus_browse.attr_text WHERE doc LIKE '%fixture%'")=='1'
        file.write_bytes(b'12345')
        os.utime(file,(2100000000,2100000000))
        Path('src/b').write_bytes(b'2')
        run('borg','create',root+'/repo::b','src')
        published(2)
        check_clock(2100000000)
        assert totals()=='2|2|6',totals()
        assert sql("SELECT generations FROM janus_browse.node WHERE path='src/sub/a'")=='2'
        index_pins.check()
        shared(root,addr,published)
        run('borg','delete',root+'/repo::b')
        published(1)
        check_clock(2000000000)
        assert totals()=='1|2|3',totals()
        assert sql("SELECT count(*) FROM janus_browse.facts")=='1'
        fail(root,addr)
        proc.terminate()
        proc.wait()
        sql('GRANT INSERT ON janus_browse.published TO janusd_indexer')
        proc=Popen([sys.argv[1],'--bind',addr])
        resume(root,addr,published)
    finally:
        proc.terminate()
        proc.wait()
