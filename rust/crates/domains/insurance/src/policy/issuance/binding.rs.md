<!-- Read authoritative binding evidence without issuance; planned design only, no implementation claimed. -->

# Ownership

This file owns read authoritative binding evidence without issuance for BoundProof, PolicyRef and edition.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Neither quote nor application provides binding status

# Integration

~~~text
Scoped BoundProof, PolicyRef and edition
   ↓
Read authoritative binding evidence without issuance
   ↓
Authorized binding review
~~~

# Scalability

Index scoped binding at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original binding state unchanged.

# Serialization

Versioned scope, BoundProof, PolicyRef and edition, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Quoted premium remains frozen and coverage unconfirmed.
