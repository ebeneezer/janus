# SPDX-License-Identifier: GPL-3.0-or-later
"""Apply server policy without restarting and exercise the full Trash lifecycle."""
from pathlib import Path
import time, json


def configure(api):
    url="client/hosts/one"
    d=api(url)
    opts=d["host"]["backup"]
    opts.update(compression="zstd",level=23,auto=True)
    assert "error" in api(url,d,"PUT")
    opts.update(level=4,quota_gb=2,parallel=2,purge_days=30,lock_seconds=25,idle_seconds=90)
    saved=api(url,d,"PUT")
    assert saved["host"]["backup"]==opts,saved


def remove(api,name,pin,doc):
    def drop(repo,confirm):
        return api("client/hosts/one/repositories",dict(name=repo,confirm=confirm),"DELETE")
    assert "error" in drop("sample","sample")
    assert "error" in drop(name,"wrong")
    assert "tasks" in drop(name,name)["error"]
    row=api("client/definitions")[0]
    api("client/definitions/"+row["id"]+"?server=one&revision=1",None,"DELETE")
    assert drop(name,name)=={"removed":name}
    assert name not in api("catalog/read",dict(server="one",view="repositories"))["repositories"]
    assert Path("new/.trash",pin,"config").is_file()
    marker=Path("exports","trash-"+pin)
    assert marker.read_text().strip().endswith(" "+name)
    assert not Path(doc["repositories"][name]).exists()
    print("Protected targets, exact confirmation, task guard and move to Trash OK")
