<!-- Bind initial right-of-use evidence separately; planned design only, no implementation claimed. -->

# Ownership

This file owns bind initial right-of-use evidence separately for LeaseRef and opening basis revision.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Rights use no legal title assumption

# Integration

~~~text
Scoped LeaseRef and opening basis revision
   ↓
Bind initial right-of-use evidence separately
   ↓
Authorized initial measurement review
~~~

# Scalability

Use scoped initial measurement indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous initial measurement status.

# Serialization

Versioned scope, LeaseRef and opening basis revision, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Same serial of leased and owned asset remains distinct.
