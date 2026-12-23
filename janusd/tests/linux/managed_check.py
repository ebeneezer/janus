# SPDX-License-Identifier: GPL-3.0-or-later
from pathlib import Path
import tomllib, json, time
from subprocess import check_output

def check(root,cfg,api):
    def create(name):
        return api("client/hosts/one/repositories",dict(name=name))
    def inventory():
        return api("catalog/read",dict(server="one",view="repositories"))
    assert inventory()["can_create"]
    original=Path("repo/config").read_bytes()
    Path("new/exists").symlink_to(Path("repo").absolute())
    for name in ["..","test/sub","sample","SAMPLE","exists","bad?"]:
        assert "error" in create(name)
    from managed_policy import configure, remove
    configure(api)
    name="Demo-1.2"
    result=create(name)
    assert result==dict(name=name),result
    assert "error" in create(name)
    assert set(inventory()["repositories"])=={name,"sample"}
    doc=tomllib.loads((cfg/"server.toml").read_text())
    pin=doc["repository_ids"][name]
    assert Path("exports/"+name+".key").read_text().startswith("BORG_KEY "+pin)
    repo=root+"/new/"+name
    assert "storage_quota = 2000000000" in Path(repo,"config").read_text()
    assert "append_only = 1" in Path(repo,"config").read_text()
    assert json.loads(check_output(["borg","info","--json",repo]))["encryption"]["mode"]=="repokey-blake2"
    Path("src").write_text("test backup")
    task=dict(server="one",schema_version=1,action=dict(kind="backup",repo=name,paths=[root+"/src"]))
    api("client/definitions/"+"b"*32,task,"PUT")
    api("client/runs",api("client/definitions")[0])
    for _ in range(100):
        if inventory()["metrics"].get(name,{}).get("files")==1:
            break
        time.sleep(.2)
    else:
        raise RuntimeError(api("client/definitions")[0])
    assert Path("repo/config").read_bytes()==original
    from managed_retention import exercise
    exercise(root,cfg,api,name)
    remove(api,name,pin,doc)
    print("Managed repository, encrypted key, collision prevention, backup and indexing OK")
