# Batch 92 — Actuarial original closure review

Proposed design qualification; not implementation or D4 certification.

## Evidence
Fresh retrieval of rust/crates/common/actuarial/ACTUARIAL-DESIGN.md at a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 123943ac36d3c75931b5ebe23c74d00effa22137; opening 15,000 characters reviewed. Historical consumer observations refer to ec730a4c8d21ddf31b37d5c4dc56fb8381c213f3, not freshly verified.

## Ownership and migration
Actuarial owns life tables, mortality and morbidity assumptions, longevity, decrement and multistate models, life-contingent benefits, insurance loss and reserve mathematics, pension projections and demographic models. Statistics owns generic estimation and sampling; Financial Mathematics owns discounting; Calendar owns temporal conventions; Valuation owns measurement basis; Accounting owns recognition and pension roll-forward policy; Insurance, Pensions and Payroll own administration. Regulatory capital policy belongs to Risk and Compliance. Ledger Core remains unchanged. Historical pension implementations substitute expected return for actual zero and duplicate roll-forward arithmetic; migrate through checked adapters, preserving genuine zero and historical results. No new dependency edges admitted.

## Model and execution contract
Pin population, cohort, table edition, effective and knowledge times, improvement basis, benefit terms, currency, discount curve, model version and numerical tolerance. Validate probabilities in [0,1], nonnegative exposures, transition row sums and compatible time steps; distinguish competing decrements from independent probabilities. Survival is nonincreasing for a closed cohort; terminal age and extrapolation require explicit policy. Expected cash flows preserve signed amounts and use Money with explicit approximation bounds. Distinguish observed zero from missing experience. Reserve and premium estimates are conditional model outputs, not accounting recognition or regulatory approval. Stochastic execution pins generator, seed and partition; protect personal data and require reviewed segmentation. Runtime supplies budgets and cancellation; incomplete results cannot be authoritative. Preserve assumption revisions and reproducible evidence; no silent fallback or invented mortality rates.

## Proposed acceptance vectors (not executed)
| ID | Input | Expected |
|---|---|---|
| AQ-01 | q=0.1 | survival 0.9 |
| AQ-02 | successive q=0.1,0.2 | survival 0.72 |
| AQ-03 | q=1.1 | reject |
| AQ-04 | competing decrement probabilities 0.2,0.3 | remaining probability 0.5 |
| AQ-05 | transition row [0.7,0.4] | reject |
| AQ-06 | benefit 100, death probability 0.1, discount factor 0.8 | expected present value 8 |
| AQ-07 | survival benefit 100, survival 0.9, factor 0.8 | expected present value 72 |
| AQ-08 | actual investment return zero | preserve zero, never substitute expected return |
| AQ-09 | missing mortality edition | unavailable, no invented assumption |
| AQ-10 | revised assumptions published after cutoff | preserve historical replay |
| AQ-11 | identical simulation contract | reproducible declared stream |
| AQ-12 | exhausted budget | typed incomplete result, no authoritative posting |

## Register continuity
All sixteen initial specialist reviews now recorded. Existing OVL, CO, DA and FC registers unchanged; no D4 promotion. Individual bindings, full clause comparison, fresh consumer audits, package allocation and executable qualification remain pending. See specifications/actuarial/LIFE-CONTINGENT-MODELS.md and CONTINGENT-PROJECTION-CONTRACT.md.
