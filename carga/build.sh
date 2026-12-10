#!/usr/bin/env bash
# Compila tudo dentro de contêineres, então roda igual em Linux, macOS e Windows (Git Bash).
set -euo pipefail
cd "$(dirname "$0")"
export MSYS_NO_PATHCONV=1
mkdir -p bin
[ -f .env ] || echo "APP_KEY=base64:$(openssl rand -base64 32)" > .env
only=${1:-all}
want() { [ "$only" = all ] || [ "$only" = "$1" ]; }

if want php; then
    echo "PHP..."
    docker run --rm -e COMPOSER_HOME=/tmp -v "$PWD/php:/app" composer:2 \
        composer install --no-dev --optimize-autoloader --ignore-platform-reqs -n -q
    docker build -q -t carga-php php
fi

if want go; then
    echo "Go (Laravel for Go)..."
    docker run --rm -e HOME=/tmp -e CGO_ENABLED=0 -v carga-gocache:/go -v "$PWD:/work" -w /work/go golang:1 go build -o ../bin/go .
fi

if want rust; then
    echo "Rust (Laravel for Rust, alguns minutos)..."
    docker run --rm -v carga-cargo:/usr/local/cargo/registry -v "$PWD/rust:/src" -w /src rust:1 \
        cargo build --release --target-dir /src/target-linux
    cp rust/target-linux/release/laravel-rust-estudos bin/rust
fi

for app in axum node gopuro; do
    if want "$app" && [ -f "$app/Dockerfile" ]; then
        echo "$app..."
        docker build -q -t "carga-$app" "$app"
    fi
done
echo "Pronto. Agora rode ./run.sh"
