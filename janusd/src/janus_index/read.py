# SPDX-License-Identifier: GPL-3.0-or-later
def emit(obj):
    print(json.dumps(obj,separators=(',',':')),flush=True)

path=sys.argv[1]
if not __version__.startswith("1.4.") or Path(path,'lock.exclusive').exists():
    raise RuntimeError('unsupported version or busy')
files={}
with Repository(path,lock=False) as repo:
    manifest,key=Manifest.load(repo,(Manifest.Operation.READ,))
    names={a.id.hex():a.name for a in manifest.archives.list(sort_by=['ts'])
           if not re.search(r'\.checkpoint(?:\.\d+)?$',a.name)}
    emit([repo.id.hex(),manifest.id.hex(),list(names)])
    for line in sys.stdin:
        archive=line.strip()
        src=Archive(repo,key,manifest,names[archive])
        d=src.metadata
        emit([enc(d.hostname).hex(),[h.hex() for h in d.items]])
        ids,prior=json.loads(input())
        aid=num(ids['archive'])
        rid=num(ids['repo'])
        sid=num(ids['origin'])
        attrs={}
        chunk_ids={}
        pos=0
        first=ids['version']
        begin()
        fetch.cache_clear()
        decode(d.items,prior)
        put('archive',aid,sid,bytes.fromhex(archive),enc(src.name),enc(d.username),
            stamp(d.time),stamp(d.get('time_end',d.time)),enc(d.get('comment','')),
            big(d.get('nfiles')),big(d.get('size')),big(d.get('csize')),num(pos),flag(False))
        finish()
        if Path(path,'lock.exclusive').exists():
            raise RuntimeError('busy')
        emit([pos,ids['version']-first,fetch.cache_info().misses])
