<p align="center"><img src="assets/demo.gif" alt="ARA 1559 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1559 logo" width="120"></p>

# ARA 1559 — Checklist Jurídico da Pequena Empresa

**Licenças, impostos e contratos no balcão da loja — nada vencido escondido.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1559/actions/workflows/ci.yml/badge.svg)

## O que faz

Acompanha obrigações jurídicas da pequena empresa por categoria: feitas/pendentes, itens vencidos e críticos, próximo vencimento e nota de prontidão que penaliza crítico vencido.

- Dashboard escuro de vidro único: shop counter checklist, acento #fbbf24
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código
- Ressalva jurídica honesta na interface e nos três READMEs

## Interface

![ARA 1559](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1559 demo
./bin/ara1559 checklist exemplo/obligations.json
./bin/ara1559 grafico assets/grafico.svg
./bin/ara1559 serve   # http://127.0.0.1:15590
make check
```

## Demo determinística

```text
ARA 1559 — Small Business Legal Checklist (demo, 2026-12-18)
- Privacy notice published     privacy · done
- Employee contracts archived  labor · done
- Fire safety certificate      licenses · 6d overdue · critical
- Monthly tax filing           tax · due in 5d · critical
- Payroll charges paid         labor · done
- Business license renewal     licenses · due in 18d · critical
- Supplier contract review     contracts · due in 25d
- Insurance policy renewal     contracts · due in 40d
score 15/100 · 3/8 · 3/8 · 1 · 3 · -6
⚠ Fire safety certificate overdue by 6 day(s) (critical)
```

## Exemplo de entrada

[`exemplo/obligations.json`](exemplo/obligations.json) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1559","porta":15590}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/checklist` | analyze JSON like the example |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Apenas ajuda de planejamento — isto não é aconselhamento jurídico e não substitui advogado, contador ou órgão oficial qualificado. Regras, prazos e formulários variam por local e mudam com o tempo; confirme em fontes oficiais antes de agir.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
