<p align="center"><img src="assets/demo.gif" alt="ARA 1559 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1559 logo" width="120"></p>

# ARA 1559 — Lista Legal de la Pequeña Empresa

**Licencias, impuestos y contratos en el mostrador: nada vencido escondido.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1559/actions/workflows/ci.yml/badge.svg)

## Qué hace

Sigue las obligaciones legales de la pequeña empresa por categoría: hechas/pendientes, ítems vencidos y críticos, próximo vencimiento y nota de preparación.

- Panel oscuro de cristal único: shop counter checklist, acento #fbbf24
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código
- Aviso legal honesto en la interfaz y en los tres README

## Interfaz

![ARA 1559](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1559 demo
./bin/ara1559 checklist exemplo/obligations.json
./bin/ara1559 grafico assets/grafico.svg
./bin/ara1559 serve   # http://127.0.0.1:15590
make check
```

## Demo determinista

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

## Ejemplo de entrada

[`exemplo/obligations.json`](exemplo/obligations.json) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1559","porta":15590}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/checklist` | analyze JSON like the example |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Solo ayuda de planificación: esto no es asesoramiento legal y no sustituye a un abogado, contador u organismo oficial cualificado. Las reglas, plazos y formularios varían según el lugar y cambian con el tiempo; confirma en fuentes oficiales antes de actuar.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
