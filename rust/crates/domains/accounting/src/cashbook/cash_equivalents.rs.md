<!-- Accounting cash equivalents contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the `cashbook/cash_equivalents` Accounting contract for the scoped cashbook reconciler. Planned source: `rust/crates/domains/accounting/src/cashbook/cash_equivalents.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no external dispatch, physical control, or financial effect.

# Invariants

Apply versioned Accounting classification separately from bank account type or convenience labels. Group qualification: Settlement evidence and accounting application must be proven independently.

# Integration

~~~text
verified cash observations and canonical ledger evidence
   ↓
Accounting cash equivalents contract
   ↓
scoped cashbook reconciler
~~~

# Scalability

No semantic limit is imposed on eligible scoped `cashbook` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry CashSource, ReportCut, ExactPosition, MatchStatus with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC102-07 (NotRun). Given: Two bank rows share reference, date and USD 20 amount and neither has a unique attachment. Expected: Return ambiguous, preserve exact residual and open discrepancy, and neither apply nor claim settlement. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped cash equivalents evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `cashbook/cash_equivalents.rs`. Tested by `the_label_does_not_decide`.
