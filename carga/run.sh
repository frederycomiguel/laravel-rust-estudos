#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
duration=${DURATION:-20s}
connections=${CONNECTIONS:-100}
mkdir -p results
trap 'docker compose down -v >/dev/null 2>&1' EXIT

load() {
    docker run --rm --network carga_default ghcr.io/hatoo/oha:latest \
        --no-tui --output-format json -c "$connections" "$@"
}

printf '%-8s %-10s %10s %10s %10s %10s %8s\n' app cenario req/s p50_ms p99_ms memoria erros
for app in php octane go rust; do
    docker compose down -v >/dev/null 2>&1
    docker compose up -d --wait db >/dev/null 2>&1
    docker compose up -d "$app" >/dev/null 2>&1
    for _ in $(seq 60); do
        docker run --rm --network carga_default curlimages/curl -sf "http://$app:8000/api/members/1" >/dev/null 2>&1 && break
        sleep 1
    done
    load -z 5s "http://$app:8000/api/members/1" >/dev/null

    for scenario in buscar listar cadastrar; do
        case $scenario in
            buscar) args=("http://$app:8000/api/members/500") ;;
            listar) args=("http://$app:8000/api/members") ;;
            cadastrar) args=(-m POST -H 'Accept: application/json' -T application/json
                -d '{"name":"Carga","email":"carga@example.com"}' "http://$app:8000/api/members") ;;
        esac
        if [ "$scenario" = cadastrar ]; then
            docker compose exec -T db psql -U postgres -d laravel -qc \
                'ALTER TABLE members DROP CONSTRAINT members_email_key' >/dev/null
        fi
        load -z "$duration" "${args[@]}" > "results/$app-$scenario.json" &
        pid=$!
        sleep 10
        memory=$(docker stats --no-stream --format '{{.MemUsage}}' "carga-$app-1" | cut -d/ -f1)
        wait $pid
        python3 - "$app" "$scenario" "$memory" <<'PY'
import json, sys
app, scenario, memory = sys.argv[1:]
data = json.load(open(f"results/{app}-{scenario}.json"))
codes = data["statusCodeDistribution"]
errors = sum(count for code, count in codes.items() if code != "200")
errors += sum(count for reason, count in data["errorDistribution"].items() if "deadline" not in reason)
print(f"{app:<8} {scenario:<10} {data['summary']['requestsPerSec']:>10.0f} "
      f"{data['latencyPercentiles']['p50'] * 1000:>10.1f} {data['latencyPercentiles']['p99'] * 1000:>10.1f} "
      f"{memory.strip():>10} {errors:>8}")
PY
    done
done
