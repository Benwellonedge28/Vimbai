# Ownership

This file owns the `reporting/mod` Accounting contract for the authorized report composition. Planned source: `rust/crates/domains/accounting/src/reporting/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 755; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Own Accounting interpretation and snapshot inputs, not report rendering, publication or delivery.

Group qualification: Insufficient inputs never produce verified published totals.

Reconciliation rule: Report facade retains generation, evidence coverage and observed publication outcome as separate facts. Direct child contracts: `comparatives.rs`, `completeness.rs`, `drill_down.rs`, `presentation_currency.rs`, `provenance.rs`, `request.rs`, `scope.rs`, `snapshot.rs`.

# Integration

```text
qualified ledger facts and versioned policy
   ↓
rust/crates/domains/accounting/src/reporting/mod.rs
   ↓
authorized report composition
```

Logical roles: ReportEdition, ComponentRefs, CurrentCut, ObservedCoverage. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `reporting` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry ReportEdition, ComponentRefs, CurrentCut, ObservedCoverage with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

Historical named case `ACC103-10` (NotRun), exact verified owner master line 2119; [owner master](../../ACCOUNTING-DESIGN.md).

File-specific proposed acceptance (NotRun): A generated report R exists without publication evidence; display generated R and publication unknown.

[ACC103-10 acceptance](../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

## As built, 2027-01-02

Built in `reporting.rs`. Tested by `an_unknown_part_makes_the_total_incomplete`.
