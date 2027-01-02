# Ownership

This file owns the `payroll_accounting/employee_benefits` Accounting contract for the Accounting payroll subledger. Planned source: `rust/crates/domains/accounting/src/payroll_accounting/employee_benefits.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1278; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Separate employer obligation, employee contribution, provision and paid evidence.

Group qualification: Payroll obligation and disbursement are independently verified.

Reconciliation rule: Benefit description and approved valuation evidence remain separately identified in record metadata.

# Integration

```text
approved payroll run and separate settlement facts
   ↓
rust/crates/domains/accounting/src/payroll_accounting/employee_benefits.rs
   ↓
Accounting payroll subledger
```

Logical roles: RunRevision, Component, ExactAmount, AppliedReceipt. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `payroll_accounting` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry RunRevision, Component, ExactAmount, AppliedReceipt with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

Historical named case `ACC103-05` (NotRun), exact verified owner master line 2109; [owner master](../../ACCOUNTING-DESIGN.md).

File-specific proposed acceptance (NotRun): A synthetic benefit reference carries type B but valuation observation absent; show B and value unknown.

[ACC103-05 acceptance](../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

## As built, 2027-01-02

Built in `payroll_accounting/employee_benefits.rs`. Tested by `no_valuation_no_obligation_figure`.
