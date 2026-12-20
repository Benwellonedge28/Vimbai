<!-- Access minimal metadata only with current grant; planned design only, no implementation claimed. -->

# Ownership

This file owns access minimal metadata only with current grant for DocRef and RecipientScope.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No disclosure on revoked consent

# Integration

~~~text
Scoped DocRef and RecipientScope
   ↓
Access minimal metadata only with current grant
   ↓
Authorized document reference review
~~~

# Scalability

Page indexed document reference records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior document reference status and immutable history.

# Serialization

Versioned scope, DocRef and RecipientScope, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Repeated request after revocation yields no names.
