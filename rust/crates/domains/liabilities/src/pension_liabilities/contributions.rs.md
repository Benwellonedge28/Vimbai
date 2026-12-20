<!-- Keep contribution and liability overlap qualified; planned design only, no implementation claimed. -->

# Ownership

This file owns keep contribution and liability overlap qualified for ContributionRef, original obligation and evidence cut.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

No duplicate obligation for an already scoped amount

# Integration

~~~text
Scoped ContributionRef, original obligation and evidence cut
   ↓
Keep contribution and liability overlap qualified
   ↓
Authorized contributions review
~~~

# Scalability

Use scoped contributions indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous contributions status.

# Serialization

Versioned scope, ContributionRef, original obligation and evidence cut, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Unbilled and invoiced fractions sum to original.
