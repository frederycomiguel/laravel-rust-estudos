# Laravel em PHP, Go e Rust: estudos e benchmarks

Projeto de estudo criado na primeira semana do **Laravel for Rust** e do **Laravel for Go** (ambos em beta, dezembro de 2026).

## O que tem aqui

| Pasta | Conteúdo |
| --- | --- |
| `/` | Aplicação Laravel for Rust com React (Inertia), Tailwind e SQLite |
| `benchmarks/` | A mesma conta pesada em PHP, Go e Rust (mede as linguagens) |
| `carga/` | A mesma API em Laravel PHP, Go e Rust, e em Rust axum, Go puro e Node, sob carga (mede os frameworks) |

## Teste de carga

100 mil registros no PostgreSQL, 100 conexões simultâneas, cada aplicação limitada a 4 CPUs e 1 GB.

### Requisições por segundo (mais é melhor)

| Cenário | PHP | PHP + Octane | Go | Rust |
| --- | ---: | ---: | ---: | ---: |
| Buscar 1 membro | 477 | 1.178 | 4.526 | **17.324** |
| Listar 50 membros | 247 | 300 | 4.837 | **10.864** |
| Cadastrar | 384 | 840 | 2.331 | **8.273** |

### Latência p99 e memória (menos é melhor)

| | PHP | PHP + Octane | Go | Rust |
| --- | ---: | ---: | ---: | ---: |
| Buscar | 311 ms | 160 ms | 102 ms | 12 ms |
| Listar | 510 ms | 479 ms | 64 ms | 19 ms |
| Cadastrar | 471 ms | 192 ms | 165 ms | 31 ms |
| Memória | 84–106 MB | 140–173 MB | 62–66 MB | 61–63 MB |

### Leia antes de citar os números

- Medição feita em um notebook, com outros contêineres ligados. Banco e gerador de carga dividem o mesmo processador.
- Nenhuma aplicação foi afinada a fundo.
- O resultado do Go é **suspeito**: buscar um registro saiu igual ou mais lento que listar 50, e variou bastante entre rodadas. A causa não foi investigada.
- No cenário de cadastro, a restrição de e-mail único é removida para repetir o mesmo envio.
- São duas rodadas, sem tratamento estatístico. As tabelas mostram a segunda.

## Segunda rodada: Rust puro, Go puro, Node e 1000 conexões

Mesma API, mesmo banco e mesmos limites (4 CPUs e 1 GB por app). Entraram três versões sem framework "Laravel": Rust com axum, Go só com a biblioteca padrão e Node com Fastify. A carga agora mede p50, p95 e p99, com 100 e 1000 conexões simultâneas, em 3 rodadas (a tabela mostra a mediana). Números completos, incluindo 100 conexões e a variação entre rodadas, em [`carga/RESULTADOS.md`](carga/RESULTADOS.md).

### 1000 conexões simultâneas

| App | Buscar req/s | p99 | Listar req/s | p99 | Cadastrar req/s | p99 | Memória |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| PHP | 350 | 3,8 s | 151 | 10,5 s | 181 | 7,8 s | 182–207 MB |
| PHP + Octane | 787 | 1,7 s | 170 | 8,9 s | 313 | 4,1 s | 250–321 MB |
| Laravel Go | 4.131 | 1,1 s | 2.256 | 2,0 s | 794 | 5,5 s | 140–234 MB |
| Laravel Rust | 11.377 | 191 ms | **7.616** | **234 ms** | 736 | 1,6 s | 120–130 MB |
| Go puro | **17.577** | **114 ms** | 7.923 | 255 ms | 699 | 1,7 s | 74–121 MB |
| Rust axum | 11.296 | 191 ms | 5.794 | 283 ms | 682 | 1,8 s | **29–39 MB** |
| Node (Fastify, corrigido) | 7.153 | 322 ms | 3.809 | 530 ms | 714 | 2,4 s | 172–178 MB |

Nenhuma app teve erro HTTP.

### O que os números mostram

- **Laravel Rust × Rust puro:** empate no buscar e vantagem do Laravel Rust no listar. O framework não cobra pedágio de desempenho. O axum puro usa um quarto da memória.
- **Go puro** foi o mais rápido no buscar. O Laravel Go ficou 4 vezes atrás dele e com cauda longa (p99 de 1,1 s).
- **Cadastrar** empata entre todas as compiladas (680–800 req/s): o limite é o PostgreSQL gravando, não a linguagem.
- **Com 1000 conexões**, PHP e Octane enfileiram: o p99 passa de segundos. As compiladas seguram abaixo de 300 ms para leitura.
- A suspeita sobre o Go da primeira rodada não se repetiu: agora buscar sai 2 vezes mais rápido que listar, como esperado.

### Quanto custa o Claude escrever cada versão

Cada versão nova foi escrita do zero por um agente Claude separado (Sonnet), com a mesma especificação ([`carga/POC_SPEC.md`](carga/POC_SPEC.md)) e o mesmo teste de contrato ([`carga/contrato/test_contrato.py`](carga/contrato/test_contrato.py), 18 casos). Depois um revisor independente deu notas ao código (5 critérios, de 1 a 5).

| | Rust axum | Go puro | Node |
| --- | ---: | ---: | ---: |
| Tokens do agente | 101 mil | 86 mil | 88 mil |
| Builds até passar | 3 | 1 | 1 |
| Rodadas do contrato até passar | 2 | 1 | 1 |
| Tempo do agente | 19 min | 13 min | 9 min |
| Linhas de código | 135 | 182 | 85 |
| **Nota do revisor (máx. 25)** | **20** | 17 | 16 |

- **Rust custou mais para escrever e saiu melhor.** O compilador cobrou duas correções (uma feature do `sqlx` esquecida), mas o código final conta caracteres certo no limite de 255, devolve 409 em duplicidade e roda sem root.
- **Go e Node passaram de primeira, com defeitos que o contrato não pega.** Go: duplicidade vira 500 e o contêiner roda como root. Node: o limite de 255 conta unidades UTF-16 (emoji conta 2) e o `id` vira `float8`.
- **O defeito mais caro foi de desempenho.** No Node, `SELECT id::float8 AS id ... ORDER BY id` ordena pela coluna convertida, não pela chave primária: o Postgres varre e ordena as 100 mil linhas a cada listagem (49 ms contra 0,06 ms com o índice). Como o agente escreveu, o Node fez **19 req/s** no listar com 100 conexões e travou o cadastro logo depois. Com a correção de uma linha (`ORDER BY members.id`), fez 4.635. Passar no teste de contrato não garante desempenho.
- **Achado na versão original:** PHP e Octane devolvem **500** em `GET /api/members/abc` (o Postgres rejeita o texto como `bigint` e o Laravel não trata). As outras versões devolvem 404.

### Leia antes de citar

- Mesmo notebook (8 CPUs para o Docker), com outros contêineres ligados durante a medição. Banco e gerador de carga dividem a máquina com as apps.
- Uma implementação por linguagem: a diferença de tokens (≈15%) pode mudar em outra tentativa. Para concluir sobre a LLM, seria preciso repetir cada versão 3 a 5 vezes.
- O Node foi corrigido pelo orquestrador depois da carga, não pelo agente (registrado em `carga/node/POC_LOG.md`). As outras versões estão como os agentes entregaram.
- O revisor deu notas lendo o código; parte dos achados não foi confirmada por execução.

### Como reproduzir

Precisa de Docker e Python 3. Tudo compila dentro de contêineres, inclusive no Windows (Git Bash).

```bash
cd carga
./build.sh                       # ou ./build.sh axum, node, gopuro, go, rust, php
./run.sh                         # todas as apps, 100 e 1000 conexões, 3 rodadas
APPS="axum gopuro" CONNECTIONS="1000" ROUNDS=1 ./run.sh
python resumo.py results/resultados.csv
```

Teste de contrato de uma app:

```bash
docker compose -p carga-x up -d --wait db && docker compose -p carga-x up -d axum
docker run --rm --network carga-x_default -v "$PWD/contrato:/t:ro" python:3.13-alpine \
    python /t/test_contrato.py http://axum:8000
docker compose -p carga-x down -v
```

## Benchmark das linguagens

PHP 8.4 com JIT e Go rodam no Docker; Rust roda direto na máquina.

| Tarefa | PHP | Go | Rust | Go paralelo | Rust paralelo |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primos até 10 milhões | 4445 ms | 4677 ms | 2471 ms | 819 ms | 810 ms |
| Mandelbrot 1600×1200 | 4880 ms | 421 ms | 452 ms | 84 ms | 108 ms |
| Ordenar 5 milhões | 1274 ms | 415 ms | 117 ms | — | — |

Os tempos variam bastante entre rodadas.

```bash
./benchmarks/run.sh
```

## Aplicação Rust

Precisa de Rust 1.99+, [Laravel CLI](https://laravel.com/rust/docs/installation), Node 22+ e **npm 11** (o npm 9 não instala as dependências).

```bash
cp .env.example .env
npm install
laravel key:generate
laravel migrate
laravel dev
```

| Página | O que mostra |
| --- | --- |
| `/` | Boas-vindas do framework |
| `/membros` | Cadastro e listagem, com validação |
| `/por-que-rust` | 1 thread contra todos os núcleos |
| `/comparativo` | Barras PHP x Go x Rust (rode antes `./benchmarks/run.sh`) |

> Para estudo local: o cadastro não tem autenticação.

### Testes

```bash
cargo test
npm run check
npm run types:check
```

## Documentação

[Laravel for Rust](https://laravel.com/rust/docs) · [Laravel for Go](https://laravel.com/go/docs) · [Laravel](https://laravel.com/docs)

## Licença

MIT, como os esqueletos oficiais do Laravel.
