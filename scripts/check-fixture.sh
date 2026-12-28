#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --bin etcd-plugin
cd fixture
export COMPOSE_PROJECT_NAME="tabularis-etcd-check-$$"
trap 'docker compose down --volumes' EXIT
docker compose up --wait --wait-timeout 60
./seed.sh
(cd .. && python3 scripts/check-connection.py running)
ctl=(docker compose exec -T etcd etcdctl --endpoints=http://127.0.0.1:2379)
test "$("${ctl[@]}" get /demo/app/name --print-value-only)" = Tabularis
test "$("${ctl[@]}" get /demo/ --prefix --keys-only | grep -c "^/demo/")" = 3
"${ctl[@]}" get /demo/binary --print-value-only | cmp - <(printf '\x00\xff\x01\n')
(cd .. && python3 scripts/check-reads.py)
docker compose stop etcd
(cd .. && python3 scripts/check-connection.py stopped)
