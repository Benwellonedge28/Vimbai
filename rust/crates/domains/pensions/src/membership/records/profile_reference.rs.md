<!-- Project minimal member-profile reference for purpose; planned design only, no implementation claimed. -->

# Ownership

This file owns project minimal member-profile reference for purpose for ProfileId, qualified recipient scope and report cutoff.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Prior identity consent not perpetual authority

# Integration

~~~text
Scoped ProfileId, qualified recipient scope and report cutoff
   ↓
Project minimal member-profile reference for purpose
   ↓
Authorized profile reference review
~~~

# Scalability

Index scoped profile reference at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original profile reference state unchanged.

# Serialization

Versioned scope, ProfileId, qualified recipient scope and report cutoff, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Revoked recipient cannot see member metadata.
