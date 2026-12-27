#!/usr/bin/env bash
# Test only the disposable fixture until the driver has a client.
set -euo pipefail
cd "$(dirname "$0")/../fixture"
export COMPOSE_PROJECT_NAME="tabularis-etcd-check-$$"
trap 'docker compose down --volumes' EXIT
docker compose up --wait --wait-timeout 60
./seed.sh
ctl=(docker compose exec -T etcd etcdctl --endpoints=http://127.0.0.1:2379)
test "$("${ctl[@]}" get /demo/app/name --print-value-only)" = Tabularis
test "$("${ctl[@]}" get /demo/ --prefix --keys-only | grep -c "^/demo/")" = 3
"${ctl[@]}" get /demo/binary --print-value-only | cmp - <(printf '\x00\xff\x01\n')
