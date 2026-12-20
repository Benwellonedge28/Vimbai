<!-- Compare insured party edges by stable ID; planned design only, no implementation claimed. -->

# Ownership

This file owns compare insured party edges by stable id for PolicyRevision, PartyRef and qualification proof.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

No duplicate holder change after lost reply

# Integration

~~~text
Scoped PolicyRevision, PartyRef and qualification proof
   ↓
Compare insured party edges by stable ID
   ↓
Authorized insured party change review
~~~

# Scalability

Index scoped insured party change at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original insured party change state unchanged.

# Serialization

Versioned scope, PolicyRevision, PartyRef and qualification proof, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Swapped parties fail migration despite equal counts.
