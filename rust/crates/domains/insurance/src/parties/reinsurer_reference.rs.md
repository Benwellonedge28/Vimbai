<!-- Identify recovery counterpart independently; planned design only, no implementation claimed. -->

# Ownership

This file owns identify recovery counterpart independently for ReinsurerRef and GrossClaimRef.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Counterparty relationship not proof of cash

# Integration

~~~text
Scoped ReinsurerRef and GrossClaimRef
   ↓
Identify recovery counterpart independently
   ↓
Authorized reinsurer reference review
~~~

# Scalability

Page indexed reinsurer reference records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior reinsurer reference status and immutable history.

# Serialization

Versioned scope, ReinsurerRef and GrossClaimRef, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Assessed30 not confirmed received.
