# Ownership

This file owns the `revenue_recognition/recognition/mod` Accounting contract for the Revenue posting intent. Planned source: `rust/crates/domains/accounting/src/revenue_recognition/recognition/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact repository placement verified against [pinned master](../../../ACCOUNTING-DESIGN.md) line 961 for `rust/crates/domains/accounting/src/revenue_recognition/recognition/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Expose approved performance timing methods as typed decisions.

Group qualification: Timing and exact accumulated evidence must align.

Reconciliation rule: recognition catalogue distinguishes supplied progress observation from completed obligation outcome; direct owner interfaces are exactly point_in_time.rs, over_time.rs, progress_measurement.rs, completion.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `completion.rs.md`, `over_time.rs.md`, `point_in_time.rs.md`, `progress_measurement.rs.md`.

# Integration

```text
applicable treatment and observed fulfillment
   ↓
rust/crates/domains/accounting/src/revenue_recognition/recognition/mod.rs
   ↓
Revenue posting intent
```

Logical roles: PerformanceRef, Basis, EffectiveDate, Delta. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `revenue_recognition/recognition` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry PerformanceRef, Basis, EffectiveDate, Delta with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic progress records both report 100 percent but only one has supplied completion evidence; facade reports observed versus qualified reference separately.

Case trace: [ACCOUNTING-DESIGN.md](../../../ACCOUNTING-DESIGN.md) / ACC103-03.

[ACC103-03 acceptance](../../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

## As built, 2027-01-02

Built in `revenue_recognition/recognition.rs`.
