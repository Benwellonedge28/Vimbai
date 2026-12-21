<!-- Verify enrolled sponsor links by scope; planned design only, no implementation claimed. -->

# Ownership

This file owns verify enrolled sponsor links by scope for RegistrationRef and stable scheme key.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No migrating from display text alone

# Integration

~~~text
Scoped RegistrationRef and stable scheme key
   ↓
Verify enrolled sponsor links by scope
   ↓
Authorized sponsor registration review
~~~

# Scalability

Page indexed sponsor registration records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior sponsor registration status and immutable history.

# Serialization

Versioned scope, RegistrationRef and stable scheme key, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Swapped member-sponsor map blocks activation.
