# SPDX-License-Identifier: GPL-3.0-or-later
from packet import HOME, STATE, read, check, replace
from network import request, peers
from install import activate, build, BINARY
import fcntl,sys,os

def update():
    fd=os.open(STATE,os.O_DIRECTORY)
    fcntl.flock(fd,fcntl.LOCK_EX|fcntl.LOCK_NB)
    active=best=build(BINARY)
    failed=int((STATE/'failed').read_text()) if (STATE/'failed').exists() else 0
    relay=STATE/'relay/latest.janus'
    local=relay if relay.parent.is_dir() else STATE/'latest.janus'
    targets=list(peers())
    package=None
    sources=list((STATE/'inbox').glob('*.janus'))
    if relay.exists():sources.append(relay)
    for src in [*sources,*(a for a,v in targets if v>active)]:
        try:
            data=request(src,'GET') if isinstance(src,str) else read(src)
            n=check(data)
            if n>best and n!=failed:best,package=n,data
        except Exception as error:
            print('Release rejected',type(error).__name__,file=sys.stderr)
    if package:
        activate(best,package)
        if local!=relay:replace(local,package)
        active=best
        (STATE/'failed').unlink(missing_ok=True)
        for src in sources:
            if src!=relay and read(src)==package:src.unlink()
    if local.exists():
        for addr,remote in targets:
            if remote<active:
                data=read(local)
                if check(data)==active:
                    try:
                        request(addr,'PUT',data)
                        print('Distributed',active,'to',addr)
                    except Exception as error:
                        print('Distribution failed',addr,type(error).__name__)

if __name__=='__main__':update()
