# SPDX-License-Identifier: GPL-3.0-or-later
def attributes(raw):
    if raw in attrs:
        return attrs[raw]
    if len(attrs)>16384:
        attrs.clear()
    a=attrs[raw]=num(allocate('attr'))
    fields=mp.unpackb(raw,raw=True,strict_map_key=False)
    for key,v in (fields.pop(b'xattrs',None) or {}).items():
        put('xattr',a,key,v)
    vals=[a]
    names='mode uid gid user group bsdflags rdev hardlink_master part acl_nfs4 acl_access acl_default acl_extended'
    for k in names.split():
        v=fields.pop(k.encode(),None)
        if v is not None:
            if k in ('mode','part'):
                v=num(v)
            elif k in ('uid','gid','bsdflags','rdev'):
                v=big(v)
            elif k=='hardlink_master':
                v=flag(v)
        vals.append(v)
    put('attributes',*vals,mp.packb(fields) if fields else None,raw)
    return a

def payload(chunks):
    if chunks is None:
        return None
    p=num(allocate('payload'))
    total=com=0
    for j,(digest,size,z) in enumerate(chunks):
        total+=size
        com+=z
        if len(digest)!=32:
            raise ValueError('invalid chunk reference')
        c=chunk_ids.get((digest,size,z))
        if not c:
            if len(chunk_ids)>65536:
                chunk_ids.clear()
            c=chunk_ids[digest,size,z]=num(allocate('chunk'))
            put('chunk',c,rid,digest,num(size),num(z))
        put('extent',p,num(j),c)
    put('payload',p,rid,num(len(chunks)),big(total),big(com))
    return p
