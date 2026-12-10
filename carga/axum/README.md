# axum (Rust puro)

API de membros da POC (ver `../POC_SPEC.md`) com `axum` + `tokio` + `sqlx` (Postgres), sem ORM.

- `src/main.rs`: tudo em um arquivo. Configuração por variáveis de ambiente, pool `sqlx` (`DB_MAX_CONNECTIONS`), rotas, validação do POST e tratamento de erros.
- `Dockerfile`: multi-stage (`rust:1-bookworm` compila, `debian:bookworm-slim` executa), com cache de dependências.
- `POC_LOG.md`: tentativas de build e de teste de contrato.

Datas são formatadas no SQL (`to_char`) em ISO 8601 com microssegundos e `Z`. O runtime do tokio usa 4 threads.

Build: `docker build -t carga-axum .`
