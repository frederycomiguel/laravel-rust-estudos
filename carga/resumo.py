"""Resume results/resultados.csv: mediana das rodadas por app, conexões e cenário, em tabelas Markdown."""

import csv
import statistics
import sys
from collections import defaultdict

path = sys.argv[1] if len(sys.argv) > 1 else "results/resultados.csv"
rows = list(csv.DictReader(open(path)))
ordem_apps = ["php", "octane", "go", "rust", "gopuro", "axum", "node", "node-v1"]
nomes = {
    "php": "PHP",
    "octane": "PHP + Octane",
    "go": "Laravel Go",
    "rust": "Laravel Rust",
    "gopuro": "Go puro",
    "axum": "Rust axum",
    "node": "Node (corrigido)",
    "node-v1": "Node (como o agente escreveu)",
}
cenarios = ["buscar", "listar", "cadastrar"]

grupos = defaultdict(list)
for r in rows:
    grupos[(r["app"], r["conexoes"], r["cenario"])].append(r)

apps = [a for a in ordem_apps if any(k[0] == a for k in grupos)]
conexoes = sorted({k[1] for k in grupos}, key=int)


def med(lista, campo):
    return statistics.median(float(x[campo]) for x in lista)


def mem_mb(valor):
    v = valor.strip()
    for suf, fator in (("GiB", 1024), ("MiB", 1), ("KiB", 1 / 1024)):
        if v.endswith(suf):
            return float(v[: -len(suf)]) * fator
    return float("nan")


for c in conexoes:
    print(f"\n### {c} conexões simultâneas (mediana de {max(len(v) for v in grupos.values())} rodadas)\n")
    print("| App | Cenário | req/s | p50 | p95 | p99 | Memória | Erros |")
    print("| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |")
    for a in apps:
        for s in cenarios:
            g = grupos.get((a, c, s))
            if not g:
                continue
            erros = sum(int(x["erros"]) for x in g)
            total = sum(int(x["total"]) for x in g)
            taxa = f"{erros} ({erros / total:.1%})" if total and erros else "0"
            mem = statistics.median(mem_mb(x["memoria"]) for x in g)
            print(
                f"| {nomes.get(a, a)} | {s} | {med(g, 'req_s'):,.0f} | {med(g, 'p50_ms'):.1f} ms | "
                f"{med(g, 'p95_ms'):.1f} ms | {med(g, 'p99_ms'):.1f} ms | {mem:.0f} MB | {taxa} |".replace(",", ".")
            )

    # variação entre rodadas (req/s): ajuda a saber se a diferença é real
    print("\nVariação de req/s entre rodadas (mín–máx):\n")
    for a in apps:
        partes = []
        for s in cenarios:
            g = grupos.get((a, c, s))
            if g:
                v = [float(x["req_s"]) for x in g]
                partes.append(f"{s} {min(v):,.0f}–{max(v):,.0f}".replace(",", "."))
        print(f"- {nomes.get(a, a)}: " + "; ".join(partes))
