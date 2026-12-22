# SPDX-License-Identifier: GPL-3.0-or-later
"""Run an independent backup and trigger a manual index pass via the client."""
import sys, tempfile, time, os, configparser
from pathlib import Path
from contextlib import ExitStack
from index_lab import init, sql, port
from instances import start
from backup_check import verify, interrupted

with tempfile.TemporaryDirectory() as root, ExitStack() as stack:
    binary, web = sys.argv[1:]
    init(root,stack)
    cfg=configparser.ConfigParser()
    cfg.read("repo/config")
    repo=cfg["repository"]["id"]
    os.environ.update(JANUSD_BACKUP_TARGETS="sample="+repo,JANUSD_BACKUP_ROOTS=root+"/src",
                      JANUSD_RESTORE="1",JANUSD_BACKUP_CACHE=root+"/cachebase")
    sql("GRANT USAGE ON SCHEMA catalog,janus_browse TO janusd_state;"
        "GRANT SELECT ON ALL TABLES IN SCHEMA catalog,janus_browse TO janusd_state")
    peers={"one":port(),"two":port()}
    start(stack,binary,web,"one",peers,restore=True)
    folder=Path("one"+peers["one"].split(":")[1])
    (folder/"indexer").write_bytes(Path("indexer").read_bytes())
    with (folder/"server.toml").open("a") as out:
        out.write("[indexer]\nenabled=true\ninterval_seconds=600\n")
    url=start(stack,binary,web,"alice",peers,"one")
    time.sleep(2)
    interrupted(peers["one"])
    verify(url,root)
    for _ in range(90):
        if sql("SELECT count(*) FROM catalog.archive")=="1":
            break
        time.sleep(.2)
    else:
        raise RuntimeError("backup not indexed")
    print("Backup catalog publication OK")
