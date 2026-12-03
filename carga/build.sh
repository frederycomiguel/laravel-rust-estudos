#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
user="$(id -u):$(id -g)"
mkdir -p bin
[ -f .env ] || echo "APP_KEY=base64:$(openssl rand -base64 32)" > .env

echo "PHP..."
docker run --rm -u "$user" -e COMPOSER_HOME=/tmp -v "$PWD/php:/app" composer:2 \
    composer install --no-dev --optimize-autoloader --ignore-platform-reqs -n -q
docker build -q -t carga-php php

echo "Go..."
docker run --rm -u "$user" -e HOME=/tmp -e CGO_ENABLED=0 -v "$PWD:/work" -w /work/go golang:1 go build -o ../bin/go .

echo "Rust (alguns minutos)..."
(cd rust && cargo build --release --target-dir target)
cp rust/target/release/laravel-rust-estudos bin/rust
echo "Pronto. Agora rode ./run.sh"
