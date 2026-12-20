<!-- Stale data detection; planned design only, no implementation claimed. -->

# Ownership

This file owns Stale data detection read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

Use versioned explicit freshness policy and source cutoff, not receipt time alone.

# Integration

~~~text
Qualified owner scope, instrument/position identity and existing observations
   ↓
Stale data detection
   ↓
Authorized scoped evidence consumers, advisory planning and independent review
~~~

# Scalability

Read pinned, scoped ranges with stable ordered keys; bound resources, expose partial coverage and retain cut in continuation.

# Determinism

Identify exact original subject, owner, typed Money/units, observation role, effective and recorded cuts, and rule edition.

# Resource safety

Safe Rust only, with checked arithmetic and resource budgets; no credential handling or effects from read paths.

# Errors

ScopeMismatch, EvidenceIncomplete, UnsupportedEdition, or SourceRevisionConflict.

# Serialization

Serialize original scoped IDs, source cut and independent status roles; absence, explicit zero and unknown differ.

# Testing

**Proposed; NotRun.** **Offline recovery and official financial effects (NotRun).** Capture external transaction receipt while offline with policy revision 4. Current owner rejects application in revision 5; retain unconfirmed observation but no authoritative mutation. If a separate operation did commit before response loss, resolve original ID exactly once. A corresponding Accounting proposal is not posting; require matched durable Ledger Services receipt. Replay while preserving the historic cutoff. Additional module case: Stale data detection: Change policy revision during reconnect and keep the original unconfirmed observation. Expected: Use versioned explicit freshness policy and source cutoff, not receipt time alone. No independently authoritative financial effect is emitted.
