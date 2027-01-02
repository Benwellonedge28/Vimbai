<!-- Accounting distributions contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the `equity/distributions` Accounting contract for the equity statement builder. Planned source: `rust/crates/domains/accounting/src/equity/distributions.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no external dispatch, physical control, or financial effect.

# Invariants

Separate declaration, liability, verified settlement and committed accounting effect. Group qualification: Declaration, verified payment and posting remain separate.

# Integration

~~~text
Ownership facts and independent verified settlement
   ↓
Accounting distributions contract
   ↓
equity statement builder
~~~

# Scalability

No semantic limit is imposed on eligible scoped `equity` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry OwnerScope, Declaration, EquityComponent, DurableEffect with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC103-08 (NotRun). Given: A USD 100 dividend is declared and local history shows a posted liability, but there is no verified payment receipt. Expected: Retain declaration and qualified payable effect; payment remains unknown and must not modify legal share records. Separate synthetic fixture: A USD100 declared distribution with USD60 separately verified settlement retains USD40 outstanding only when receipt application is verified; otherwise settlement stays separate from payable balance.

## As built, 2027-01-02

Built in `equity/distributions.rs`. Tested by `a_liability_is_not_a_payment`.
