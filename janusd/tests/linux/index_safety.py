# SPDX-License-Identifier: GPL-3.0-or-later
"""Check restart, failed publication, identical blocks and removal."""
from index_lab import Path, wait, run, sql

def shared(root,addr,published):
    seen=sql('SELECT count(*) FROM catalog.file_version')
    run('borg','create',root+'/repo::clone','src')
    row=published(3)
    assert row['last_change']['decoded']==0,row
    assert sql('SELECT count(*) FROM catalog.file_version')==seen
    assert sql("""SELECT generations,convert_from(archive_name,'UTF8')
      FROM janus_browse.node JOIN janus_browse.latest USING(file_id)
      JOIN janus_browse.published USING(archive_id) WHERE path='src/sub/a'""")=='3|clone'
    run('borg','delete',root+'/repo::clone')
    published(2)

def fail(root,addr):
    sql('REVOKE INSERT ON janus_browse.published FROM janusd_indexer')
    run('borg','rename',root+'/repo::a','renamed')
    wait(addr,lambda row:row.get('result',{}).get('sqlstate')=='42501' and row['result']['reason']=='database')
    assert sql("SELECT count(*) FROM catalog.archive")=='4'
    assert sql("SELECT convert_from(archive_name,'UTF8') FROM janus_browse.published")=='a'

def resume(root,addr,published):
    wait(addr,lambda row:row.get('last_change',{}).get('removed')==1)
    assert sql("SELECT convert_from(archive_name,'UTF8') FROM janus_browse.published")=='renamed'
    assert sql("SELECT count(*) FROM catalog.archive")=='4'
    wait(addr,lambda row:row.get('result',{}).get('changed')==False)
    assert sql("SELECT count(*) FROM catalog.catalog_generation")=='6'
    run('borg','delete',root+'/repo::renamed')
    published(0)
    assert sql('SELECT count(*) FROM janus_browse.node')=='0'
    assert sql('SELECT count(*) FROM janus_browse.facts')=='0'
    assert sql('SELECT files,folders,bytes,latest_ns FROM janus_browse.totals')=='0|0|0|'
    print('Shared blocks, rollback, restart, removal and unchanged poll OK')
