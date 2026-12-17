<p align="center"><img src="assets/demo.gif" alt="ARA 1155 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1155 logo" width="120"></p>

# ARA 1155 — Companheiro de Crianças

**Um arco coral e gentil do dia para a rotina da sua criança — refeições, sono, higiene, brincadeira, cuidado e estudo, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1155/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1155 acompanha a rotina e os cuidados diários de uma criança: a partir das tarefas do dia (nome, tipo `meal`/`sleep`/`hygiene`/`play`/`care`/`study`, minuto planejado, minuto feito ou `null`, duração) e da idade em meses, calcula o percentual de conclusão do dia, a pontualidade dentro de ±30 minutos, as tarefas pendentes e a próxima, e os minutos de sono/refeições feitos (e planejados).

- Arco coral como componente-herói mostrando quanto do dia já foi concluído
- Pontualidade por tarefa: no horário (±30 min), adiantado ou atrasado, com o delta exato
- Minutos de sono e refeições, lista de pendentes e próxima tarefa num relance
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1155](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só a biblioteca padrão do Rust, sem crates externas.

```bash
./bin/ara1155 demo
./bin/ara1155 demo --lang pt
./bin/ara1155 plan exemplo/rotina.json
./bin/ara1155 grafico assets/grafico.svg
./bin/ara1155 serve   # http://127.0.0.1:11550
make check
```

## Demo determinística

```text
ARA 1155 — Kids Companion · Luna, 48 months · 2026-12-17
- 07:00 Wake up          [Care      ] done 06:55 (-5 min, on time) · 10 min
- 07:30 Breakfast        [Meal      ] done 07:35 (+5 min, on time) · 25 min
- 08:00 Brush teeth      [Hygiene   ] done 08:40 (+40 min, late) · 5 min
- 09:00 Play in the park [Play      ] done 08:55 (-5 min, on time) · 60 min
- 12:00 Lunch            [Meal      ] done 11:50 (-10 min, on time) · 35 min
- 13:00 Nap              [Sleep     ] done 13:15 (+15 min, on time) · 90 min
- 16:00 Reading          [Study     ] pending · 30 min
- 18:00 Bath             [Hygiene   ] pending · 20 min
- 19:00 Dinner           [Meal      ] pending · 30 min
- 20:00 Bedtime story    [Care      ] pending · 15 min
- 20:30 Night sleep      [Sleep     ] pending · 600 min
6/11 done (54.5%) · punctuality 83.3% · sleep 90 min · meals 60 min · next Reading 16:00
```

## Exemplo de entrada

Veja [`exemplo/rotina.json`](exemplo/rotina.json) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline. Horários em minutos do dia (`450` = 07:30); `done_min: null` significa pendente. A idade é validada em meses (0–216).

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1155","porta":11550}` |
| GET | `/api/demo` | resumo determinístico da rotina demo |
| POST | `/api/plan` | planeja `{"child":"Luna","age_months":48,"tasks":[...]}` |

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

Os testes cobrem o núcleo (conclusão, limites de pontualidade ±30 min, pendentes/próxima, minutos de sono/refeições, validações) e os três idiomas (chaves i18n equivalentes, seletor, `localStorage`, READMEs linkados).

## Privacidade

Roda só em `127.0.0.1:11550`, offline, sem telemetria, sem CDN e sem nuvem. A rotina da sua criança nunca sai da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage` na chave `ara1155-lang`.

## Limites honestos

É um organizador local de rotina a partir dos horários que você informa. Não substitui pediatra nem qualquer profissional de saúde, e não faz recomendações de saúde, desenvolvimento ou alimentação. Para qualquer dúvida de saúde sobre a criança, fale com o médico dela.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
