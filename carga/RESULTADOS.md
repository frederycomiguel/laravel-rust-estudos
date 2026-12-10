# Resultados completos da carga (dezembro de 2026)

Gerado por `python resumo.py results/resultados.csv`. Mediana de 3 rodadas de 20 s por cenário; cada app com 4 CPUs e 1 GB; PostgreSQL 16 com 100 mil membros.

### 100 conexões simultâneas (mediana de 3 rodadas)

| App | Cenário | req/s | p50 | p95 | p99 | Memória | Erros |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| PHP | buscar | 311 | 317.1 ms | 421.1 ms | 489.7 ms | 92 MB | 0 |
| PHP | listar | 106 | 985.6 ms | 1160.9 ms | 1224.9 ms | 197 MB | 0 |
| PHP | cadastrar | 135 | 755.9 ms | 879.3 ms | 919.6 ms | 205 MB | 0 |
| PHP + Octane | buscar | 698 | 135.7 ms | 206.9 ms | 250.9 ms | 197 MB | 0 |
| PHP + Octane | listar | 130 | 791.4 ms | 1084.1 ms | 1180.6 ms | 269 MB | 0 |
| PHP + Octane | cadastrar | 271 | 367.6 ms | 472.5 ms | 538.4 ms | 305 MB | 0 |
| Laravel Go | buscar | 4.953 | 17.6 ms | 45.2 ms | 61.6 ms | 39 MB | 0 |
| Laravel Go | listar | 2.293 | 39.9 ms | 86.5 ms | 115.1 ms | 142 MB | 0 |
| Laravel Go | cadastrar | 755 | 109.0 ms | 269.5 ms | 380.4 ms | 148 MB | 0 |
| Laravel Rust | buscar | 13.435 | 6.8 ms | 13.0 ms | 18.4 ms | 38 MB | 0 |
| Laravel Rust | listar | 7.969 | 11.7 ms | 20.8 ms | 29.0 ms | 78 MB | 0 |
| Laravel Rust | cadastrar | 685 | 145.9 ms | 204.7 ms | 272.0 ms | 74 MB | 0 |
| Go puro | buscar | 19.669 | 4.0 ms | 12.0 ms | 20.2 ms | 29 MB | 0 |
| Go puro | listar | 8.054 | 10.4 ms | 28.7 ms | 42.5 ms | 75 MB | 0 |
| Go puro | cadastrar | 651 | 147.9 ms | 224.0 ms | 271.1 ms | 83 MB | 0 |
| Rust axum | buscar | 11.925 | 7.5 ms | 14.9 ms | 21.1 ms | 7 MB | 0 |
| Rust axum | listar | 6.110 | 15.1 ms | 25.2 ms | 37.9 ms | 28 MB | 0 |
| Rust axum | cadastrar | 687 | 141.0 ms | 212.5 ms | 257.8 ms | 32 MB | 0 |
| Node (corrigido) | buscar | 8.025 | 10.9 ms | 21.7 ms | 33.7 ms | 120 MB | 0 |
| Node (corrigido) | listar | 4.635 | 19.8 ms | 35.9 ms | 52.4 ms | 170 MB | 0 |
| Node (corrigido) | cadastrar | 681 | 144.6 ms | 218.9 ms | 269.5 ms | 177 MB | 0 |
| Node (como o agente escreveu) | buscar | 7.596 | 11.6 ms | 23.4 ms | 35.7 ms | 120 MB | 0 |
| Node (como o agente escreveu) | listar | 19 | 5683.1 ms | 9250.7 ms | 10166.6 ms | 112 MB | 0 |
| Node (como o agente escreveu) | cadastrar | 5 | 0.0 ms | 0.0 ms | 0.0 ms | 116 MB | 0 |

Variação de req/s entre rodadas (mín–máx):

- PHP: buscar 298–320; listar 102–107; cadastrar 134–135
- PHP + Octane: buscar 683–743; listar 122–132; cadastrar 260–277
- Laravel Go: buscar 4.537–5.121; listar 2.273–2.388; cadastrar 748–763
- Laravel Rust: buscar 13.026–13.574; listar 7.254–8.096; cadastrar 665–691
- Go puro: buscar 18.538–19.799; listar 7.780–8.076; cadastrar 634–660
- Rust axum: buscar 11.155–12.233; listar 6.033–6.164; cadastrar 633–718
- Node (corrigido): buscar 8.007–8.077; listar 4.514–4.642; cadastrar 661–744
- Node (como o agente escreveu): buscar 7.452–8.106; listar 19–20; cadastrar 5–5

### 1000 conexões simultâneas (mediana de 3 rodadas)

| App | Cenário | req/s | p50 | p95 | p99 | Memória | Erros |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| PHP | buscar | 350 | 3223.8 ms | 3757.5 ms | 3814.7 ms | 182 MB | 0 |
| PHP | listar | 151 | 9418.0 ms | 10470.7 ms | 10545.4 ms | 202 MB | 0 |
| PHP | cadastrar | 181 | 7470.4 ms | 7688.2 ms | 7786.5 ms | 207 MB | 0 |
| PHP + Octane | buscar | 787 | 1339.7 ms | 1613.2 ms | 1664.9 ms | 250 MB | 0 |
| PHP + Octane | listar | 170 | 7927.1 ms | 8733.7 ms | 8878.5 ms | 292 MB | 0 |
| PHP + Octane | cadastrar | 313 | 3736.4 ms | 4001.6 ms | 4066.1 ms | 321 MB | 0 |
| Laravel Go | buscar | 4.131 | 169.6 ms | 702.7 ms | 1076.8 ms | 140 MB | 0 |
| Laravel Go | listar | 2.256 | 320.1 ms | 1267.8 ms | 1951.9 ms | 216 MB | 0 |
| Laravel Go | cadastrar | 794 | 905.5 ms | 3568.3 ms | 5455.6 ms | 234 MB | 0 |
| Laravel Rust | buscar | 11.377 | 77.5 ms | 133.6 ms | 191.0 ms | 120 MB | 0 |
| Laravel Rust | listar | 7.616 | 123.8 ms | 184.1 ms | 233.9 ms | 128 MB | 0 |
| Laravel Rust | cadastrar | 736 | 1412.9 ms | 1582.5 ms | 1613.9 ms | 130 MB | 0 |
| Go puro | buscar | 17.577 | 52.4 ms | 86.7 ms | 113.6 ms | 74 MB | 0 |
| Go puro | listar | 7.923 | 121.1 ms | 168.8 ms | 254.6 ms | 121 MB | 0 |
| Go puro | cadastrar | 699 | 1530.1 ms | 1692.1 ms | 1726.8 ms | 113 MB | 0 |
| Rust axum | buscar | 11.296 | 81.8 ms | 132.7 ms | 191.2 ms | 29 MB | 0 |
| Rust axum | listar | 5.794 | 161.7 ms | 248.2 ms | 282.6 ms | 34 MB | 0 |
| Rust axum | cadastrar | 682 | 1563.5 ms | 1766.5 ms | 1829.1 ms | 39 MB | 0 |
| Node (corrigido) | buscar | 7.153 | 126.6 ms | 213.6 ms | 322.4 ms | 172 MB | 0 |
| Node (corrigido) | listar | 3.809 | 241.8 ms | 378.0 ms | 530.4 ms | 177 MB | 0 |
| Node (corrigido) | cadastrar | 714 | 1432.3 ms | 1868.7 ms | 2410.6 ms | 178 MB | 0 |
| Node (como o agente escreveu) | buscar | 7.168 | 129.0 ms | 192.1 ms | 275.9 ms | 173 MB | 0 |
| Node (como o agente escreveu) | listar | 63 | 11403.1 ms | 19064.2 ms | 19782.7 ms | 109 MB | 0 |
| Node (como o agente escreveu) | cadastrar | 164 | 1816.0 ms | 11005.7 ms | 15336.7 ms | 132 MB | 0 |

Variação de req/s entre rodadas (mín–máx):

- PHP: buscar 335–362; listar 146–152; cadastrar 178–182
- PHP + Octane: buscar 772–800; listar 169–174; cadastrar 311–315
- Laravel Go: buscar 3.976–4.420; listar 2.224–2.268; cadastrar 789–799
- Laravel Rust: buscar 10.462–11.817; listar 6.847–7.731; cadastrar 722–757
- Go puro: buscar 17.511–17.917; listar 6.513–7.978; cadastrar 686–699
- Rust axum: buscar 10.308–11.344; listar 5.781–5.956; cadastrar 679–685
- Node (corrigido): buscar 7.141–7.206; listar 3.739–3.950; cadastrar 689–731
- Node (como o agente escreveu): buscar 7.136–7.329; listar 63–63; cadastrar 123–297
