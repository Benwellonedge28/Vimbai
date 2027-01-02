<!-- Accounting authorisation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the `ports/authorisation` Accounting contract for the responsible registered owner. Planned source: `rust/crates/domains/accounting/src/ports/authorisation.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no external dispatch, physical control, or financial effect.

# Invariants

Consume current action/scope/version decision without generating grants or extrapolating unrestricted access. Group qualification: A port is an authority boundary, not a way to mint missing owner evidence.

# Integration

~~~text
evidence-backed scoped accounting requests
   ↓
Accounting authorisation contract
   ↓
responsible registered owner
~~~

# Scalability

No semantic limit is imposed on eligible scoped `ports` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry PortVersion, Scope, OriginalOperation, ObservedOutcome with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC102-11 (NotRun). Given: An owner endpoint accepts the Accounting request but cannot yet supply scoped durable outcome evidence. Expected: Report pending/unknown; do not treat transport success as completed posting, and resolve with the original operation. Separate synthetic fixture: Provide reviewed authorisation evidence for fictional revision 1 and substitute revision 2. The earlier review is historical only; issue no operative approval and make no external or financial change.

## As built, 2027-01-02

Built in `ports/authorisation.rs`. Tested by `no_answer_is_not_permission`.
