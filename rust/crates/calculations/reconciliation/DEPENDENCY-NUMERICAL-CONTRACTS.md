# Revision 94 — Dependency and numerical contracts

Proposed design contracts only; no verified Rust signatures. Common is unchanged. No dependency on Domains, Ledger Core, platform, persistence or network. Common Money, Financial Mathematics, Statistics, Valuation, Actuarial, Calendar, Units, Currency and immutable Market Data inputs are permitted only through verified pure APIs. Cost Accounting may depend on Variance, never reverse. Reject dependency cycles including feature-enabled paths. No local substitute if canonical API missing.

## Universal contract

Use authoritative exact Money and quantity types; six-decimal wire boundary is not an internal precision ceiling. Explicit rounding mode, scale, stage and residual recipient; checked arithmetic; no implicit currency conversion or missing-to-zero. Typed errors for invalid input, incompatible dimension/currency, missing input, undefined denominator, overflow, nonconvergence, resource exhaustion and unavailable canonical capability (design gate, not fabricated runtime fallback). Approximate estimates include method, tolerance and precision; never silently convert to authoritative money. Inputs include method/version, effective and knowledge time where relevant, immutable observations and explicit conventions. No ambient clock, random state or I/O. Stable ordering and deterministic reduction; caller-supplied resource budget, no arbitrary population limits. On exhaustion return error, not partial success.

## Operation-specific contracts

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

## Verification gates

For every operation: reference vector, invalid input, boundary, overflow, deterministic replay, rounding conservation, permutation invariance where mathematically applicable, differential legacy comparison and consumer compilation. For streaming reductions verify chunking equivalence; quantile methods must disclose approximation and not claim exact streaming equivalence without evidence. No source tests executed. Preserve legacy errors and signatures until migration verified. No findings closed.
