<!-- Keep exact endorsement lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns keep exact endorsement lineage for AmendmentRef, predecessor and recorded cut.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Do not overwrite original beneficiary maps

# Integration

~~~text
Scoped AmendmentRef, predecessor and recorded cut
   ↓
Keep exact endorsement lineage
   ↓
Authorized endorsement review
~~~

# Scalability

Index scoped endorsement at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original endorsement state unchanged.

# Serialization

Versioned scope, AmendmentRef, predecessor and recorded cut, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Changed identity under same replay conflicts.
