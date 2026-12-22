# SPDX-License-Identifier: GPL-3.0-or-later
from http.client import HTTPSConnection
from packet import CONFIG, LIMIT
import ssl

def request(addr,method,data=None):
    ctx=ssl.create_default_context(cafile=str(CONFIG/'ca.pem'))
    ctx.load_cert_chain(CONFIG/'cert.pem', CONFIG/'key.pem')
    host,port=addr.rsplit(':',1)
    conn=HTTPSConnection(host,int(port),timeout=20,context=ctx)
    try:
        conn.request(method,'/api/release',body=data)
        response=conn.getresponse()
        if response.status==404 and method=='HEAD':
            return 0
        if response.status not in (200,201,204):
            raise RuntimeError('peer response '+str(response.status))
        if method=='HEAD':
            return int(response.headers['x-janus-release'])
        return response.read(LIMIT+1)
    finally:
        conn.close()

def peers():
    config=CONFIG/'update-peers'
    if config.exists():
        for addr in config.read_text().splitlines():
            if addr.strip():
                try:
                    yield addr,request(addr,'HEAD')
                except Exception as error:
                    print('Release poll failed',addr,type(error).__name__)
