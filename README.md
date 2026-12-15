# ARA 923 — Transporte Autônomo

![Demonstração do ARA 923](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 923: carro-sensor com arcos de percepção entre cones">

> Veículos que percebem, decidem e dirigem — na pista de testes simulada, sem sair da máquina.

Ferramenta **local e privada** da família ARA: **grade de ocupação** de uma
pista de testes, planejamento de rota com **A\***, **distância de frenagem**
por física declarada e **regras de decisão explícitas**
(FREAR / REDUZIR / SEGUIR). Rust só com a stdlib, zero crates, sem rede,
sem nuvem.

> **Honestidade científica:** o veículo é **simulado e rotulado** — a grade
> é um mapa de brinquedo digitado à mão, não há sensores, câmera nem carro
> de verdade. As premissas são declaradas: célula de 2 m, tempo de reação
> de 0,5 s e desaceleração de 4,5 m/s². Serve para estudar os algoritmos,
> não para dirigir.

## O que a demo mostra (valores conferidos)

```
$ ./bin/ara923 demo
Grade de ocupação: 16x10 células de 2 m · 21 barreiras · 5 cones
Rota A* partida → chegada: 29 passos · 58 m de percurso

Distância de parada (reação 0,5 s + desaceleração 4,5 m/s², premissas declaradas):
  30 km/h → 11,9 m
  50 km/h → 28,4 m
  80 km/h → 66,0 m

Regras de decisão a 50 km/h (parada em 28,4 m):
  obstáculo a 20 m → FREAR
  obstáculo a 40 m → REDUZIR
  obstáculo a 80 m → SEGUIR
```

A regra é transparente: obstáculo dentro da distância de parada + 10% →
**FREAR**; dentro do dobro → **REDUZIR**; além → **SEGUIR**. E a conta
inversa também sai: para parar em 20 m, a velocidade segura é **40,9 km/h**
(`./bin/ara923 decisao --velocidade 50 --distancia 20`).

![Pista de testes vista de cima com a rota A* e o carro-sensor](assets/print.png)

![Grade de ocupação com o caminho A* marcado](assets/grafico.svg)

## Como rodar

Requer Rust/cargo (sem baixar crates — só stdlib).

```sh
./bin/ara923 demo                              # demonstração determinística
./bin/ara923 rota                              # A* na pista de exemplo, mapa em texto
./bin/ara923 rota minha-pista.txt              # sua grade, mesmo formato
./bin/ara923 frenagem --velocidade 50          # distância de parada
./bin/ara923 decisao --velocidade 50 --distancia 20
./bin/ara923 grafico assets/grafico.svg        # regenera o gráfico
./bin/ara923 serve                             # http://127.0.0.1:9230/
```

### Formato da grade (`exemplo/pista.txt`)

```
....#.......#...
S...#...#...#..G
......C.#.....C.
```

`#` barreira · `C` cone · `S` partida · `G` chegada · `.` livre. O A* anda
em 4 direções com custo 1 por célula e heurística de Manhattan.

## Interface web

`./bin/ara923 serve` abre a **pista de testes vista de cima** em
<http://127.0.0.1:9230/> (só localhost): asfalto com grade, cones laranja,
barreiras, a rota A* tracejada em amarelo e o carro-sensor com arcos de
percepção pulsando. Informe velocidade e distância do obstáculo e clique
em “Decidir”.

### API JSON local

| Rota | Descrição |
| --- | --- |
| `GET /api/health` | `{ok, agente, nome, porta}` |
| `GET /api/demo` | passos, caminho A*, barreiras e cones |
| `POST /api/decisao` | `{"velocidade_kmh":50,"distancia_m":20}` → decisão, parada e velocidade segura |

## Testes

```sh
make test    # cargo test
make check   # testes + gráfico byte a byte + demo
```

Cobrem a otimalidade do A* (29 passos, sem atravessar obstáculo), a física
da frenagem e sua inversa, as regras de decisão, a igualdade entre
`exemplo/pista.txt` e a grade embutida e o servidor (health, página e
`POST /api/decisao`).

## Privacidade

Tudo roda na sua máquina: o servidor escuta só em `127.0.0.1:9230`, nenhum
dado é enviado para fora e não há dependências externas para baixar.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
