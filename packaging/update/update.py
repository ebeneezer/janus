# SPDX-License-Identifier: GPL-3.0-or-later
from packet import HOME, STATE, read, check, replace
from network import request, peers
from install import activate
import fcntl,sys

lock=(STATE/'lock').open('w')
fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
active=int((HOME/'current/build').read_text())
failed=int((STATE/'failed').read_text()) if (STATE/'failed').exists() else 0
local=STATE/'latest.janus'
relay=STATE/'relay/latest.janus'
targets=list(peers())
best=active
package=None
sources=list((STATE/'inbox').glob('*.janus'))
if relay.exists():
    sources.append(relay)
for src in [*sources,*(a for a,v in targets if v>active)]:
    try:
        data=request(src,'GET') if isinstance(src,str) else read(src)
        n=check(data)
        if n>best and n!=failed:
            best,package=n,data
    except Exception as error:
        print('Release rejected',type(error).__name__,file=sys.stderr)
if package:
    activate(best,package)
    active=best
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
