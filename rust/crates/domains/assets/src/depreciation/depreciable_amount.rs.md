<!-- Bound depreciable amount by evidenced basis; planned design only, no implementation claimed. -->

# Ownership

This file owns bound depreciable amount by evidenced basis for CostRevision, ResidualRevision and exact Money.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Candidate depreciation does not equal posted expense

# Integration

~~~text
Scoped CostRevision, ResidualRevision and exact Money
   ↓
Bound depreciable amount by evidenced basis
   ↓
Authorized depreciable amount view
~~~

# Scalability

Index scoped depreciable amount and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous depreciable amount unchanged.

# Serialization

Versioned scope, CostRevision, ResidualRevision and exact Money, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** USD1000 minus USD100 yields USD900 candidate only.
