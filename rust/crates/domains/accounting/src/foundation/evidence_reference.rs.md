<!-- Accounting evidence reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the `foundation/evidence_reference` Accounting contract for the authorized accounting decision service. Planned source: `rust/crates/domains/accounting/src/foundation/evidence_reference.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no external dispatch, physical control, or financial effect.

# Invariants

Preserve stable owner, record, edition and scope; a value or legacy status cannot replace provenance. Group qualification: Typed meaning, permissions and durable evidence remain distinct.

# Integration

~~~text
owned economic facts and Accounting scope
   ↓
Accounting evidence reference contract
   ↓
authorized accounting decision service
~~~

# Scalability

No semantic limit is imposed on eligible scoped `foundation` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry Scope, FactId, PolicyEdition, OriginalOperation, ActualOutcome with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC102-01 (NotRun). Given: Two domains send the same reference and numeric amount for two different scoped owner facts. Expected: Keep independent identities, policies and effect references. Match only actual scoped original IDs and equivalent content. Separate synthetic fixture: Reuse the display label of evidence reference on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.

## As built, 2027-01-02

Built in `foundation/evidence_reference.rs`. Tested by `provenance_is_required`.
