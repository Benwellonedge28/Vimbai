<!-- Preserve independent assertions for exact matches; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve independent assertions for exact matches for AssertionKey, account references and expected correspondence.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Numerical balance not adequate scope proof

# Integration

~~~text
Scoped AssertionKey, account references and expected correspondence
   ↓
Preserve independent assertions for exact matches
   ↓
Authorized assertion registry review
~~~

# Scalability

Page indexed assertion registry records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior assertion registry status and immutable history.

# Serialization

Versioned scope, AssertionKey, account references and expected correspondence, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** USD100 equal but account refs swapped fail.
