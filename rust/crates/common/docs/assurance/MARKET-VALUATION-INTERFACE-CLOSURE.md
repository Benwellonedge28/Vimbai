# Batch 109 — Market Data and Valuation interface closure

Design-only. Pinned repository commit a8b5ac33941a5a008718c45c6771f0d78de503d3; complete common/src/fx.rs blob dfbb3fe43bbfae3bdb6e67eb42d1edc1b658b18 freshly inspected. Rate fields from/to/rate/day/source lack recorded time and immutable revision identity. Constructor normalizes strings but does not validate rates. dated checks syntax only. in_force chooses max effective day, ties depend on order; latest has no freshness policy. gap fixes 5% and two decimals, checks zero not negative. Rates::for_item embeds accounting policy. Translated::balances subtracts its own computed residual, so cannot independently validate completeness. Preserve exact Money arithmetic and signed differences. Historical-cost versus fair-value translation policy belongs to Accounting; no universal official-rate rule.

## Contract dispositions (proposed, not implemented)
| ID | Registered path | Required behavior |
|---|---|---|
| FC-367 | `src/market_data/exchange_rates/authority.rs` | Require explicit source eligibility and authority policy; source labels alone do not prove authority. |
| FC-370 | `src/market_data/observations/identity.rs` | Bind observation identity to immutable content and namespace; changed content under same revision conflicts. |
| FC-372 | `src/market_data/observations/time.rs` | Require valid effective and recorded instants and explicit cutoff. |
| FC-373 | `src/market_data/quality/eligibility.rs` | Return stale, unavailable, invalid or eligible distinctly; never default to parity. |
| FC-376 | `src/market_data/quotes/normalisation.rs` | Normalize quote direction and unit using exact rational arithmetic; reject incompatible denominations. |
| FC-377 | `src/market_data/selection/evidence.rs` | Return selected revision, rejected candidates and policy edition; equal-ranked conflicting values are ambiguous. |
| FC-380 | `src/market_data/series/revisions.rs` | Append revisions; preserve prior observations and replay cutoff. |
| FC-381 | `src/valuation/approaches/cost.rs` | Require evidenced replacement cost and depreciation assumptions; no default zero. |
| FC-382 | `src/valuation/approaches/income.rs` | Use Financial Mathematics discounting and signed cash flows; missing assumptions unavailable. |
| FC-383 | `src/valuation/approaches/market.rs` | Require comparable instrument, unit, market and date evidence. |
| FC-386 | `src/valuation/history/reproduction.rs` | Replay pinned inputs, model and precision editions; missing edition unavailable. |
| FC-387 | `src/valuation/inputs/evidence.rs` | Bind every material input to observation or explicit assumption evidence. |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | Expose input observability and method evidence; Accounting decides applicable hierarchy policy. |
| FC-391 | `src/valuation/measurement/recoverable.rs` | Compute recoverable amount only under supplied measurement policy; missing inputs not zero. |
| FC-393 | `src/valuation/methods/registry.rs` | Version method identity and supported input domains; unknown method rejected. |
| FC-396 | `src/valuation/pricing/options.rs` | Validate option domains; delegate distributions to Statistics; handle expiry and zero volatility explicitly. |
| FC-398 | `src/valuation/results/quantisation.rs` | Use shared quantisation and residual contract; preserve unrounded result. |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | Report sensitivity method, perturbation units, uncertainty and numerical enclosure. |

## Selection and measurement protocol
Validate identity, currency, unit, effective and recorded times, provenance and authority before selection. Pin immutable dataset and policy edition. Apply effective and knowledge cutoffs independently. Rank eligible observations by explicit policy; conflicting equal-ranked observations return ambiguity, not insertion-order preference. Missing offline edition returns unavailable; stale observation may be used only under explicit policy and marked stale. Never overwrite a historical revision. Valuation receives selected evidence and assumptions, returns method edition, unrounded result, uncertainty, residual and provenance; Accounting selects recognition policy; Ledger Core commits only validated instructions. Market Data owns published observations, Financial Mathematics owns constructed curves, Currency owns conversion, Statistics owns estimation. Storage owns durable snapshots, Runtime budgets, Security authority, integrations acquisition. No new dependency edges admitted.

## Reference checks executed
24 permutations of four synthetic observations × six cutoff cases = 144 checks, including unavailable, historical correction and ambiguous ties. Reference ranking is illustrative (effective, recorded, rank), not a universal market policy. 201 signed amounts × four positive rational rates = 804 exact round-trip checks. Total 948 passed. Python Fraction only; no Rust tests or consumer migration. Additional pending vectors: invalid date, stale offline, missing model edition, fair-value versus historical cost, expiry and zero volatility, incompatible units, nonconvergence and exhaustion without partial commitment. Preserve 300 OVL, 20 CO, 36 DA, 487 FC, 573 provisional edges and 187 incomplete prerequisite contracts; no D4 promotion.
