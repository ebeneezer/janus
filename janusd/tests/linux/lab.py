# SPDX-License-Identifier: GPL-3.0-or-later
"""Ephemeral SQL clusters and TLS identities for the loopback test."""
from pathlib import Path
from subprocess import check_call, DEVNULL
import os, socket

def run(*args):
    check_call(args, stdout=DEVNULL)

def setup(path, stack):
    sql=Path('sql/state.sql').absolute()
    os.chdir(path)
    os.environ['PGHOST']=path
    run('initdb','-D','db','-A','trust','-U','lab')
    os.environ['PGUSER']='lab'
    run('pg_ctl','-D','db','-l','lab.log','-o',f"-k {path} -h ''",'-w','start')
    stack.callback(run,'pg_ctl','-D','db','-m','fast','-w','stop')
    run('psql','-d','postgres','-c','CREATE ROLE janusd_state LOGIN')
    alg=['-newkey','ed25519','-nodes','-days','1']
    run('openssl','req','-x509',*alg,'-addext','keyUsage=critical,keyCertSign,cRLSign','-subj','/CN=lab','-keyout','ca.key','-out','ca.pem')
    Path('ext').write_text('subjectAltName=IP:127.0.0.1\nextendedKeyUsage=serverAuth,clientAuth\n')
    for name in ('alice','bob','one','two'):
        run('openssl','req','-new','-newkey','ed25519','-nodes','-subj','/CN='+name,
            '-out','csr','-keyout',name+'.key')
        run('openssl','x509','-req','-in','csr','-CA','ca.pem','-CAkey','ca.key',
            '-CAcreateserial','-extfile','ext','-out',name+'.pem')
    for name in ('one','two'):
        run('createdb',name)
        run('psql','-v','ON_ERROR_STOP=1','-d',name,'-f',sql)

def port():
    with socket.socket() as s:
        s.bind(('127.0.0.1',0))
        return '127.0.0.1:'+str(s.getsockname()[1])
