<!-- Keep effective dates and recorded dates distinct; planned design only, no implementation claimed. -->

# Ownership

This file owns keep effective dates and recorded dates distinct for RetroactiveDateTerms and recorded cut.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Do not backfill missing proof

# Integration

~~~text
Scoped RetroactiveDateTerms and recorded cut
   ↓
Keep effective dates and recorded dates distinct
   ↓
Authorized retroactive date review
~~~

# Scalability

Page indexed retroactive date records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior retroactive date status and immutable history.

# Serialization

Versioned scope, RetroactiveDateTerms and recorded cut, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Old quote preserved and cover unknown.
