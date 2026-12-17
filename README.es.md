<p align="center"><img src="assets/demo.gif" alt="ARA 1155 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1155 logo" width="120"></p>

# ARA 1155 — Compañero de Niños

**Un arco coral y amable del día para la rutina de tu niño o niña — comidas, sueño, higiene, juego, cuidado y estudio, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1155/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1155 acompaña la rutina y los cuidados diarios de un niño: a partir de las tareas del día (nombre, tipo `meal`/`sleep`/`hygiene`/`play`/`care`/`study`, minuto planificado, minuto hecho o `null`, duración) y la edad en meses, calcula el porcentaje de finalización del día, la puntualidad dentro de ±30 minutos, las tareas pendientes y la siguiente, y los minutos de sueño/comidas hechos (y planificados).

- Arco coral como componente héroe que muestra cuánto del día ya está completado
- Puntualidad por tarea: a tiempo (±30 min), adelantado o tarde, con el delta exacto
- Minutos de sueño y comidas, lista de pendientes y próxima tarea de un vistazo
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1155](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutarlo

Sin dependencias externas. Solo la biblioteca estándar de Rust, sin crates externos.

```bash
./bin/ara1155 demo
./bin/ara1155 demo --lang es
./bin/ara1155 plan exemplo/rotina.json
./bin/ara1155 grafico assets/grafico.svg
./bin/ara1155 serve   # http://127.0.0.1:11550
make check
```

## Demo determinista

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

## Ejemplo de entrada

Ver [`exemplo/rotina.json`](exemplo/rotina.json) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión. Horarios en minutos del día (`450` = 07:30); `done_min: null` significa pendiente. La edad se valida en meses (0–216).

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1155","porta":11550}` |
| GET | `/api/demo` | resumen determinista de la rutina demo |
| POST | `/api/plan` | planifica `{"child":"Luna","age_months":48,"tasks":[...]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

Las pruebas cubren el núcleo (finalización, límites de puntualidad ±30 min, pendientes/siguiente, minutos de sueño/comidas, validaciones) y los tres idiomas (claves i18n equivalentes, selector, `localStorage`, READMEs enlazados).

## Privacidad

Se ejecuta solo en `127.0.0.1:11550`, sin conexión, sin telemetría, sin CDN y sin nube. La rutina de tu niño nunca sale de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage` en la clave `ara1155-lang`.

## Límites honestos

Es un organizador local de rutina a partir de los horarios que introduces. No sustituye a un pediatra ni a ningún profesional de la salud, y no hace recomendaciones de salud, desarrollo o alimentación. Ante cualquier duda de salud sobre el niño, habla con su médico.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
