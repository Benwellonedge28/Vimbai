<!-- Accounting error classification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the `corrections/error_classification` Accounting contract for the Ledger Services and authorized reporting reader. Planned source: `rust/crates/domains/accounting/src/corrections/error_classification.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no external dispatch, physical control, or financial effect.

# Invariants

Distinguish error, changed estimate, policy change and new event using evidence; unclear goes for review. Group qualification: A new correction effect never overwrites the original.

# Integration

~~~text
immutable original and approved correction source
   ↓
Accounting error classification contract
   ↓
Ledger Services and authorized reporting reader
~~~

# Scalability

No semantic limit is imposed on eligible scoped `corrections` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry OriginalEffect, CorrectionIntent, Receipt, KnownAsOf with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC102-10 (NotRun). Given: Original USD 120 receivable remains immutable. A USD 40 qualifying correction is recorded once; an earlier attempted adjustment has no receipt. Expected: Show USD 80 under later qualified cut without losing original USD 120 or counting pending adjustment. Separate synthetic fixture: Reuse the display label of error classification on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.

## As built, 2027-01-02

Built in `corrections/error_classification.rs`. Tested by `unclear_cases_go_to_review`.
