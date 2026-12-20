# Audit-side advisory calculations

Pinned source: [rust/crates/calculations/advisory/src/audit.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/advisory/src/audit.rs). Git blob `8364e0472195716af85d98aa84aa1b0e763818f7`.

**Observed at the pin.** Transfer pricing computes range bound minus actual and absolute total; analytical procedures preserve legacy expense ratio label and rounding boundary; controls returns advisory findings.

**Implementation and preservation contract.** Keep labels/signs/thresholds without claiming statutory approval, audit assurance or posted adjustment.

**Acceptance and floor.** Actual120 against80–100 gives signed−20 absolute20; test near-threshold variance and material-weakness label.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Reconciled implementation contract: Audit calculation evidence contract

### Ownership

This file owns file-scoped calculation evidence at fn analyze_transfer_pricing only.

### Does not own

This file does not own authority over approved treatment, posting, settlement, verification of source facts, or live action.

### Invariants

Label method and version, effective date and exact source revisions; analytical outliers create review candidates, not findings or official determinations. Source observation: The public functions analyze transfer pricing, analytical procedures and control evaluations separately. The calculation returns evidence, not a journal, payment or approval.

### Integration

~~~text
Typed financial inputs with named scope, units and method revision
   ↓
Audit calculation evidence contract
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

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts. Protected representation: Return scenario provenance, method and explicit unavailable comparison; do not serialize sensitive subject data into summaries. Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

### Testing

**Proposed; NotRun.** ASX12 (NotRun). Shared acceptance source: Audit notes a USD 20 difference; correction is scheduled but ledger commit is absent Expected: Difference remains USD 20 uncorrected; only original scoped durable posting evidence changes status. At fn analyze_transfer_pricing verify the file-specific rule and preserve the prior result when its inputs are unqualified.
