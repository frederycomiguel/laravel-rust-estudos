# Log da POC (node)

N | tipo | resultado | motivo
1 | build | ok | primeira tentativa
1 | contrato | ok | 0 falhas na primeira tentativa
4 | build | ok | correção pós-carga feita pelo orquestrador (não pelo agente): ORDER BY members.id, para usar o índice
