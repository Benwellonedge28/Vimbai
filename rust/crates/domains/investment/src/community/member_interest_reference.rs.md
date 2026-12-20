<!-- Member interest reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Member interest reference read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

Use authorized member-interest evidence rather than contribution as title inference.

# Integration

~~~text
Qualified owner scope, instrument/position identity and existing observations
   ↓
Member interest reference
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

**Proposed; NotRun.** **Institutional and user views (NotRun).** Community records show USD100 pledged and USD60 independently confirmed received, of which USD40 has confirmed investment allocation. Show USD40 investment and do not promote the unpaid pledge. Restricted holdings remain restricted in every profile; household ownership/custody and endowment policy changes add no member, trading, withdrawal or Book authority. Additional module case: Member interest reference: Change the profile view while retaining original owner and restriction evidence. Expected: Use authorized member-interest evidence rather than contribution as title inference. No independently authoritative financial effect is emitted.
