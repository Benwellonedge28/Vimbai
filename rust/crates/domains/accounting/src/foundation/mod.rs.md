# Ownership

This file owns the `foundation/mod` Accounting contract for the authorized accounting decision service. Planned source: `rust/crates/domains/accounting/src/foundation/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 329; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Expose reusable accounting vocabulary without routing by Book profile or domain name.

Group qualification: Typed meaning, permissions and durable evidence remain distinct.

Reconciliation rule: Accounting foundation facade preserves exact source identifiers and independently observed qualification status without replacing owner results. Direct child contracts: `accounting_basis.rs`, `capabilities.rs`, `context.rs`, `effective_time.rs`, `evidence_reference.rs`, `identifiers.rs`, `outcomes.rs`, `policy_reference.rs`, `reporting_scope.rs`.

# Integration

```text
owned economic facts and Accounting scope
   ↓
rust/crates/domains/accounting/src/foundation/mod.rs
   ↓
authorized accounting decision service
```

Logical roles: Scope, FactId, PolicyEdition, OriginalOperation, ActualOutcome. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `foundation` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry Scope, FactId, PolicyEdition, OriginalOperation, ActualOutcome with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

Historical named case `ACC102-01` (NotRun), exact verified owner master line 2123; [owner master](../../ACCOUNTING-DESIGN.md).

File-specific proposed acceptance (NotRun): Two observations share display amount 10 but different source IDs and grades; retain both.

[ACC102-01 acceptance](../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

## As built, 2027-01-02

Built in `foundation.rs`.
