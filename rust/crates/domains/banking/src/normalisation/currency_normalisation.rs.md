<!-- Currency normalisation; planned design only, no implementation claimed. -->

# Ownership

This file owns Currency normalisation read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

Resolve source namespace against an effective currency mapping and reject ambiguity without using USD as fallback.

# Integration

~~~text
Original authorized scoped bank observations and review metadata
   ↓
Currency normalisation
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

**Proposed; NotRun.** Import two identical-looking USD 20 entries with different qualified provider IDs, then retry identical feed bytes. Keep both entries, never import either twice, and flag missing statement continuation. Additional module case: BT77-05 (NotRun): Submit an exact USD 25 candidate and a EUR 25 candidate at the same reference. Expected: Reject cross-currency matching without an approved exact linkage and preserve original observations. BT77-12 (NotRun): Import USD 100 ledger cash and USD 100 provider cash describing the same account plus EUR 30 from another account. Expected: Produce separate native positions of USD 100 and EUR 30 with reconciliation, never USD 200 or scalar 130.
