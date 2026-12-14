# Revision 89 — Treasury FX internal reconciliation

Baseline design evidence: Treasury Rev34, Risk Rev30, Common Currency, Market Data, Financial Mathematics, Valuation, Statistics, Calendar and Financial Instruments comparisons. Treasury explicitly depends on vimbai_treasury_fx; preserve consumers. Conditional retention only for unique reusable compositions; no source migration authorised.

| Inventory path | Disposition |
|---|---|
| `treasury_fx/Cargo.toml` | Preserve dependencies; verify canonical APIs |
| `treasury_fx/src/lib.rs` | Compatibility facade; no duplicated algorithms |
| `treasury_fx/src/analytics.rs` | Treasury/Analytics; delegate ratios |
| `treasury_fx/src/cash.rs` | Candidate cash-flow composition; exclude restricted cash explicitly |
| `treasury_fx/src/cash_forecast.rs` | Statistics forecasting; Treasury assumptions |
| `treasury_fx/src/credit_derivatives.rs` | Valuation pricing; Risk exposure |
| `treasury_fx/src/derivatives.rs` | Financial Instruments terms; Valuation pricing |
| `treasury_fx/src/exotics.rs` | Valuation exotic pricing |
| `treasury_fx/src/forwards.rs` | Valuation/Financial Mathematics; explicit quote direction |
| `treasury_fx/src/fx_hedging.rs` | Treasury hedge decisions; Risk exposure |
| `treasury_fx/src/fx_rates.rs` | Market Data observations; reject missing rates |
| `treasury_fx/src/fx_translation.rs` | Accounting translation policy; Financial Mathematics arithmetic |
| `treasury_fx/src/hedging_analytics.rs` | Candidate effectiveness composition; supplied method |
| `treasury_fx/src/liquidity.rs` | Candidate liquidity gap composition |
| `treasury_fx/src/multi_currency.rs` | Financial Mathematics conversion |
| `treasury_fx/src/operations.rs` | Treasury operations; no execution |
| `treasury_fx/src/options.rs` | Valuation option pricing |
| `treasury_fx/src/payment_optimization.rs` | Statistics optimisation; no payment execution |
| `treasury_fx/src/tests.rs` | Preserve regression coverage |
| `treasury_fx/src/funding/mod.rs` | Conditional interface |
| `treasury_fx/src/funding/funding_gap.rs` | Candidate funding gap |
| `treasury_fx/src/funding/debt_service.rs` | Financial Mathematics debt service |
| `treasury_fx/src/funding/refinancing.rs` | Treasury/Finance decisions |
| `treasury_fx/src/liquidity/maturity_ladder.rs` | Candidate maturity buckets; Calendar boundaries |
| `treasury_fx/src/liquidity/cash_buffer.rs` | Treasury buffer policy; arithmetic only |
| `treasury_fx/src/liquidity/liquidity_stress.rs` | Risk scenarios; Treasury policy |
| `treasury_fx/src/interest_rate/mod.rs` | Compatibility interface |
| `treasury_fx/src/interest_rate/duration.rs` | Financial Mathematics/Valuation duration |
| `treasury_fx/src/interest_rate/convexity.rs` | Valuation convexity |
| `treasury_fx/src/interest_rate/repricing_gap.rs` | Candidate repricing gap |
| `treasury_fx/src/hedging/mod.rs` | Conditional interface |
| `treasury_fx/src/hedging/hedge_ratio.rs` | Financial Mathematics/Statistics ratio |
| `treasury_fx/src/hedging/effectiveness.rs` | Candidate effectiveness; explicit aligned observations |
| `treasury_fx/src/hedging/residual_exposure.rs` | Candidate residual exposure; signed positions |
| `treasury_fx/tests/dated_fx_vectors.rs` | Preserve dated FX vectors |
| `treasury_fx/tests/hedge_vectors.rs` | Preserve hedge vectors |
| `treasury_fx/tests/liquidity_vectors.rs` | Preserve liquidity vectors |

## Numerical contracts and acceptance vectors
- FX: EUR 100 × 1.10 USD/EUR = USD 110; reverse quote requires explicit inversion; absent rate errors, never unity except identical currencies. Preserve snapshot, effective time, knowledge time and quote direction.
- Liquidity: unrestricted cash 100 + eligible receipts 40 − obligations 180 = −40; restricted cash excluded; uncertain receipts separate. Funding shortfall magnitude 40. Bucket boundaries supplied via Calendar, no double count.
- Hedge residual: signed exposure +100 and hedge −80 = +20 in compatible units and dates. Hedge effectiveness illustrative offset ratio 80/100 = 80%; zero denominator undefined; no accounting eligibility conclusion.
- Repricing gap: rate-sensitive assets 150 minus liabilities 110 = 40 for supplied bucket; do not infer duration or policy.
- Debt service: principal 100 + interest 5 = 105; delegate schedule and interest arithmetic; zero rate valid.
- Preserve exact Money, explicit rounding, typed errors, dimensional compatibility and deterministic replay. Approximate estimates labelled; no silent defaults, I/O, policy, balances, execution or posting.

## Migration gates
Compare equations, units, error contracts, precision and consumers against canonical APIs and market_risk, capital_valuation, ifrs and ratios_statements. Missing API blocks migration; no local fallback or Common changes. Preserve all public interfaces until parity and consumer migration demonstrated. OVL-048,050,058,065,066,069,116,151,210 remain open. Vectors are specifications, not executed Rust tests.
