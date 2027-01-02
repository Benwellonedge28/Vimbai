# Ownership

This file owns the `receivables/impairment/recoveries` Accounting contract for the Accounting impairment decision. Planned source: `rust/crates/domains/accounting/src/receivables/impairment/recoveries.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact planned placement: [pinned master](../../../ACCOUNTING-DESIGN.md) at source line 1000; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Record recovery as independently confirmed receipt and governed recognition without recreating original written-off invoice.

Group qualification: Classification and allowance do not silently write off or settle.

Reconciliation rule: Recovery observation retains original source obligation ID and independent application evidence.

# Integration

```text
approved Risk estimates and receivable evidence
   ↓
rust/crates/domains/accounting/src/receivables/impairment/recoveries.rs
   ↓
Accounting impairment decision
```

Logical roles: ReceivableRef, EstimateEdition, Allowance, ApprovalRef. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `receivables/impairment` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry ReceivableRef, EstimateEdition, Allowance, ApprovalRef with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

Historical named case `ACC103-02` (NotRun), exact verified owner master line 2103; [owner master](../../../ACCOUNTING-DESIGN.md).

File-specific proposed acceptance (NotRun): Synthetic provider observation 3 names written-off reference A but application missing; show observation and no qualified recovery application.

[ACC103-02 acceptance](../../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

## As built, 2027-01-02

Built in `receivables/impairment/recoveries.rs`. Tested by `a_recovery_links_back_without_reopening`.
