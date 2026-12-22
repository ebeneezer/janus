# SPDX-License-Identifier: GPL-3.0-or-later
"""Round-trip calendar rules and legacy schedules in the isolated hive."""
from actions import actions
import urllib.request as http
from urllib.error import HTTPError


def schedules(call, client):
    url = client + 'client/definitions'
    entry = url + '/' + 'a' * 32
    task = dict(schema_version=1, server='one', start_ms=None,
                action=dict(kind='backup', paths=['/srv'], repo='sample'))
    for rule in [
        None,
        dict(kind='weekdays', days=[1, 3, 5], at='07:45', zone='Asia/Bangkok'),
        dict(kind='monthly', days=[1, 15, 31], at='12:00', every=3, zone='UTC'),
        dict(kind='cron', expression='0,15,30,45 8-17 * * 1-5', zone='Europe/Berlin')
    ]:
        task['interval_minutes'] = 60 if rule is None else None
        if rule:
            task['calendar'] = rule
        call(entry, task)
        assert call(entry) == task
        header, = call(url)
        assert header['calendar'] == rule
        assert header['interval_minutes'] == task['interval_minutes']
    try:
        call(entry, dict(task, interval_minutes=30))
    except HTTPError as err:
        assert err.code == 400
    else:
        raise AssertionError('conflicting schedule accepted')
    assert call(entry) == task
    assert http.urlopen(http.Request(entry, method='DELETE')).status == 204
    assert not call(url)
    print('Schedule persistence and validation OK')
    actions(call, url, task)
