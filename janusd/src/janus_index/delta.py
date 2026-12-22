# SPDX-License-Identifier: GPL-3.0-or-later
def decode(chunks,previous):
    old={}
    pairs={}
    prev=edge=None
    for key,b,offset,end,n in previous:
        if key is None:
            edge=b
        else:
            key=bytes.fromhex(key)
            if key in old:
                old.clear()
                pairs.clear()
                break
            old[key]=(b,offset,end,n)
            if bool(offset)==bool(edge):
                pairs[prev,key]=edge
            prev,edge=key,None
    prev=None
    end=0
    carry=b''
    for h in chunks:
        start=0
        if not carry and (prev,h) in pairs:
            edge=pairs[prev,h]
            if edge:
                ref(edge,1)
            start=old[h][1]
        else:
            if prev:
                carry=fetch(prev)[end:]
            if carry:
                joined=carry+fetch(h)
                stop=unpack(None,joined,0,True)
                if not stop:
                    if len(joined)>64*1024**2:
                        raise ValueError('oversize item')
                    carry=joined
                    prev=None
                    continue
                start=stop-len(carry)
                if start<=0:
                    raise ValueError('bad boundary')
                carry=b''
        if h in old and old[h][1]==start:
            b,off,end,n=old[h]
            ref(b,n)
        else:
            end=unpack(h,fetch(h),start,False)
        prev=h
    if carry or prev and end!=len(fetch(prev)):
        raise ValueError('truncated item')

from functools import lru_cache
@lru_cache(maxsize=4)
def fetch(h):
    return bytes(key.decrypt(h,repo.get(h)))
