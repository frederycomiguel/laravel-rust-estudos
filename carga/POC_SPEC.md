# POC: a mesma API em Rust (axum), Node e Go, sem framework "Laravel"

Especificação única entregue, sem alteração, a cada implementação. Cada versão foi escrita do zero por um agente Claude separado, para comparar o resultado e o custo em tokens por linguagem.

## API

Tabela `members` no PostgreSQL 16 (já criada e populada com 100 mil linhas por `init.sql`):

```sql
CREATE TABLE members (
    id bigserial PRIMARY KEY,
    name varchar(255) NOT NULL,
    email varchar(255) NOT NULL UNIQUE,
    created_at timestamp(6) NOT NULL DEFAULT now(),
    updated_at timestamp(6) NOT NULL DEFAULT now()
);
```

| Rota | Comportamento |
| --- | --- |
| `GET /api/members` | Os 50 membros de maior `id`, em ordem decrescente. Status 200, array JSON. |
| `GET /api/members/{id}` | O membro. Status 200. Inexistente: 404. `id` não numérico: 400 ou 404. |
| `POST /api/members` | Corpo JSON `{"name", "email"}`. Cria e devolve o membro criado, status 200 ou 201. |
| Qualquer outra rota | 404. |

Formato de cada membro: `{"id": 1, "name": "...", "email": "...", "created_at": "...", "updated_at": "..."}`. `id` é número; as datas são strings ISO 8601 (ex.: `2026-12-09T20:00:00.000000Z`).

Validação do `POST`, com status 422 e corpo JSON com a mensagem do erro:
- `name`: obrigatório, string, até 255 caracteres;
- `email`: obrigatório, string, formato de e-mail, até 255 caracteres.

Corpo que não é JSON: qualquer 4xx. Erros de banco: 500 sem derrubar o processo. A carga de cadastro repete o mesmo e-mail com a restrição `UNIQUE` removida, então não é preciso tratar duplicidade de forma especial (um 409 ou 422 em caso de violação é aceitável).

## Ambiente de execução

- Contêiner com limite de **4 CPUs e 1 GB**. A aplicação deve aproveitar os 4 núcleos.
- Variáveis: `DATABASE_URL` (`postgres://postgres:carga@db:5432/laravel`), `DB_MAX_CONNECTIONS` (40: total de conexões com o banco somando todos os processos/workers), `PORT` (8000). Escutar em `0.0.0.0`.
- Entrega um `Dockerfile` multi-stage na pasta da versão, gerando imagem final enxuta. O build é `docker build -t carga-<versão> <pasta>`.
- Código de produção: sem log por requisição, sem modo debug, tratamento de erro sem pânico/crash, SQL parametrizado.

## Stacks

| Versão | Pasta | Stack |
| --- | --- | --- |
| Rust puro | `axum/` | Rust estável, `axum` + `tokio` + `sqlx` (Postgres), sem ORM |
| Node | `node/` | Node 22 LTS, `fastify` + `pg`, com `node:cluster` (4 workers, pool dividido entre eles) |
| Go puro | `gopuro/` | Go estável, `net/http` da biblioteca padrão (roteamento do Go 1.22+) + `pgx/v5` (`pgxpool`), sem framework |

## Pronto quando

1. `docker build` passa.
2. O teste de contrato passa sem falhas:
   ```bash
   cd carga
   docker compose -p carga-<versão> up -d --wait db
   docker compose -p carga-<versão> up -d <versão>
   docker run --rm --network carga-<versão>_default -v "$PWD/contrato:/t:ro" python:3.13-alpine \
       python /t/test_contrato.py http://<versão>:8000
   docker compose -p carga-<versão> down -v
   ```
3. Há um `README.md` curto na pasta explicando a estrutura.
