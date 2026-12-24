# SPDX-License-Identifier: GPL-3.0-or-later
import json,time,os,urllib.request as http
from pathlib import Path
links=dict(rel=b"././\xc3\xa4",absolute=b"/etc/passwd",up=b"../outside//foo",
           cycle=b"cycle",broken=b"missing",raw=b"x\xfe",long=b"./"*70+b"x\xff")
stamp=1600000000123456789

def create():
    for name,text in links.items():
        p=Path("src",name)
        os.symlink(text,p)
        os.utime(p,ns=(stamp,stamp),follow_symlinks=False)

def check(url,root,sql):
    def api(name,data=None,method=None):
        req=http.Request(url+"client/"+name,None if data is None else json.dumps(data).encode(),
                         {"Content-Type":"application/json"},method=method)
        return json.loads(http.urlopen(req,timeout=10).read() or b"null")
    gen,origin=sql("SELECT generation_id,origin_id FROM janus_browse.snapshot CROSS JOIN catalog.origin").split("|")
    item=dict(repo="sample",generation=gen,origin=int(origin),path=root[1:]+"/src",folder=True)
    task=dict(schema_version=1,server="one",action=dict(kind="restore",items=[item],target=root+"/out"))
    api("definitions/"+"b"*32,task,"PUT")
    dest=Path("out",item["path"])
    dest.mkdir(parents=True)
    (dest/"rel").symlink_to("/not/a/destination")
    api("runs",api("definitions")[1])
    for _ in range(140):
        r=api("definitions")[1]["run"]
        if r["state"] not in ("running","waiting"):break
        time.sleep(.15)
    assert r["state"]=="complete",r
    for name,text in links.items():
        p=dest/name
        assert os.readlink(bytes(p))==text,name
        assert p.lstat().st_mtime_ns==stamp,name
    print("Automatic backup, restore and raw symlink round trip OK")
