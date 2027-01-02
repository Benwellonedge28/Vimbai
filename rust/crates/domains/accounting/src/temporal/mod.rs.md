# Ownership

This file owns the `temporal/mod` Accounting contract for the historical or restated accounting reader. Planned source: `rust/crates/domains/accounting/src/temporal/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 853; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Expose bitemporal accounting interpretation without changing source clocks or ledger history.

Group qualification: Late facts cannot rewrite the as-known edition.

Reconciliation rule: Accounting temporal view retains effective interval and recorded cutoff independently of report generation date. Direct child contracts: `backdated_events.rs`, `economic_time.rs`, `effective_intervals.rs`, `historical_queries.rs`, `knowledge_time.rs`, `late_arrivals.rs`, `posting_time.rs`, `recognition_time.rs`, `reporting_time.rs`, `restatements.rs`, `subsequent_events.rs`.

# Integration

```text
recorded cut, effective facts and approved accounting decision
   ↓
rust/crates/domains/accounting/src/temporal/mod.rs
   ↓
historical or restated accounting reader
```

Logical roles: EffectiveDate, KnowledgeCut, RecognitionDate, RecordingCut. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `temporal` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry EffectiveDate, KnowledgeCut, RecognitionDate, RecordingCut with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

Historical named case `ACC102-08` (NotRun), exact verified owner master line 2137; [owner master](../../ACCOUNTING-DESIGN.md).

File-specific proposed acceptance (NotRun): Fact effective day 2 recorded day 6 appears only in knowledge cut day 6 or later; earlier view unchanged.

[ACC102-08 acceptance](../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

## As built, 2027-01-02

Built in `temporal.rs`. Tested by `a_fact_appears_only_once_known`.
