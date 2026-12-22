# SPDX-License-Identifier: GPL-3.0-or-later
"""Exercise versioned edits through both daemon profiles and PostgreSQL."""
import json
import urllib.request as http
from urllib.error import HTTPError


def actions(call, url, task):
    entry = url + '/' + 'e' * 32
    copy = url + '/' + 'f' * 32
    call(entry, task)
    first, = call(url)
    assert first['repos']==['sample']
    assert first['revision'] == 1
    assert not first['disabled']

    def change(rev, method, data, expected=204):
        path = entry + '?server=one&revision=' + str(rev)
        req = http.Request(path, json.dumps(data).encode(),
                           {'Content-Type':'application/json'}, method=method)
        try:
            with http.urlopen(req,timeout=7) as response:
                assert response.status == expected
        except HTTPError as err:
            assert err.code == expected

    change(1, 'PATCH', dict(disabled=True))
    assert call(url)[0]['disabled'] and call(entry)['disabled']
    change(1, 'PUT', task, 409)
    change(1, 'DELETE', None, 409)
    edited = dict(call(entry), action=dict(kind='backup', paths=['/other'], repo='sample'))
    change(2, 'PUT', edited)
    assert call(entry) == edited
    call(copy, edited)
    change(3, 'PATCH', dict(disabled=False))
    assert not call(entry)['disabled'] and call(copy)['disabled']
    change(4, 'DELETE', None)
    change(4, 'PUT', task, 409)
    assert call(copy) == edited and len(call(url)) == 1
    assert http.urlopen(http.Request(copy,method='DELETE')).status == 204
    assert not call(url)
    print('Edit, disable, copy, enable, stale update and delete OK')
