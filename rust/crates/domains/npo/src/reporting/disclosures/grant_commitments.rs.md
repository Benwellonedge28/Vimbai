<!-- Show committed grant funds within correct purpose; planned design only, no implementation claimed. -->

# Ownership

This file owns show committed grant funds within correct purpose for GrantCut, ProgrammeId and commitments.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

No funds enactment or borrowing programme eligibility

# Integration

~~~text
Scoped GrantCut, ProgrammeId and commitments
   ↓
Show committed grant funds within correct purpose
   ↓
Authorized grant commitments review
~~~

# Scalability

Index scoped grant commitments by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous grant commitments state.

# Serialization

Versioned scope, GrantCut, ProgrammeId and commitments, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** USD70 commitment leaves USD30 eligible for named programme only.
