# Revision 90 — Variance internal reconciliation

Evidence: Revision 89 variance design existing and candidate inventories; previously reconciled Costing, Budgeting, Analytics, Manufacturing and Sales designs; Common Financial Mathematics, Statistics, Units and Money boundaries. Cost Accounting labour_variance.rs, material_variance.rs and overhead_variance.rs are competing candidates, not authorised parallel implementations. Budgeting owns baseline selection, Costing owns standards and cost objects, Analytics owns interpretation. Common owns generic arithmetic, statistical decomposition where equivalent, currency conversion and interest. No changes to these owners are authorised.

| Inventory path | Provisional disposition |
|---|---|
| `variance/Cargo.toml` | Preserve dependency contract; verify canonical API and consumers before migration |
| `variance/src/lib.rs` | Compatibility facade; verify canonical API and consumers before migration |
| `variance/src/generic.rs` | Common arithmetic; specialist decomposition only; verify canonical API and consumers before migration |
| `variance/src/labour.rs` | Consolidate Cost Accounting labour variance; verify canonical API and consumers before migration |
| `variance/src/sales.rs` | Sales price/volume/mix composition; verify canonical API and consumers before migration |
| `variance/src/materials/mod.rs` | Conditional interface; verify canonical API and consumers before migration |
| `variance/src/materials/price.rs` | Material price attribution; verify canonical API and consumers before migration |
| `variance/src/materials/usage.rs` | Material usage attribution; verify canonical API and consumers before migration |
| `variance/src/materials/mix.rs` | Material mix attribution; verify canonical API and consumers before migration |
| `variance/src/materials/yield.rs` | Material yield attribution; verify canonical API and consumers before migration |
| `variance/src/overhead/mod.rs` | Conditional interface; verify canonical API and consumers before migration |
| `variance/src/overhead/expenditure.rs` | Overhead expenditure attribution; verify canonical API and consumers before migration |
| `variance/src/overhead/efficiency.rs` | Overhead efficiency attribution; verify canonical API and consumers before migration |
| `variance/src/overhead/capacity.rs` | Capacity attribution; verify canonical API and consumers before migration |
| `variance/src/overhead/volume.rs` | Volume attribution; verify canonical API and consumers before migration |
| `variance/src/financial/mod.rs` | Conditional interface; verify canonical API and consumers before migration |
| `variance/src/financial/exchange_rate.rs` | Delegate FX; retain unique attribution; verify canonical API and consumers before migration |
| `variance/src/financial/interest_rate.rs` | Delegate interest; retain unique attribution; verify canonical API and consumers before migration |
| `variance/src/financial/budget_variance.rs` | Budgeting baseline; delegate generic difference; verify canonical API and consumers before migration |
| `variance/src/decomposition/mod.rs` | Conditional interface; verify canonical API and consumers before migration |
| `variance/src/decomposition/price_volume_mix.rs` | Price-volume-mix attribution; verify canonical API and consumers before migration |
| `variance/src/decomposition/interaction_effect.rs` | Explicit interaction attribution; verify canonical API and consumers before migration |
| `variance/src/decomposition/reconciliation.rs` | Conservation check; delegate summation; verify canonical API and consumers before migration |
| `variance/tests/variance_vectors.rs` | Regression vectors; verify canonical API and consumers before migration |
| `variance/tests/decomposition_conservation.rs` | Conservation vectors; verify canonical API and consumers before migration |
| `variance/tests/cross_package_consistency.rs` | Cross-package equivalence; verify canonical API and consumers before migration |

## Numerical contract and acceptance vectors
Use actual-minus-standard cost sign convention explicitly; sales revenue attribution uses actual-minus-baseline. Favourability is external. Actual quantity AQ=12, standard allowed SQ=10, actual price AP=5, standard SP=4: price AQ*(AP-SP)=12; usage SP*(AQ-SQ)=8; total 20 = 60-40. Labour AH=12, SH=10, AR=15, SR=12: rate 36, efficiency 24, total 60. Sales baseline 10*5=50, actual 12*6=72: price 12, volume 10, total 22. Alternative baseline-weighted price 10, volume 10, interaction 2; never combine conventions. Fixed overhead budget 100, actual 110, absorbed 80: expenditure 10, volume 20, total 30. Mix: actual quantities 60/40, standard mix 50/50 at total 100, standard prices 2/4: mix 10*2-10*4=-20. Yield must use explicitly supplied standard input/output relationship and compatible units; zero baseline ratio undefined, not zero. Missing input typed error. Mixed currency rejected absent explicit canonical conversion; preserve snapshot and quote direction. Exact Money, checked arithmetic, explicit residual rounding and deterministic ordering. No hardcoded limits. No I/O, ledger posting, policy, workflow, or corrective action. Vectors are specifications, not executed Rust tests.

## Migration gates
Compare normalized equations, sign conventions, units, rounding, error semantics, interaction allocation and consumer contracts across Cost Accounting, Budgeting, Analytics and Common. Select one owner per formula; preserve existing interfaces until parity and migration demonstrated. Missing canonical API blocks migration; no fallback. Candidate paths are inventory only. OVL-058,063,064,069,073,116,210 remain open. All 16 packages now have design-level internal reviews; final cross-package consolidation and 300-finding semantic verification remain pending. No source deletion or repository edits authorised.
