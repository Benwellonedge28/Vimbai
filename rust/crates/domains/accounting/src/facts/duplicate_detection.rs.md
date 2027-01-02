<!-- Accounting duplicate detection contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the `facts/duplicate_detection` Accounting contract for the consumer-neutral recognition workflow. Planned source: `rust/crates/domains/accounting/src/facts/duplicate_detection.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no external dispatch, physical control, or financial effect.

# Invariants

Use scoped source fact identity and exact input edition; equal amounts or display receipt numbers don't establish retry equivalence. Group qualification: Business observation does not imply recognition or posting.

# Integration

~~~text
authorized source facts and approved treatment inputs
   ↓
Accounting duplicate detection contract
   ↓
consumer-neutral recognition workflow
~~~

# Scalability

No semantic limit is imposed on eligible scoped `facts` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry FactEdition, Decision, ExactValue, ReceiptRef with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC102-02 (NotRun). Given: An invoice shows USD 100 outstanding and a verified USD 30 incoming cash observation arrives before authorized allocation. Expected: Retain separate observations; outstanding stays USD 100 until the verified allocation. After authorized application it is USD 70. Never book sale revenue a second time. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped duplicate detection evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `facts/duplicate_detection.rs`. Tested by `equal_amounts_are_not_retries`.
