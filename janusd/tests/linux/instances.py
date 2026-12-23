# SPDX-License-Identifier: GPL-3.0-or-later
import os,subprocess,time,urllib.request
from pathlib import Path
from lab import port

def start(stack, binary, root, name, peers, client=None, restore=False):
    address=port() if client else peers[name]
    folder=Path(name+address.split(':')[1]).absolute()
    folder.mkdir()
    for tag in ['ca.pem','alice.pem','bob.pem','one.pem','two.pem']:
        (folder/tag).symlink_to(Path(tag).absolute())
    for ext in ['key','pem']:
        (folder/('key.pem' if ext=='key' else 'cert.pem')).symlink_to(Path(name+'.'+ext).absolute())
    env=dict(os.environ,CREDENTIALS_DIRECTORY=str(folder),JANUSD_WEB_ROOT=root)
    args=[binary,'--bind',address]
    if client:
        args+=['--client']
        cfg=folder/'client.toml'
        cfg.write_text(f'[servers]\n{client}="{peers[client]}"\n')
        env['JANUSD_CONFIG']=str(cfg)
    else:
        other='one' if name=='two' else 'two'
        cfg=folder/'server.toml'
        cfg.write_text(f'name="{name}"\nbind="{address}"\n[clients]\nalice="127.0.0.1"\nbob="127.0.0.1"\n'
                       f'[replicas]\n{other}="{peers[other]}"\n')
        if restore:
            cfg.write_text('name="one"\nborg_version="1"\n[clients]\nalice="127.0.0.1"\n'
                           f'[repositories]\nsample="{os.getcwd()}/repo"\n')
        dsn=f'host={os.getcwd()} dbname={name} user=janusd_state'
        cfg.write_text(cfg.read_text().replace('[clients]',f'[database]\ncatalog="{dsn}"\nstate="{dsn}"\n[clients]'))
        env['JANUSD_CONFIG']=str(cfg)
    process=subprocess.Popen(args,env=env)
    stack.callback(process.wait,timeout=4)
    stack.callback(process.terminate)
    url='http://'+address+'/api/'
    if client:
        for _ in range(120):
            try:
                urllib.request.urlopen(url+'health',timeout=1).close()
                return url
            except OSError:
                time.sleep(.1)
        raise RuntimeError('client unavailable')
    return process
