<!-- Reporting Validation Accounting Equation evidence cut; planned design only, no implementation claimed. -->

# Ownership

This file owns the `reporting/validation/accounting_equation` Accounting contract for the authorized statement verifier. Planned source: `rust/crates/domains/accounting/src/reporting/validation/accounting_equation.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit. The pinned owner design declares `src/reporting/validation/accounting_equation.rs` at line 816.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Require exact compatible scopes/bases before testing equality; separate materiality from arithmetic. Group qualification: Numeric agreement is not source or disclosure qualification.

# Integration

~~~text
compatible exact statement editions and expected rules
   ↓
Reporting Validation Accounting Equation evidence cut
   ↓
authorized statement verifier
~~~

# Scalability

No semantic limit is imposed on eligible scoped `reporting/validation` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry RuleEdition, ReferenceCut, ActualCoverage, Result with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** Assets 100, liabilities 40, equity 60 may balance even when a required source is incomplete; distinguish the checks.

## As built, 2027-01-02

Built in `reporting/validation/accounting_equation.rs`. Tested by `the_difference_is_exact_and_only_on_one_cut`.
