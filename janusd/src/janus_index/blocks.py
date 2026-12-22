# SPDX-License-Identifier: GPL-3.0-or-later
def item(raw,block,index):
    obj=mp.unpackb(raw,raw=True,strict_map_key=False,use_list=False)
    path=obj.pop(b'path')
    key=num(allocate('file'))
    version=num(allocate('version'))
    put('file_path',key,sid,path)
    p=payload(obj.pop(b'chunks',None))
    source=obj.pop(b'source',None)
    vals=[]
    for field in (b'size',b'mtime',b'ctime',b'atime',b'birthtime'):
        v=big(obj.get(field))
        if v is not None:
            obj.pop(field)
        vals.append(v)
    attr=attributes(mp.packb(obj))
    put('file_version',version,key,attr,p,*vals,source)
    put('member',num(block),num(index),version)

def ref(block,n):
    global pos
    put('archive_block',aid,num(pos),num(block))
    pos+=n

def unpack(h,data,start,edge):
    u=mp.Unpacker(raw=True,max_buffer_size=64*1024**2)
    u.feed(data[start:])
    last=start
    count=0
    b=None
    while True:
        try:
            u.skip()
        except mp.OutOfData:
            break
        end=start+u.tell()
        if b is None:
            b=allocate('block')
        item(data[last:end],b,count)
        last=end
        count+=1
        if edge:
            break
    if count:
        put('item_block',num(b),sid,h,num(start),num(last),num(count),flag(edge))
        ref(b,count)
    return last
