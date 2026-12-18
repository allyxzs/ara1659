<p align="center"><img src="assets/demo.gif" alt="ARA 1659 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1659 logo" width="120"></p>

# ARA 1659 — Monitor de Ciencia del Sueño

**Tu noche, dibujada como rueda circadiana.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1659/actions/workflows/ci.yml/badge.svg)

## Qué hace

Convierte hora de dormir, hora de despertar y calidad percibida en duración, ciclos aproximados de 90 minutos, deuda frente a una referencia de 8 horas y una puntuación transparente.

- **Duración del sueño (h)**
- **Ciclos de 90 min**
- **Deuda vs 8 h (h)**
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interfaz

![ARA 1659](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Solo biblioteca estándar, cero dependencias. (Rust)

```bash
./bin/ara1659 demo
./bin/ara1659 analyze exemplo/input.json
./bin/ara1659 grafico assets/grafico.svg
./bin/ara1659 serve   # http://127.0.0.1:16590
make check
```

## Demo determinista (datos ficticios, 2026-12-18)

```json
{
  "agente": "ara1659",
  "input": {
    "bedtime_hour": 23.17,
    "wake_hour": 6.67,
    "quality_1_5": 4
  },
  "metrics": [
    7.5,
    5.0,
    0.5
  ],
  "score": 98.0,
  "verdict": "high"
}
```

## Entrada de ejemplo

Mira [`exemplo/input.json`](exemplo/input.json) — datos ficticios y fijos, totalmente sin conexión.

| Field | Meaning | Demo value |
|---|---|---|
| `bedtime_hour` | Hora de dormir (0-24) | 23.17 |
| `wake_hour` | Hora de despertar (0-24) | 6.67 |
| `quality_1_5` | Calidad del sueño (1-5) | 4 |

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1659","porta":16590}` — verificación de salud |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/analyze` | analiza tu entrada JSON |

## Cómo funciona

La duración cruza la medianoche; ciclos = duración / 1,5 h; la puntuación penaliza deuda y ciclos parciales.

## Pruebas

```bash
make check
```

Fórmulas del núcleo, diccionarios trilingües de la página (mismas claves EN/PT/ES), los tres README y sus enlaces, gráfico determinista, endpoints health/demo/analyze.

## Privacidad

Funciona solo en `127.0.0.1`, no envía nada a ningún sitio, sin telemetría, sin cuentas. Tus números nunca salen de esta máquina.

## Límites honestos

> Aritmética educativa del sueño, no es consejo médico; los problemas persistentes merecen un clínico.

## Licencia

MIT — mira [LICENSE](LICENSE).
