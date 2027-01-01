#!/usr/bin/env bash
# Requires etcd and etcdctl 3.6.18 on PATH, OpenSSL 3+, Python 3 and a debug build.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
umask 077
tmp=$(mktemp -d)
pid=
plain_pid=
cleanup() {
    for process in "$pid" "$plain_pid"; do
        if [[ -n "$process" ]]; then
            kill "$process" 2>/dev/null || true
            wait "$process" || true
        fi
    done
    rm -rf "$tmp"
}
trap cleanup EXIT
cd "$tmp"
for name in ca other; do
    openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -days 1 \
        -subj "/CN=$name" -addext 'basicConstraints=critical,CA:TRUE' -keyout "$name.key" -out "$name.pem"
done
for name in server reader; do
    openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -subj "/CN=$name" \
        -keyout "$name.key" -out "$name.csr"
    if [[ $name == server ]]; then
        printf 'subjectAltName=IP:127.0.0.1\nextendedKeyUsage=serverAuth\n' > extensions
    else
        echo 'extendedKeyUsage=clientAuth' > extensions
    fi
    openssl x509 -req -in "$name.csr" -CA ca.pem -CAkey ca.key -CAcreateserial \
        -days 1 -extfile extensions -out "$name.pem"
done
url=https://127.0.0.1:32379
peer=http://127.0.0.1:32380
ctl=(etcdctl --endpoints="$url" --cacert=ca.pem --command-timeout=2s)
wait_for_endpoint() {
    local process=$1 log=$2
    shift 2
    for _ in {1..40}; do
        kill -0 "$process" || { tail "$log"; return 1; }
        if "$@" endpoint status >/dev/null 2>&1; then return; fi
        sleep .2
    done
    tail "$log"
    return 1
}
start() {
    etcd --data-dir=data --listen-client-urls="$url" --advertise-client-urls="$url" \
        --listen-peer-urls="$peer" --initial-advertise-peer-urls="$peer" --initial-cluster="default=$peer" \
        --cert-file=server.pem --key-file=server.key "$@" >server.log 2>&1 &
    pid=$!
    wait_for_endpoint "$pid" server.log "${ctl[@]}"
}
# Keep an independent anonymous endpoint alive during both secured probe batches.
plain_port=32381
plain_url="http://127.0.0.1:$plain_port"
plain_peer=http://127.0.0.1:32382
etcd --data-dir=plain-data --listen-client-urls="$plain_url" --advertise-client-urls="$plain_url" \
    --listen-peer-urls="$plain_peer" --initial-advertise-peer-urls="$plain_peer" \
    --initial-cluster="default=$plain_peer" >plain.log 2>&1 &
plain_pid=$!
wait_for_endpoint "$plain_pid" plain.log etcdctl --endpoints="$plain_url" --command-timeout=2s
start
"${ctl[@]}" put /demo/test readable
"${ctl[@]}" put /demo-other/outside forbidden
"${ctl[@]}" user add root:fixture-root
"${ctl[@]}" user grant-role root root
"${ctl[@]}" role add demo
"${ctl[@]}" role grant-permission demo read /demo/ --prefix
"${ctl[@]}" user add reader:fixture-reader
"${ctl[@]}" user grant-role reader demo
"${ctl[@]}" auth enable
reader=("${ctl[@]}" --user=reader:fixture-reader)
"${reader[@]}" get /demo/test >/dev/null
if "${reader[@]}" get /demo-other/outside 2>denied.log; then exit 1; fi
grep -qi 'permission denied' denied.log
python3 "$root/scripts/check-secure.py" "$root/target/debug/etcd-plugin" tls "$plain_port"
kill "$pid"
wait "$pid" || true
pid=
ctl+=(--cert=reader.pem --key=reader.key)
start --client-cert-auth --trusted-ca-file=ca.pem
python3 "$root/scripts/check-secure.py" "$root/target/debug/etcd-plugin" mtls "$plain_port"
