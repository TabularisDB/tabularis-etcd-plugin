"""Drive one plugin process and mutate only the disposable Compose fixture."""
import json
import subprocess


def ctl(*args, data=None):
    return subprocess.check_output(
        ['docker', 'compose', 'exec', '-T', 'etcd', 'etcdctl', *args],
        cwd='fixture', input=data, timeout=10,
    )


connection = dict(host='127.0.0.1', port=2379, ssl_mode='disable')
with subprocess.Popen(['target/debug/etcd-plugin'], text=True, stdin=subprocess.PIPE,
                      stdout=subprocess.PIPE) as plugin:
    def query(text, page=1, limit=1, session='test', error=None):
        request = dict(jsonrpc='2.0', method='execute_query', id=42, params=dict(
            params=connection, query=text, page=page, limit=limit, session_id=session))
        print(json.dumps(request), file=plugin.stdin, flush=True)
        reply = json.loads(plugin.stdout.readline())
        assert reply['id'] == 42
        if error:
            assert error in reply['error']['message'], reply
            return
        assert 'result' in reply, reply
        result = reply['result']
        assert result['affected_rows'] == 0 and result['pagination']['page'] == page
        return result

    assert query('GET "/demo/app/name"')['rows'][0][1] == 'Tabularis'
    assert query('GET "/demo/missing"')['rows'] == []
    prefix = 'PREFIX "/demo/"'
    first = query(prefix)
    assert first['pagination']['has_more']
    assert first['rows'][0][:2] == ['/demo/app/config', '{"enabled":true}']
    assert all(isinstance(x, str) for x in first['rows'][0][2:])
    ctl('put', '/demo/app/new', 'inserted')
    ctl('put', '/demo/app/name', 'updated')
    query(prefix, 2, session='other', error='restart')
    second = query(prefix, 2)
    assert second['pagination']['has_more']
    assert second['rows'][0][:2] == ['/demo/app/name', 'Tabularis']
    third = query(prefix, 3)
    assert third['rows'][0][:2] == ['/demo/binary', {'encoding': 'base64', 'data': 'AP8B'}]
    assert not third['pagination']['has_more']
    query(prefix)
    query(prefix, 2, limit=2, error='restart')
    query(prefix)
    ctl('put', '/demo/empty', '')
    rev = json.loads(ctl('get', '/demo/empty', '-w', 'json'))['header']['revision']
    ctl('compact', str(rev))
    query(prefix, 2, error='compacted')
    query(prefix, 2, error='restart')
    assert query('GET "/demo/empty"')['rows'][0][1] == ''
    ctl('put', '/demo/oversize', data=b'\x00' * 400_000)
    query('GET "/demo/oversize"', error='too large')
    for i in range(2):
        ctl('put', f'/demo/large/{i}', data=b'x' * 1_100_000)
    query('PREFIX "/demo/large/"', limit=2, error='too large')
    assert query('PREFIX "/demo/large/"')['pagination']['has_more']
    print(json.dumps(dict(jsonrpc='2.0', id=43, method='initialize',
                          params=dict(settings=dict(prefix='/demo/app/')))), file=plugin.stdin, flush=True)
    assert json.loads(plugin.stdout.readline())['result'] is None
    browse = query('SELECT * FROM "keys" LIMIT 2', limit=100)
    assert len(browse['rows']) == 2 and browse['pagination']['has_more']
    query('PREFIX "/demo/"', error='outside')
    plugin.stdin.close()
    assert plugin.wait(timeout=5) == 0
print('Scoped Range reads, paging, compaction, encoding and size limits passed')
