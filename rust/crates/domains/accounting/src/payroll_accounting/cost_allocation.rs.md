<!-- Accounting cost allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns the `payroll_accounting/cost_allocation` Accounting contract for the Accounting payroll subledger. Planned source: `rust/crates/domains/accounting/src/payroll_accounting/cost_allocation.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no payment, external filing, authority change, or journal execution.

# Invariants

Consume attributable approved cost-centre and project splits with exact residual policy. Group qualification: Payroll obligation and disbursement are independently verified.

# Integration

~~~text
approved payroll run and separate settlement facts
   ↓
Accounting cost allocation
   ↓
Accounting payroll subledger
~~~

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

**Proposed; NotRun.** ACC103-05: Given: An approved payroll original shows 24 hours at USD 10, then 26 hours are approved after period closure. Expected: Preserve original USD 240, prepare separate governed USD 20 adjustment, and do not claim settlement or rewrite original. Confirm the cost allocation outcome keeps the same scoped evidence reference at the declared cut; unrelated effects remain unchanged.

## As built, 2027-01-02

Built in `payroll_accounting/cost_allocation.rs`. Tested by `splits_add_back_to_the_cost`.
