<!-- Scope new procedure metadata to engagement; planned design only, no implementation claimed. -->

# Ownership

This file owns scope new procedure metadata to engagement for RegistryOpId and engagement context.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Registration no new scope approval

# Integration

~~~text
Scoped RegistryOpId and engagement context
   ↓
Scope new procedure metadata to engagement
   ↓
Authorized registration review
~~~

# Scalability

Page indexed registration records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior registration status and immutable history.

# Serialization

Versioned scope, RegistryOpId and engagement context, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** E2 record denied under E1.
