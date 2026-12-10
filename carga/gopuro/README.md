# gopuro

API de `members` em Go puro: `net/http` da biblioteca padrão (roteamento 1.22+) e `pgx/v5` (`pgxpool`), sem framework.

- `main.go`: servidor, rotas, validação e acesso ao banco.
- `Dockerfile`: multi-stage, binário estático em imagem `scratch`.
- `go.mod`/`go.sum`: dependências.

Variáveis: `DATABASE_URL`, `DB_MAX_CONNECTIONS` (tamanho do pool), `PORT`.
Build: `docker build -t carga-gopuro .`
