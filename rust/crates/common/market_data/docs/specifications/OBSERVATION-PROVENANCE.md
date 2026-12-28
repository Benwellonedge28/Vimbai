# Market observation provenance

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

## Identity and temporal model
An observation binds provider namespace, source record identity, revision, instrument or commodity identity, quote basis, effective instant, publication instant, receipt instant and original evidence digest. Equal numeric values are not identity equivalence. Corrections append revision lineage; conflicting revisions remain unresolved. As-known queries exclude records published or received after the specified cutoff according to the declared policy. Effective time alone is insufficient.

## Quote semantics
Retain bid and ask separately, currency, quantity basis, settlement convention and original representation. Midpoint is a derived value (bid+ask)/2 only under an explicit policy; it is not an observed trade. Directed FX rates bind numerator and denominator currencies; inversion requires nonzero rate and exact rational or bounded decimal evidence. Negative prices are permitted when the instrument and quote convention allow them. Curve observations are not fitted curves: fitting belongs to Financial Mathematics. Missing values are not zero.

## Eligibility and selection
Caller supplies freshness, source priority, permitted observation kinds, cutoff and tie policy. Return candidate references, exclusions and reasons. Unresolved conflicting equal-priority observations cannot silently become selected. An observation is not an approved accounting exchange rate; Banking and Accounting retain their respective approval and recognition responsibilities. No network is required to evaluate a supplied dataset.

## Portability and acceptance
Portable datasets bind schema edition, record identities, original evidence and manifest digests. Streaming verification must distinguish partial from complete. Test conflicting revisions, late publication, inverted currency pairs, missing quote basis, bid 99 and ask 101, stale observations under supplied policy, truncated datasets and deterministic selection. Resource exhaustion returns incomplete or failed status. No hardcoded market freshness limits or floating-point arithmetic.


## Batch 67 — Reference lifecycle reconciliation

Observation revisions preserve original source and knowledge cutoff; catalogue activation does not overwrite observations.

See `assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` under Common for RD-01–12 and release gates.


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
