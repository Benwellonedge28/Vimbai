# Revision 82 — IFRS internal reconciliation

Evidence: Revision 81 IFRS package design inventories and prior Common Financial Mathematics, Valuation, Actuarial, Standards and Accounting design comparisons, pinned repository baseline ba0466dca2a0e33d60f482d6bab25210bc2128e7. Design-level dispositions only. Common Standards assigns existing IFRS algorithms as historical ownership evidence; reconcile rather than delete. Accounting selects framework and recognition, Regulatory supplies applicable rules. No independent standards engine. Conditional migration candidate; no permanent residual certified.

| Path | Provisional disposition |
|---|---|
| `ifrs/Cargo.toml` | Preserve manifest |
| `ifrs/src/lib.rs` | Compatibility facade |
| `ifrs/src/instruments.rs` | Financial Instruments / Valuation / Accounting |
| `ifrs/src/interim.rs` | Accounting / Reporting |
| `ifrs/src/lease_accounting.rs` | Accounting; delegate PV |
| `ifrs/src/lease_management.rs` | Contracts / Accounting |
| `ifrs/src/provisions.rs` | Accounting / Valuation |
| `ifrs/src/revenue.rs` | Accounting; delegate allocation |
| `ifrs/src/segments.rs` | Accounting / Reporting |
| `ifrs/src/share_based.rs` | Accounting / Valuation |
| `ifrs/src/financial_instruments/mod.rs` | Compatibility or relocation |
| `ifrs/src/financial_instruments/amortized_cost.rs` | Financial Mathematics / Accounting |
| `ifrs/src/financial_instruments/effective_interest.rs` | Financial Mathematics |
| `ifrs/src/financial_instruments/expected_credit_loss.rs` | Risk / Valuation |
| `ifrs/src/financial_instruments/modification.rs` | Contracts / Accounting / Valuation |
| `ifrs/src/leases/mod.rs` | Compatibility or relocation |
| `ifrs/src/leases/present_value.rs` | Financial Mathematics |
| `ifrs/src/leases/remeasurement.rs` | Accounting / Valuation |
| `ifrs/src/leases/modifications.rs` | Contracts / Accounting |
| `ifrs/src/revenue_measurement/mod.rs` | Accounting |
| `ifrs/src/revenue_measurement/transaction_price.rs` | Accounting |
| `ifrs/src/revenue_measurement/variable_consideration.rs` | Accounting / Financial Mathematics |
| `ifrs/src/revenue_measurement/allocation.rs` | Financial Mathematics |
| `ifrs/src/insurance_measurement/mod.rs` | Accounting / Actuarial |
| `ifrs/src/insurance_measurement/fulfilment_cash_flows.rs` | Actuarial / Valuation |
| `ifrs/src/insurance_measurement/contractual_service_margin.rs` | Accounting; specialist composition candidate |
| `ifrs/src/insurance_measurement/risk_adjustment.rs` | Actuarial / Valuation |
| `ifrs/src/measurement/mod.rs` | Compatibility or relocation |
| `ifrs/src/measurement/recoverable_amount.rs` | Valuation / Accounting |
| `ifrs/src/measurement/hyperinflation.rs` | Financial Mathematics / Accounting |
| `ifrs/src/measurement/decommissioning.rs` | Valuation / Financial Mathematics |
| `ifrs/tests/measurement_vectors.rs` | Preserve numerical regression tests |
| `ifrs/tests/standards_versioning.rs` | Preserve framework compatibility tests |

## Numerical contracts and acceptance vectors

- Lease PV: 110 due in one year at 10% = 100. Zero rate valid; irregular dates use Calendar and Financial Mathematics. Lease modifications require supplied revised cash flows and rate; no automatic classification.
- Amortised cost: opening 1000 + effective interest 50 - cash 40 = 1010, excluding other movements. Preserve effective-rate precision; distinguish fees and cash flows; Accounting supplies measurement basis.
- Simplified ECL: 100000 × 0.05 × 0.4 = 2000 before discounting. Not a complete IFRS 9 model; Risk supplies scenario probabilities, exposures and loss assumptions; reconcile market_risk and Valuation. No duplicate model.
- Revenue allocation: transaction price 90, standalone prices 60 and 40 gives 54 and 36. Exact residual conservation; Accounting supplies allocation exceptions and eligible obligations. Zero total weights invalid.
- Recoverable amount: supplied value in use 80 and fair value less disposal costs 90 gives 90; carrying amount 100 implies illustrative shortfall 10. Accounting determines applicability and recognition; no independent valuation model.
- Provision PV: 121 in two years at 10% = 100. Uncertainty and timing explicit; no recognition decision.
- Inflation restatement: 100 × 150/120 = 125. Index vintage and dates supplied; zero base invalid. No automatic framework applicability.
- Insurance: supplied fulfilment cash flows and risk adjustment must not be counted twice; CSM roll-forward depends on supplied measurement model and movements, not a universal formula. Delegate actuarial models; no independent IFRS 17 engine.
- Interim and segments: supplied periods and classifications only; no closing requirement, no report generation or recognition. Share-based valuation delegates to Valuation; vesting policy Accounting.

## Migration gates
Compare normalized formulas, units, rounding, errors, versions and consumer contracts with canonical APIs and group_accounting, equity_payroll, market_risk, treasury_fx and reporting. Preserve existing interfaces until feature and numerical parity, including historical corrections, zero/missing distinctions and exact Money. Missing canonical API blocks migration; no fallback or Common changes. No source deletion, no executed Rust tests. OVL-048, 058, 069, 070, 071, 072, 077, 116, 149, 150, 151, 152, 153, 210 remain open.
