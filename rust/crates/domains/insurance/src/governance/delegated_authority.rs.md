<!-- Retain scoped delegation provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns retain scoped delegation provenance for DelegationRev and BookScope.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Role cannot cross scope by same party

# Integration

~~~text
Scoped DelegationRev and BookScope
   ↓
Retain scoped delegation provenance
   ↓
Authorized delegated authority review
~~~

# Scalability

Page indexed delegated authority records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior delegated authority status and immutable history.

# Serialization

Versioned scope, DelegationRev and BookScope, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Creator blocked in foreign Book.
