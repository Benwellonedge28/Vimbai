<!-- Normalisation profile; planned design only, no implementation claimed. -->

# Ownership

This file owns Normalisation profile read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

Pin versioned locale, sign, date and identifier conventions; rerun produces a new qualification witness rather than rewriting source bytes.

# Integration

~~~text
Original authorized scoped bank observations and review metadata
   ↓
Normalisation profile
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

**Proposed; NotRun.** Import two identical-looking USD 20 entries with different qualified provider IDs, then retry identical feed bytes. Keep both entries, never import either twice, and flag missing statement continuation. Additional module case: BT77-02 (NotRun): Import two observations with same external transaction key and different amount under the same provider account namespace. Expected: Preserve both payload witnesses in a conflict and commit neither as an additional economic event. BT77-16 (NotRun): Migrate two accounts with matching totals but swapped external account links; interrupt migration and resume. Expected: Reject activation until owner and external identities match. Resume from the original checkpoint with no duplicated rows or effects.
