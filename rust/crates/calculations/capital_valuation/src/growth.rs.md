# Market value added and growth estimates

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
