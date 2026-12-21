<!-- Portfolio register; planned design only, no implementation claimed. -->

# Ownership

This file owns Portfolio register read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

Register immutable scoped key and aliases, rejecting collision without linking different owners by account name.

# Integration

~~~text
Qualified owner scope, instrument/position identity and existing observations
   ↓
Portfolio register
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

**Proposed; NotRun.** **Scope and position identity (NotRun).** Two instruments reuse ticker X in different markets; require matching issuer, issue and venue identity, not ticker. In a Book profile transition, retain exactly the approved stable positions without new permissions. Check Personal, Household, Community, Hustle, Sole Trader and Company. A separate legal owner has isolated position history and no automatic transfer. Additional module case: IR71-08 (NotRun): A migrated account has the same units and amounts but a holding is attributed to another Book or instrument. Expected: Exact scope/ownership/custodian/lot links fail verification and block activation.
