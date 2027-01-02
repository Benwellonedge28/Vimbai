<!-- Accounting reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the `cashbook/reconciliation` Accounting contract for the scoped cashbook reconciler. Planned source: `rust/crates/domains/accounting/src/cashbook/reconciliation.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no external dispatch, physical control, or financial effect.

# Invariants

Compare independently qualified position and rows; exact signed difference persists even if tolerance classifies it. Group qualification: Settlement evidence and accounting application must be proven independently.

# Integration

~~~text
verified cash observations and canonical ledger evidence
   ↓
Accounting reconciliation contract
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

**Proposed; NotRun.** ACC102-07 (NotRun). Given: Two bank rows share reference, date and USD 20 amount and neither has a unique attachment. Expected: Return ambiguous, preserve exact residual and open discrepancy, and neither apply nor claim settlement. Separate synthetic fixture: Replay the same authorised reconciliation input after an interrupted response and retain the original result if complete. A reused operation ID tied to a changed scope/revision must not overwrite the preceding result.

## As built, 2027-01-02

Built in `cashbook/reconciliation.rs`. Tested by `the_signed_difference_is_kept`.
