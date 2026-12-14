# Revision 81 — Group Accounting internal reconciliation

Baseline ba0466dca2a0e33d60f482d6bab25210bc2128e7; source: existing package design inventory and prior Accounting, Ownership, Partnerships, Pensions, Valuation, Actuarial, Financial Mathematics and Currency comparisons. Design-level only. Conditional migration candidate; no deletion or Common change authorised.

| Path | Proposed disposition |
|---|---|
| `group_accounting/Cargo.toml` | Preserve manifest |
| `group_accounting/src/lib.rs` | Compatibility facade |
| `group_accounting/src/business_combination.rs` | Accounting / Valuation |
| `group_accounting/src/buyout.rs` | Equity / Ownership / Valuation |
| `group_accounting/src/combination.rs` | Accounting; compare business_combination |
| `group_accounting/src/consolidation.rs` | Accounting; delegate arithmetic |
| `group_accounting/src/consolidation_views.rs` | Accounting / Reporting |
| `group_accounting/src/divestiture.rs` | Accounting / Equity |
| `group_accounting/src/impairment.rs` | Accounting / Valuation |
| `group_accounting/src/partnership.rs` | Partnerships; compare equity_payroll |
| `group_accounting/src/pension.rs` | Actuarial; compare equity_payroll |
| `group_accounting/src/tests.rs` | Preserve tests |
| `group_accounting/src/acquisition/mod.rs` | Accounting |
| `group_accounting/src/acquisition/goodwill.rs` | Accounting; exact arithmetic |
| `group_accounting/src/acquisition/purchase_price_allocation.rs` | Accounting / Valuation |
| `group_accounting/src/acquisition/non_controlling_interest.rs` | Accounting / Ownership |
| `group_accounting/src/acquisition/contingent_consideration.rs` | Valuation / Accounting |
| `group_accounting/src/elimination/mod.rs` | Accounting |
| `group_accounting/src/elimination/intercompany_balances.rs` | Accounting |
| `group_accounting/src/elimination/intercompany_profit.rs` | Accounting / Costing |
| `group_accounting/src/elimination/dividends.rs` | Accounting |
| `group_accounting/src/ownership_changes/mod.rs` | Accounting / Ownership |
| `group_accounting/src/ownership_changes/step_acquisition.rs` | Accounting / Valuation |
| `group_accounting/src/ownership_changes/loss_of_control.rs` | Accounting / Ownership |
| `group_accounting/src/equity_method/mod.rs` | Accounting |
| `group_accounting/src/equity_method/associates.rs` | Accounting |
| `group_accounting/src/equity_method/joint_ventures.rs` | Accounting |
| `group_accounting/tests/consolidation_vectors.rs` | Preserve tests |
| `group_accounting/tests/elimination_conservation.rs` | Preserve conservation tests |

## Numerical contracts and acceptance vectors
- Goodwill arithmetic: consideration 800 + measured NCI 200 + previously held interest 0 − identifiable net assets 900 = 100. Accounting selects measurement basis and assesses bargain purchases; negative residual is not automatically recognised income.
- NCI proportion: supplied 20% of eligible net assets 900 = 180; not a universal acquisition-date measurement rule. Ownership percentage does not determine control by itself.
- Elimination: reciprocal receivable/payable 100 each yields zero each after matched elimination; unmatched 100 versus 90 must expose difference 10, never silently force balance. Accounting owns matching and elimination entries.
- Unrealised profit: supplied transfer price 120, cost 100, remaining fraction 0.25 yields 5. Tax and recognition separate; preserve inventory cost basis.
- Equity method illustration: opening 100 + supplied share of profit 20 − distributions 5 = 115, before other adjustments. Accounting supplies applicability and treatment.
- Pension roll-forward: 1000 + 80 + 50 + 20 − 60 = 1090. Compare both existing pension modules, delegate actuarial estimation, distinguish obligation from plan assets and recognised liability.
- FX: 100 EUR × supplied 1.10 USD/EUR = 110 USD; missing rate is an error. Accounting selects rate basis and translation treatment; Market Data supplies observation; Financial Mathematics owns conversion.
- Exact allocation: 100 split 3:2 yields 60 and 40; residual policy explicit. No universal two-decimal rounding; preserve exact Money and historical evidence.

## Migration gates
Compare normalized equations, input semantics, rounding, error contracts and consumers for combination/business_combination, partnership across packages, pension across packages, impairment versus IFRS/market_risk and goodwill versus capital_valuation. Do not consolidate unlike measurement bases. Preserve old interfaces and regression vectors until canonical API availability and numerical parity are demonstrated. No ledger access, journals, consolidation perimeter, control decision, reporting or recognition in pure kernels. Missing canonical APIs block migration; no fallback. All 300 findings remain open; relevant OVL-018, OVL-059, OVL-060, OVL-065, OVL-069, OVL-116, OVL-148, OVL-151, OVL-210. Acceptance vectors are design examples, not executed Rust tests.
