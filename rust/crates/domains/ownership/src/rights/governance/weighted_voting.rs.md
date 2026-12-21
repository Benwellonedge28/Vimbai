<!-- Use qualified voting weights independently; planned design only, no implementation claimed. -->

# Ownership

This file owns use qualified voting weights independently for ClassVoteTerms, eligible units and RecordDate.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Economic interest is not a voting multiplier

# Integration

~~~text
Scoped ClassVoteTerms, eligible units and RecordDate
   ↓
Use qualified voting weights independently
   ↓
Authorized weighted voting review
~~~

# Scalability

Index scoped weighted voting by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous weighted voting state.

# Serialization

Versioned scope, ClassVoteTerms, eligible units and RecordDate, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Nonvoting position with consent remains separate.
