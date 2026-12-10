# Versão Node

API de membros (ver `../POC_SPEC.md`) com Node 22, `fastify` e `pg`.

- `src/index.js`: processo primário do `node:cluster`; sobe 4 workers e recria os que caírem.
- `src/server.js`: cada worker cria seu pool do `pg` (`DB_MAX_CONNECTIONS` dividido por 4) e as rotas.
- `Dockerfile`: multi-stage (instala dependências de produção, depois copia para imagem alpine, usuário não root).
- `POC_LOG.md`: registro das tentativas de build e de contrato.

Variáveis: `DATABASE_URL`, `DB_MAX_CONNECTIONS`, `PORT`.
