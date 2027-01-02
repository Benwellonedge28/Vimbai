<!-- Accounting completion contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the `revenue_recognition/recognition/completion` Accounting contract for the Revenue posting intent. Planned source: `rust/crates/domains/accounting/src/revenue_recognition/recognition/completion.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no external dispatch, physical control, or financial effect.

# Invariants

Require verified satisfaction and remaining amount evidence; progress reported is not final acceptance. Group qualification: Timing and exact accumulated evidence must align.

# Integration

~~~text
applicable treatment and observed fulfillment
   ↓
Accounting completion contract
   ↓
Revenue posting intent
~~~

# Scalability

No semantic limit is imposed on eligible scoped `revenue_recognition/recognition` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry PerformanceRef, Basis, EffectiveDate, Delta with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC103-03 (NotRun). Given: USD 1,200 obligation has USD 500 recognized, later completes with USD 700 earned. Posting succeeds and updating the contract is interrupted. Expected: Exactly USD 700 new effect; re-read original operation and repair metadata without another journal. Draft total or obligation price alone is not recognized. Separate synthetic fixture: Progress is locally 100% but one required acceptance item remains unverified. Do not release remaining obligation amount from progress status alone.

## As built, 2027-01-02

Built in `revenue_recognition/recognition/completion.rs`. Tested by `reported_progress_is_not_acceptance`.
