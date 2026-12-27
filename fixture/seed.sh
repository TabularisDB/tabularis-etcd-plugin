#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
ctl=(docker compose exec -T etcd etcdctl --endpoints=http://127.0.0.1:2379)
"${ctl[@]}" put /demo/app/name Tabularis
"${ctl[@]}" put /demo/app/config '{"enabled":true}'
printf '\x00\xff\x01' | "${ctl[@]}" put /demo/binary
"${ctl[@]}" put /demo-other/outside excluded
