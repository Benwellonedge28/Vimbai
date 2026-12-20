<!-- Separate quoted and bound state; planned design only, no implementation claimed. -->

# Ownership

This file owns separate quoted and bound state for QuoteRev and BindingProof.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Draft never becomes bound by aging

# Integration

~~~text
Scoped QuoteRev and BindingProof
   ↓
Separate quoted and bound state
   ↓
Authorized insurance state review
~~~

# Scalability

Page indexed insurance state records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior insurance state status and immutable history.

# Serialization

Versioned scope, QuoteRev and BindingProof, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Quoted USD100 remains unbound on read.
