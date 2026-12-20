<!-- Retain exact effective window evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns retain exact effective window evidence for EffectiveWindow and PolicyBoundRef.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Quote cannot start qualifying waiting clock

# Integration

~~~text
Scoped EffectiveWindow and PolicyBoundRef
   ↓
Retain exact effective window evidence
   ↓
Authorized waiting period review
~~~

# Scalability

Page indexed waiting period records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior waiting period status and immutable history.

# Serialization

Versioned scope, EffectiveWindow and PolicyBoundRef, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Unknown bound date blocks evaluation.
