"""Secure stdio probes for check-secure-fixture.sh, using only disposable credentials."""
import json
from pathlib import Path
import subprocess
import sys

plugin, mode, plain_port = sys.argv[1:]
base = dict(host='127.0.0.1', port=32379, ssl_mode='verify_identity', ssl_ca=str(Path('ca.pem').resolve()))
if mode == 'tls':
    base.update(username='reader', password='fixture-reader')
    cases = [
        ({}, None),
        ({'password': 'wrong-secret'}, 'authentication'),
        ({'ssl_ca': 'other.pem'}, 'TLS'),
        ({'ssl_ca': None}, 'TLS'),
        ({'host': 'localhost'}, 'TLS'),  # Certificate only has an IP SAN.
        ({'ssl_mode': 'required'}, None),
        ({'ssl_mode': None}, None),
        ({'ssl_mode': ''}, None),
        ({'ssl_mode': None, 'ssl_ca': 'other.pem'}, 'TLS'),
        ({'username': '', 'password': ''}, 'authentication required'),
    ]
else:
    base.update(ssl_cert='reader.pem', ssl_key='reader.key')
    cases = [({}, None), ({'ssl_key': 'server.key'}, 'TLS'),
             ({'ssl_key': None, 'ssl_cert': None}, 'client certificate'), ({}, None)]
requests = [
    dict(jsonrpc='2.0', id=i, method='ping' if i % 2 else 'test_connection',
         params={'params': {**base, **changes}})
    for i, (changes, _) in enumerate(cases)
]
# Interleave independent anonymous and secured endpoints in one process. A
# cached channel, TLS mode, or login must not leak between these requests.
plain = dict(host='127.0.0.1', port=int(plain_port), ssl_mode='disable')
requests[:0] = [
    dict(jsonrpc='2.0', id=i, method=method, params={'params': plain})
    for i, method in enumerate(['test_connection', 'ping'], start=len(cases))
]
# Web omits the field on untouched forms rather than sending a mode.
for request in requests:
    params = request['params']['params']
    if params['ssl_mode'] is None:
        del params['ssl_mode']
result = subprocess.run([plugin], input=''.join(json.dumps(r) + '\n' for r in requests),
                        capture_output=True, text=True, check=True, timeout=35)
for secret in ['fixture-reader', 'wrong-secret', 'reader.key', 'other.pem', 'PRIVATE KEY']:
    assert secret not in result.stdout + result.stderr, 'sensitive data in plugin output'
replies = [json.loads(line) for line in result.stdout.splitlines()]
replies.sort(key=lambda r: r['id'])
assert [reply['id'] for reply in replies] == list(range(len(cases) + 2)), replies
assert replies[-2]['result'] == {'success': True}, replies[-2]
assert replies[-1]['result'] is None, replies[-1]
for i, ((_, expected), reply) in enumerate(zip(cases, replies[:-2])):
    assert reply['id'] == i
    if expected is None:
        assert reply.get('result', False) == (None if i % 2 else {'success': True}), reply
    else:
        assert reply.get('error', {}).get('code') == -32000, reply
        assert expected in reply['error']['message'], reply
queries = ['PREFIX "/demo/"', 'GET "/demo-other/outside"']
reads = [dict(jsonrpc='2.0', id=i, method='execute_query', params=dict(params=base, query=query))
         for i, query in enumerate(queries)]
result = subprocess.run([plugin], input=''.join(json.dumps(r) + '\n' for r in reads),
                        capture_output=True, text=True, check=True, timeout=8)
assert 'forbidden' not in result.stdout + result.stderr
allowed, denied = sorted(map(json.loads, result.stdout.splitlines()), key=lambda r: r['id'])
assert allowed['result']['rows'][0][:2] == ['/demo/test', 'readable'], allowed
assert 'authorization denied' in denied['error']['message'], denied
print(f'{mode}: {len(cases)} secured checks, 2 concurrent anonymous probes and scoped reads passed')
