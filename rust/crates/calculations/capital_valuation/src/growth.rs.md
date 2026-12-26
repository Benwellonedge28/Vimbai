# Market value added and growth estimates

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `mva-service-calculate` and `sustainable-growth-calculate`.

| Rule | Where it is tested |
| --- | --- |
| What the market pays above the capital | `what_the_market_pays_above_the_capital` |
| Without capital there is no signal | `without_capital_there_is_no_signal` |
| Return, retention and growth (B103-24-A) | `how_fast_a_company_can_grow` |
| A loss keeps no part; no equity has no growth (B103-24-B) | `a_loss_keeps_no_part_and_no_equity_has_no_growth` |

Pinned source: [rust/crates/calculations/capital_valuation/src/growth.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/growth.rs). Git blob `2303bfff6a59743189502d9bd80529e38bede753`.

**Observed at the pin.** market_value_added and sustainable_growth expose separate f64 models with safe_div zero-denominator fallback and different rounding helpers.

**Implementation and preservation contract.** Preserve legacy zero-vs-unavailable compatibility; not measured valuation, forecast guarantee or an investment recommendation.

**Acceptance and floor.** Zero denominator returns exact legacy zero rather than infinity/NaN; change only growth drivers and pin response labels.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Separate undefined ratios and target advice

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `2303bfff6a59743189502d9bd80529e38bede753`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns growth metrics, Finance supplies assumptions.

**Typed input and preconditions:** Exact net income, same-currency equity and dividends, formula revision and scenario.

**Required result:** When income and equity are positive, qualifying ROE is income/equity and retention is (income−dividends)/income. Growth targets are separate inputs, not outcomes.

**Failure/no-effect boundary:** Nonpositive qualified ratio bases return outside supported domain; buy/sell labels are legacy and do not authorize actions.

**Acceptance cases (NotRun):**

- B103-24-A: Income 16 on equity 100 with dividends 4.8 gives exact ROE .16 and retention .70.
- B103-24-B: Equity zero yields undefined ROE; do not label as measured 0% or approve a trade.


## Growth compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of growth. The pinned source anchor is `rust/crates/calculations/capital_valuation/src/growth.rs`, line 12. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. market_value_added and sustainable_growth expose separate f64 models with safe_div zero-denominator fallback and different rounding helpers. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Growth compatibility and qualified results
   ↓
Scoped growth compatibility harness and independently qualified result reader
~~~

### Scalability

No semantic limit is imposed on valid inputs. Process exact values according to an explicit work budget; surface incomplete scope without hiding rows.

### Determinism

Use versioned input, exact units, deterministic ordering and an explicit legacy-versus-qualified policy. Use the caller-supplied cutoff and preserve exact decimals.

### Resource safety

Use safe Rust and bounded memory. Run only synthetic compatibility fixtures; do not dispatch external orders or modify independently owned records.

### Errors

Keep absent basis, unsupported unit, qualified exact zero and source unavailability distinct; retain the original compatibility outcome.

### Serialization

Keep the existing supported wire shape; qualify scope, owner provenance and exact units independently from the legacy projection.

### Testing

**Proposed; NotRun.** Pin this synthetic compatibility case: Zero denominator returns exact legacy zero rather than infinity/NaN; change only growth drivers and pin response labels. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
