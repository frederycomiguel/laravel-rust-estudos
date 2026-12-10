# POC_LOG axum

1 | build | ok | passou, mas compilou só o stub de cache de dependências (fingerprint velho); binário vazio
1 | contrato | falhou | contêiner saiu com código 0 sem servir (binário era o stub)
2 | build | falhou | `touch`/limpeza de fingerprint no Dockerfile corrigidos; erro de compilação: faltava feature `derive` do sqlx (FromRow)
3 | build | ok | feature `derive` adicionada
2 | contrato | ok | 18 casos, 0 falhas
