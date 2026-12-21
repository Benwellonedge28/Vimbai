<!-- Conserve component basis across allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns conserve component basis across allocation for ParentBasis, weighted refs and allocated basis.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Allocation total conserved and recipient identity checked separately

# Integration

~~~text
Scoped ParentBasis, weighted refs and allocated basis
   ↓
Conserve component basis across allocation
   ↓
Authorized cost allocation view
~~~

# Scalability

Index scoped cost allocation and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous cost allocation unchanged.

# Serialization

Versioned scope, ParentBasis, weighted refs and allocated basis, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Equal-value swaps still fail even though total unchanged.
