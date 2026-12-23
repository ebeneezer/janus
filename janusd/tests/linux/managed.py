# SPDX-License-Identifier: GPL-3.0-or-later
"""Provision a real encrypted destination through both janusd profiles."""
import sys,os,time,urllib.request as http,json,secrets
from pathlib import Path
from tempfile import TemporaryDirectory
from contextlib import ExitStack
from index_lab import init,sql,port
from instances import start
from managed_check import check

with TemporaryDirectory() as root,ExitStack() as stack:
    binary,web=sys.argv[1:]
    init(root,stack)
    peers={"one":port(),"two":port()}
    for folder in ("new","exports"):
        Path(folder).mkdir(mode=0o700)
    os.environ["JANUSD_BACKUP_ROOTS"]=root+"/src"
    sql("GRANT USAGE ON SCHEMA catalog,janus_browse TO janusd_state;"
        "GRANT SELECT ON ALL TABLES IN SCHEMA catalog,janus_browse TO janusd_state")
    from managed_retention import scope
    os.environ["TEST_BINARY"]=binary
    process=start(stack,binary,web,"one",peers,restore=True)
    cfg=Path("one"+peers["one"].split(":")[1])
    secret=secrets.token_hex(32)
    (cfg/"borg-pass").write_text(secret)
    path=cfg/"server.toml"
    path.write_text(path.read_text().replace('[database]',f'[database]\nindexer="host={root} dbname=one user=janusd_indexer"'))
    with (cfg/"server.toml").open("a") as out:
        out.write(f'[storage]\nrepository_root="{root}/new"\nkey_exports="{root}/exports"\n[repository_ids]\nsample="{scope()}"\n')
        out.write("[indexer]\nenabled=true\ninterval_seconds=600\n")
    url=start(stack,binary,web,"alice",peers,"one")
    def api(name,data=None,method=None):
        req=http.Request(url+name,None if data is None else json.dumps(data).encode(),
                         {"Content-Type":"application/json"},method=method)
        with http.urlopen(req,timeout=50) as r:
            return json.loads(r.read() or b'null')
    time.sleep(2)
    os.environ["BORG_PASSPHRASE"]=secret
    check(root,cfg,api)
    from managed_expiry import expire
    expire(process,cfg)
