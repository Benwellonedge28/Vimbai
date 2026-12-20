<!-- Preserve loss inputs by denomination; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve loss inputs by denomination for EvidenceCut, exact Money and qualified FX.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Never combine currencies without authority

# Integration

~~~text
Scoped EvidenceCut, exact Money and qualified FX
   ↓
Preserve loss inputs by denomination
   ↓
Authorized loss inputs review
~~~

# Scalability

Index scoped loss inputs at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original loss inputs state unchanged.

# Serialization

Versioned scope, EvidenceCut, exact Money and qualified FX, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD100 plus EUR100 kept separate.
