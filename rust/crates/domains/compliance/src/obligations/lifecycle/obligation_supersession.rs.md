<!-- Keep earlier closed obligations immutable; planned design only, no implementation claimed. -->

# Ownership

This file owns keep earlier closed obligations immutable for OriginalObligationRef, successor and source history.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Successor doesn't overwrite historic outcomes

# Integration

~~~text
Scoped OriginalObligationRef, successor and source history
   ↓
Keep earlier closed obligations immutable
   ↓
Authorized obligation supersession review
~~~

# Scalability

Page indexed obligation supersession records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior obligation supersession status and immutable history.

# Serialization

Versioned scope, OriginalObligationRef, successor and source history, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Changed source under equal totals blocks migration.
