# Revision 84 — Performance Measures internal reconciliation

Evidence: Revision 83 performance_measures/PERFORMANCE-MEASURES-CALCULATIONS-DESIGN.md existing and candidate inventories; prior Analytics, Costing, Inventory, Transport, Manufacturing, Workflow, Common Financial Mathematics, Statistics, Units and Valuation design comparisons at pinned baseline. Design-level only.

| Path | Provisional disposition |
|---|---|
| `Cargo.toml` | Preserve until migration |
| `src/lib.rs` | Compatibility interface |
| `src/controls.rs` | Audit/Compliance/Analytics policy; no control decisions in mathematics |
| `src/fx.rs` | Financial Mathematics; Treasury FX unique exposure only |
| `src/inventory.rs` | Inventory/Costing/Analytics; generic ratios delegate |
| `src/profit.rs` | Cost Accounting unique composition; generic ratios delegate |
| `src/realizable.rs` | Valuation NRV; Accounting recognition |
| `src/scorecard.rs` | Analytics KPI definitions; Statistics weighting |
| `src/tests.rs` | Preserve regression coverage |
| `src/profitability/mod.rs` | Conditional interface |
| `src/profitability/economic_value_added.rs` | Finance supplies NOPAT, capital and rate; Financial Mathematics arithmetic |
| `src/profitability/residual_income.rs` | Finance supplies income and capital charge |
| `src/profitability/return_on_capital.rs` | Financial Mathematics ratio; Analytics defines basis |
| `src/productivity/mod.rs` | Analytics |
| `src/productivity/labour.rs` | Analytics/HR; explicit hours and output units |
| `src/productivity/capital.rs` | Analytics/Finance |
| `src/productivity/resource_efficiency.rs` | Analytics/Units |
| `src/operational/mod.rs` | Operational domains |
| `src/operational/utilization.rs` | Analytics/domain; explicit capacity basis |
| `src/operational/throughput.rs` | Compare Cost Accounting throughput; Manufacturing owns observations |
| `src/operational/efficiency.rs` | Analytics/domain; explicit benchmark |
| `tests/measure_vectors.rs` | Preserve vectors |
| `tests/dimensional_consistency.rs` | Preserve dimension checks |

## Acceptance vectors (specifications, not executed Rust tests)

| Model | Inputs | Expected |
|---|---|---|
| Gross margin | revenue 100, cost 60 | 40% |
| Markup | revenue 100, cost 60 | 2/3 |
| Inventory turnover | period cost of sales 600, supplied average inventory 150 | 4 turns per period |
| EVA | NOPAT 120, capital 1000, rate 0.08 | 40 |
| Residual income | income 90, capital 500, rate 0.10 | 40 |
| Labour productivity | 120 units, 30 hours | 4 units/hour |
| Utilisation | 8 operating hours, 10 available hours | 80% |
| Weighted score | 80 and 60, weights 0.6 and 0.4 | 72 |
| NRV | selling price 100, completion 10, selling cost 5 | 85 |
| Zero denominator | any ratio with zero denominator | typed undefined |

## Canonical boundaries and migration

Compare profit/margin with ratios_statements and cost_accounting; throughput with cost_accounting; FX with treasury_fx; inventory turnover with ratios_statements; NRV with Common Valuation; scorecard weighting with Statistics. No second implementation merely because an API is absent. Explicit period, scope, currency, units, numerator/denominator definitions, weighting basis, source snapshot and rounding. Do not mix stocks and flows without an approved basis. Negative denominators require explicit method applicability; missing data is not zero. Preserve exact Money and distinguish dimensionless ratios from quantities and approximations. No KPI thresholds, control verdicts, report construction, recognition, persistence or workflow. No hardcoded population truncation. Keep all public interfaces until dependency and consumer inventory, semantic parity, historical reproducibility and regression evidence pass. No Common or domain edits. No package deletion authorised. Conditional migration candidate; no unique permanent kernel proven. OVL-058, OVL-069, OVL-073, OVL-079, OVL-080, OVL-116, OVL-210 remain open.
