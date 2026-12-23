# SPDX-License-Identifier: GPL-3.0-or-later
"""Original bind-mounted repository lifecycle, simulated in a temporary directory."""
from contextlib import ExitStack
from tempfile import TemporaryDirectory
from pathlib import Path
import os,sys,time,configparser,json,urllib.request as http
from instances import start
from lab import setup,run,port
with TemporaryDirectory() as root, ExitStack() as stack:
    binary,web=sys.argv[1:]
    setup(root,stack)
    os.environ.update(BORG_BASE_DIR=root+"/cache")
    run("borg","init","--encryption=none",root+"/sample")
    c=configparser.ConfigParser()
    c.read("sample/config")
    pin=c["repository"]["id"]
    Path(".janus-trash").mkdir()
    peers={"one":port(),"two":port()}
    start(stack,binary,web,"one",peers,restore=True)
    cfg=next(Path().glob("one*/server.toml"))
    cfg.write_text(cfg.read_text().replace("/repo\"","/sample\""))
    with cfg.open("a") as out:
        out.write(f'[storage]\nexisting_root="{root}"\n[repository_ids]\nsample="{pin}"\n')
    os.environ["JANUSD_CONFIG"]=str(cfg.absolute())
    url=start(stack,binary,web,"alice",peers,"one")
    time.sleep(2)
    req=http.Request(url+"client/hosts/one/repositories",b'{"name":"sample","confirm":"sample"}',
                     {"Content-Type":"application/json"},method="DELETE")
    assert json.load(http.urlopen(req,timeout=10))["removed"]=="sample"
    run(binary,"--trash")
    dest=Path(".janus-trash",pin)
    assert dest.is_dir() and not Path("sample").exists()
    run(binary,"--trash")
    assert dest.is_dir()
    marker=dest.with_suffix(".time")
    marker.write_text("1")
    import re
    cfg.write_text(re.sub(r"requested = [0-9]+","requested = 1",cfg.read_text()))
    run(binary,"--trash")
    assert not dest.exists()
    print("Original repository queued, protected until expiry and purged OK")
