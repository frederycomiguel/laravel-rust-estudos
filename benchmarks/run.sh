#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT

echo "Compilando Rust otimizado..."
rustc --edition 2024 -C opt-level=3 -C target-cpu=native bench.rs -o "$out/bench"
echo "Rodando Rust..."
"$out/bench" > "$out/rust.txt"
echo "Rodando Go..."
docker run --rm -v "$PWD/bench.go:/src/bench.go:ro" golang:1 \
    sh -c 'go build -o /tmp/bench /src/bench.go && /tmp/bench' > "$out/go.txt"
echo "Rodando PHP 8.4 com JIT (demora mais)..."
docker run --rm -v "$PWD/bench.php:/bench.php:ro" php:8.4-cli \
    php -d opcache.enable_cli=1 -d opcache.jit=tracing -d opcache.jit_buffer_size=128M /bench.php > "$out/php.txt"

echo
awk -F';' -v json="$out/results.json" '
    FNR == 1 { file++ }
    { ms[file, $1] = $2 }
    file == 1 { result[$1] = $3; if ($1 !~ /_paralelo$/) tasks[++total] = $1; next }
    $3 != result[$1] { print "resultados diferentes em " $1; failed = 1; exit 1 }
    END {
        if (failed) exit 1
        printf "%-12s %9s %9s %9s %13s %15s\n", "tarefa", "PHP", "Go", "Rust", "Go paralelo", "Rust paralelo"
        printf "[" > json
        for (i = 1; i <= total; i++) {
            task = tasks[i]
            parallel = task "_paralelo"
            printf "%-12s %6d ms %6d ms %6d ms %13s %15s\n", task, ms[3, task], ms[2, task], ms[1, task],
                ((2, parallel) in ms) ? ms[2, parallel] " ms" : "-", ((1, parallel) in ms) ? ms[1, parallel] " ms" : "-"
            printf "%s{\"task\":\"%s\",\"php\":%d,\"go\":%d,\"rust\":%d,\"go_parallel\":%s,\"rust_parallel\":%s}",
                (i > 1 ? "," : ""), task, ms[3, task], ms[2, task], ms[1, task],
                ((2, parallel) in ms) ? ms[2, parallel] : "null", ((1, parallel) in ms) ? ms[1, parallel] : "null" > json
        }
        print "]" > json
    }
' "$out/rust.txt" "$out/go.txt" "$out/php.txt"
mv "$out/results.json" ../storage/app/benchmarks.json
