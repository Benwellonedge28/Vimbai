<!-- Preserve nonrevealing errors; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve nonrevealing errors for ScopedRequest and ReasonCode.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Cross-Book denial omits record metadata

# Integration

~~~text
Scoped ScopedRequest and ReasonCode
   ↓
Preserve nonrevealing errors
   ↓
Authorized errors review
~~~

# Scalability

Page indexed errors records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior errors status and immutable history.

# Serialization

Versioned scope, ScopedRequest and ReasonCode, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Same-named party produces no disclosure.
