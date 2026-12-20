<!-- Scope class taxonomy to issuer; planned design only, no implementation claimed. -->

# Ownership

This file owns scope class taxonomy to issuer for ClassId and TaxonomyRevision.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Classification never proves cover

# Integration

~~~text
Scoped ClassId and TaxonomyRevision
   ↓
Scope class taxonomy to issuer
   ↓
Authorized insurance class review
~~~

# Scalability

Page indexed insurance class records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior insurance class status and immutable history.

# Serialization

Versioned scope, ClassId and TaxonomyRevision, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Quoted class with missing bind remains unresolved.
