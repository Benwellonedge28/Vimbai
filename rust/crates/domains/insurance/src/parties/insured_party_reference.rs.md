<!-- Scope insured identity and policy links; planned design only, no implementation claimed. -->

# Ownership

This file owns scope insured identity and policy links for PartyId and PolicyOwnerScope.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Other Book role not entitled

# Integration

~~~text
Scoped PartyId and PolicyOwnerScope
   ↓
Scope insured identity and policy links
   ↓
Authorized insured party reference review
~~~

# Scalability

Page indexed insured party reference records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior insured party reference status and immutable history.

# Serialization

Versioned scope, PartyId and PolicyOwnerScope, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Foreign insured record stays hidden.
