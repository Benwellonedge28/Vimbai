<!-- Retain exact contribution lineage across split proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns retain exact contribution lineage across split proposal for SourceMember, proposed successor refs and edition.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

No duplicate or guessed assignment

# Integration

~~~text
Scoped SourceMember, proposed successor refs and edition
   ↓
Retain exact contribution lineage across split proposal
   ↓
Authorized member split review
~~~

# Scalability

Index scoped member split at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original member split state unchanged.

# Serialization

Versioned scope, SourceMember, proposed successor refs and edition, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Equal projected totals with altered member proof blocked.
