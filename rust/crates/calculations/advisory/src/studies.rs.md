# Project and disclosure studies

Pinned source: [rust/crates/calculations/advisory/src/studies.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/advisory/src/studies.rs). Git blob `5821f72150445daa70784d4ab2c2343f8e651837`.

**Observed at the pin.** Profitability index ranks discounted flows; equity options only under selected dilutive test; related party significance above one million; event disclosure identifies litigation updates; household ratings use 20/10/0 percent.

**Implementation and preservation contract.** Keep endpoint-specific text/JSON behavior. Outputs are no automatic project selection or verified disclosure completeness.

**Acceptance and floor.** No eligible project sentence, cash-settled option nondilutive, exactly one million not significant, household around each boundary.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Reconciled implementation contract: Studies calculation evidence contract

### Ownership

This file owns file-scoped calculation evidence at fn analyze_profitability_index only.

### Does not own

This file does not own authority over approved treatment, posting, settlement, verification of source facts, or live action.

### Invariants

Protected results preserve condition evidence, applicable threshold authority, version and withheld scope; no recognition or case closure from compatibility metric. Source observation: Related-party significance has a fixed threshold and option model omits vesting factor in its response. The calculation returns evidence, not a journal, payment or approval.

### Integration

~~~text
Typed financial inputs with named scope, units and method revision
   ↓
Studies calculation evidence contract
   ↓
Owning reader evaluating the result at its declared cut
~~~

### Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

### Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

### Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

### Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

### Serialization

Versioned scoped IDs, exact decimal quantities/Money and units, immutable calculation or observation cuts, typed result status and evidence references; legacy encoding remains distinct. Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

### Testing

**Proposed; NotRun.** IV06 (NotRun). Shared acceptance source: USD100 at t0, USD110 in year one at decimal 0.10 on annual basis Expected: Exact fixture NPV USD0 and indifferent recommendation; cannot authorize a purchase.. At fn analyze_profitability_index verify the file-specific rule and preserve the prior result when its inputs are unqualified.
