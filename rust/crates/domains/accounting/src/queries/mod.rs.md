# Ownership

This file owns the `queries/mod` Accounting contract for the authorized report or insight consumer. Planned source: `rust/crates/domains/accounting/src/queries/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1499; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Expose qualified Accounting views, never performing side effects as part of reads.

Group qualification: Do not present inferred or partial observations as verified totals.

Reconciliation rule: Accounting query composition retains requested period, actual source cut and coverage as independent result metadata. Direct child contracts: `account_search.rs`, `accounting_filters.rs`, `drill_down.rs`, `historical_activity.rs`, `pagination.rs`, `transaction_search.rs`.

# Integration

```text
qualified accounting evidence at a stable cut
   ↓
rust/crates/domains/accounting/src/queries/mod.rs
   ↓
authorized report or insight consumer
```

Logical roles: ActualCoverage, Scope, CurrencyBasis, QueryCut. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `queries` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry ActualCoverage, Scope, CurrencyBasis, QueryCut with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

Historical named case `ACC102-13` (NotRun), exact verified owner master line 2147; [owner master](../../ACCOUNTING-DESIGN.md).

File-specific proposed acceptance (NotRun): Request C2 receives observed C1; query result reports C1 and mismatch C2, no fabricated complete current view.

[ACC102-13 acceptance](../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

## As built, 2027-01-02

Built in `queries.rs`. Tested by `a_different_cut_is_reported_as_a_mismatch`.
