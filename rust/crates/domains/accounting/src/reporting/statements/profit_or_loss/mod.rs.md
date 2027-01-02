# Ownership

This file owns the `reporting/statements/profit_or_loss/mod` Accounting contract for the profit and loss composer. Planned source: `rust/crates/domains/accounting/src/reporting/statements/profit_or_loss/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact planned placement: [pinned master](../../../../ACCOUNTING-DESIGN.md) at source line 773; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Expose Accounting profit components without inventing missing cost or rendering artifacts.

Group qualification: Missing cost means profit grade is incomplete.

Reconciliation rule: Profit report view retains revenue, expense and source-cost qualification independently. Direct child contracts: `builder.rs`, `cost_of_sales.rs`, `expenses.rs`, `revenue.rs`.

# Integration

```text
verified recognized amounts and applicable cost basis
   ↓
rust/crates/domains/accounting/src/reporting/statements/profit_or_loss/mod.rs
   ↓
profit and loss composer
```

Logical roles: RecognitionCut, ExactRevenue, ExactCost, Coverage. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `reporting/statements/profit_or_loss` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry RecognitionCut, ExactRevenue, ExactCost, Coverage with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

Historical named case `ACC103-10` (NotRun), exact verified owner master line 2119; [owner master](../../../../ACCOUNTING-DESIGN.md).

File-specific proposed acceptance (NotRun): Revenue 85 and expenses 10 observed but required stock cost unavailable; preserve components and qualified profit unavailable.

[ACC103-10 acceptance](../../../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

## As built, 2027-01-02

Built in `reporting/statements/profit_or_loss.rs`.
