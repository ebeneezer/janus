# SPDX-License-Identifier: GPL-3.0-or-later
"""Only an expired receipt paired with an actual deleted repository can be purged."""
import os,time
from pathlib import Path
from subprocess import Popen


def expire(process,cfg):
    process.terminate()
    process.wait(timeout=8)
    marker,=Path("exports").glob("trash-*")
    target=Path("new/.trash")/marker.name[6:]
    assert target.is_dir()
    unknown=Path("new/.trash")/("b"*64)
    unknown.mkdir()
    (unknown/"config").write_text("id = "+"b"*64)
    env=dict(os.environ,CREDENTIALS_DIRECTORY=str(cfg.absolute()),JANUSD_CONFIG=str((cfg/"server.toml").absolute()))
    def restart():
        child=Popen(process.args,env=env)
        try:
            time.sleep(3.8)
            assert child.poll() is None
        finally:
            child.terminate()
            child.wait(timeout=5)
    restart()
    assert target.is_dir()
    marker.write_text("1 "+marker.read_text().split()[1]+"\n")
    restart()
    assert not marker.exists() and not target.exists() and unknown.exists()
    print("Fresh and unrelated data retained, expired item purged OK")
