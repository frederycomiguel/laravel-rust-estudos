# Laravel em PHP, Go e Rust: estudos e benchmarks

Projeto de estudo criado na primeira semana do **Laravel for Rust** e do **Laravel for Go** (ambos em beta, dezembro de 2026).

## O que tem aqui

| Pasta | Conteúdo |
| --- | --- |
| `/` | Aplicação Laravel for Rust com React (Inertia), Tailwind e SQLite |
| `benchmarks/` | A mesma conta pesada em PHP, Go e Rust (mede as linguagens) |
| `carga/` | A mesma API em Laravel PHP, Go e Rust sob carga (mede os frameworks) |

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

### Como reproduzir

Precisa de Docker, Rust 1.99+ e Python 3.

```bash
cd carga
./build.sh
./run.sh
DURATION=60s CONNECTIONS=500 ./run.sh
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
