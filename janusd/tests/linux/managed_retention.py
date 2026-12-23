# SPDX-License-Identifier: GPL-3.0-or-later
"""Exercise actual Borg retention in two isolated repositories."""
import configparser,os,time
from pathlib import Path
from subprocess import check_call,check_output,run,DEVNULL


def scope():
    cfg=configparser.ConfigParser()
    cfg.read("repo/config")
    return cfg["repository"]["id"]


def exercise(root,cfg,api,name):
    url="client/hosts/one"
    settings=api(url)
    assert settings["host"]["backup"]["prune_days"]==0
    settings["host"]["backup"]["prune_days"]=10
    assert "error" not in api(url,settings,"PUT")
    env=dict(os.environ,CREDENTIALS_DIRECTORY=str(cfg.absolute()),
             JANUSD_CONFIG=str((cfg/"server.toml").absolute()))
    binary=os.environ["TEST_BINARY"]
    repos=[root+"/repo",root+"/new/"+name]
    for p in repos:
        for n in [1,2]:
            check_call(["borg","create","--timestamp",f"2001-01-0{n}T00:00:00",
                        p+"::old"+str(n),"src"])
    bad=cfg/"wrong.toml"
    bad.write_text((cfg/"server.toml").read_text().replace(scope(),"0"*64))
    wrong=dict(env,JANUSD_CONFIG=str(bad.absolute()))
    assert run([binary,"--prune"],env=wrong).returncode
    def names(p):
        return check_output(["borg","list","--short",p]).decode().splitlines()
    assert all("old1" in names(p) for p in repos)
    check_call([binary,"--check-prune"],env=env)
    check_call([binary,"--prune"],env=env)
    for p in repos:
        left=names(p)
        assert "old1" not in left and "old2" in left,left
    assert len(names(repos[1]))==2
    print("All-repository preflight, disabled default and pruning OK")
