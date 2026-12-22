# SPDX-License-Identifier: GPL-3.0-or-later
import time

def monitor(api, count, status,minimum=None):
    parallel=0
    for i in range(240):
        active=api('runs')
        parallel=max(parallel,len(active))
        if i%4==0:
            rows=api('definitions')
            states=[row.get('run',{}) for row in rows]
            if len([s for s in states if s.get('state')==status])==count:
                assert parallel>=(count if minimum is None else minimum),(parallel,states)
                if status=='complete':
                    for s in states:
                        assert s['files']==1 and s['bytes']==s['total']==16777216
                        assert s['average']>0 and s['files_per_second']>0
                return
            if any(s.get('state')=='failed' for s in states) and status=='complete':
                raise AssertionError(states)
        time.sleep(.1)
    raise AssertionError(states)
