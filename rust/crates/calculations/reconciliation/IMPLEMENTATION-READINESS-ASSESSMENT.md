# Revision 107 — Implementation readiness and release gates

Design consolidation stage 9: assessment complete; implementation readiness NOT established. Baseline inherited from Rev106. No fresh repository audit or Rust execution. All 300 findings remain open; 397 migration records remain blocked. Common, Domains and Ledger Core are unchanged. This assessment authorises no deletion or implementation.

## Evidence gates (fail closed)

| Gate | Required evidence | State |
|---|---|---|
| G1 | Pinned source commit, workspace manifests, actual files, exported symbols and all consumers | Unverified |
| G2 | Canonical Common signatures, exact types, feature graph including build/target/optional dependencies; no reverse dependencies | Unverified |
| G3 | Independent Rust vectors, property tests, overflow, missing vs zero, rounding and resource exhaustion | Unverified |
| G4 | Legacy differential tests; explicitly approved corrections rather than preserving known defects | Unverified |
| G5 | Consumer compilation, supported target/feature builds, offline operation and deterministic replay | Unverified |
| G6 | Performance evidence under caller budgets, bounded memory where applicable, no silent truncation | Unverified |
| G7 | Rollback rehearsal, historical version reproducibility, approved retirement and finding-specific evidence | Unverified |

## Package admission

| Package | Prerequisite | Stop condition |
|---|---|---|
| variance | Common exact Money, quantities, allocation; explicit interaction conventions | Any nonconserving bridge or implicit favourable classification |
| cost_accounting | Common allocation and units; Variance if needed; settle/JobSettlement compatibility | Unreconciled WIP or competing inventory engine |
| market_risk | Statistics quantile/tail APIs, supplied Risk model inputs, Financial Mathematics discounting | Unspecified tail convention, fabricated probability or silent approximation |
| treasury_fx | Calendar, exact Money, supplied Banking/Market Data observations, Financial Mathematics | Missing rate fallback, repeated funding capacity or inconsistent bucket scope |
| tax | Exact arithmetic and supplied Taxation parameters | Embedded statutory eligibility, ambiguous band coverage or cyclic tax bases |

Eleven transitional packages remain protected. Each symbol requires a verified destination and consumer migration before retirement. Unresolved capabilities in the master consolidation remain admission blockers, not discarded features.

## Operation-specific readiness register

Original numerical contracts reproduced below for traceability. Every operation is BLOCKED pending G1–G7 as applicable. For each, test the stated vector independently, reject invalid preconditions, verify boundary/overflow behavior, deterministic replay and legacy parity or approved correction. No Rust signatures are inferred.

| Operation | Formula / delegation | Preconditions | Acceptance vector |
|---|---|---|---|
| `equivalent_units` | completed + closing WIP × completion, per element; FIFO separates opening work remaining | nonnegative quantities; fractions 0..1; reconcile physical flow | 800+200×0.5=900; reject inconsistent flow |
| `activity_allocation` | allocate each pool by driver share using Common allocation | nonnegative weights; nonzero total for nonzero pool; stable residual order | 120 at 2:1 = 80,40 |
| `job_settlement` | sum supplied signed cost components; reconcile supplied control total | same currency; explicit credits; no posting; preserve settle/JobSettlement | 60+40=100 |
| `joint_cost_allocation` | joint pool × supplied weight / total weight | explicit method and residual policy; no inferred sales values | 100 at 3:2 = 60,40 |
| `overhead_absorption` | pool / capacity; rate × actual activity | compatible units; capacity positive; explicit rounding stage | 1200/300=4; 20 hours=80 |
| `material_decomposition` | AQ(AP−SP), SP(AQ−SQ); sum equals AQ×AP−SQ×SP | aligned units and currency; explicit actual-minus-standard convention | 12×(5−4)=12; 4×(12−10)=8; total 20 |
| `labour_decomposition` | AH(AR−SR), SR(AH−SH) | aligned hours and rates; same sign convention | 12×3=36; 12×2=24; total 60 |
| `overhead_decomposition` | actual−budget; budget−absorbed; total actual−absorbed | same scope; budget basis explicit | 110−100=10; 100−80=20; total 30 |
| `sales_decomposition` | Q0×ΔP + P0×ΔQ + ΔP×ΔQ | explicit interaction convention; no favourable classification | P0=5,Q0=10,P1=6,Q1=12: 10+10+2=22 |
| `mix_yield_decomposition` | actual mix vs standard mix at actual total; then actual total vs standard allowed total | compatible units or supplied conversion; standard shares sum to one | standard mix 50:50, rates 2,4; actual 60,40 vs allowed 45,45: mix −20; yield 30; total 10 |
| `loss_tail_composition` | delegate weighted quantile and tail integration; fractional boundary mass | confidence strictly between 0 and 1; finite losses; positive total weight; explicit convention | 0,10,20,30,40 equally weighted at 80% nearest rank: VaR 30, ES 40 |
| `credit_loss_composition` | sum scenario weight × exposure × PD × LGD with supplied discount factors | probabilities 0..1; scenario weights sum to one; explicit horizon and currency | 100000×.05×.4=2000 under unit discount |
| `risk_weighted_exposure` | sum exposure × supplied risk weight | nonnegative exposure and weight; weights may exceed one; no compliance decision | 100×.5+200×1=250 |
| `liquidity_gap` | opening available cash + cumulative signed dated flows | explicit bucket boundaries and restricted cash exclusion; no double counting opening cash | 100+40−180=−40 |
| `funding_gap` | max(0, −gap − eligible available funding) | nonnegative supplied funding; no duplicate facility use across buckets | gap −40, funding 15 =>25 |
| `hedge_residual` | sum aligned signed exposure and hedge | same currency, horizon and risk factor; hedge sign explicit | 100+(−80)=20 |
| `hedge_effectiveness` | supplied method; offset example −hedge change / exposure change | aligned observations; nonzero denominator; no eligibility decision | 100 and −80 => .8 |
| `repricing_gap` | sum assets minus liabilities per supplied repricing bucket | explicit repricing date not maturity proxy; consistent currency | 150−110=40 |
| `progressive_bands` | sum taxable amount within each supplied interval × rate | ordered nonoverlapping bands; coverage explicit; no assumed rates | 250 with 0..100 at 0%,100..200 at 10%, remainder 20% =>20 |
| `inclusive_tax` | base=gross/(1+rate); tax=gross−base | nonzero divisor; explicit allowed rate domain and rounding residual | 115 at .15 =>100+15 |
| `compound_tax` | ordered tax components on supplied dependency bases; gross=base+sum tax | acyclic dependency graph; explicit additive vs compound; no implicit exemptions | 100 at 10% then 5% on 110 =>115.50 |

Additional targeted gates: FIFO separates opening work; allocation residual recipient is explicit; variance bridges conserve exact totals; tail quantile fractional mass is tested; credit cash-shortfall and exposure models are separate; funding capacity cannot be reused; repricing is not maturity; tax dependencies are acyclic. Approximate results require method and tolerance metadata. Exact Money must not silently pass through binary floating point.

## Individual target file readiness

All paths below are proposed, not verified existing files. For each path require source mapping (or new-file justification), ownership review, compilation and applicable tests. No empty placeholder counts as implementation.

- `cost_accounting/Cargo.toml` — BLOCKED pending evidence.
- `cost_accounting/src/lib.rs` — BLOCKED pending evidence.
- `cost_accounting/src/error.rs` — BLOCKED pending evidence.
- `cost_accounting/src/types.rs` — BLOCKED pending evidence.
- `cost_accounting/tests/vectors.rs` — BLOCKED pending evidence.
- `cost_accounting/tests/properties.rs` — BLOCKED pending evidence.
- `cost_accounting/tests/compatibility.rs` — BLOCKED pending evidence.
- `cost_accounting/src/process/mod.rs` — BLOCKED pending evidence.
- `cost_accounting/src/process/equivalent_units.rs` — BLOCKED pending evidence.
- `cost_accounting/src/process/weighted_average.rs` — BLOCKED pending evidence.
- `cost_accounting/src/process/fifo.rs` — BLOCKED pending evidence.
- `cost_accounting/src/allocation/mod.rs` — BLOCKED pending evidence.
- `cost_accounting/src/allocation/activity_allocation.rs` — BLOCKED pending evidence.
- `cost_accounting/src/allocation/joint_cost_allocation.rs` — BLOCKED pending evidence.
- `cost_accounting/src/settlement/mod.rs` — BLOCKED pending evidence.
- `cost_accounting/src/settlement/job_settlement.rs` — BLOCKED pending evidence.
- `cost_accounting/src/capacity/mod.rs` — BLOCKED pending evidence.
- `cost_accounting/src/capacity/overhead_absorption.rs` — BLOCKED pending evidence.
- `cost_accounting/src/compat/mod.rs` — BLOCKED pending evidence.
- `variance/Cargo.toml` — BLOCKED pending evidence.
- `variance/src/lib.rs` — BLOCKED pending evidence.
- `variance/src/error.rs` — BLOCKED pending evidence.
- `variance/src/types.rs` — BLOCKED pending evidence.
- `variance/tests/vectors.rs` — BLOCKED pending evidence.
- `variance/tests/properties.rs` — BLOCKED pending evidence.
- `variance/tests/compatibility.rs` — BLOCKED pending evidence.
- `variance/src/production/mod.rs` — BLOCKED pending evidence.
- `variance/src/production/material_decomposition.rs` — BLOCKED pending evidence.
- `variance/src/production/labour_decomposition.rs` — BLOCKED pending evidence.
- `variance/src/production/overhead_decomposition.rs` — BLOCKED pending evidence.
- `variance/src/production/mix_yield_decomposition.rs` — BLOCKED pending evidence.
- `variance/src/commercial/mod.rs` — BLOCKED pending evidence.
- `variance/src/commercial/sales_decomposition.rs` — BLOCKED pending evidence.
- `variance/src/attribution/mod.rs` — BLOCKED pending evidence.
- `variance/src/attribution/interaction_effect.rs` — BLOCKED pending evidence.
- `variance/src/attribution/conservation.rs` — BLOCKED pending evidence.
- `variance/src/compat/mod.rs` — BLOCKED pending evidence.
- `market_risk/Cargo.toml` — BLOCKED pending evidence.
- `market_risk/src/lib.rs` — BLOCKED pending evidence.
- `market_risk/src/error.rs` — BLOCKED pending evidence.
- `market_risk/src/types.rs` — BLOCKED pending evidence.
- `market_risk/tests/vectors.rs` — BLOCKED pending evidence.
- `market_risk/tests/properties.rs` — BLOCKED pending evidence.
- `market_risk/tests/compatibility.rs` — BLOCKED pending evidence.
- `market_risk/src/market/mod.rs` — BLOCKED pending evidence.
- `market_risk/src/market/loss_tail_composition.rs` — BLOCKED pending evidence.
- `market_risk/src/credit/mod.rs` — BLOCKED pending evidence.
- `market_risk/src/credit/credit_loss_composition.rs` — BLOCKED pending evidence.
- `market_risk/src/capital/mod.rs` — BLOCKED pending evidence.
- `market_risk/src/capital/risk_weighted_exposure.rs` — BLOCKED pending evidence.
- `market_risk/src/compat/mod.rs` — BLOCKED pending evidence.
- `treasury_fx/Cargo.toml` — BLOCKED pending evidence.
- `treasury_fx/src/lib.rs` — BLOCKED pending evidence.
- `treasury_fx/src/error.rs` — BLOCKED pending evidence.
- `treasury_fx/src/types.rs` — BLOCKED pending evidence.
- `treasury_fx/tests/vectors.rs` — BLOCKED pending evidence.
- `treasury_fx/tests/properties.rs` — BLOCKED pending evidence.
- `treasury_fx/tests/compatibility.rs` — BLOCKED pending evidence.
- `treasury_fx/src/liquidity/mod.rs` — BLOCKED pending evidence.
- `treasury_fx/src/liquidity/liquidity_gap.rs` — BLOCKED pending evidence.
- `treasury_fx/src/liquidity/funding_gap.rs` — BLOCKED pending evidence.
- `treasury_fx/src/hedging/mod.rs` — BLOCKED pending evidence.
- `treasury_fx/src/hedging/hedge_residual.rs` — BLOCKED pending evidence.
- `treasury_fx/src/hedging/hedge_effectiveness.rs` — BLOCKED pending evidence.
- `treasury_fx/src/interest_rate/mod.rs` — BLOCKED pending evidence.
- `treasury_fx/src/interest_rate/repricing_gap.rs` — BLOCKED pending evidence.
- `treasury_fx/src/compat/mod.rs` — BLOCKED pending evidence.
- `tax/Cargo.toml` — BLOCKED pending evidence.
- `tax/src/lib.rs` — BLOCKED pending evidence.
- `tax/src/error.rs` — BLOCKED pending evidence.
- `tax/src/types.rs` — BLOCKED pending evidence.
- `tax/tests/vectors.rs` — BLOCKED pending evidence.
- `tax/tests/properties.rs` — BLOCKED pending evidence.
- `tax/tests/compatibility.rs` — BLOCKED pending evidence.
- `tax/src/direct/mod.rs` — BLOCKED pending evidence.
- `tax/src/direct/progressive_bands.rs` — BLOCKED pending evidence.
- `tax/src/indirect/mod.rs` — BLOCKED pending evidence.
- `tax/src/indirect/inclusive_tax.rs` — BLOCKED pending evidence.
- `tax/src/indirect/compound_tax.rs` — BLOCKED pending evidence.
- `tax/src/compat/mod.rs` — BLOCKED pending evidence.

## Finding closure and migration protocol

For each OVL-001 through OVL-300 record original requirement, authoritative owner, pinned commit, affected symbols, independent test IDs/results, consumer evidence, reviewer and disposition. Indirect findings require proof of boundary compliance, not implementation of another crate's responsibility. For each M-001 through M-397 preserve original path evidence, map each symbol, compare canonical API, verify compatibility and rollback. Unknown mapping blocks retirement. No production dual authority. Rollback restores prior code and dependency graph without rewriting financial history.

## Release decision

Design assessment complete. Implementation admission: BLOCKED until G1 and G2 are evidenced for the affected operation. Release: BLOCKED until all applicable gates pass. No tests executed, no source changes, no findings closed. Design inventory counts are not limits. Any required changes outside Calculations require separate owner approval.


## TRUST design upgrade: implementation handoff

Vimbai Common owns exact value and unit semantics. Calculations remains consumer-independent and pure; no calculation result establishes ledger posting, payment or policy approval.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.
