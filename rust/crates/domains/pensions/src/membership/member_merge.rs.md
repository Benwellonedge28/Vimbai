<!-- Compare stable member data without alias merges; planned design only, no implementation claimed. -->

# Ownership

This file owns compare stable member data without alias merges for PriorMemberRefs, approved source mapping and checkpoint.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Names and totals insufficient to merge

# Integration

~~~text
Scoped PriorMemberRefs, approved source mapping and checkpoint
   ↓
Compare stable member data without alias merges
   ↓
Authorized member merge review
~~~

# Scalability

Index scoped member merge at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original member merge state unchanged.

# Serialization

Versioned scope, PriorMemberRefs, approved source mapping and checkpoint, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Swapped balanced members fail migration.
