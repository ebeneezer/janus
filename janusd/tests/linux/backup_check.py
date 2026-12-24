# SPDX-License-Identifier: GPL-3.0-or-later
import ssl, http.client, urllib.request, json, os, time
from pathlib import Path
from subprocess import check_output


def interrupted(addr):
    ctx=ssl.create_default_context(cafile="ca.pem")
    ctx.load_cert_chain("alice.pem","alice.key")
    for target,expected in [("unknown",404),("sample",502)]:
        c=http.client.HTTPSConnection(addr,context=ctx,timeout=20)
        c.request("POST","/api/backup/"+target,b"JNB1")
        r=c.getresponse()
        assert r.status==expected,r.status
        c.close()


def verify(url,root):
    def api(name,data=None,method=None):
        req=urllib.request.Request(url+name,None if data is None else json.dumps(data).encode(),
                         {"Content-Type":"application/json"},method=method)
        with urllib.request.urlopen(req,timeout=12) as r:
            return json.loads(r.read() or b'null')
    listing=api("catalog/read",dict(server="one",view="repositories"))
    assert listing["repositories"]==["sample"] and "backup" not in listing
    assert api("catalog/read",dict(server="one",view="status"))["ping_ms"]>=0
    assert api("client/hosts/one/check",{})["queued"]
    Path("src").mkdir()
    data=os.urandom(5_000_000)
    Path("src/ä").write_bytes(data)
    Path("src/empty").touch()
    from links import create
    create()
    name="Source Sicherung täglich"
    paths=[root+"/src",root+"/src/ä"]
    task=dict(schema_version=1,name=name,server="one",action=dict(kind="backup",repo="sample",paths=paths))
    api("client/definitions/"+"a"*32+"?activate=true",task,"PUT")
    row=api("client/definitions")[0]
    assert row["name"]==name
    assert row.get("run")
    from backup_result import result
    result(api,root,data)
