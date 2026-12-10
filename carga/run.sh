#!/usr/bin/env bash
# Teste de carga: cada app sozinha com o banco, cenários buscar/listar/cadastrar,
# para cada nível de conexões simultâneas e várias rodadas.
#
# Variáveis: APPS, CONNECTIONS (lista), ROUNDS, DURATION.
#   APPS="axum node" CONNECTIONS="100 1000" ROUNDS=3 ./run.sh
set -euo pipefail
cd "$(dirname "$0")"
export MSYS_NO_PATHCONV=1
apps=${APPS:-php octane go rust axum node gopuro}
connections_list=${CONNECTIONS:-100 1000}
rounds=${ROUNDS:-3}
duration=${DURATION:-20s}
py=$(command -v python3 || command -v python)
mkdir -p results
csv=results/resultados.csv
[ -f "$csv" ] || echo "app,conexoes,rodada,cenario,req_s,p50_ms,p95_ms,p99_ms,memoria,erros,total" > "$csv"
trap 'docker compose down -v >/dev/null 2>&1' EXIT

load() {
    docker run --rm --network carga_default --ulimit nofile=65535:65535 ghcr.io/hatoo/oha:latest \
        --no-tui --output-format json "$@"
}

printf '%-8s %6s %3s %-10s %10s %9s %9s %9s %10s %7s\n' app conex rod cenario req/s p50_ms p95_ms p99_ms memoria erros
for app in $apps; do
    for round in $(seq "$rounds"); do
        docker compose down -v >/dev/null 2>&1
        docker compose up -d --wait db >/dev/null 2>&1
        docker compose up -d "$app" >/dev/null 2>&1
        for _ in $(seq 90); do
            docker run --rm --network carga_default curlimages/curl -sf "http://$app:8000/api/members/1" >/dev/null 2>&1 && break
            sleep 1
        done
        load -c 50 -z 5s "http://$app:8000/api/members/1" >/dev/null

        for scenario in buscar listar cadastrar; do
            if [ "$scenario" = cadastrar ]; then
                docker compose exec -T db psql -U postgres -d laravel -qc \
                    'ALTER TABLE members DROP CONSTRAINT IF EXISTS members_email_key' >/dev/null
            fi
            for c in $connections_list; do
                case $scenario in
                    buscar) args=("http://$app:8000/api/members/500") ;;
                    listar) args=("http://$app:8000/api/members") ;;
                    cadastrar) args=(-m POST -H 'Accept: application/json' -T application/json
                        -d '{"name":"Carga","email":"carga@example.com"}' "http://$app:8000/api/members") ;;
                esac
                out="results/$app-c$c-r$round-$scenario.json"
                load -c "$c" -z "$duration" "${args[@]}" > "$out" &
                pid=$!
                sleep 10
                memory=$(docker stats --no-stream --format '{{.MemUsage}}' "carga-$app-1" | cut -d/ -f1)
                wait $pid
                "$py" - "$app" "$c" "$round" "$scenario" "$memory" "$out" "$csv" <<'PY'
import json, sys
app, c, rnd, scenario, memory, out, csv = sys.argv[1:]
data = json.load(open(out))
codes = data["statusCodeDistribution"]
ok = codes.get("200", 0) + codes.get("201", 0)
errors = sum(n for code, n in codes.items() if code not in ("200", "201"))
# -z encerra as requisições em voo com "deadline"; isso não é erro da aplicação.
errors += sum(n for reason, n in data["errorDistribution"].items() if "deadline" not in reason)
p = data["latencyPercentiles"]
ms = lambda k: (p.get(k) or 0) * 1000
row = [app, c, rnd, scenario, f"{data['summary']['requestsPerSec']:.0f}",
       f"{ms('p50'):.1f}", f"{ms('p95'):.1f}", f"{ms('p99'):.1f}", memory.strip(), str(errors), str(ok + errors)]
open(csv, "a").write(",".join(row) + "\n")
print(f"{app:<8} {c:>6} {rnd:>3} {scenario:<10} {row[4]:>10} {row[5]:>9} {row[6]:>9} {row[7]:>9} {row[8]:>10} {errors:>7}")
PY
            done
        done
    done
done
"$py" resumo.py "$csv"
