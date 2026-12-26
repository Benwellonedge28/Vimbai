# Valuation measurement models

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

## Measurement contract
Bind measurement purpose, asset or liability identity, method edition, currency, unit, effective and as-known dates, input evidence, assumptions, precision and resource context. Return measurement, basis, uncertainty, limitations and reproducibility references; never a journal entry or regulatory certification. Missing inputs are unresolved, not zero. Historical replay uses pinned evidence, not latest quotes.

## Approaches
Market approach uses qualified comparable observations and explicit adjustments; preserve exclusions. Cost approach uses supplied replacement or reproduction cost and evidenced adjustments, without inventing depreciation policy. Income approach delegates discounting and cash-flow present value to Financial Mathematics; terminal assumptions and extrapolation must be explicit. For qualified cash flows C_i and factors d_i, value is sum(C_i*d_i), with compatible currency or explicit conversion. Option pricing consumes instrument payoff semantics, statistical models and financial mathematics; at expiry a call payoff is max(S-K,0). Before expiry a payoff is not a price.

## Measurement policy and uncertainty
Hierarchy classification uses the applicable standards edition and supplied significance policy; a significant unobservable input cannot be concealed by observable inputs. Recoverable amount under a policy requiring the maximum of value in use and fair value less disposal costs is max of those qualified amounts; this does not decide recognition or impairment posting. Distinguish numerical approximation error, input uncertainty and model uncertainty. Sensitivities bind parameter units, perturbation, method and base result. Quantization delegates to Common; an interval spanning multiple rounding outcomes remains unresolved until sufficient evidence exists.

## Acceptance and failure
Test 100 discounted by 4/5 equals 80, cost 100 minus qualified adjustment 20 equals 80, recoverable max(80,90)=90 under the stated policy, expired option payoff, incompatible currencies, missing rate, stale observation, unsupported method, rounding ambiguity and historical replay after market revisions. Nonconvergence, unavailable evidence and exhausted resources cannot yield a fabricated successful measurement. No floating-point arithmetic, automatic accounting recognition or competing ledger authority.

## Batch 46 refinement
See [MEASUREMENT-REPRODUCIBILITY-CONTRACT](MEASUREMENT-REPRODUCIBILITY-CONTRACT.md) for the proposed interface and qualification obligations.


## Batch 109 — Market Data and Valuation

Design-only. Pinned repository commit a8b5ac33941a5a008718c45c6771f0d78de503d3; complete common/src/fx.rs blob dfbb3fe43bbfae3bdb6e67eb42d1edc1b658b18 freshly inspected. Rate fields from/to/rate/day/source lack recorded time and immutable revision identity. Constructor normalizes strings but does not validate rates. dated checks syntax only. in_force chooses max effective day, ties depend on order; latest has no freshness policy. gap fixes 5% and two decimals, checks zero not negative. Rates::for_item embeds accounting policy. Translated::balances subtracts its own computed residual, so cannot independently validate completeness. Preserve exact Money arithmetic and signed differences. Historical-cost versus fair-value translation policy belongs to Accounting; no universal official-rate rule.


See `common/rust/crates/common/assurance/MARKET-VALUATION-INTERFACE-CLOSURE.md` for individual dispositions and 948 reference checks. No status promotion.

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
