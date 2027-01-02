# Ownership

This file owns the `tax_accounting/recoverability` Accounting contract for the tax accounting and reconciliation. Planned source: `rust/crates/domains/accounting/src/tax_accounting/recoverability.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1245; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Require owner-approved eligibility evidence; missing proof is neither fully recoverable nor verified zero.

Group qualification: Calculated amount does not prove filed, accepted or settled.

Reconciliation rule: Recoverability observation remains scope- and edition-bound, separate from the raw amount.

# Integration

```text
approved Taxation inputs and document/authority observations
   ↓
rust/crates/domains/accounting/src/tax_accounting/recoverability.rs
   ↓
tax accounting and reconciliation
```

Logical roles: TaxPeriod, RuleEdition, RecognizedAmount, ExternalStatus. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `tax_accounting` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry TaxPeriod, RuleEdition, RecognizedAmount, ExternalStatus with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

Historical named case `ACC103-06` (NotRun), exact verified owner master line 2111; [owner master](../../ACCOUNTING-DESIGN.md).

File-specific proposed acceptance (NotRun): A source amount 10 names recoverability review edition V1; a later V2 unresolved review cannot replace V1 history.

[ACC103-06 acceptance](../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

## As built, 2027-01-02

Built in `tax_accounting/recoverability.rs`. Tested by `an_unresolved_review_keeps_the_last_resolved_one`.
