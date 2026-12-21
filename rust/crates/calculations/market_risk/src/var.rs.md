# VaR and stress model

Pinned source: [rust/crates/calculations/market_risk/src/var.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/market_risk/src/var.rs). Git blob `e71e2be975a43f066e804dc3ea93e62505ff11d3`.

**Observed at the pin.** calculate models weighted volatility×.85 and square-root holding days, uses 1.645 and2.326 quantiles and fixed2.063 expected shortfall; stress uses2/3 without horizon scaling.

**Implementation and preservation contract.** Retain explicit approximation and guards; not calibrated capital or exposure assurance.

**Acceptance and floor.** Same exposure at one vs four days doubles modeled VaR but preserves stress; empty portfolio guard.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Separate legacy VaR approximation from qualified diversification

### Ownership

This file owns portfolio risk metric calculation and declaration of model assumptions.

### Does not own

This file does not own position identity resolution, market provenance, risk approval or journal posting.

### Invariants

The legacy 0.85 volatility multiplier is not covariance evidence. A qualified estimate requires resolved held-interest identity and covariance evidence before granting diversification credit.

### Integration

~~~text
position and exposure provider
   ↓
portfolio VaR calculator
   ↓
risk report qualifier
~~~

### Scalability

No semantic position-count limit; apply caller resource budgets and distinguish budget exhaustion from zero exposure.

### Determinism

Key the qualified result to the resolved exposure set, covariance snapshot, horizon and confidence level; retain legacy call semantics separately.

### Resource safety

Stop qualified computation under actual resource exhaustion or incomplete input; neither path changes position or ledger state.

### Errors

Return MissingCovariance or UnresolvedExposureIdentity for missing prerequisites, not a zero-risk result.

### Serialization

Keep the legacy VarResult shape readable. Qualified output records its model and covariance provenance, gross exposure and qualification state.

### Testing

Proposed; NotRun. IR71-11: two positions reference overlapping exposure and no covariance source. Gross exposure remains visible and no diversification credit or duplicate held-interest claim is emitted.

Provenance: pinned owner source, line 91; original design case `rust/crates/platform/books/PROFILE-ACCEPTANCE.md#IR71-11`.
