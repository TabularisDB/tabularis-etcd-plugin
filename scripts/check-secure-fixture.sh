#!/usr/bin/env bash
# Requires etcd and etcdctl 3.6.18 on PATH, OpenSSL 3+, Python 3 and a debug build.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
umask 077
tmp=$(mktemp -d)
pid=
cleanup() {
    if [[ -n "$pid" ]]; then kill "$pid" 2>/dev/null || true; wait "$pid" || true; fi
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
start() {
    etcd --data-dir=data --listen-client-urls="$url" --advertise-client-urls="$url" \
        --listen-peer-urls="$peer" --initial-advertise-peer-urls="$peer" --initial-cluster="default=$peer" \
        --cert-file=server.pem --key-file=server.key "$@" >server.log 2>&1 &
    pid=$!
    for _ in {1..40}; do
        kill -0 "$pid" || { tail server.log; exit 1; }
        if "${ctl[@]}" endpoint status >/dev/null 2>&1; then return; fi
        sleep .2
    done
    tail server.log
    exit 1
}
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
python3 "$root/scripts/check-secure.py" "$root/target/debug/etcd-plugin" tls
kill "$pid"
wait "$pid" || true
pid=
ctl+=(--cert=reader.pem --key=reader.key)
start --client-cert-auth --trusted-ca-file=ca.pem
python3 "$root/scripts/check-secure.py" "$root/target/debug/etcd-plugin" mtls
