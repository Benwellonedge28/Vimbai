# Audit-side advisory calculations

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `transfer-pricing-analyze`, `analytical-procedures-analyze` and `internal-control-evaluation`.

| Rule | Where it is tested |
| --- | --- |
| A price outside the range is brought to its nearest end, with its sign; the total has no sign | `a_price_outside_the_range_is_brought_to_its_nearest_end` |
| Five ratios are compared with last year. `operating_margin` is what is left after the expenses; the part they take is `operating_expense_ratio` | `this_year_is_compared_with_the_last` |
| A change of more than a fifth is a finding | `a_large_change_is_a_finding` |
| A missing figure is `not_comparable` and lowers the reliance | `a_figure_that_is_missing_cannot_be_as_expected` |
| A material or significant fault makes the whole ineffective; the advice names the controls | `a_material_fault_makes_the_whole_ineffective` |
| Another fault is still a fault | `a_small_fault_is_still_a_fault` |
| A control without a result was not tested, and then nothing is concluded | `a_control_that_was_not_tested_proves_nothing` |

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
