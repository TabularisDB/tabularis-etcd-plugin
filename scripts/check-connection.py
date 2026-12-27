"""Exercise the actual plugin with the local fixture running or stopped."""
import argparse
import json
import socket
import subprocess

parser = argparse.ArgumentParser()
parser.add_argument('state', choices=['running', 'stopped'])
parser.add_argument('--port', type=int, default=2379)
args = parser.parse_args()

connection = {'host': '127.0.0.1', 'port': args.port, 'ssl_mode': 'disable'}
requests = [
    {'jsonrpc': '2.0', 'id': i, 'method': method, 'params': {'params': connection}}
    for i, method in enumerate(['test_connection', 'ping', 'initialize'])
]
# Switching off TLS in Web may leave hidden paths; never load those files.
requests.append(dict(jsonrpc='2.0', id=3, method='test_connection', params={'params': {
    **connection, 'ssl_mode': 'disabled', 'ssl_ca': 'missing-ca.pem',
    'ssl_cert': 'missing-cert.pem', 'ssl_key': 'missing.key',
}}))
# An omitted mode must never silently fall back to a plaintext connection.
requests.append(dict(jsonrpc='2.0', id=4, method='ping', params={'params': {
    'host': connection['host'], 'port': args.port,
}}))
# A real, healthy connection must complete ahead of a stalled first request.
with socket.socket() as stalled:
    if args.state == 'running':
        stalled.bind(('127.0.0.1', 0))
        stalled.listen()
        requests.insert(0, dict(jsonrpc='2.0', id=5, method='ping', params={'params': {
            **connection, 'port': stalled.getsockname()[1],
        }}))
    output = subprocess.run(
        ['target/debug/etcd-plugin'], check=True, text=True, stdout=subprocess.PIPE,
        input=''.join(json.dumps(req) + '\n' for req in requests), timeout=12,
    )
replies = [json.loads(line) for line in output.stdout.splitlines()]
if args.state == 'running':
    ids = [r['id'] for r in replies]
    assert ids.index(0) < ids.index(5), replies
    slow = replies.pop(ids.index(5))
    assert 'timed out' in slow['error']['message'], slow
replies.sort(key=lambda r: r['id'])
assert [r['id'] for r in replies] == [0, 1, 2, 3, 4], replies
assert replies[4]['error']['code'] == -32000, replies
assert replies[2]['result'] is None, replies
if args.state == 'running':
    assert replies[0]['result'] == {'success': True}, replies
    assert replies[1]['result'] is None, replies
    assert replies[3]['result'] == {'success': True}, replies
else:
    assert all(r['error']['code'] == -32000 for r in [replies[0], replies[1], replies[3]]), replies
