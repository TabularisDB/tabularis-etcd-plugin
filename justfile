set windows-shell := ["powershell.exe", "-NoProfile", "-Command"]

build:
    cargo build --locked --bin etcd-plugin

release:
    cargo build --locked --release --bin etcd-plugin

test:
    cargo test --locked --all-targets

lint:
    cargo fmt --all --check
    cargo clippy --locked --all-targets -- -D warnings

fmt:
    cargo fmt --all

repl:
    cargo run --locked --bin test_plugin

fixture-up:
    docker compose -f fixture/docker-compose.yml up --wait
    bash fixture/seed.sh

fixture-down:
    docker compose -f fixture/docker-compose.yml down --volumes

[linux]
dev-install: build
    install -Dm755 target/debug/etcd-plugin "$HOME/.local/share/tabularis/plugins/drivers/etcd/etcd-plugin"
    install -Dm644 .tabularium "$HOME/.local/share/tabularis/plugins/drivers/etcd/.tabularium"

[macos]
dev-install: build
    mkdir -p "$HOME/Library/Application Support/tabularis/plugins/drivers/etcd"
    cp target/debug/etcd-plugin .tabularium "$HOME/Library/Application Support/tabularis/plugins/drivers/etcd/"

[windows]
dev-install: build
    $dest = Join-Path $env:APPDATA "tabularis/plugins/drivers/etcd"; New-Item -ItemType Directory -Force -Path $dest | Out-Null; Copy-Item target/debug/etcd-plugin.exe,.tabularium $dest -ErrorAction Stop
