<!-- Check provider scope before linkage; planned design only, no implementation claimed. -->

# Ownership

This file owns check provider scope before linkage for ProviderId and qualifying ClaimRef.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No provider name lookup across Books

# Integration

~~~text
Scoped ProviderId and qualifying ClaimRef
   ↓
Check provider scope before linkage
   ↓
Authorized service provider reference review
~~~

# Scalability

Page indexed service provider reference records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior service provider reference status and immutable history.

# Serialization

Versioned scope, ProviderId and qualifying ClaimRef, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Foreign alias remains undisclosed.
