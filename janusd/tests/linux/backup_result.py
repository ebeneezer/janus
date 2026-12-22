# SPDX-License-Identifier: GPL-3.0-or-later
import time, json
from subprocess import check_output


def result(api,root,data):
    for _ in range(150):
        run=api("client/definitions")[0]["run"]
        if run["state"] not in ["waiting","running"]:
            break
        time.sleep(.15)
    assert run["state"]=="complete" and run["files"]==2 and run["bytes"]==len(data),run
    archives=json.loads(check_output(["borg","list","--json",root+"/repo"]))["archives"]
    assert len(archives)==1
    path=root+"/repo::"+archives[0]["name"]
    assert check_output(["borg","extract","--stdout",path,root[1:]+"/src/ä"])==data
    print("Task name, restricted destination, interrupted upload, overlap and binary comparison OK")
