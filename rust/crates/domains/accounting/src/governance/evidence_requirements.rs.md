<!-- Accounting evidence requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the `governance/evidence_requirements` Accounting contract for the scoped approval or reporting workflow. Planned source: `rust/crates/domains/accounting/src/governance/evidence_requirements.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no payment, external filing, authority change, or journal execution.

# Invariants

Specify mandatory source/fact/receipt proof per treatment; missing proof is not zero or nonexistent. Group qualification: Authorisation, segregation and effect proof are separate requirements.

# Integration

~~~text
authoritative role evidence and versioned Accounting policy
   ↓
Accounting evidence requirements
   ↓
scoped approval or reporting workflow
~~~

# Scalability

No semantic limit is imposed on eligible scoped `governance` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry ActorRef, ActionScope, PolicyEdition, EvidenceCoverage with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC102-09: Given: One actor without independent approval tries to bypass a required second decision by changing the record label. Expected: Refuse the protected action; label or arithmetic success does not grant authority. Confirm the evidence requirements outcome keeps the same scoped evidence reference at the declared cut; unrelated effects remain unchanged.

## As built, 2027-01-02

Built in `governance/evidence_requirements.rs`. Tested by `missing_proof_is_named`.
