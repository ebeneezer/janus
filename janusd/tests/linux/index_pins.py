# SPDX-License-Identifier: GPL-3.0-or-later
"""Resolve historical selections through the SQL used by janusd."""
from pathlib import Path
from index_lab import sql

def check():
    base=Path(__file__).absolute().parents[2]/'src/janus_catalog'
    query=(base/'pinned.sql').read_text()
    prepare='SET search_path=pg_catalog,janus_browse,catalog;PREPARE p AS '+query+';'
    folder=sql(prepare+"EXECUTE p('sample','1',1,'src',true,NULL,'',0)")
    assert len(folder.splitlines())==3 and 'src/b' not in folder,folder
    fid,h,pos=sql("""SELECT n.file_id,encode(a.borg_id,'hex'),m.item_no FROM
        janus_browse.node n JOIN catalog.file_version USING(file_id)
        JOIN catalog.member m USING(version_id) JOIN catalog.archive_block USING(block_id)
        JOIN janus_browse.published a USING(archive_id)
        WHERE path='src/sub/a' AND a.archive_id=1""").split('|')
    pinned=sql(prepare+f"EXECUTE p('sample','1',1,'src/sub/a',false,{fid},'{h}',{pos})")
    assert pinned==f'{h}|{pos}|src/sub/a|3',pinned
    assert sql("""SELECT bytes FROM janus_browse.latest l JOIN janus_browse.node n
        USING(file_id) WHERE path='src/sub/a'""")=='5'
