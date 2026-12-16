# ARA 217 — Grupos de Estudo

![Demonstração do ARA 217](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 217">

**Estudar junto com ritmo, metas e apoio mútuo — o pomodoro coletivo que puxa a turma inteira.**

O ARA 217 organiza um grupo de estudo local: cada membro tem meta de minutos, sessões e apoios dados; o agente calcula o progresso do grupo, monta os anéis de meta, aponta quem precisa de apoio e quem vira tutor da semana, e cronometra o pomodoro coletivo na página. Rust só com a biblioteca padrão, zero crates.

## O que ele faz

- **Pomodoro coletivo herói** — anel grande com contagem regressiva de foco/pausa por ciclo, para a turma começar e parar junta.
- **Metas em anéis** — percentual da meta, ritmo em minutos por sessão e apoios dados por membro.
- **Apoio mútuo** — quem está abaixo de 50% da meta entra na lista de chamada da próxima sessão; quem bateu a meta vira tutoria da semana.
- **Segredos mascarados** nas notas de entrada, em qualquer saída.


## Formato de entrada

Arquivo JSON com `grupo`, `meta_minutos`, `pomodoro` (`foco`, `pausa`, `ciclos`) e `membros` (`nome`, `minutos`, `meta`, `sessoes`, `apoios`, `nota`). Veja `exemplo/grupo-exemplo.json`.

## Demonstração (saída real conferida)

```console
$ ./bin/ara217 demo
ARA 217 — Grupos de Estudo · Turma da Madrugada
Total estudado: 900 de 1200 min (75% da meta do grupo)
Pomodoro coletivo: 4 ciclos de 25 min de foco + 5 min de pausa = 115 min de sessão (100 min de foco)
Metas por membro (anel de progresso):
  Clara    100%  300 de 300 min · 10 sessões · ritmo 30 min/sessão · 6 apoios dados · meta batida, virou tutora da semana
  Ana       90%  270 de 300 min · 9 sessões · ritmo 30 min/sessão · 5 apoios dados · revisou o resumo com a turma
  Bruno     70%  210 de 300 min · 7 sessões · ritmo 30 min/sessão · 3 apoios dados · travou em integrais, pediu ajuda
  Diego     40%  120 de 300 min · 4 sessões · ritmo 30 min/sessão · 1 apoios dados · semana corrida no trabalho token=••••
Apoio mútuo: chamar para a próxima sessão — Diego.
Tutoria da semana: Clara (meta batida).
```

![Interface do ARA 217](assets/print.png)

![Gráfico da demo](assets/grafico.svg)

## Como rodar

```console
./bin/ara217 demo
./bin/ara217 analisar exemplo/grupo-exemplo.json
./bin/ara217 grafico assets/grafico.svg
./bin/ara217 serve   # http://127.0.0.1:2170
```

A página e a API ficam só em `http://127.0.0.1:2170` — nada é exposto
para a rede. Sem dependências externas: só a biblioteca padrão da linguagem.

## API JSON (local)

- `GET /api/health` → `{"ok":true,"agente":"ara217","porta":2170}`
- `GET /api/demo` → resumo da demo em JSON
- `POST /api/analisar` → corpo no formato de entrada; devolve total, progresso, pomodoro, apoio, tutores e membros ordenados

## Testes

```console
make check
```

`make check` roda a suíte, regenera o gráfico em `/tmp` e confere byte a
byte com `assets/grafico.svg`, além de executar a demo e o comando principal
no arquivo de exemplo.

## Privacidade

Tudo roda na sua máquina: sem nuvem, sem telemetria, sem CDN. Comunicação
externa só aconteceria com endereço ou credencial que você mesmo indicar —
por padrão, tudo é simulação local determinística offline. Segredos ou
tokens que aparecerem nas notas de entrada são mascarados em qualquer saída
(CLI, API e página), nunca ecoados por inteiro. Os dados da demo e do
exemplo são fictícios, com data de referência fixa.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja `LICENSE`.
