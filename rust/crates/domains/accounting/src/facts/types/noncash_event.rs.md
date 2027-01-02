<!-- Accounting noncash event contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the `facts/types/noncash_event` Accounting contract for the fact-to-intent resolver. Planned source: `rust/crates/domains/accounting/src/facts/types/noncash_event.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no external dispatch, physical control, or financial effect.

# Invariants

Carry recognized economic change without creating implied settlement or cashflow. Group qualification: Do not infer settlement, custody or a journal from a fact.

# Integration

~~~text
typed scoped document, payment or business observations
   ↓
Accounting noncash event contract
   ↓
fact-to-intent resolver
~~~

# Scalability

No semantic limit is imposed on eligible scoped `facts/types` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry Scope, SourceId, ExactAmount, Observations, EvidenceGrade with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC102-03 (NotRun). Given: Nine of twelve ordered units were independently accepted; the supplier invoice states twelve and a payment provider reports received. Expected: Only accepted/supported facts qualify for the governed accounting decision; unresolved quantity stays explicit and provider status does not prove allocation or posting. Separate synthetic fixture: Deliver noncash event input twice and vary transport timestamps without changing its owner event ID/revision. The second delivery is not a new business event; records and amounts are not duplicated.

## As built, 2027-01-02

Built in `facts/types/noncash_event.rs`. Tested by `a_noncash_event_moves_no_cash`.
