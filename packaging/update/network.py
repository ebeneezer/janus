# SPDX-License-Identifier: GPL-3.0-or-later
from http.client import HTTPSConnection
from packet import CONFIG, LIMIT
import ssl, tomllib, os, ipaddress

def request(addr,method,data=None):
    ctx=ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
    ctx.load_verify_locations(cadata=identity['ca.pem'])
    fd=os.memfd_create('tls')
    try:
        os.write(fd,(identity['cert.pem']+'\n'+identity['key.pem']).encode())
        ctx.load_cert_chain('/proc/self/fd/'+str(fd))
    finally:
        os.close(fd)
    host,port=addr.rsplit(':',1)
    ip=str(ipaddress.ip_address(host.strip('[]')))
    conn=HTTPSConnection(ip,int(port),timeout=20,context=ctx)
    try:
        conn.request(method,'/api/release',body=data)
        r=conn.getresponse()
        if r.status==404 and method=='HEAD':return 0
        if r.status not in (200,201,204):raise RuntimeError('peer response '+str(r.status))
        if method=='HEAD':return int(r.headers['x-janus-release'])
        return r.read(LIMIT+1)
    finally:
        conn.close()

identity={}
def peers():
    if (STATE/'relay').is_dir():return
    path=CONFIG.with_suffix('.toml')
    if not path.exists():return
    with path.open('rb') as f:cfg=tomllib.load(f)
    identity.update(cfg.get('identity',{}))
    for addr in cfg.get('servers',{}).values():
        try:
            yield addr,request(addr,'HEAD')
        except Exception as error:
            print('Release poll failed',type(error).__name__)
