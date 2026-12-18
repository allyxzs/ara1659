<p align="center"><img src="assets/demo.gif" alt="ARA 1659 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1659 logo" width="120"></p>

# ARA 1659 — Monitor de Ciência do Sono

**Sua noite, desenhada como roda circadiana.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1659/actions/workflows/ci.yml/badge.svg)

## O que faz

Transforma hora de dormir, hora de acordar e qualidade percebida em duração, ciclos aproximados de 90 minutos, débito contra referência de 8 horas e pontuação transparente.

- **Duração do sono (h)**
- **Ciclos de 90 min**
- **Débito vs 8 h (h)**
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself

## Interface

![ARA 1659](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Só biblioteca padrão, zero dependências. (Rust)

```bash
./bin/ara1659 demo
./bin/ara1659 analyze exemplo/input.json
./bin/ara1659 grafico assets/grafico.svg
./bin/ara1659 serve   # http://127.0.0.1:16590
make check
```

## Demo determinística (dados fictícios, 2026-12-18)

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

## Entrada de exemplo

Veja [`exemplo/input.json`](exemplo/input.json) — dados fictícios e fixos, totalmente offline.

| Field | Meaning | Demo value |
|---|---|---|
| `bedtime_hour` | Hora de dormir (0-24) | 23.17 |
| `wake_hour` | Hora de acordar (0-24) | 6.67 |
| `quality_1_5` | Qualidade do sono (1-5) | 4 |

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1659","porta":16590}` — verificação de saúde |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/analyze` | analisa sua entrada JSON |

## Como funciona

A duração atravessa a meia-noite; ciclos = duração / 1,5 h; a pontuação penaliza débito e ciclos parciais.

## Testes

```bash
make check
```

Fórmulas do núcleo, dicionários trilíngues da página (mesmas chaves EN/PT/ES), os três READMEs e seus links, gráfico determinístico, endpoints health/demo/analyze.

## Privacidade

Roda só em `127.0.0.1`, não envia nada para lugar nenhum, sem telemetria, sem contas. Seus números nunca saem desta máquina.

## Limites honestos

> Aritmética educativa do sono, não é orientação médica; problemas persistentes merecem um clínico.

## Licença

MIT — veja [LICENSE](LICENSE).
